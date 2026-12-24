//! Several threads counting at once: each in a lane of its own, with sums
//! that stay exact and a peak within its bound (ADR-0263).

use super::super::lanes::{Claim, LANES, Level, Part, STEP};
use super::super::{Tagged, tags, thread};
use super::*;
use crate::TagCounts;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Barrier, Mutex};

type Heap = CountingAlloc<System, Tagged>;

/// The most a peak is off for each thread that allocates.
const BOUND: usize = 2 * STEP;

/// A block's address and size, to hand to another thread.
#[derive(Debug, Clone, Copy)]
struct Handed(*mut u8, usize);

// SAFETY: a block of the system's, which any thread may free.
unsafe impl Send for Handed {}

/// A block of `size` bytes from `heap` under `tag`.
fn alloc_in(heap: &Heap, tag: u16, size: usize) -> Handed {
    let before = tags::enter(tag);
    // SAFETY: every caller's size is above zero.
    let block = unsafe { heap.alloc(layout(size)) };
    tags::leave(before);
    if !block.is_null() {
        return Handed(block, size);
    }
    unreachable!("the heap gave no block")
}

fn grow_in(heap: &Heap, tag: u16, Handed(block, size): Handed, new_size: usize) -> Handed {
    let before = tags::enter(tag);
    // SAFETY: `block` is `heap`'s, of `size` bytes, and `new_size` is above
    // zero.
    let moved = unsafe { heap.realloc(block, layout(size), new_size) };
    tags::leave(before);
    if !moved.is_null() {
        return Handed(moved, new_size);
    }
    unreachable!("the heap moved no block")
}

fn free_in(heap: &Heap, Handed(block, size): Handed) {
    // SAFETY: `block` is `heap`'s, of `size` bytes.
    unsafe { heap.dealloc(block, layout(size)) };
}

/// `heap`'s rows as (tag, live bytes, live blocks, allocated bytes).
fn rows(heap: &Heap) -> Vec<(u16, u64, u32, u64)> {
    let row = |r: TagCounts| (r.tag, r.live_bytes, r.live_blocks, r.allocated_bytes);
    heap.rows().into_iter().map(row).collect()
}

/// A level counted in one part, as the lane `claim` counts, and what each
/// change leaves: the bytes its part holds back, the live bytes, the peak.
fn after(claim: Claim, changes: &[isize]) -> Vec<(usize, usize, usize)> {
    let (level, part) = (Level::new(), Part::new());
    let all = || std::iter::once(&part);
    let change = |&more: &isize| {
        level.change(claim, &part, more, all);
        (part.held(), level.live(all()), level.peak(all()))
    };
    changes.iter().map(change).collect()
}

/// A lane keeps under `STEP` bytes to itself, and moves them on at `STEP`:
/// one thread's own, and the shared one.
#[test]
fn a_lane_holds_back_less_than_a_step() {
    assert_eq!(BOUND, 65_536, "the bound the docs give");
    let step = STEP.cast_signed();
    for claim in [Claim::of(0), Claim::shared()] {
        let changes = [step - 1, 1, 10, -4, step, 1 - step, -10];
        let got = after(claim, &changes);
        let mut live = 0;
        let mut most = 0;
        for (&more, &(_, now, peak)) in changes.iter().zip(&got) {
            live += more;
            most = most.max(live);
            assert_eq!((now, peak), (live.cast_unsigned(), most.cast_unsigned()));
        }
        let held: Vec<usize> = got.iter().map(|&(held, ..)| held).collect();
        // A block of a step or more moves on alone from the shared lane,
        // and with what the lane holds from a thread's own.
        let held_after_big = if claim.is_shared() { 6 } else { 0 };
        assert_eq!(held[..5], [STEP - 1, 0, 10, 6, held_after_big]);
        // The bytes held back go below zero by themselves too.
        assert!(held[5].cast_signed().unsigned_abs() < STEP);
    }
}

/// Blocks made and freed on two threads, `(thread, bytes)`, read only at the
/// end: the peak read, and the true one.
fn unread_peak(changes: &[(usize, isize)]) -> (usize, usize) {
    let (level, parts) = (Level::new(), [Part::new(), Part::new()]);
    let (mut live, mut most) = (0, 0);
    for &(thread, more) in changes {
        level.change(Claim::of(thread), &parts[thread], more, || parts.iter());
        live += more;
        most = most.max(live);
    }
    assert_eq!(level.live(parts.iter()), live.cast_unsigned());
    (level.peak(parts.iter()), most.cast_unsigned())
}

/// What a peak isn't, when a thread frees what another allocated and nothing
/// reads between: exact. It is off either way, within the bound.
#[test]
fn a_peak_is_within_its_bound_when_another_thread_frees() {
    // Too high: the block freed elsewhere is still in the lane's highest
    // point.
    assert_eq!(unread_peak(&[(0, 100), (1, -100), (0, 100)]), (200, 100));
    // Too low: the bytes were freed elsewhere after the highest point.
    let kib = 1024;
    let low = unread_peak(&[(0, 24 * kib), (1, -8 * kib), (0, -16 * kib)]);
    assert_eq!(low, (16 * 1024, 24 * 1024));
    // As far off as two threads can bring it, each just under a step.
    let step = STEP.cast_signed() - 1;
    let mut far = vec![(0, step), (1, -step)];
    far.extend([(0, -step), (1, step)]);
    far.extend([(1, step), (0, -step)]);
    for changes in [&far[..2], &far[..4], &far[2..], &far[..]] {
        let (read, most) = unread_peak(&[&[(0, 4 * step)], changes].concat());
        assert!(read.abs_diff(most) <= 2 * BOUND, "{read} for {most}");
    }
}

#[test]
fn only_the_last_lane_is_shared() {
    assert!(Claim::shared().is_shared());
    assert_eq!(Claim::shared(), Claim::of(LANES - 1));
    assert!(!Claim::of(LANES - 2).is_shared());
}

/// This thread's lane.
fn my_lane() -> Claim {
    thread::with(thread::Thread::lane).unwrap()
}

/// Held by the tests that look at which lanes threads get: one of them
/// takes them all, and the tests share the process.
static ALL_LANES: Mutex<()> = Mutex::new(());

/// [`ALL_LANES`], also after a test failed holding it.
fn all_lanes() -> std::sync::MutexGuard<'static, ()> {
    ALL_LANES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// What keeps threads from waiting for each other: two that run at once
/// never write the same cache line.
#[test]
fn threads_at_once_count_in_lanes_of_their_own() {
    let _held = all_lanes();
    let heap = Heap::with_tags(System);
    let start = Barrier::new(8);
    let lanes = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let lane = my_lane();
                let words = std::ptr::from_ref(heap.total.lanes.of(lane)).addr();
                let (counted, table) = heap.tags.tables.of(lane);
                assert_eq!(counted, lane);
                lanes
                    .lock()
                    .unwrap()
                    .extend([words / 128, std::ptr::from_ref(table).addr() / 128]);
                assert_eq!(words % 128, 0);
                assert_eq!(std::ptr::from_ref(table).addr() % 128, 0);
                start.wait();
            });
        }
    });
    let mut lanes = lanes.into_inner().unwrap();
    lanes.sort_unstable();
    lanes.dedup();
    assert_eq!(lanes.len(), 16);
}

#[test]
fn a_thread_keeps_its_lane_until_it_ends() {
    let _held = all_lanes();
    // On a thread of its own: this one may have started while another test
    // had every lane.
    let kept = std::thread::spawn(|| {
        let mine = my_lane();
        assert_ne!(mine, Claim::shared());
        // More threads one after another than there are lanes: each gives
        // its lane back, or the last ones would share.
        for _ in 0..2 * LANES {
            let theirs = std::thread::spawn(my_lane).join().unwrap();
            assert_ne!(theirs, mine);
            assert_ne!(theirs, Claim::shared());
        }
        assert_eq!(my_lane(), mine);
    });
    kept.join().unwrap();
}

/// Threads past the lanes share one, and count in it exactly.
#[test]
fn threads_past_the_lanes_share_one_and_lose_nothing() {
    let _held = all_lanes();
    let heap = Heap::with_tags(System);
    let threads = LANES + 8;
    let start = Barrier::new(threads);
    let shared = Mutex::new(0);
    std::thread::scope(|scope| {
        let work = |_| {
            scope.spawn(|| {
                if my_lane() == Claim::shared() {
                    *shared.lock().unwrap() += 1;
                }
                start.wait();
                for n in 1..200 {
                    // Past `STEP` at times, so the bytes move too.
                    let block = alloc_in(&heap, 4, n * 300);
                    free_in(&heap, grow_in(&heap, 5, block, n * 400));
                }
                alloc_in(&heap, 6, 10);
            })
        };
        let workers: Vec<_> = (0..threads).map(work).collect();
        // Joined one by one: a scope's end alone doesn't wait for a thread
        // to give its lane back.
        for worker in workers {
            worker.join().unwrap();
        }
    });
    assert!(*shared.lock().unwrap() >= 8);
    let n = u64::try_from(threads).unwrap();
    let steps = 199 * 200 / 2 * n;
    assert_eq!(heap.live_bytes(), threads * 10);
    assert_eq!(
        rows(&heap),
        [
            (4, 0, 0, steps * 300),
            (5, 0, 0, steps * 400),
            (6, 10 * n, u32::try_from(threads).unwrap(), 10 * n),
        ]
    );
    assert_eq!(
        heap.take_allocs(),
        u32::try_from(threads * (199 * 2 + 1)).unwrap()
    );
}

/// One lane goes below zero, and the sum doesn't.
#[test]
fn a_block_freed_on_another_thread_leaves_the_counts_exact() {
    let heap = Heap::with_tags(System);
    for size in [100, STEP - 1, STEP, 10 * STEP] {
        let bytes = u64::try_from(size).unwrap();
        let block = alloc_in(&heap, 3, size);
        assert_eq!(heap.live_bytes(), size);
        let heap = &heap;
        std::thread::scope(|scope| {
            scope.spawn(move || free_in(heap, block));
        });
        assert_eq!(heap.live_bytes(), 0);
        assert_eq!(heap.peak_bytes(), size);
        let [row] = heap.rows()[..] else { panic!() };
        assert_eq!((row.live_bytes, row.live_blocks), (0, 0));
        assert_eq!(row.peak_bytes, bytes);
    }
}

#[test]
fn a_thread_that_ends_leaves_its_counts_behind() {
    let heap = Heap::with_tags(System);
    let kept = std::thread::scope(|scope| {
        let worker = scope.spawn(|| [alloc_in(&heap, 7, 100), alloc_in(&heap, 7, 50)]);
        worker.join().unwrap()
    });
    assert_eq!(heap.counts(), Counts::new(150).with_allocs(2));
    assert_eq!(rows(&heap), [(7, 150, 2, 150)]);
    for block in kept {
        free_in(&heap, block);
    }
    assert_eq!(rows(&heap), [(7, 0, 0, 150)]);
}

/// Two threads that take the calls while others make them: each call is in
/// one answer, never in two.
#[test]
fn calls_taken_by_two_threads_are_each_taken_once() {
    const CALLS: usize = 20_000;
    let heap = Heap::with_tags(System);
    let left = std::sync::atomic::AtomicUsize::new(2);
    let taken: u32 = std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                for _ in 0..CALLS {
                    free_in(&heap, alloc_in(&heap, 1, 8));
                }
                left.fetch_sub(1, std::sync::atomic::Ordering::Release);
            });
        }
        let take = || {
            let mut sum = 0;
            while left.load(std::sync::atomic::Ordering::Acquire) > 0 {
                sum += heap.take_allocs();
            }
            sum
        };
        let takers = [scope.spawn(take), scope.spawn(take)];
        takers.into_iter().map(|t| t.join().unwrap()).sum()
    });
    let all = taken + heap.take_allocs();
    assert_eq!(all, u32::try_from(2 * CALLS).unwrap());
    assert_eq!(heap.take_allocs(), 0);
}

/// Two threads that never hold much at once: the peak isn't the sum of
/// all they ever held.
#[test]
fn a_reading_starts_each_threads_highest_point_again() {
    let heap = Heap::with_tags(System);
    std::thread::scope(|scope| {
        scope.spawn(|| free_in(&heap, alloc_in(&heap, 1, 9000)));
    });
    assert_eq!(heap.peak_bytes(), 9000);
    let mine = alloc_in(&heap, 1, 8000);
    assert_eq!(heap.peak_bytes(), 9000);
    heap.reset_peak();
    assert_eq!(heap.peak_bytes(), 8000);
    free_in(&heap, mine);
}

/// One step of a run spread over threads: the thread that does it, the tag
/// current there, and what it does, as in the other models.
#[derive(Debug, Clone)]
enum Step {
    Alloc(usize),
    Grow(usize, usize),
    Free(usize),
}

fn step() -> impl Strategy<Value = (usize, u16, Step)> {
    // Up to past `STEP`, so the bytes are held back and moved both.
    let size = || prop_oneof![1usize..4096, 1usize..100_000];
    let step = prop_oneof![
        size().prop_map(Step::Alloc),
        (any::<usize>(), size()).prop_map(|(i, n)| Step::Grow(i, n)),
        any::<usize>().prop_map(Step::Free),
    ];
    (0usize..3, 0u16..3, step)
}

/// What a worker is told to do, and the block it answers with.
type Order = (u16, Option<Handed>, usize);

/// Does each order: a block grown to a size, or made, or (size 0) freed.
fn worker(heap: &Heap, orders: &Receiver<Order>, done: &Sender<Option<Handed>>) {
    for (tag, block, size) in orders {
        let answer = match (block, size) {
            (Some(block), 0) => {
                free_in(heap, block);
                None
            }
            (Some(block), size) => Some(grow_in(heap, tag, block, size)),
            (None, size) => Some(alloc_in(heap, tag, size)),
        };
        done.send(answer).unwrap();
    }
}

proptest! {
    /// A lane alone, its thread's own or the shared one, keeps the exact
    /// peak however rarely it is read.
    #[test]
    fn one_lane_keeps_the_exact_peak(
        changes in proptest::collection::vec((any::<bool>(), 1isize..100_000), 0..64),
        shared in any::<bool>(),
        every in 1usize..64,
    ) {
        let claim = if shared { Claim::shared() } else { Claim::of(0) };
        let (level, part) = (Level::new(), Part::new());
        let all = || std::iter::once(&part);
        let (mut live, mut most) = (0isize, 0);
        for (n, (grows, bytes)) in changes.into_iter().enumerate() {
            // Never more freed than there is.
            let more = if grows { bytes } else { -bytes.min(live) };
            level.change(claim, &part, more, all);
            live += more;
            most = most.max(live);
            if n % every == 0 {
                prop_assert_eq!(level.peak(all()), most.cast_unsigned());
            }
        }
        prop_assert_eq!(level.live(all()), live.cast_unsigned());
        prop_assert_eq!(level.peak(all()), most.cast_unsigned());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Three threads take turns on the same blocks. Read after each step,
    /// one thread allocates between two readings, and every number is the
    /// model's. Read at the end alone, the peak is within its bound.
    #[test]
    fn threads_in_turn_count_as_the_model_does(
        steps in proptest::collection::vec(step(), 0..96),
        reads in any::<bool>(),
    ) {
        let heap = Heap::with_tags(System);
        std::thread::scope(|scope| {
            let (orders, inboxes): (Vec<Sender<Order>>, Vec<_>) =
                (0..3).map(|_| channel()).unzip();
            let mut answers = Vec::new();
            for inbox in inboxes {
                // A channel each: a worker that panics closes its own, and
                // the test fails rather than waits.
                let (done, answer) = channel();
                answers.push(answer);
                let heap = &heap;
                scope.spawn(move || worker(heap, &inbox, &done));
            }
            // The threads that allocated or freed.
            let mut busy = std::collections::BTreeSet::new();
            let mut ask = |thread: usize, order: Order| {
                busy.insert(thread);
                orders[thread].send(order).unwrap();
                answers[thread].recv().unwrap()
            };
            let mut blocks: Vec<(u16, Handed)> = Vec::new();
            let mut most = 0;
            let mut most_by_tag = [0u64; 3];
            for (thread, tag, step) in steps {
                match step {
                    Step::Alloc(size) => {
                        blocks.push((tag, ask(thread, (tag, None, size)).unwrap()));
                    }
                    Step::Grow(i, size) if !blocks.is_empty() => {
                        let i = i % blocks.len();
                        let moved = ask(thread, (tag, Some(blocks[i].1), size));
                        blocks[i] = (tag, moved.unwrap());
                    }
                    Step::Free(i) if !blocks.is_empty() => {
                        let (_, block) = blocks.swap_remove(i % blocks.len());
                        ask(thread, (tag, Some(block), 0));
                    }
                    Step::Grow(..) | Step::Free(_) => {}
                }
                let live: usize = blocks.iter().map(|(_, b)| b.1).sum();
                most = most.max(live);
                if reads {
                    prop_assert_eq!(heap.live_bytes(), live);
                    prop_assert_eq!(heap.peak_bytes(), most);
                }
                let rows = if reads { heap.rows() } else { Vec::new() };
                for (tag, most) in (0u16..).zip(&mut most_by_tag) {
                    let mine = blocks.iter().filter(|(t, _)| *t == tag);
                    let (count, bytes) = mine.fold((0, 0), |(n, sum), (_, b)| (n + 1, sum + b.1));
                    *most = (*most).max(u64::try_from(bytes).unwrap());
                    let row = rows.iter().find(|r| r.tag == tag);
                    prop_assert!(!reads || count == 0 || row.is_some(), "no row {}", tag);
                    if let Some(row) = row {
                        prop_assert_eq!((row.live_blocks, row.live_bytes), (count, bytes as u64));
                        prop_assert_eq!(row.peak_bytes, *most);
                    }
                }
            }
            let bound = if reads || busy.len() <= 1 {
                0
            } else {
                busy.len() * BOUND
            };
            let off = heap.peak_bytes().abs_diff(most);
            prop_assert!(off <= bound, "off by {}, over {}", off, bound);
            for (_, block) in blocks {
                free_in(&heap, block);
            }
            prop_assert_eq!(heap.live_bytes(), 0);
            Ok(())
        })?;
    }
}

/// Threads allocate, grow and free all at once, hand blocks on to each
/// other, and end while others run; a reader reads all the while.
#[test]
fn threads_at_once_leave_every_count_exact() {
    const THREADS: usize = 6;
    const ROUNDS: usize = 3000;
    let heap = Heap::with_tags(System);
    let kept = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for wave in 0..2 {
            let start = &*Box::leak(Box::new(Barrier::new(THREADS)));
            let workers: Vec<_> = (0..THREADS)
                .map(|n| {
                    let (heap, kept) = (&heap, &kept);
                    scope.spawn(move || {
                        let tag = u16::try_from(n % 3).unwrap();
                        start.wait();
                        for round in 0..ROUNDS {
                            let size = 1 + (round * 37 + n) % 5000;
                            let block = grow_in(heap, tag, alloc_in(heap, 3, size), size + 8);
                            kept.lock().unwrap().push(block);
                            // Mostly another thread's.
                            let other = kept.lock().unwrap().swap_remove(0);
                            free_in(heap, other);
                        }
                        // It ends with this one still live.
                        kept.lock().unwrap().push(alloc_in(heap, 9, 1000 + wave));
                    })
                })
                .collect();
            for _ in 0..50 {
                // No block is much over 5 KB, and few live at once.
                assert!(heap.peak_bytes() < 1 << 20);
                heap.live_bytes();
                heap.rows();
            }
            for worker in workers {
                worker.join().unwrap();
            }
        }
    });
    let kept = kept.into_inner().unwrap();
    let live: usize = kept.iter().map(|b| b.1).sum();
    assert_eq!(heap.live_bytes(), live);
    assert_eq!(kept.len(), 2 * THREADS);
    let rows = heap.rows();
    let bytes: u64 = rows.iter().map(|r| r.live_bytes).sum();
    let blocks: u32 = rows.iter().map(|r| r.live_blocks).sum();
    assert_eq!((bytes, blocks), (live as u64, 12));
    let calls = 2 * THREADS * (ROUNDS * 2 + 1);
    assert_eq!(heap.take_allocs(), u32::try_from(calls).unwrap());
    for block in kept {
        free_in(&heap, block);
    }
    assert_eq!(heap.live_bytes(), 0);
    assert!(
        heap.rows()
            .iter()
            .all(|r| (r.live_bytes, r.live_blocks) == (0, 0))
    );
}
