//! [`SoundBed`]: one looping sound under the music, shared by every screen.

use crate::prelude::*;

use super::{AudioQueue, SoundId, whole_ms};
use crate::input::frame_seconds;

/// Seconds a bed fades in, out or to silence, unless
/// [`SoundBed::with_fade_s`] says otherwise.
const FADE_S: f32 = 0.5;

/// A looping sound bed (rain, a forest, a town's hum) under the music: one
/// per game, kept in the game's data and shared by every screen, so that
/// two screens asking for the same bed hear one loop go on. Which bed goes
/// with which place is the game's to say. It only asks the [`AudioQueue`]
/// for sounds: the rules never hear it.
///
/// Every screen with a bed calls [`play`](Self::play) each frame, and
/// [`leave`](Self::leave) as it leaves the stack. A screen with no bed
/// calls nothing, or [`tick`](Self::tick) to go on with a fade left half
/// way. The loop's handle belongs to the screen that started it, as any
/// handle does: if that screen leaves without `leave`, the sound stops at
/// once, and the next `play` starts it again.
///
/// A frame ends at [`AudioQueue::advance`], which
/// [`Game`](crate::Game) calls every frame: however many calls a frame
/// makes, the bed's fade moves once.
///
/// ```
/// # use shuyi_ui::audio::{AudioQueue, SoundBed};
/// let mut audio = AudioQueue::<()>::default();
/// let mut bed = SoundBed::new();
/// bed.play(&mut audio, "farm", Some("rain"), false, 0.25);
/// audio.advance(0.25);
/// bed.play(&mut audio, "farm", Some("rain"), false, 0.25);
/// assert_eq!(bed.cue(), Some("rain"));
/// bed.leave(&mut audio, "farm");
/// assert_eq!(bed.cue(), None);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SoundBed {
    playing: Option<Bed>,
    fade_s: f32,
    off: bool,
    /// The queue's frame the fade last moved in.
    moved: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
struct Bed {
    cue: String,
    id: SoundId,
    /// The screen that started it, by name.
    owner: &'static str,
    /// Its volume now, 0–1.
    level: f32,
    /// Where the volume is going: 1, or 0 while hushed.
    target: f32,
}

impl Default for SoundBed {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundBed {
    /// A bed with nothing playing and a fade of half a second.
    pub fn new() -> Self {
        Self {
            playing: None,
            fade_s: FADE_S,
            off: false,
            moved: None,
        }
    }

    /// A bed that never plays anything, for a target that runs none.
    pub fn off() -> Self {
        Self {
            off: true,
            ..Self::new()
        }
    }

    /// The same bed, fading over `seconds`; 0, or a time that isn't a
    /// finite positive number, changes the volume at once.
    #[must_use]
    pub fn with_fade_s(mut self, seconds: f32) -> Self {
        self.fade_s = frame_seconds(seconds);
        self
    }

    /// The sound cue of the bed playing, if any.
    pub fn cue(&self) -> Option<&str> {
        self.playing.as_ref().map(|bed| bed.cue.as_str())
    }

    /// Plays the bed `cue` for screen `owner` this frame, `dt` seconds after
    /// the last. A new cue starts at volume 0 and fades in; the one it
    /// replaces fades out. `None` fades the bed out. While `hushed`, the
    /// volume falls to 0 and comes back after, as the loop goes on. A bed
    /// whose sound has been stopped (its screen left the stack) is
    /// forgotten, and started again.
    pub fn play<V>(
        &mut self,
        audio: &mut AudioQueue<V>,
        owner: &'static str,
        cue: Option<&str>,
        hushed: bool,
        dt: f32,
    ) {
        let cue = cue.filter(|_| !self.off);
        let target = if hushed { 0.0 } else { 1.0 };
        self.forget_stopped(audio);
        if self.cue() != cue {
            self.fade_out(audio);
            self.playing = cue.map(|cue| Bed {
                cue: cue.to_owned(),
                id: audio.start_sound_at(cue, 0.0),
                owner,
                level: 0.0,
                target,
            });
            self.moved = Some(audio.frame());
            return;
        }
        if let Some(bed) = &mut self.playing {
            bed.target = target;
        }
        self.step(audio, dt);
    }

    /// Fades out the bed, if screen `owner` started it: for a screen that
    /// leaves the stack. Another screen's bed plays on.
    pub fn leave<V>(&mut self, audio: &mut AudioQueue<V>, owner: &'static str) {
        if self.playing.as_ref().is_some_and(|bed| bed.owner == owner) {
            self.fade_out(audio);
        }
    }

    /// Goes on with the fade the bed is in, for a frame in which no screen
    /// called [`play`](Self::play): a screen with no bed on top, a loading
    /// card. In a frame with both, the fade moves once.
    pub fn tick<V>(&mut self, audio: &mut AudioQueue<V>, dt: f32) {
        self.forget_stopped(audio);
        self.step(audio, dt);
    }

    fn forget_stopped<V>(&mut self, audio: &AudioQueue<V>) {
        self.playing = self
            .playing
            .take()
            .filter(|bed| audio.sound_is_live(bed.id));
    }

    fn fade_out<V>(&mut self, audio: &mut AudioQueue<V>) {
        if let Some(bed) = self.playing.take() {
            audio.stop_sound(bed.id, whole_ms(self.fade_s));
        }
    }

    /// Moves the volume toward its target by `dt`, once a frame.
    fn step<V>(&mut self, audio: &mut AudioQueue<V>, dt: f32) {
        let dt = frame_seconds(dt);
        if dt <= 0.0 || self.moved == Some(audio.frame()) {
            return;
        }
        let Some(bed) = &mut self.playing else {
            return;
        };
        if bed.level.total_cmp(&bed.target).is_eq() {
            return;
        }
        let step = if self.fade_s > 0.0 {
            dt / self.fade_s
        } else {
            1.0
        };
        let mut level = if bed.level < bed.target {
            (bed.level + step).min(bed.target)
        } else {
            (bed.level - step).max(bed.target)
        };
        // Frame times that add up to the fade end on the target.
        if (level - bed.target).abs() < 1e-5 {
            level = bed.target;
        }
        bed.level = level;
        audio.set_sound_volume(bed.id, level);
        self.moved = Some(audio.frame());
    }
}

#[cfg(test)]
mod tests;
