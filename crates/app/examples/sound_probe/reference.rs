//! The sound gates' reference workload (ticket 3942): a fixed integer mix that no
//! sound ticket changes, measured in the same job as the in-house backend's timed
//! workload, so that its `own:cpu_ms` is a ratio to this, not a number that moves
//! with the runner (`tools/sound-parity/README.md`, *Performance*).
//!
//! It is shaped like a mix: [`VOICES`] voices of `i16` samples times fixed gains,
//! summed into `i32` and clamped, over a buffer of [`FRAMES`] stereo frames, once a
//! pass, [`PASSES`] passes. It uses nothing but `std`'s vectors, so the probe runs it
//! natively and on the web, and `cargo xtask`'s tests pin its result.
//!
//! **Changing it changes what `own:cpu_ms` is a ratio to: calibrate `budget.ron`'s
//! `own` section again in the same PR** (the README's *Performance*), and set
//! [`PINNED`] to what the test then finds.

/// The voices mixed in each pass.
pub const VOICES: usize = 8;
/// The frames of each voice and of the mix: about a second of stereo at 44,100 Hz.
pub const FRAMES: usize = 44_100;
/// How many passes a run makes, one a tick of the probe's loop: about the CPU the
/// in-house backend's timed workload takes natively.
pub const PASSES: u32 = 160;
/// [`Reference::hash`] after the last of [`PASSES`] passes: the test that pins it
/// fails when the workload changes.
pub const PINNED: u64 = 0x466a_874e_94ea_8964;

/// Each voice's gain, where 256 is unity.
const GAINS: [i32; VOICES] = [256, 192, 160, 128, 96, 80, 64, 48];

/// The workload's voices and the mix it writes.
pub struct Reference {
    voices: Vec<Vec<i16>>,
    mix: Vec<i16>,
}

impl Default for Reference {
    fn default() -> Self {
        Self::new()
    }
}

impl Reference {
    /// The voices, from a fixed sequence: the same numbers on every machine.
    pub fn new() -> Self {
        let mut state: u32 = 3942;
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let [high, low, _, _] = state.to_be_bytes();
            i16::from_be_bytes([high, low])
        };
        let voices = (0..VOICES)
            .map(|_| (0..FRAMES * 2).map(|_| next()).collect())
            .collect();
        Self {
            voices,
            mix: vec![0; FRAMES * 2],
        }
    }

    /// One pass: every voice times its gain, moved by the pass's number so that no
    /// two passes in a row are the same work, summed and clamped into the mix.
    pub fn pass(&mut self, pass: u32) {
        let moved = i32::try_from(pass % 32).unwrap_or(0);
        for (i, out) in self.mix.iter_mut().enumerate() {
            let mut sum: i32 = 0;
            for (voice, gain) in self.voices.iter().zip(GAINS) {
                sum += i32::from(voice[i]) * (gain + moved);
            }
            let clamped = (sum >> 8).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
            *out = i16::try_from(clamped).unwrap_or(0);
        }
        core::hint::black_box(&self.mix);
    }

    /// The mix's FNV-1a hash: what [`PINNED`] holds.
    pub fn hash(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for sample in &self.mix {
            for byte in sample.to_le_bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        hash
    }
}
