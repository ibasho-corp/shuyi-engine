//! The output that discards: a thread that calls the callback as often as a device
//! would, for tests and for a machine with no sound.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::firsts::Firsts;
use crate::{Callback, OutputConfig};

/// See the [module docs](self).
pub(crate) struct NullOutput {
    stop: Arc<AtomicBool>,
    held: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    firsts: Arc<Firsts>,
}

impl NullOutput {
    pub(crate) fn open(config: OutputConfig, callback: Callback) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let held = Arc::new(AtomicBool::new(false));
        let firsts = Arc::new(Firsts::new());
        let (thread_stop, thread_held) = (Arc::clone(&stop), Arc::clone(&held));
        let thread_firsts = Arc::clone(&firsts);
        let thread = std::thread::Builder::new()
            .name("sound-null".to_owned())
            .spawn(move || {
                run(
                    config,
                    &callback,
                    &thread_stop,
                    &thread_held,
                    &thread_firsts,
                );
            })
            .ok();
        Self {
            stop,
            held,
            thread,
            firsts,
        }
    }

    /// When it first called the callback, and the callback first gave sound.
    pub(crate) fn firsts(&self) -> (Option<Instant>, Option<Instant>) {
        self.firsts.get()
    }

    pub(crate) fn hold(&self, on: bool) {
        self.held.store(on, Ordering::Release);
    }
}

impl Drop for NullOutput {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            // It waits a period at a time, and comes out of that at once for this.
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

fn run(
    config: OutputConfig,
    callback: &Callback,
    stop: &AtomicBool,
    held: &AtomicBool,
    firsts: &Firsts,
) {
    let channels = usize::from(config.channels.count());
    let frames = usize::try_from(config.frames.max(1)).unwrap_or(1);
    let mut block = vec![0; frames * channels];
    let period =
        Duration::from_secs_f64(f64::from(config.frames.max(1)) / f64::from(config.rate.max(1)));
    // A sleep's overshoot makes it a little slower than a device, which nothing here
    // can hear: what plays only ends a little late.
    while !stop.load(Ordering::Acquire) {
        std::thread::park_timeout(period);
        if stop.load(Ordering::Acquire) || held.load(Ordering::Acquire) {
            continue;
        }
        if let Ok(mut callback) = callback.try_lock() {
            let began = Instant::now();
            firsts.called(began);
            callback(&mut block);
            firsts.gave(&block, &0, began);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    use shuyi_sound::Channels;

    use super::*;

    fn counted() -> (Arc<AtomicUsize>, Callback) {
        let count = Arc::new(AtomicUsize::new(0));
        let inner = Arc::clone(&count);
        let callback: Callback = Arc::new(Mutex::new(move |out: &mut [i16]| {
            inner.fetch_add(out.len() / 2, Ordering::AcqRel);
        }));
        (count, callback)
    }

    fn wait_for(what: &str, done: impl Fn() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(20), "{what}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn it_asks_for_blocks_of_the_size_it_was_told_until_dropped() {
        let (count, callback) = counted();
        let config = OutputConfig::new(48_000, Channels::Stereo, 240);
        let output = NullOutput::open(config, callback);
        wait_for("it never asked", || count.load(Ordering::Acquire) >= 480);
        assert_eq!(count.load(Ordering::Acquire) % 240, 0);
        drop(output);
        let after = count.load(Ordering::Acquire);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(count.load(Ordering::Acquire), after, "it stopped");
    }

    #[test]
    fn held_it_asks_for_nothing_and_it_goes_on_after() {
        let (count, callback) = counted();
        let output = NullOutput::open(OutputConfig::new(48_000, Channels::Stereo, 48), callback);
        wait_for("it never asked", || count.load(Ordering::Acquire) > 0);
        output.hold(true);
        // One call may have been on its way.
        std::thread::sleep(Duration::from_millis(20));
        let held = count.load(Ordering::Acquire);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(count.load(Ordering::Acquire), held);
        output.hold(false);
        wait_for("it never went on", || count.load(Ordering::Acquire) > held);
    }
}
