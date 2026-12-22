//! A value a worker thread makes while the game goes on: a music track or a voice
//! clip is read and opened off the game's thread, which only polls for the result.

use std::sync::mpsc::{self, Receiver, TryRecvError};

/// A value being made on a worker thread.
///
/// Dropping it before the worker is done detaches the thread: the worker
/// finishes and drops the value itself, so nothing leaks.
pub struct Pending<T> {
    rx: Receiver<T>,
    /// The value (or the worker's failure) has been handed out.
    taken: bool,
}

impl<T: Send + 'static> Pending<T> {
    /// Runs `work` on a new thread named `name`.
    pub(crate) fn spawn(name: &str, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                // No one waiting any more: the value is dropped here.
                let _ = tx.send(work());
            });
        // A thread that couldn't start drops `tx`: `poll` reports it.
        drop(spawned);
        Self { rx, taken: false }
    }

    /// The value once the worker is done: `None` before that, then the
    /// value exactly once, then `None` again. A worker that died without
    /// one (it panicked or never started) yields an `Err` instead.
    pub(crate) fn poll(&mut self) -> Option<Result<T, String>> {
        if self.taken {
            return None;
        }
        let result = match self.rx.try_recv() {
            Ok(value) => Ok(value),
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the loading thread stopped".to_owned()),
        };
        self.taken = true;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    use super::*;

    const WAIT: Duration = Duration::from_secs(10);

    /// Polls `pending` until it yields, like `Audio` does once per frame.
    fn wait<T: Send + 'static>(pending: &mut Pending<T>) -> Result<T, String> {
        let start = std::time::Instant::now();
        loop {
            if let Some(result) = pending.poll() {
                return result;
            }
            assert!(start.elapsed() < WAIT, "the worker never finished");
            std::thread::yield_now();
        }
    }

    #[test]
    fn not_ready_until_the_worker_is_done_then_yields_once() {
        let (go_tx, go_rx) = mpsc::channel::<()>();
        let mut pending =
            Pending::spawn("test-load", move || go_rx.recv_timeout(WAIT).map(|()| 42));
        for _ in 0..5 {
            assert!(pending.poll().is_none(), "the worker is still waiting");
        }
        go_tx.send(()).ok();
        assert_eq!(wait(&mut pending), Ok(Ok(42)));
        assert!(pending.poll().is_none(), "yielded exactly once");
        assert!(pending.poll().is_none());
    }

    /// Records its own drop.
    struct Tracked(mpsc::Sender<()>);

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.0.send(()).ok();
        }
    }

    #[test]
    fn a_dropped_pending_value_is_dropped_by_the_worker() {
        let (go_tx, go_rx) = mpsc::channel::<()>();
        let (dropped_tx, dropped_rx) = mpsc::channel();
        let pending = Pending::spawn("test-load", move || {
            go_rx.recv_timeout(WAIT).ok();
            Tracked(dropped_tx)
        });
        drop(pending);
        assert_eq!(
            dropped_rx.recv_timeout(Duration::from_millis(50)),
            Err(RecvTimeoutError::Timeout),
            "the value doesn't exist yet"
        );
        go_tx.send(()).ok();
        assert_eq!(dropped_rx.recv_timeout(WAIT), Ok(()), "freed, not leaked");
    }

    #[test]
    fn a_worker_that_panics_is_an_error_once() {
        let mut pending: Pending<u8> = Pending::spawn("test-load", || panic!("decode failed"));
        assert_eq!(wait(&mut pending), Err("the loading thread stopped".into()));
        assert!(pending.poll().is_none());
    }
}
