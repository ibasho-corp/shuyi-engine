//! The one thread that decodes the bank's files, while there are any.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::JoinHandle;

use super::{Bytes, Decoded, Decoding};

/// The most files with the thread at once, so that one wanted all of a sudden is soon
/// its turn.
pub(super) const MOST_OUT: usize = 8;
/// The bytes with the thread past which it is given no more, for the same reason.
pub(super) const MOST_OUT_BYTES: usize = 1 << 20;

/// The thread, if there is one.
#[derive(Default)]
pub(super) enum Helper {
    /// None is needed yet, or any more.
    #[default]
    Idle,
    /// It decodes.
    Busy(Thread),
    /// None starts, or it died: the frame's share decodes.
    Gone,
}

/// A thread that decodes files in the order it is given them.
pub(super) struct Thread {
    /// Taken when it is to end.
    files: Option<Sender<(String, Bytes)>>,
    back: Receiver<(String, Decoded)>,
    /// The files it has, and how many bytes each is.
    out: BTreeMap<String, usize>,
    stop: Arc<AtomicBool>,
    /// Taken when it is waited for.
    handle: Option<JoinHandle<()>>,
}

impl Thread {
    /// Starts it running `decode` on each file, or says that the system has no thread
    /// to give.
    pub(super) fn start(
        decode: impl Fn(&str, Bytes, &AtomicBool) -> Option<Decoded> + Send + 'static,
    ) -> Option<Self> {
        let (files, given) = channel::<(String, Bytes)>();
        let (done, back) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let work = move || {
            for (file, bytes) in given {
                let Some(decoded) = decode(&file, bytes, &stopping) else {
                    return;
                };
                if done.send((file, decoded)).is_err() {
                    return;
                }
            }
        };
        let thread = std::thread::Builder::new().name("sound-load".to_owned());
        let handle = thread.spawn(work).ok()?;
        Some(Self {
            files: Some(files),
            back,
            out: BTreeMap::new(),
            stop,
            handle: Some(handle),
        })
    }
}

/// Ends it at its next chunk and waits for that: a game that closes while its sounds
/// load leaves nothing running.
impl Drop for Thread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.files = None;
        if let Some(handle) = self.handle.take() {
            // It has no more to say: a panic of its was the crash report's.
            let _ = handle.join();
        }
    }
}

/// `bytes` of the file `file` decoded, unless told to `stop` first.
fn decode(file: &str, bytes: Bytes, stop: &AtomicBool) -> Option<Decoded> {
    let stop = || stop.load(Ordering::Acquire);
    if stop() {
        return None;
    }
    match Decoding::new(file, bytes) {
        Ok(mut decoding) => decoding.run(stop),
        Err(why) => Some(Err(why)),
    }
}

impl Helper {
    /// Puts what the thread is done with in `decoded`. One that died fails the files
    /// it had.
    pub(super) fn collect(&mut self, decoded: &mut BTreeMap<String, Decoded>) {
        let Self::Busy(thread) = self else { return };
        loop {
            match thread.back.try_recv() {
                Ok((file, done)) => {
                    thread.out.remove(&file);
                    decoded.insert(file, done);
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => break,
            }
        }
        for file in std::mem::take(&mut thread.out).into_keys() {
            decoded.insert(file, Err("the loading thread stopped".to_owned()));
        }
        *self = Self::Gone;
    }

    /// Whether the thread has the file `file`.
    pub(super) fn has(&self, file: &str) -> bool {
        matches!(self, Self::Busy(thread) if thread.out.contains_key(file))
    }

    /// Whether the thread has enough to do.
    pub(super) fn is_full(&self) -> bool {
        matches!(self, Self::Busy(thread) if thread.out.len() >= MOST_OUT
            || thread.out.values().sum::<usize>() >= MOST_OUT_BYTES)
    }

    /// Gives the thread the file `file`, started for the first, or gives `bytes` back
    /// where there is none.
    pub(super) fn give(&mut self, file: &str, bytes: Bytes) -> Option<Bytes> {
        if matches!(self, Self::Idle) {
            *self = Thread::start(decode).map_or(Self::Gone, Self::Busy);
        }
        let Self::Busy(Thread {
            files: Some(files),
            out,
            ..
        }) = self
        else {
            return Some(bytes);
        };
        let size = bytes.len();
        match files.send((file.to_owned(), bytes)) {
            Ok(()) => {
                out.insert(file.to_owned(), size);
                None
            }
            // It died since the frame began, which the next one sees.
            Err(refused) => Some(refused.0.1),
        }
    }

    /// Ends a thread that has nothing left to do.
    pub(super) fn rest(&mut self) {
        if matches!(self, Self::Busy(thread) if thread.out.is_empty()) {
            *self = Self::Idle;
        }
    }
}
