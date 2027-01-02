//! Whether the running game is at rest (ADR-0286): what [`App`] knows of
//! each frame (did it read input, did its picture change), and the rule
//! over the last of them ([`Counter`]) that its [`Rest`] policy is. Whether
//! a frame repeats the last one ([`Frame::repeats`]) is found here too, for
//! every policy.
//!
//! [`App`]: super::App
//! [`Frame::repeats`]: crate::Frame::repeats

use alloc::collections::VecDeque;
use core::time::Duration;

use shuyi_ui::debug::DebugView;
use shuyi_ui::frame::Rgb;
use shuyi_ui::frame::glyph_buffer::GlyphBuffer;
use shuyi_ui::frame_cap::{FrameCap, Rest};
use shuyi_ui::{Game, GameData, RawInputEvent};

use super::LookOf;
use crate::alloc_prelude::*;
use crate::platform::Look;

/// How many frames in a row that change the picture wake a game at rest.
/// *Tunable.*
const WAKING_CHANGES: u8 = 3;

/// The frames a second no cap counts as, for the changes a rest allows.
const UNCAPPED_FPS: u32 = 60;

/// What a whole frame weighs in [`Counter`].
const WHOLE_FRAME: u64 = 1_000;

/// What a game's frame says of its rate and of the frame before it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pace {
    /// [`Frame::rest`](crate::Frame::rest).
    pub(super) rest: Option<u16>,
    /// [`Frame::background_cap`](crate::Frame::background_cap).
    pub(super) background_cap: Option<FrameCap>,
    /// [`Frame::repeats`](crate::Frame::repeats).
    pub(super) repeats: bool,
}

impl Pace {
    /// That of a game's first frame.
    pub(super) const fn first(background_cap: Option<FrameCap>) -> Self {
        Self {
            rest: None,
            background_cap,
            repeats: false,
        }
    }
}

/// The game's rest, a frame at a time.
#[derive(Debug)]
pub(super) struct Resting {
    policy: Rest,
    /// The cap of a window without focus, while it has none.
    pub(super) background_cap: Option<FrameCap>,
    counter: Counter,
    /// How long every frame has been quiet.
    alone: Duration,
    /// Whether something but its input keeps the frame that runs from being
    /// quiet: a system event, a reload.
    disturbed: bool,
    /// Whether files were read again before the frame that runs: a picture
    /// or a font may look different in an equal buffer.
    reloaded: bool,
    /// What the last frame showed; `None` before one.
    last: Option<Box<Shown>>,
    /// The rate the last frame gave ([`rate_under`](Self::rate_under)).
    rate: Option<u16>,
}

impl Resting {
    pub(super) fn new(policy: Rest) -> Self {
        Self {
            policy,
            background_cap: None,
            counter: Counter::default(),
            alone: Duration::ZERO,
            disturbed: false,
            reloaded: false,
            last: None,
            rate: None,
        }
    }

    /// The frame that runs isn't quiet, whatever else it reads.
    pub(super) fn disturb(&mut self) {
        self.disturbed = true;
    }

    /// [`disturb`](Self::disturb), by files read again: nor does the frame
    /// repeat the last.
    pub(super) fn reloaded(&mut self) {
        self.disturb();
        self.reloaded = true;
    }

    /// The rate the last frame rests at, if it rests, under `cap`, which may
    /// have changed since: for a frame that shows it again.
    pub(super) fn rate_under(&self, cap: FrameCap) -> Option<u16> {
        self.rate.map(|fps| Rest::held(fps, cap))
    }

    /// A frame that shows what the last did, whatever happens in it (a
    /// paused game's, or why it couldn't start), under `cap`: `read` says
    /// whether it read input, and `time` how long after the last it came.
    pub(super) fn still(&mut self, read: bool, time: Duration, cap: FrameCap) -> Option<u16> {
        self.end_frame(!read, false, time, cap)
    }

    /// `game`'s last frame, about to be shown again with `look` and counted
    /// for nothing.
    pub(super) fn again<G: GameData>(&mut self, game: &Game<G>, look: Option<LookOf<G>>) -> Pace {
        let cap = lower(game.ctx().settings().frame_cap, self.background_cap);
        Pace {
            rest: self.rate_under(cap),
            background_cap: self.background_cap,
            repeats: !self.compare(game, look).1,
        }
    }

    /// [`again`](Self::again) in a frame of its own that doesn't run the
    /// game (paused, or quit), counted as [`still`](Self::still), whose
    /// `input` nothing took.
    pub(super) fn paused<G: GameData>(
        &mut self,
        game: &Game<G>,
        look: Option<LookOf<G>>,
        input: &[RawInputEvent],
        time: Duration,
    ) -> Pace {
        let cap = lower(game.ctx().settings().frame_cap, self.background_cap);
        self.still(!input.is_empty(), time, cap);
        self.again(game, look)
    }

    /// `game`'s frame, about to be shown with `look`: the rate it rests at,
    /// if it rests, and whether its picture is the last frame's. `read` says
    /// whether it read input, and `time` how long after the last it came.
    pub(super) fn game<G: GameData>(
        &mut self,
        game: &mut Game<G>,
        look: Option<LookOf<G>>,
        read: bool,
        time: Duration,
    ) -> Pace {
        let awake = game.ctx_mut().take_keep_awake();
        let (same_state, changed) = self.compare(game, look);
        let mut pace = Pace {
            rest: None,
            background_cap: self.background_cap,
            repeats: !(core::mem::take(&mut self.reloaded) || changed),
        };
        if self.policy.fps.is_none() && self.policy.idle_fps.is_none() {
            self.disturbed = false;
            return pace;
        }
        let quiet = same_state && !(read || awake || game.holds_input());
        let cap = lower(game.ctx().settings().frame_cap, self.background_cap);
        pace.rest = self.end_frame(quiet, changed, time, cap);
        pace
    }

    /// Whether what `game` shows around its picture is as the last frame's,
    /// and whether its picture differs; keeps both for the next.
    fn compare<G: GameData>(&mut self, game: &Game<G>, look: Option<LookOf<G>>) -> (bool, bool) {
        let ctx = game.ctx();
        let background = ctx.game.blank_cell(&ctx.palette).bg;
        let look = look.map(|look| look_id(&look(&ctx.game)));
        let fullscreen = ctx.settings().fullscreen;
        let debug = ctx.debug_tools.then_some(&ctx.debug_view);
        let Some(last) = &mut self.last else {
            self.last = Some(Box::new(Shown {
                buffer: game.buffer().clone(),
                background,
                look,
                fullscreen,
                reload_errors: ctx.reload_errors().to_vec(),
                debug: debug.cloned(),
            }));
            return (true, true);
        };
        let changed = last.buffer != *game.buffer();
        if changed {
            last.buffer.clone_from(game.buffer());
        }
        let look_changed = (last.background, last.look) != (background, look);
        (last.background, last.look) = (background, look);
        let mut same_state = last.fullscreen == fullscreen;
        last.fullscreen = fullscreen;
        if last.reload_errors != ctx.reload_errors() {
            last.reload_errors = ctx.reload_errors().to_vec();
            same_state = false;
        }
        if last.debug.as_ref() != debug {
            last.debug = debug.cloned();
            same_state = false;
        }
        (same_state, changed || look_changed)
    }

    /// Counts the frame, and gives the rate it rests at under `cap`: the
    /// lower of the rest's and that of a game left alone.
    fn end_frame(
        &mut self,
        quiet: bool,
        changed: bool,
        time: Duration,
        cap: FrameCap,
    ) -> Option<u16> {
        // Taken whatever `quiet` says: it is this frame's alone.
        let disturbed = core::mem::take(&mut self.disturbed);
        let quiet = quiet && !disturbed;
        self.alone = if quiet {
            self.alone.saturating_add(time)
        } else {
            Duration::ZERO
        };
        let after = self.policy.after_frames.max(1);
        let mut rates = [None, None];
        if let Some(fps) = self.policy.fps {
            let fps = Rest::held(fps, cap);
            let limit = most_changes(after, fps, cap);
            if self
                .counter
                .frame(quiet, changed, weight(time, cap), after, limit)
            {
                rates[0] = Some(fps);
            }
        }
        if let Some(fps) = self.policy.idle_fps
            && quiet
            && self.alone >= self.policy.idle_after
        {
            rates[1] = Some(Rest::held(fps, cap));
        }
        self.rate = rates.into_iter().flatten().min();
        self.rate
    }
}

/// What a frame showed.
#[derive(Debug)]
struct Shown {
    buffer: GlyphBuffer,
    background: Rgb,
    look: Option<[usize; 5]>,
    fullscreen: bool,
    reload_errors: Vec<String>,
    /// The debug view, with debug tools on.
    debug: Option<DebugView>,
}

/// Which look `look` is, by where its parts are in the game's data: the
/// parts themselves only change in a reload, which is no quiet frame.
fn look_id(look: &Look<'_>) -> [usize; 5] {
    fn at<T: ?Sized>(part: &T) -> usize {
        core::ptr::from_ref(part).cast::<()>().addr()
    }
    let one_bit = look.one_bit.as_ref();
    [
        at(look.font),
        at(look.images),
        one_bit.map_or(0, |o| at(o.map)),
        one_bit.map_or(0, |o| at(o.font)),
        one_bit.map_or(0, |o| at(o.images)),
    ]
}

/// The cap that holds: the player's `cap`, or the lower one a window without
/// focus has ([`FrameCap::Off`] is no limit).
pub(super) fn lower(cap: FrameCap, background: Option<FrameCap>) -> FrameCap {
    let limit = |cap: &FrameCap| cap.limit().unwrap_or(u16::MAX);
    background.map_or(cap, |b| core::cmp::min_by_key(cap, b, limit))
}

/// The most frames of the last `after` that may change the picture of a
/// game that rests at `fps` under `cap`: half as many as the rest shows in
/// that time, so motion in every frame of a rest never starts one.
fn most_changes(after: u16, fps: u16, cap: FrameCap) -> usize {
    let cap = cap.limit().map_or(UNCAPPED_FPS, u32::from);
    let most = u32::from(after) * u32::from(fps) / (cap * 2);
    usize::try_from(most).unwrap_or(usize::MAX)
}

/// What a frame that came `time` after the last counts under `cap`: one
/// frame, or with no cap its part of one at 60 a second, so a rest starts
/// no sooner on a faster display, nor takes quick motion for a still picture.
fn weight(time: Duration, cap: FrameCap) -> u64 {
    if cap.limit().is_some() {
        return WHOLE_FRAME;
    }
    let part = time.as_micros() * u128::from(UNCAPPED_FPS) / 1_000;
    u64::try_from(part).map_or(WHOLE_FRAME, |part| part.min(WHOLE_FRAME))
}

/// The rule: a rest starts once the last `after` frames since the last wake
/// were quiet and few of them changed, and ends on a frame that isn't quiet
/// or on the third changed frame in a row shown at rest.
#[derive(Debug, Default)]
struct Counter {
    /// The quiet frames since the last wake, each counting its weight.
    quiet: u64,
    /// Which of the last of them changed, by their count.
    changes: VecDeque<u64>,
    /// While at rest, the changed frames in a row up to the last.
    resting: Option<u8>,
}

impl Counter {
    /// A frame, `quiet` or not, whose picture `changed` or not, that counts
    /// `weight` ([`weight`]): whether the game is at rest in it, resting after
    /// `after` frames of which at most `limit` changed.
    fn frame(&mut self, quiet: bool, changed: bool, weight: u64, after: u16, limit: usize) -> bool {
        if !quiet {
            *self = Self::default();
            return false;
        }
        if let Some(in_a_row) = &mut self.resting {
            *in_a_row = if changed { *in_a_row + 1 } else { 0 };
            if *in_a_row < WAKING_CHANGES {
                return true;
            }
            *self = Self::default();
            return false;
        }
        self.quiet += weight;
        if changed {
            self.changes.push_back(self.quiet);
        }
        let after = u64::from(after) * WHOLE_FRAME;
        let before = self.quiet.saturating_sub(after);
        while self.changes.front().is_some_and(|&frame| frame <= before) {
            self.changes.pop_front();
        }
        let rests = self.quiet >= after && self.changes.len() <= limit;
        if rests {
            self.changes.clear();
            self.resting = Some(0);
        }
        rests
    }
}

#[cfg(test)]
mod tests;
