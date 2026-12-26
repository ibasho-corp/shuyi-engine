#![cfg(feature = "std")]
//! FLAC files, over the `claxon` crate: integer samples of any width up to 32
//! bits, each shifted to 16, one block decoded at a time.

use std::io::Cursor;

use claxon::frame::FrameReader;
use claxon::{Block, FlacReader};

use crate::error::Error;
use crate::guard::guarded;
use crate::pcm::{Channels, Limits, PcmFormat};
use crate::source::{Source, room};

const FORMAT: &str = "FLAC";

/// A FLAC file's samples, decoded from its bytes a block at a time as they are
/// asked for. It borrows them or owns them, as `B` does: a worker that outlives its
/// caller holds an `Arc<[u8]>`.
pub struct FlacSource<B: AsRef<[u8]>> {
    frames: FrameReader<Cursor<B>>,
    format: PcmFormat,
    /// The width of a sample in the file.
    bits: u32,
    /// What `STREAMINFO` says the sound's length is.
    total: Option<u64>,
    max_frames: u64,
    /// How many frames it has decoded, to check against `max_frames`.
    decoded: u64,
    /// The last block decoded, and the next of its frames to go out.
    block: Block,
    at: u32,
    ended: bool,
    /// The library failed: nothing more comes of this reader.
    broken: bool,
}

fn malformed(error: &claxon::Error) -> Error {
    Error::Malformed {
        format: FORMAT,
        reason: error.to_string(),
    }
}

/// Where the first audio frame of a FLAC file starts: past `fLaC` and each
/// metadata block, the last of which says it is. `None` if the bytes end first.
fn frames_start(bytes: &[u8]) -> Option<u64> {
    let mut at: usize = 4;
    loop {
        let header = bytes.get(at..at.checked_add(4)?)?;
        let length = u32::from_be_bytes([0, header[1], header[2], header[3]]);
        at = at
            .checked_add(4)?
            .checked_add(usize::try_from(length).ok()?)?;
        if header[0] & 0x80 != 0 {
            return (at <= bytes.len()).then_some(at as u64);
        }
    }
}

/// A sample of `bits` bits as 16 bits: shifted, then clamped (only a broken file
/// has a sample wider than its bits). What `shuyi-assets`' `decode_to_wav` does.
fn to_16(sample: i32, bits: u32) -> i16 {
    let shifted = if bits >= 16 {
        sample >> (bits - 16).min(31)
    } else {
        sample << (16 - bits)
    };
    let clamped = shifted.clamp(i32::from(i16::MIN), i32::from(i16::MAX));
    // In range once clamped.
    i16::try_from(clamped).unwrap_or_default()
}

impl<B: AsRef<[u8]>> FlacSource<B> {
    /// A source of `bytes`, whose `STREAMINFO` says what it holds, which must be
    /// within `limits`. It reads every metadata block now, and decodes no audio yet.
    pub fn new(bytes: B, limits: &Limits) -> Result<Self, Error> {
        guarded(FORMAT, || Self::open(bytes, limits))
    }

    fn open(bytes: B, limits: &Limits) -> Result<Self, Error> {
        let info = FlacReader::new(bytes.as_ref())
            .map_err(|e| malformed(&e))?
            .streaminfo();
        let format = PcmFormat::new(
            info.sample_rate,
            Channels::from_count(info.channels)?,
            limits,
        )?;
        // claxon says `None` for a count of zero, which is how a file says it doesn't know.
        let total = info.samples;
        if let Some(frames) = total.filter(|&frames| frames > limits.max_frames) {
            return Err(Error::TooLong {
                frames,
                limit: limits.max_frames,
            });
        }
        let start = frames_start(bytes.as_ref()).ok_or_else(|| Error::Malformed {
            format: FORMAT,
            reason: "its metadata runs past its end".to_owned(),
        })?;
        let mut cursor = Cursor::new(bytes);
        cursor.set_position(start);
        Ok(Self {
            frames: FrameReader::new(cursor),
            format,
            bits: info.bits_per_sample,
            total,
            max_frames: limits.max_frames,
            decoded: 0,
            block: Block::empty(),
            at: 0,
            ended: false,
            broken: false,
        })
    }

    /// Decodes the next block, or says the file has ended. After an error nothing
    /// more comes of it.
    fn next_block(&mut self) -> Result<(), Error> {
        if self.broken {
            return Err(Error::Malformed {
                format: FORMAT,
                reason: "it failed earlier, and the decoder can't go on from there".to_owned(),
            });
        }
        let decoded = self.decode_block();
        self.broken = decoded.is_err();
        match decoded? {
            Some(block) => {
                self.block = block;
                self.at = 0;
            }
            None => self.ended = true,
        }
        Ok(())
    }

    /// The next block, checked, or `None` at the file's end.
    fn decode_block(&mut self) -> Result<Option<Block>, Error> {
        let buffer = core::mem::replace(&mut self.block, Block::empty()).into_buffer();
        let frames = &mut self.frames;
        let next = guarded(FORMAT, || {
            frames.read_next_or_eof(buffer).map_err(|e| malformed(&e))
        });
        let Some(block) = next? else {
            return Ok(None);
        };
        let channels = self.format.channels.count();
        if block.channels() != u32::from(channels) {
            return Err(Error::Malformed {
                format: FORMAT,
                reason: format!(
                    "a block has {} channels; the file has {channels}",
                    block.channels()
                ),
            });
        }
        self.decoded += u64::from(block.duration());
        if self.decoded > self.max_frames {
            return Err(Error::TooLong {
                frames: self.decoded,
                limit: self.max_frames,
            });
        }
        Ok(Some(block))
    }
}

impl<B: AsRef<[u8]>> Source for FlacSource<B> {
    fn format(&self) -> PcmFormat {
        self.format
    }

    /// What the file's `STREAMINFO` says, if it says: the reads count what they
    /// decode against the limit whatever it says.
    fn total_frames(&self) -> Option<u64> {
        self.total
    }

    fn read(&mut self, out: &mut [i16]) -> Result<usize, Error> {
        let room = room(self.format, out)?;
        let channels = usize::from(self.format.channels.count());
        let mut frames = 0;
        for frame in out[..room * channels].chunks_exact_mut(channels) {
            while self.at >= self.block.duration() {
                if self.ended {
                    return Ok(frames);
                }
                self.next_block()?;
            }
            // A block has the file's channels: `decode_block` checks.
            for (channel, slot) in (0..).zip(frame) {
                *slot = to_16(self.block.sample(channel, self.at), self.bits);
            }
            self.at += 1;
            frames += 1;
        }
        Ok(frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_samples_width_becomes_16_bits() {
        assert_eq!(to_16(-5, 16), -5);
        assert_eq!(to_16(0x7f_ffff, 24), i16::MAX);
        assert_eq!(to_16(-0x80_0000, 24), i16::MIN);
        assert_eq!(to_16(0x100, 24), 1);
        assert_eq!(to_16(127, 8), 127 << 8);
        assert_eq!(to_16(-128, 8), i16::MIN);
        assert_eq!(to_16(1 << 20, 16), i16::MAX);
        assert_eq!(to_16(-(1 << 20), 16), i16::MIN);
        assert_eq!(to_16(i32::MAX, 32), i16::MAX);
    }

    #[test]
    fn the_frames_start_past_the_last_metadata_block() {
        // A block of 2 bytes, then the last, of 3.
        let bytes = b"fLaC\x00\x00\x00\x02ab\x84\x00\x00\x03xyzFRAMES";
        assert_eq!(frames_start(bytes), Some(17));
        assert_eq!(frames_start(&bytes[..17]), Some(17));
        assert_eq!(frames_start(&bytes[..16]), None);
        assert_eq!(frames_start(b"fLaC"), None);
        assert_eq!(frames_start(b"fLaC\x00\x00\x00\x02ab"), None);
        assert_eq!(frames_start(b""), None);
    }
}
