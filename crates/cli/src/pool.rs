//! A pool of threads for the tools that play many slow tries (`playtest`,
//! and later `autobalance`): every item of a work list run on one of `n`
//! threads and timed, the answers given back in the list's order, so what
//! is made of them never depends on the thread count. The clock is the
//! tools'; the core never reads one.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

/// An item's place in the work list, and its timed answer.
type Done<A, E> = (usize, Result<(A, Duration), E>);

/// The threads to use when not told: one a core, or 1 if that's unknown.
pub fn cores() -> usize {
    thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

/// Runs `run` on every item of `work` on `threads` threads (at least one,
/// and no more than there are items): each free thread takes the next item
/// no thread has taken, and times it, so a slow item holds its own thread
/// and no other. The answers come back in `work`'s order with their times,
/// or the first error in that order, whatever the thread count: once an
/// item fails, no thread starts a later one, but the earlier ones all run.
/// A panic in `run` is resumed here, on the calling thread.
pub fn run<T, A, E, F>(work: &[T], threads: usize, run: &F) -> Result<Vec<(A, Duration)>, E>
where
    T: Sync,
    A: Send,
    E: Send,
    F: Fn(&T) -> Result<A, E> + Sync,
{
    let done = run_until(work, threads, run, None, &mut |_| {})?;
    // With no time limit, every item ran.
    Ok(done.into_iter().flatten().collect())
}

/// [`run`], but no thread starts an item once `until` has passed, and
/// `done` hears on the calling thread, each time an item ends, how many
/// have ended: for a tool to say how far it has got
/// ([`crate::progress`]). Each item's answer in `work`'s order, none for
/// an item never started; or the first error in that order.
pub fn run_until<T, A, E, F>(
    work: &[T],
    threads: usize,
    run: &F,
    until: Option<Instant>,
    done: &mut dyn FnMut(usize),
) -> Result<Vec<Option<(A, Duration)>>, E>
where
    T: Sync,
    A: Send,
    E: Send,
    F: Fn(&T) -> Result<A, E> + Sync,
{
    let threads = threads.clamp(1, work.len().max(1));
    // The earliest item that failed yet.
    let failed = AtomicUsize::new(usize::MAX);
    let failed = &failed;
    // The next item no thread has taken. Items are handed out in the list's
    // order, so every one before a failed item has been taken already.
    let next = AtomicUsize::new(0);
    let next = &next;
    let late = move || until.is_some_and(|until| Instant::now() >= until);
    let (ended, ends) = channel::<()>();
    let finished: Vec<Done<A, E>> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                let ended = ended.clone();
                scope.spawn(move || {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = work.get(i) else { break };
                        if i > failed.load(Ordering::Relaxed) || late() {
                            break;
                        }
                        let started = Instant::now();
                        let answer = run(item).map(|a| (a, started.elapsed()));
                        if answer.is_err() {
                            failed.fetch_min(i, Ordering::Relaxed);
                        }
                        done.push((i, answer));
                        let _ = ended.send(());
                    }
                    done
                })
            })
            .collect();
        // Each worker holds a sender: the count ends when they all have.
        drop(ended);
        for (count, ()) in ends.iter().enumerate() {
            done(count + 1);
        }
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    let mut answers: Vec<Option<Result<(A, Duration), E>>> = work.iter().map(|_| None).collect();
    for (i, answer) in finished {
        answers[i] = Some(answer);
    }
    answers.into_iter().map(Option::transpose).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::{Condvar, Mutex};

    /// Item `i` of `n` sleeps longer the earlier it is, so the threads
    /// finish them out of order.
    fn slow(n: u64) -> impl Fn(&u64) -> Result<u64, String> + Sync {
        move |&i| {
            thread::sleep(Duration::from_millis(n - i));
            Ok(i * 10)
        }
    }

    #[test]
    fn the_answers_come_back_in_the_works_order_whatever_the_thread_count() {
        let work: Vec<u64> = (0..12).collect();
        let want: Vec<u64> = work.iter().map(|i| i * 10).collect();
        for threads in [0, 1, 3, 4, 12, 50] {
            let done = run(&work, threads, &slow(12)).unwrap();
            let answers: Vec<u64> = done.iter().map(|(a, _)| *a).collect();
            assert_eq!(answers, want, "{threads} thread(s)");
            // Each item slept its time, and was timed doing it.
            assert!(done[0].1 >= Duration::from_millis(12), "{:?}", done[0].1);
        }
        let found = run(&[] as &[u64], 4, &slow(0)).unwrap();
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(
            cores(),
            thread::available_parallelism().map_or(1, std::num::NonZero::get)
        );
    }

    #[test]
    fn the_first_error_in_the_works_order_stops_it() {
        let work: Vec<u64> = (0..40).collect();
        let fails = |&i: &u64| {
            if i % 7 == 3 {
                Err(format!("item {i}"))
            } else {
                Ok(i)
            }
        };
        assert_eq!(run(&work, 1, &fails).unwrap_err(), "item 3");
        // On one thread, nothing after the failing item runs.
        let started = AtomicUsize::new(0);
        let counted = |i: &u64| {
            started.fetch_add(1, Ordering::Relaxed);
            fails(i)
        };
        assert!(run(&work, 1, &counted).is_err());
        assert_eq!(started.load(Ordering::Relaxed), 4);
        // On several threads too, though a later item may fail first.
        for threads in [2, 4, 8] {
            assert_eq!(run(&work, threads, &fails).unwrap_err(), "item 3");
        }
    }

    #[test]
    fn the_count_is_heard_on_the_calling_thread_as_items_end() {
        let work: Vec<u64> = (0..9).collect();
        let mut heard = Vec::new();
        let done = run_until(&work, 3, &slow(9), None, &mut |n| heard.push(n)).unwrap();
        assert_eq!(heard, (1..=9).collect::<Vec<_>>());
        assert!(done.iter().all(Option::is_some));
    }

    #[test]
    fn no_item_starts_once_the_time_is_up() {
        let work: Vec<u64> = (0..6).collect();
        // Already past: nothing starts.
        let none = run_until(&work, 2, &slow(6), Some(Instant::now()), &mut |_| {}).unwrap();
        assert!(none.iter().all(Option::is_none), "{none:?}");
        // On one thread, an item outlasts the limit: it ends, and no later
        // one starts (a busy machine may start none at all).
        let long = |&i: &u64| -> Result<u64, String> {
            thread::sleep(Duration::from_millis(60));
            Ok(i)
        };
        let until = Instant::now() + Duration::from_millis(30);
        let one = run_until(&work, 1, &long, Some(until), &mut |_| {}).unwrap();
        assert!(one.iter().filter(|a| a.is_some()).count() <= 1, "{one:?}");
        assert!(one[1..].iter().all(Option::is_none), "{one:?}");
        // A limit far off stops nothing.
        let later = Instant::now() + Duration::from_secs(3600);
        let all = run_until(&work, 2, &slow(6), Some(later), &mut |_| {}).unwrap();
        assert!(all.iter().all(Option::is_some), "{all:?}");
    }

    /// The guard of the share-out: a slow item holds its own thread and no
    /// other. Each even item waits for three threads to have taken one, and
    /// the odd ones return at once. A fixed share of the list per thread
    /// gives the even items to two of four threads, so that wait times out.
    #[test]
    fn a_free_thread_takes_the_next_item_however_slow_the_others_are() {
        let work: Vec<usize> = (0..16).collect();
        let slow_on = Mutex::new(HashSet::new());
        let joined = Condvar::new();
        let play = |&i: &usize| -> Result<usize, String> {
            if i % 2 == 0 {
                let mut ids = slow_on.lock().unwrap();
                ids.insert(thread::current().id());
                joined.notify_all();
                let (_ids, waited) = joined
                    .wait_timeout_while(ids, Duration::from_secs(30), |ids| ids.len() < 3)
                    .unwrap();
                if waited.timed_out() {
                    return Err(format!("item {i}: no third thread took a slow item"));
                }
            }
            Ok(i)
        };
        let done = run(&work, 4, &play).unwrap();
        // Whichever thread played each, the answers are in the list's order.
        let answers: Vec<usize> = done.iter().map(|(a, _)| *a).collect();
        assert_eq!(answers, work);
    }

    #[test]
    #[should_panic(expected = "a bug in a try")]
    fn a_panic_on_a_thread_is_resumed_here() {
        let work = [1, 2, 3];
        let _ = run(&work, 3, &|&i: &i32| -> Result<i32, String> {
            assert!(i != 2, "a bug in a try");
            Ok(i)
        });
    }
}
