//! Where a voice is in its source, in fixed point: a sound's rate against the
//! output's, and a playback rate, as an exact step, with linear interpolation
//! between frames.
//!
//! A position counts 1/65536 of a source frame. A step in those units is
//! `source rate * rate / output rate`, whose remainder is carried from frame to
//! frame as a whole fraction of the output rate, so nothing drifts however long
//! a sound plays, and no frame divides anything.
//!
//! [`resample`] makes a whole sound's frames at another rate with the same two,
//! for whoever needs the samples rather than a mix.

use alloc::vec::Vec;

use super::RATE_ONE;
use crate::pcm::Channels;

/// The interleaved `samples` of `channels` channels at `from` Hz, made at `to`
/// Hz, in integers, by the arithmetic the [`Mixer`](super::Mixer) plays a sound
/// of another rate with: linear interpolation, rounded to the nearest.
///
/// It gives `frames * to / from` frames, rounded down, and at least one if
/// there is any frame. Nothing past the last frame is read: the end holds it.
/// When `from` is `to`, the samples come back as they are. Samples short of a
/// whole frame at the end are left out, and a rate of 0 counts as 1.
#[must_use]
pub fn resample(samples: &[i16], channels: Channels, from: u32, to: u32) -> Vec<i16> {
    if from == to {
        return samples.to_vec();
    }
    let width = usize::from(channels.count());
    let Some(last) = (samples.len() / width).checked_sub(1) else {
        return Vec::new();
    };
    let (from, to) = (from.max(1), to.max(1));
    let frames = (last as u64 + 1).saturating_mul(u64::from(to)) / u64::from(from);
    let frames = usize::try_from(frames.max(1)).unwrap_or(usize::MAX);
    let mut out = Vec::with_capacity(frames.saturating_mul(width));
    let mut position = Position::new(from, RATE_ONE, to);
    let mut at = 0;
    for _ in 0..frames {
        let (here, next) = (at.min(last) * width, (at + 1).min(last) * width);
        for channel in 0..width {
            let value = between(
                samples[here + channel],
                samples[next + channel],
                position.fraction(),
            );
            // Between two samples, so one.
            out.push(i16::try_from(value).unwrap_or(0));
        }
        at += usize::try_from(position.advance()).unwrap_or(usize::MAX - at);
    }
    out
}

/// A step and how far past the last whole frame a voice is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Position {
    /// 1/65536 of a frame a step moves, rounded down.
    step: u64,
    /// What rounding left of a step, in 1/`denominator` of 1/65536 of a frame.
    remainder: u64,
    /// The output's rate.
    denominator: u64,
    /// How far past the current frame it is, in 1/65536 of a frame.
    fraction: u32,
    /// What the steps have left over so far, under `denominator`.
    carried: u64,
}

impl Position {
    /// The start of a source of `source_rate` played at `rate` (16.16) on an
    /// output of `output_rate`.
    pub(super) fn new(source_rate: u32, rate: u32, output_rate: u32) -> Self {
        let per_second = u64::from(source_rate) * u64::from(rate);
        let denominator = u64::from(output_rate.max(1));
        Self {
            step: per_second / denominator,
            remainder: per_second % denominator,
            denominator,
            fraction: 0,
            carried: 0,
        }
    }

    /// One output frame on: how many whole source frames that passes.
    pub(super) fn advance(&mut self) -> u64 {
        self.carried += self.remainder;
        let mut moved = u64::from(self.fraction) + self.step;
        if self.carried >= self.denominator {
            self.carried -= self.denominator;
            moved += 1;
        }
        self.fraction = u32::try_from(moved & 0xFFFF).unwrap_or(0);
        moved >> 16
    }

    /// How far past the current frame it is, in 1/65536 of a frame.
    pub(super) const fn fraction(&self) -> u32 {
        self.fraction
    }
}

/// `fraction`/65536 of the way from `from` to `to`, rounded to the nearest. A
/// result is never outside the two.
pub(super) fn between(from: i16, to: i16, fraction: u32) -> i32 {
    let distance = i64::from(to) - i64::from(from);
    let part = (distance * i64::from(fraction) + 0x8000) >> 16;
    i32::from(from) + i32::try_from(part).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// The rates a sound file may have.
    const RATES: [u32; 5] = [22_050, 24_000, 32_000, 44_100, 48_000];

    /// The output frames a source of `frames` frames plays for: one for each
    /// position before its end.
    fn played(frames: u64, source_rate: u32, rate: u32, output_rate: u32) -> u64 {
        let mut position = Position::new(source_rate, rate, output_rate);
        let (mut at, mut count) = (0, 0);
        while at < frames {
            count += 1;
            at += position.advance();
        }
        count
    }

    #[test]
    fn the_same_rate_moves_a_whole_frame_a_frame() {
        let mut position = Position::new(48_000, 65_536, 48_000);
        for _ in 0..1000 {
            assert_eq!(position.advance(), 1);
            assert_eq!(position.fraction(), 0);
        }
    }

    #[test]
    fn a_length_comes_out_exactly_whatever_the_rates() {
        assert_eq!(played(44_100, 44_100, 65_536, 48_000), 48_000);
        assert_eq!(played(48_000, 48_000, 65_536, 44_100), 44_100);
        assert_eq!(played(22_050, 22_050, 65_536, 48_000), 48_000);
        assert_eq!(played(100, 48_000, 131_072, 48_000), 50);
        assert_eq!(played(101, 48_000, 131_072, 48_000), 51);
        assert_eq!(played(100, 48_000, 32_768, 48_000), 200);
        // An hour of it: a rounded step would be off by frames by now.
        assert_eq!(played(44_100 * 3600, 44_100, 65_536, 48_000), 48_000 * 3600);
    }

    #[test]
    fn between_is_exact_at_its_ends_and_rounds_to_the_nearest() {
        assert_eq!(between(-7, 9, 0), -7);
        assert_eq!(between(0, 100, 0x8000), 50);
        assert_eq!(between(0, 1, 0x8000), 1);
        assert_eq!(between(0, 1, 0x7FFF), 0);
        assert_eq!(between(100, 0, 0xC000), 25);
        assert_eq!(
            between(i16::MIN, i16::MAX, 0x8000),
            0,
            "half of the whole range"
        );
        assert_eq!(between(i16::MIN, i16::MAX, 0xFFFF), 32_766);
        assert_eq!(between(i16::MAX, i16::MIN, 0xFFFF), -32_767);
    }

    #[test]
    fn half_steps_are_rounded_and_the_last_frame_is_held() {
        let up = resample(&[0, 100, 200, 300], Channels::Mono, 22_050, 44_100);
        assert_eq!(up, [0, 50, 100, 150, 200, 250, 300, 300]);
        assert_eq!(
            resample(&[0, 1], Channels::Mono, 22_050, 44_100),
            [0, 1, 1, 1]
        );
        // Each channel between its own samples.
        let stereo = resample(&[0, -10, 100, -30], Channels::Stereo, 22_050, 44_100);
        assert_eq!(stereo, [0, -10, 50, -20, 100, -30, 100, -30]);
    }

    #[test]
    fn lengths_are_exact_and_rounded_down_but_never_to_nothing() {
        let frames = |count: usize, from, to| {
            resample(&alloc::vec![7; count], Channels::Mono, from, to).len()
        };
        assert_eq!(frames(48_000, 48_000, 44_100), 44_100);
        assert_eq!(frames(22_050, 22_050, 44_100), 88_200 / 2);
        assert_eq!(frames(44_100, 22_050, 44_100), 88_200);
        assert_eq!(frames(479, 48_000, 44_100), 440);
        assert_eq!(frames(1, 48_000, 22_050), 1);
        assert_eq!(frames(0, 48_000, 44_100), 0);
        assert_eq!(resample(&[3], Channels::Stereo, 48_000, 44_100), []);
    }

    #[test]
    fn the_same_rate_gives_the_samples_back() {
        let samples = [1, -2, i16::MAX, i16::MIN, 5];
        for channels in [Channels::Mono, Channels::Stereo] {
            assert_eq!(resample(&samples, channels, 48_000, 48_000), samples);
        }
    }

    /// 1,000 stereo frames of 48 kHz samples made at 44.1 kHz: the
    /// FNV-1a of its bytes, the same on every target.
    #[test]
    fn a_sweep_resamples_to_the_samples_it_did() {
        let sweep: Vec<i16> = (0..2_000_i32)
            .map(|i| i16::try_from((i * i * 7 + i * 131) % 65_536 - 32_768).unwrap())
            .collect();
        let out = resample(&sweep, Channels::Stereo, 48_000, 44_100);
        assert_eq!(out.len(), 918 * 2);
        let hash = out
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        assert_eq!(hash, 0x7e7f_c0ab_44f4_e5a8);
    }

    proptest! {
        /// However the rates go, a position's whole frames over many steps are
        /// `steps * source rate * rate / output rate`, rounded down.
        #[test]
        fn positions_are_exact(
            source_rate in 1u32..=192_000,
            rate in 256u32..=1 << 24,
            output_rate in 1u32..=192_000,
            steps in 1u64..2000,
        ) {
            let mut position = Position::new(source_rate, rate, output_rate);
            let moved: u64 = (0..steps).map(|_| position.advance()).sum();
            let exact = u128::from(steps) * u128::from(source_rate) * u128::from(rate)
                / u128::from(output_rate) / 65_536;
            prop_assert_eq!(u128::from(moved), exact);
        }

        /// A result stays between its two ends.
        #[test]
        fn between_stays_between(from: i16, to: i16, fraction in 0u32..65_536) {
            let result = between(from, to, fraction);
            prop_assert!(result >= i32::from(from.min(to)));
            prop_assert!(result <= i32::from(from.max(to)));
        }

        /// Whatever the accepted rates and the length, the frames are
        /// `frames * to / from` (at least one), each between the two it is
        /// made of.
        #[test]
        fn resampled_frames_are_counted_and_stay_between_their_two(
            from in prop::sample::select(RATES.to_vec()),
            to in prop::sample::select(RATES.to_vec()),
            seed: i16,
            frames in 1usize..=10_000,
        ) {
            let samples: Vec<i16> = (0..frames)
                .map(|i| seed.wrapping_add(i16::try_from(i % 977).unwrap().wrapping_mul(31)))
                .collect();
            let out = resample(&samples, Channels::Mono, from, to);
            let expected = if from == to {
                frames
            } else {
                (frames * to as usize / from as usize).max(1)
            };
            prop_assert_eq!(out.len(), expected);
            for (i, &value) in out.iter().enumerate() {
                let at = i as u64 * u64::from(from) / u64::from(to);
                let at = usize::try_from(at).unwrap();
                let (a, b) = (samples[at], samples[(at + 1).min(frames - 1)]);
                prop_assert!(value >= a.min(b) && value <= a.max(b), "frame {}", i);
            }
        }
    }
}
