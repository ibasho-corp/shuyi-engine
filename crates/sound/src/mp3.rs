#![cfg(feature = "std")]
//! MP3 files, over the `nanomp3` crate: gapless (without the silence the encoder
//! added at the ends, when its LAME tag says how much), each sample rounded and
//! clamped to 16 bits by the library, one frame decoded at a time.
//!
//! The library's reader of a slice borrows it, so this reads through its reader of
//! a `Cursor` instead: the same decoder, over a window of the file's bytes.

use std::io::Cursor;

use nanomp3::{Channels, Options, Reader};

use crate::error::Error;
use crate::guard::guarded;
use crate::pcm::{self, Limits, PcmFormat};
use crate::source::{Source, room};

const FORMAT: &str = "MP3";

/// An MP3 file's samples, decoded from its bytes a frame at a time as they are
/// asked for. It borrows them or owns them, as `B` does: a worker that outlives its
/// caller holds an `Arc<[u8]>`.
pub struct Mp3Source<B: AsRef<[u8]>> {
    reader: Reader<Cursor<B>, i16>,
    format: PcmFormat,
    /// The sound's length, from its LAME tag or a walk over its frames' headers.
    total: Option<u64>,
    max_frames: u64,
    /// How many frames it has decoded, to check against `max_frames`.
    decoded: u64,
    /// The library failed: nothing more comes of this reader.
    broken: bool,
}

fn malformed(error: &nanomp3::Error) -> Error {
    Error::Malformed {
        format: FORMAT,
        reason: error.to_string(),
    }
}

impl<B: AsRef<[u8]>> Mp3Source<B> {
    /// A source of `bytes`, whose first frame's header says what it holds, which
    /// must be within `limits`. It walks the frames' headers now for the length,
    /// unless a LAME tag says it, and decodes no audio yet.
    pub fn new(bytes: B, limits: &Limits) -> Result<Self, Error> {
        guarded(FORMAT, || Self::open(bytes, limits, false))
    }

    /// A source of `bytes` as [`new`](Self::new) makes one, without the walk over
    /// the frames' headers: its [`total_frames`](Source::total_frames) is what a
    /// LAME tag says, if it has one, and its samples are the same. What a loop
    /// starts again from, when the length is known already: the walk takes about
    /// as long as decoding 9 seconds of the file.
    pub fn unscanned(bytes: B, limits: &Limits) -> Result<Self, Error> {
        guarded(FORMAT, || Self::open(bytes, limits, true))
    }

    fn open(bytes: B, limits: &Limits, skip_scan: bool) -> Result<Self, Error> {
        let options = Options::default().skip_scan(skip_scan);
        let reader = Reader::<_, i16>::with_options(Cursor::new(bytes), options)
            .map_err(|e| malformed(&e))?;
        let channels = match reader.channels() {
            Some(Channels::Mono) => pcm::Channels::Mono,
            Some(Channels::Stereo) => pcm::Channels::Stereo,
            None => {
                return Err(Error::Malformed {
                    format: FORMAT,
                    reason: "it has no frame of sound".to_owned(),
                });
            }
        };
        let format = PcmFormat::new(reader.sample_rate(), channels, limits)?;
        let total = reader.total_samples();
        if let Some(frames) = total.filter(|&frames| frames > limits.max_frames) {
            return Err(Error::TooLong {
                frames,
                limit: limits.max_frames,
            });
        }
        Ok(Self {
            reader,
            format,
            total,
            max_frames: limits.max_frames,
            decoded: 0,
            broken: false,
        })
    }

    /// Reads into `out`, whole frames of the file's channels, or says why not.
    fn fill(&mut self, out: &mut [i16]) -> Result<usize, Error> {
        let reader = &mut self.reader;
        let samples = guarded(FORMAT, || reader.read(out).map_err(|e| malformed(&e)))?;
        let channels = self.format.channels.count();
        if !samples.is_multiple_of(usize::from(channels)) {
            // A stream that changed its channels partway, which the library refuses:
            // this holds it to that.
            return Err(Error::PartialFrame {
                samples: samples as u64,
                channels,
            });
        }
        let frames = samples / usize::from(channels);
        self.decoded += frames as u64;
        if self.decoded > self.max_frames {
            return Err(Error::TooLong {
                frames: self.decoded,
                limit: self.max_frames,
            });
        }
        Ok(frames)
    }
}

impl<B: AsRef<[u8]>> Source for Mp3Source<B> {
    fn format(&self) -> PcmFormat {
        self.format
    }

    /// What the LAME tag or the walk over the headers says: the reads count what
    /// they decode against the limit whatever it says.
    fn total_frames(&self) -> Option<u64> {
        self.total
    }

    fn read(&mut self, out: &mut [i16]) -> Result<usize, Error> {
        let room = room(self.format, out)?;
        if self.broken {
            return Err(Error::Malformed {
                format: FORMAT,
                reason: "it failed earlier, and the decoder can't go on from there".to_owned(),
            });
        }
        let channels = usize::from(self.format.channels.count());
        let read = self.fill(&mut out[..room * channels]);
        self.broken = read.is_err();
        read
    }
}
