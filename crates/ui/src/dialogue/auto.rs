//! A dialogue that reads on by itself ([`AutoAdvance`]): a voiced line's
//! last page moves on once its clip has ended ([`VoiceClip`]), any other
//! page once there was time to read it ([`AutoTimes`]). It has no clock and
//! plays no sound: the dialogue screen says each frame what is on screen
//! ([`AutoInput`]), and does what its key to go on does when told to.

/// How long a page stays before it moves on by itself. Build it with
/// [`AutoTimes::new`] and assign what differs (ADR-0039).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AutoTimes {
    /// Seconds a voiced line's last page stays after its clip has ended.
    pub after_voice_s: f32,
    /// Seconds any other page stays, before its reading time.
    pub read_base_s: f32,
    /// Reading time: seconds for each character of the page.
    pub read_per_char_s: f32,
    /// Seconds a clip that hasn't started (its file missing, or loaded too
    /// late) is waited for before it counts as ended.
    pub voice_wait_s: f32,
}

impl AutoTimes {
    /// Half a second after a voice, a second and 0.05 more a character for
    /// a page to read, and half a second for a clip to start: as long as
    /// [`Ctx::voice_playing`](crate::Ctx::voice_playing) says one may take.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            after_voice_s: 0.5,
            read_base_s: 1.0,
            read_per_char_s: 0.05,
            voice_wait_s: 0.5,
        }
    }
}

impl Default for AutoTimes {
    fn default() -> Self {
        Self::new()
    }
}

/// The voice clip of the text box on screen, as the platform reports it.
/// Make one as the clip is asked for
/// ([`Ctx::play_voice`](crate::Ctx::play_voice)), and drop it with its box.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct VoiceClip {
    /// Whether it has been heard.
    heard: bool,
    /// Seconds of silence: since it ended or, never heard, since it was
    /// asked for.
    quiet_s: f32,
}

impl VoiceClip {
    /// A clip just asked for, not heard yet.
    #[must_use]
    pub const fn asked() -> Self {
        Self {
            heard: false,
            quiet_s: 0.0,
        }
    }

    /// `dt` seconds on, with the clip `sounding` or not: the seconds since
    /// it ended, or `None` while it sounds or might still start. A clip
    /// never heard counts as ended [`AutoTimes::voice_wait_s`] after it was
    /// asked for. Call it once a frame; [`AutoAdvance::step`] does so for
    /// the clip it is given.
    pub fn ended_s(&mut self, sounding: bool, dt: f32, times: &AutoTimes) -> Option<f32> {
        if sounding {
            self.heard = true;
            self.quiet_s = 0.0;
            return None;
        }
        self.quiet_s += dt;
        let wait = if self.heard { 0.0 } else { times.voice_wait_s };
        Some(self.quiet_s - wait).filter(|&s| s >= 0.0)
    }
}

/// What is on screen this frame, for [`AutoAdvance::step`]. Build it with
/// [`AutoInput::new`] and assign the rest (ADR-0039).
#[derive(Debug, PartialEq)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a fact of the frame the screen fills in by itself: no state they make up together"
)]
pub struct AutoInput<'a> {
    /// Whether the player has auto-advance on.
    pub on: bool,
    /// Whether the scene waits for an answer: a choice, or a question such
    /// as "Skip scene?".
    pub waiting: bool,
    /// Whether the player pressed anything this frame.
    pub pressed: bool,
    /// Whether the whole page is revealed.
    pub revealed: bool,
    /// Whether it is the text box's last page.
    pub last_page: bool,
    /// How many characters the page has.
    pub chars: usize,
    /// The text box's voice clip; `None` for a line with no voice.
    pub clip: Option<&'a mut VoiceClip>,
    /// Whether that clip is sounding: whether
    /// [`Ctx::voice_playing`](crate::Ctx::voice_playing) names the line.
    pub sounding: bool,
    /// Seconds since the last frame.
    pub dt: f32,
}

impl AutoInput<'_> {
    /// `dt` seconds on, with auto-advance off, an empty page still being
    /// typed, and no voice.
    #[must_use]
    pub const fn new(dt: f32) -> Self {
        Self {
            on: false,
            waiting: false,
            pressed: false,
            revealed: false,
            last_page: false,
            chars: 0,
            clip: None,
            sounding: false,
            dt,
        }
    }
}

/// Says when the page on screen moves on by itself. One serves a whole
/// scene: [`step`](Self::step) it every frame, with auto-advance off too, so
/// it knows how long a voice has been over when the player turns it on.
///
/// ```
/// use shuyi_ui::dialogue::auto::{AutoAdvance, AutoInput, AutoTimes};
///
/// // A silent page of 20 characters: a second, and 20 × 0.05 to read it.
/// let mut auto = AutoAdvance::new(AutoTimes::new());
/// let mut frame = || {
///     let mut input = AutoInput::new(0.75);
///     input.on = true;
///     input.revealed = true;
///     input.chars = 20;
///     auto.step(input)
/// };
/// assert_eq!([frame(), frame(), frame()], [false, false, true]);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AutoAdvance {
    times: AutoTimes,
    /// Seconds the page has been revealed with nothing in the way.
    waited_s: f32,
}

impl AutoAdvance {
    /// Moves on after `times`.
    #[must_use]
    pub const fn new(times: AutoTimes) -> Self {
        Self {
            times,
            waited_s: 0.0,
        }
    }

    /// Whether the page moves on this frame, as if the player had pressed
    /// the key that goes on.
    ///
    /// Never while auto-advance is off, the scene waits for an answer, the
    /// player presses something, or the page is still being typed: the
    /// wait starts over then. A voiced line's last page moves on
    /// [`after_voice_s`](AutoTimes::after_voice_s) after its clip ended.
    /// With a clip never heard, that and
    /// [`voice_wait_s`](AutoTimes::voice_wait_s) count from the page being
    /// revealed, so a long page isn't gone as soon as it is typed. Any
    /// other page moves on after its reading time.
    pub fn step(&mut self, input: AutoInput<'_>) -> bool {
        let times = self.times;
        // The clip goes on whatever else holds the page.
        let clip = input.clip.map(|clip| {
            let ended_s = clip.ended_s(input.sounding, input.dt, &times);
            (ended_s, clip.heard)
        });
        if !input.on || input.waiting || input.pressed || !input.revealed {
            self.waited_s = 0.0;
            return false;
        }
        self.waited_s += input.dt;
        let over = match clip.filter(|_| input.last_page) {
            Some((ended_s, true)) => ended_s.is_some_and(|s| s >= times.after_voice_s),
            Some((_, false)) => self.waited_s >= times.voice_wait_s + times.after_voice_s,
            None => {
                self.waited_s >= times.read_base_s + times.read_per_char_s * seconds(input.chars)
            }
        };
        if over {
            self.waited_s = 0.0;
        }
        over
    }
}

/// `chars` as a factor of seconds.
fn seconds(chars: usize) -> f32 {
    // A page is a few hundred characters at most, so this is exact.
    #[expect(clippy::cast_precision_loss, reason = "at most a few hundred")]
    let chars = chars as f32;
    chars
}

#[cfg(test)]
mod tests;
