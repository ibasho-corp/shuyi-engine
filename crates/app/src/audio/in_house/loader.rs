//! The sound files decoded while the game runs, for the bank.
//!
//! The player says each frame which files it waits for, the most wanted first
//! ([`Loader::share`]), and the frame does its share, about [`SHARE_S`]: it reads
//! files, as a game's own hook runs on the game's thread alone, and hands their bytes to
//! one thread that decodes them ([`Thread`]). Where there are no threads (the web, or a
//! system that starts none), the share decodes too, a chunk at a time: a file the
//! share's end cuts short goes on in the next, after any the player has come to
//! want more. What is decoded waits here until the player takes it.

use std::borrow::Cow;
use std::collections::BTreeMap;

use shuyi_assets::audio::decode_to_wav;
use shuyi_sound::flac::FlacSource;
use shuyi_sound::mix::SharedPcm;
use shuyi_sound::mp3::Mp3Source;
use shuyi_sound::vorbis::VorbisSource;
use shuyi_sound::wav::WavSource;
use shuyi_sound::{Error, Limits, Pcm, Source};

use super::Kind;

#[cfg(not(target_arch = "wasm32"))]
mod thread;
#[cfg(not(target_arch = "wasm32"))]
use thread::Helper;

/// How long a frame spends on the sounds still to load, in seconds: a quarter of one at
/// 60 a second (*tunable*). One read, or the opening of one file, may run past it.
pub(super) const SHARE_S: f64 = 0.004;
/// The samples decoded between two looks at the clock.
const CHUNK: usize = 4096;
/// The most samples asked room for ahead, as a file's header may lie: 12 s in stereo.
const MOST_RESERVED: u64 = 1 << 20;

/// A sound file's bytes, as the game's hook handed them over.
pub(super) type Bytes = Cow<'static, [u8]>;

/// What decoding a file gave: its samples, or why it doesn't decode.
pub(super) type Decoded = Result<SharedPcm, String>;

/// A sound file as it is looked for.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Found {
    /// Its bytes, to decode.
    Bytes(Bytes),
    /// It isn't there yet, or the browser still reads it.
    Later,
    /// The browser was just asked about it, which copied its bytes.
    #[cfg(any(test, target_arch = "wasm32"))]
    Asked,
    /// It can't be played, and why.
    Failed(&'static str),
}

/// A sound file being decoded whole, for the bank.
pub(super) struct Decoding<'a> {
    source: Box<dyn Source + Send + 'a>,
    samples: Vec<i16>,
    limits: Limits,
}

impl<'a> Decoding<'a> {
    /// Opens the sound file `file`, which holds `bytes`: nothing but a sound effect's
    /// numbers is decoded yet. A FLAC or MP3 file goes to the mixer's own decoder, as
    /// a track does, so that it too is decoded in chunks.
    pub(super) fn new(file: &str, bytes: Cow<'a, [u8]>) -> Result<Self, String> {
        let bytes = match Kind::of(&bytes) {
            Ok(_) => bytes,
            Err(_) => match decode_to_wav(file, &bytes) {
                Some(wav) => Cow::Owned(wav?),
                None => bytes,
            },
        };
        let limits = Limits::default();
        let failed = |e: Error| e.to_string();
        let source: Box<dyn Source + Send + 'a> = match Kind::of(&bytes)? {
            Kind::Wav => Box::new(WavSource::new(bytes, &limits).map_err(failed)?),
            Kind::Ogg => Box::new(VorbisSource::new(bytes, &limits).map_err(failed)?),
            Kind::Flac => Box::new(FlacSource::new(bytes, &limits).map_err(failed)?),
            // Without the walk over its frames for a length nobody asks here.
            Kind::Mp3 => Box::new(Mp3Source::unscanned(bytes, &limits).map_err(failed)?),
        };
        let channels = u64::from(source.format().channels.count());
        let known = source.total_frames().unwrap_or(0).saturating_mul(channels);
        let room = usize::try_from(known.min(MOST_RESERVED)).unwrap_or(0);
        Ok(Self {
            source,
            samples: Vec::with_capacity(room),
            limits,
        })
    }

    /// Decodes until the end, which gives the file, or until `stop`, asked after each
    /// chunk, says so.
    pub(super) fn run(&mut self, mut stop: impl FnMut() -> bool) -> Option<Decoded> {
        let format = self.source.format();
        let channels = usize::from(format.channels.count());
        let mut chunk = [0; CHUNK];
        loop {
            match self.source.read(&mut chunk) {
                Ok(0) => {
                    let samples = std::mem::take(&mut self.samples);
                    let pcm = Pcm::new(format, samples, &self.limits);
                    return Some(pcm.map(SharedPcm::new).map_err(|e| e.to_string()));
                }
                Ok(frames) => self.samples.extend_from_slice(&chunk[..frames * channels]),
                Err(e) => return Some(Err(e.to_string())),
            }
            if stop() {
                return None;
            }
        }
    }
}

/// The files decoded and being decoded, by name.
#[derive(Default)]
pub(super) struct Loader {
    /// Those done, until [`forget`](Self::forget).
    decoded: BTreeMap<String, Decoded>,
    /// Those a share's end cut short, where there is no thread.
    begun: BTreeMap<String, Decoding<'static>>,
    helper: Helper,
    /// Whether a frame has done a share: every file wanted is then on its way.
    started: bool,
}

impl Loader {
    /// Does a frame's share, by `clock`'s seconds, of the files `wanted`, the most
    /// wanted first, each looked for with `find`.
    pub(super) fn share(
        &mut self,
        wanted: &[&str],
        mut find: impl FnMut(&str) -> Found,
        clock: impl Fn() -> f64,
    ) {
        let start = clock();
        let spent = || clock() - start >= SHARE_S;
        self.started = true;
        self.helper.collect(&mut self.decoded);
        for file in wanted {
            if self.decoded.contains_key(*file) || self.helper.has(file) {
                continue;
            }
            let begun = match self.begun.remove(*file) {
                Some(decoding) => Ok(decoding),
                None if self.helper.is_full() => break,
                None => match find(file) {
                    // It cost no more than a look.
                    Found::Later => continue,
                    #[cfg(any(test, target_arch = "wasm32"))]
                    Found::Asked if spent() => break,
                    #[cfg(any(test, target_arch = "wasm32"))]
                    Found::Asked => continue,
                    Found::Failed(why) => Err(why.to_owned()),
                    Found::Bytes(bytes) => match self.helper.give(file, bytes) {
                        None if spent() => break,
                        None => continue,
                        Some(bytes) => Decoding::new(file, bytes),
                    },
                },
            };
            let decoded = match begun {
                Ok(mut decoding) => {
                    let Some(decoded) = decoding.run(spent) else {
                        self.begun.insert((*file).to_owned(), decoding);
                        break;
                    };
                    decoded
                }
                Err(why) => Err(why),
            };
            self.decoded.insert((*file).to_owned(), decoded);
            if spent() {
                break;
            }
        }
        self.helper.rest();
    }

    /// Whether the file `file`, not in the bank, is still on its way there.
    pub(super) fn waits(&self, file: &str) -> bool {
        self.started && !self.decoded.contains_key(file)
    }

    /// What decoding the file `file` gave, once it is done.
    pub(super) fn decoded(&self, file: &str) -> Option<&Decoded> {
        self.decoded.get(file)
    }

    /// Lets go of the file `file`, which the bank has.
    pub(super) fn forget(&mut self, file: &str) {
        self.decoded.remove(file);
    }
}

/// No thread: the share decodes. Its methods answer as the thread's do.
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
struct Helper;

#[cfg(target_arch = "wasm32")]
#[allow(clippy::unused_self, clippy::unnecessary_wraps)]
impl Helper {
    const fn collect(&self, _: &mut BTreeMap<String, Decoded>) {}

    const fn has(&self, _: &str) -> bool {
        false
    }

    const fn is_full(&self) -> bool {
        false
    }

    const fn give(&self, _: &str, bytes: Bytes) -> Option<Bytes> {
        Some(bytes)
    }

    const fn rest(&self) {}
}

#[cfg(test)]
mod tests;
