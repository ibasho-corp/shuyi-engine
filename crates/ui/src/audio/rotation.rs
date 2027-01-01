//! [`Rotation`]: a music pool's tracks taking turns, with a quiet between.

use crate::prelude::*;

use shuyi_assets::audio::{AudioManifest, MusicSwitch};

use super::{AudioQueue, whole_ms};
use crate::input::frame_seconds;

/// The fades and the quiet of a [`Rotation`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct RotationTimes {
    /// Seconds a track fades out over, ending as it does.
    pub fade_out_s: f32,
    /// Seconds of quiet after the fade, before the next track.
    pub quiet_s: f32,
    /// Milliseconds a track fades in over.
    pub fade_in_ms: u32,
}

impl RotationTimes {
    /// A 3 s fade in and out, and 5 s of quiet.
    pub const fn new() -> Self {
        Self {
            fade_out_s: 3.0,
            quiet_s: 5.0,
            fade_in_ms: 3000,
        }
    }
}

impl Default for RotationTimes {
    fn default() -> Self {
        Self::new()
    }
}

/// What a [`Rotation`] asks of the music now.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RotationAsk {
    /// Play this track.
    Play {
        /// Its music cue.
        cue: String,
        /// Milliseconds it fades in over.
        fade_in_ms: u32,
    },
    /// Fade the music out.
    Stop {
        /// Milliseconds it fades out over.
        fade_ms: u32,
    },
}

impl RotationAsk {
    /// Asks `audio` for it. A track waits for the one playing to fade out
    /// over `manifest`'s fade, then fades in.
    pub fn ask<V>(&self, audio: &mut AudioQueue<V>, manifest: &AudioManifest) {
        match self {
            Self::Play { cue, fade_in_ms } => {
                let switch = MusicSwitch::after_fade(manifest.music_fade_ms);
                audio.play_music_with(cue, switch.with_in_ms(*fade_in_ms));
            }
            Self::Stop { fade_ms } => audio.stop_music_with(*fade_ms),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// The track plays until the time `until`, when it starts to fade out.
    Playing { until: f64 },
    /// Quiet until `until`, then the track plays.
    Quiet { until: f64 },
}

/// The tracks of a music pool taking turns, in pool order: one plays and
/// fades out as it ends, it is quiet a moment, then the next one starts.
/// No track plays twice in a row unless the pool has one track. It only
/// says what to ask for and when ([`RotationAsk::ask`]): the rules never
/// hear it.
///
/// Its time, `now`, is in seconds and is the caller's to keep, by adding up
/// the frame times its screen is given. A frame that comes late moves it on
/// one step, so no track is skipped. A time that isn't a finite number asks
/// for nothing.
///
/// Which track comes first is the caller's to pick
/// ([`Ctx::pick_music`](crate::Ctx::pick_music)).
///
/// ```no_run
/// # use shuyi_assets::audio::AudioManifest;
/// # use shuyi_ui::audio::{AudioQueue, Rotation, RotationTimes};
/// # fn demo(manifest: &AudioManifest, audio: &mut AudioQueue<()>, mut now: f64) {
/// let times = RotationTimes::new();
/// let Some((mut day, first)) = Rotation::from_pool(manifest, "day", "morning", times, now)
/// else {
///     return;
/// };
/// first.ask(audio, manifest);
/// // Each frame, `dt` seconds after the last:
/// # let dt = 0.016_f32;
/// now += f64::from(dt);
/// if let Some(ask) = day.tick(now) {
///     ask.ask(audio, manifest);
/// }
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Rotation {
    /// Each cue with its length in seconds.
    tracks: Vec<(String, f64)>,
    times: RotationTimes,
    /// The track playing or next to play.
    index: usize,
    phase: Phase,
}

impl Rotation {
    /// The rotation of `manifest`'s music pool `pool`, starting at `now`
    /// with track `first` (the pool's first if it hasn't that one), and
    /// what to ask for now. A track listed twice has one turn. `None` for a
    /// pool the manifest hasn't, or with no tracks.
    pub fn from_pool(
        manifest: &AudioManifest,
        pool: &str,
        first: &str,
        times: RotationTimes,
        now: f64,
    ) -> Option<(Self, RotationAsk)> {
        let mut tracks: Vec<(String, f64)> = Vec::new();
        for cue in manifest.pools.get(pool)? {
            let Some(track) = manifest.music.get(cue) else {
                continue;
            };
            if tracks.iter().all(|(listed, _)| listed != cue) {
                tracks.push((cue.clone(), f64::from(track.length_ms) / 1000.0));
            }
        }
        if tracks.is_empty() {
            return None;
        }
        let index = tracks.iter().position(|(cue, _)| cue == first);
        let now = if now.is_finite() { now } else { 0.0 };
        let mut rotation = Self {
            tracks,
            times,
            index: index.unwrap_or(0),
            phase: Phase::Quiet { until: now },
        };
        let ask = rotation.play(now);
        Some((rotation, ask))
    }

    /// The music cue playing, or next to play in the quiet.
    pub fn track(&self) -> &str {
        &self.tracks[self.index].0
    }

    /// Whether a track is playing, not the quiet between two.
    pub fn is_playing(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
    }

    /// The time reads `now`: what to ask for, if anything changes.
    pub fn tick(&mut self, now: f64) -> Option<RotationAsk> {
        if !now.is_finite() {
            return None;
        }
        match self.phase {
            Phase::Playing { until } if now >= until => {
                let fade_s = frame_seconds(self.times.fade_out_s);
                let gap = f64::from(fade_s) + f64::from(frame_seconds(self.times.quiet_s));
                self.index = (self.index + 1) % self.tracks.len();
                self.phase = Phase::Quiet { until: until + gap };
                Some(RotationAsk::Stop {
                    fade_ms: whole_ms(fade_s),
                })
            }
            Phase::Quiet { until } if now >= until => Some(self.play(now)),
            _ => None,
        }
    }

    /// Back on a screen whose music something else played over: the track
    /// that was playing starts again from its beginning, at `now`. In the
    /// quiet, nothing changes.
    pub fn resume(&mut self, now: f64) -> Option<RotationAsk> {
        (self.is_playing() && now.is_finite()).then(|| self.play(now))
    }

    fn play(&mut self, now: f64) -> RotationAsk {
        let (cue, length) = &self.tracks[self.index];
        // The fade-out starts its length before the end, so the track and
        // its fade end together.
        let fade_s = f64::from(frame_seconds(self.times.fade_out_s));
        let until = now + (length - fade_s).max(0.0);
        self.phase = Phase::Playing { until };
        RotationAsk::Play {
            cue: cue.clone(),
            fade_in_ms: self.times.fade_in_ms,
        }
    }
}

#[cfg(test)]
mod tests;
