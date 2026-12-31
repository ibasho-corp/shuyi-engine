//! Input scripts: the steps of a player's input a tool plays (keys,
//! controller buttons and actions, pressed or held, the pointer and its
//! wheel, waits in seconds, the crank, the debug view's channels turned
//! on, and a file dropped on the window) and the one plan that turns them
//! into frames of raw input events ([`frames`]). The Harness plays a [`Script`] (`Script::try_play`, which
//! answers a step that can't play as it comes, or `Script::play`, a test's
//! form that panics on it; the `harness` feature), the live link's server plays a `Play` request's
//! steps, and a capture plan's input steps are these: a key
//! press is written once.
//!
//! A step's form is the same in JSON and in RON: `{"keys": "Enter Up"}`,
//! `{"pad": "South+East"}`, `{"act": "Confirm"}`, `{"wait": 0.5}`,
//! `{"crank": 30}`, `{"debug": "grid"}`, `{"drop": "levels/one.txt"}`;
//! `keys("Enter Up")` and so on in a plan's RON.
//!
//! Held: `{"down": "Right"}` and `{"up": "Right"}` (also `pad_down`,
//! `pad_up`, `act_down`, `act_up`) take no frame of their own: what they
//! press or let go goes with the next frame played. `{"hold": {"keys":
//! "Right", "seconds": 0.5}}` is down, that long, and up. What a script
//! leaves down is let go in one more frame at its end ([`still_down`] names
//! it), so nothing stays stuck. The pointer: `{"point": {"x": 8, "y":
//! 16}}`, `{"click": {"x": 8, "y": 16}}`, `{"click_text": {"text":
//! "Start"}}`, `{"click_hit": {"widget": 0, "item": 2}}` (each click takes
//! `"right": true` or `"double": true`), `{"wheel": -1}`,
//! `"leave_pointer"`, and a drag's `"pointer_down"` and `"pointer_up"`.
//!
//! Every frame is [`FRAME_DT`] long, and a wait is played as
//! [`wait_frames`] of them. How long one wait may be is the player's to
//! say, not the step's: `harness::MAX_WAIT`, `link::MAX_WAIT`, a capture
//! plan's `MAX_WAIT`.

use crate::alloc_prelude::*;
use alloc::{boxed::Box, format, vec};
use core::fmt;

use serde::{Deserialize, Serialize};
use shuyi_ui::RawInputEvent;
use shuyi_ui::input::{ActionSet, Button, ButtonChord, Chord, Keymap, PadId, PadKind};

/// How long each frame of a script is: a 60th of a second.
pub const FRAME_DT: f32 = 1.0 / 60.0;

/// The pad a script's controller buttons and crank are on: a step names no
/// pad, so it is pad 0, as a front end with one pad calls its pad.
pub(crate) const SCRIPT_PAD: PadId = 0;

/// One step of a script, played in the order written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
// A set that grows: a step is added without a break (ADR-0039).
#[non_exhaustive]
pub enum Step {
    /// Each whitespace-separated key chord pressed in one frame and let go
    /// in the next, in turn (`"Enter Up Shift+Space"`).
    // Its schema's words, and those of `Pad`, `Crank`, `Debug` and `Drop`,
    // are short: they are in every MCP tool that takes a script, which the
    // tool list's budget counts (`shuyi_cli::mcp::TOOLS_LIST_BUDGET`).
    #[cfg_attr(
        feature = "schema",
        schemars(
            description = "Key chords pressed in turn, a frame each (`\"Enter Up Shift+Space\"`)."
        )
    )]
    Keys(String),
    /// Each whitespace-separated controller button pressed in one frame
    /// and let go in the next, in turn (`"South"`; `"East+DpadDown"`:
    /// those buttons together).
    #[cfg_attr(
        feature = "schema",
        schemars(
            description = "Controller buttons pressed in turn, a frame each (`\"South\"`; `\"East+DpadDown\"`: together)."
        )
    )]
    Pad(String),
    /// The game's action of that name (`Confirm`), pressed by the player's
    /// primary key for it, or its primary button if it has no key.
    Act(String),
    /// That many seconds of frames with no input, 60 a second, rounded up.
    Wait(f32),
    /// The crank wound that many degrees in one frame (backwards is
    /// negative), as a Playdate front end reports it.
    #[cfg_attr(
        feature = "schema",
        schemars(
            description = "The crank wound that many degrees in one frame; backwards is negative."
        )
    )]
    Crank(f32),
    /// Debug tools and the debug view's channels of these comma-separated
    /// ids turned on from here on (`"grid,collision"`; `"all"` turns on
    /// every channel, offered or not), and the frame drawn again: no frame
    /// passes (ADR-0085). Played by the Harness only.
    #[cfg_attr(
        feature = "schema",
        schemars(
            description = "Debug channels turned on from here on, comma-separated (`\"grid,collision\"`, `\"all\"`); no frame passes. Harness only."
        )
    )]
    Debug(String),
    /// The file at this path, from the working folder (a game's project
    /// folder, for the tool contract), dropped on the game's window in one
    /// frame: the game's system hook hears it by its name, never its path
    /// ([`SystemEvent::FilesDropped`](crate::SystemEvent::FilesDropped)).
    /// Played by the Harness only, in a build with `std`.
    #[cfg_attr(
        feature = "schema",
        schemars(
            description = "A file of the game's folder dropped on its window in one frame: the game hears its name. Harness only."
        )
    )]
    Drop(String),
    /// Key chords down together in the next frame, staying down
    /// (`"Right"`).
    #[cfg_attr(feature = "schema", schemars(description = "Keys held from here."))]
    Down(String),
    /// Held key chords let go.
    #[cfg_attr(feature = "schema", schemars(description = "Held keys let go."))]
    Up(String),
    /// Controller buttons down together, staying down (`"South"`).
    #[cfg_attr(feature = "schema", schemars(description = "Buttons held from here."))]
    PadDown(String),
    /// Held controller buttons let go.
    #[cfg_attr(feature = "schema", schemars(description = "Held buttons let go."))]
    PadUp(String),
    /// The action's primary key or button down, staying down, as
    /// [`Act`](Step::Act) finds it.
    #[cfg_attr(
        feature = "schema",
        schemars(description = "An action held from here.")
    )]
    ActDown(String),
    /// What [`ActDown`](Step::ActDown) pressed, let go.
    #[cfg_attr(feature = "schema", schemars(description = "A held action let go."))]
    ActUp(String),
    /// Keys, buttons or an action down for `seconds` of frames, at least
    /// one, and up in the next. Exactly one of `keys`, `pad` and `act`.
    #[cfg_attr(
        feature = "schema",
        schemars(description = "One of `keys`, `pad` or `act` held for `seconds`.")
    )]
    Hold {
        /// Key chords, as [`Keys`](Step::Keys) writes them.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        keys: String,
        /// Controller buttons, as [`Pad`](Step::Pad) writes them.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pad: String,
        /// An action's name.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        act: String,
        /// How long.
        seconds: f32,
    },
    /// The pointer moved to a console pixel.
    #[cfg_attr(
        feature = "schema",
        schemars(description = "Pointer to a console pixel.")
    )]
    Point {
        /// From the left edge.
        x: i32,
        /// From the top edge.
        y: i32,
    },
    /// A click at a console pixel, the pointer moved there first.
    #[cfg_attr(feature = "schema", schemars(description = "Click a console pixel."))]
    Click {
        /// From the left edge.
        x: i32,
        /// From the top edge.
        y: i32,
        /// With the right button.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        right: bool,
        /// Twice.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        double: bool,
    },
    /// A click on the first run of `text` shown, top row first, as
    /// `Harness::click_text`. Not over the live link.
    #[cfg_attr(
        feature = "schema",
        schemars(description = "Click that shown text; not over the link.")
    )]
    ClickText {
        /// The words clicked.
        text: String,
        /// With the right button.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        right: bool,
        /// Twice.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        double: bool,
    },
    /// A click on the hit area a widget recorded for an item: what has no
    /// words (`GlyphBuffer::hit_centre`).
    #[cfg_attr(
        feature = "schema",
        schemars(description = "Click a widget's item that has no text.")
    )]
    ClickHit {
        /// The widget's key, 0 unless the screen gives its own.
        widget: u16,
        /// The item in it.
        item: u32,
        /// With the right button.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        right: bool,
        /// Twice.
        #[serde(default, skip_serializing_if = "core::ops::Not::not")]
        double: bool,
    },
    /// The wheel turned that many notches, positive away from the player.
    #[cfg_attr(feature = "schema", schemars(description = "Wheel notches turned."))]
    Wheel(i32),
    /// The pointer leaves the frame.
    #[cfg_attr(feature = "schema", schemars(description = "The pointer leaves."))]
    LeavePointer,
    /// The pointer's button pressed and held: a drag is `point`, this,
    /// `point` elsewhere, `pointer_up`.
    #[cfg_attr(
        feature = "schema",
        schemars(description = "Press and hold the pointer.")
    )]
    PointerDown,
    /// The held pointer's button let go.
    #[cfg_attr(feature = "schema", schemars(description = "Let the pointer go."))]
    PointerUp,
}

/// Whether `id` can name a debug view channel in a [`Step::Debug`]: not
/// empty, and only `a`-`z`, `0`-`9` and `_`.
fn is_channel_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Step {
    /// Whether it changes the game with no frame passing: a debug step,
    /// which turns channels on and draws the frame again (ADR-0085). Every
    /// other step plays its input in frames, or plays nothing (an empty
    /// `keys`, a wait of 0 seconds). A tool that tells where a game is by
    /// its frames counts these steps too (MCP's `expect`): a new step that
    /// passes no frame says so here.
    #[must_use]
    pub fn changes_with_no_frame(&self) -> bool {
        match self {
            Step::Debug(_) => true,
            Step::Keys(_)
            | Step::Pad(_)
            | Step::Act(_)
            | Step::Wait(_)
            | Step::Crank(_)
            | Step::Drop(_)
            // What a held step leaves for later, and the release at the
            // script's end, are played in frames.
            | Step::Down(_)
            | Step::Up(_)
            | Step::PadDown(_)
            | Step::PadUp(_)
            | Step::ActDown(_)
            | Step::ActUp(_)
            | Step::Hold { .. }
            | Step::Point { .. }
            | Step::Click { .. }
            | Step::ClickText { .. }
            | Step::ClickHit { .. }
            | Step::Wheel(_)
            | Step::LeavePointer
            | Step::PointerDown
            | Step::PointerUp => false,
        }
    }

    /// Whether it can be played: names `Chord::parse` and `Button::parse`
    /// know, an action named, a wait that is a number of seconds, 0 or
    /// more, and a crank's number of degrees. An action's name is looked
    /// up when it plays, in the game's keymap; the longest wait is the
    /// player's to check ([`check_waits`]). A pointer's place is checked
    /// against the console's size when it plays, and that what a step lets
    /// go is down is [`Script::check`]'s.
    pub fn check(&self) -> Result<(), String> {
        match self {
            Step::Keys(script) => {
                for token in script.split_whitespace() {
                    Chord::parse(token).map_err(|e| format!("keys: {e}"))?;
                }
            }
            Step::Pad(script) => {
                for token in script.split_whitespace() {
                    buttons(token).map_err(|e| format!("pad: {e}"))?;
                }
            }
            Step::Act(name) => {
                if name.trim().is_empty() {
                    return Err("act: no action named".to_owned());
                }
            }
            Step::Wait(seconds) => {
                if !(seconds.is_finite() && *seconds >= 0.0) {
                    return Err(format!(
                        "wait: {seconds} is not a number of seconds, 0 or more"
                    ));
                }
            }
            Step::Crank(degrees) => {
                if !degrees.is_finite() {
                    return Err(format!("crank: {degrees} is not a number of degrees"));
                }
            }
            Step::Debug(channels) => {
                if let Some(bad) = channels
                    .split(',')
                    .map(str::trim)
                    .find(|id| !is_channel_id(id))
                {
                    return Err(format!(
                        "debug: {bad:?} is not a channel's id (a-z, 0-9 and _, comma-separated)"
                    ));
                }
            }
            Step::Drop(path) => {
                if path.trim().is_empty() {
                    return Err("drop: no file named".to_owned());
                }
            }
            Step::Down(script) => plan::check_keys("down", script)?,
            Step::Up(script) => plan::check_keys("up", script)?,
            Step::PadDown(script) => plan::check_buttons("pad_down", script)?,
            Step::PadUp(script) => plan::check_buttons("pad_up", script)?,
            Step::ActDown(name) => plan::check_named("act_down", name)?,
            Step::ActUp(name) => plan::check_named("act_up", name)?,
            Step::Hold {
                keys,
                pad,
                act,
                seconds,
            } => plan::check_hold(keys, pad, act, *seconds)?,
            Step::Point { x, y } => plan::check_place("point", *x, *y)?,
            Step::Click { x, y, .. } => plan::check_place("click", *x, *y)?,
            Step::ClickText { text, .. } => plan::check_named("click_text", text)?,
            Step::ClickHit { .. }
            | Step::Wheel(_)
            | Step::LeavePointer
            | Step::PointerDown
            | Step::PointerUp => {}
        }
        Ok(())
    }
}

impl fmt::Display for Step {
    /// The step as a plan's RON writes it: `keys("Enter")`, `wait(0.5)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Step::Keys(script) => write!(f, "keys({script:?})"),
            Step::Pad(script) => write!(f, "pad({script:?})"),
            Step::Act(name) => write!(f, "act({name:?})"),
            Step::Wait(seconds) => write!(f, "wait({seconds})"),
            Step::Crank(degrees) => write!(f, "crank({degrees})"),
            Step::Debug(channels) => write!(f, "debug({channels:?})"),
            Step::Drop(path) => write!(f, "drop({path:?})"),
            Step::Down(script) => write!(f, "down({script:?})"),
            Step::Up(script) => write!(f, "up({script:?})"),
            Step::PadDown(script) => write!(f, "pad_down({script:?})"),
            Step::PadUp(script) => write!(f, "pad_up({script:?})"),
            Step::ActDown(name) => write!(f, "act_down({name:?})"),
            Step::ActUp(name) => write!(f, "act_up({name:?})"),
            Step::Hold {
                keys,
                pad,
                act,
                seconds,
            } => {
                let (field, what) = match (keys.is_empty(), pad.is_empty()) {
                    (false, _) => ("keys", keys),
                    (true, false) => ("pad", pad),
                    (true, true) => ("act", act),
                };
                write!(f, "hold({field}: {what:?}, seconds: {seconds})")
            }
            Step::Point { x, y } => write!(f, "point(x: {x}, y: {y})"),
            Step::Click {
                x,
                y,
                right,
                double,
            } => write!(f, "click(x: {x}, y: {y}{})", how(*right, *double)),
            Step::ClickText {
                text,
                right,
                double,
            } => write!(f, "click_text(text: {text:?}{})", how(*right, *double)),
            Step::ClickHit {
                widget,
                item,
                right,
                double,
            } => write!(
                f,
                "click_hit(widget: {widget}, item: {item}{})",
                how(*right, *double)
            ),
            Step::Wheel(notches) => write!(f, "wheel({notches})"),
            Step::LeavePointer => f.write_str("leave_pointer"),
            Step::PointerDown => f.write_str("pointer_down"),
            Step::PointerUp => f.write_str("pointer_up"),
        }
    }
}

/// A click's `right` and `double`, as its RON writes them.
fn how(right: bool, double: bool) -> &'static str {
    match (right, double) {
        (false, false) => "",
        (true, false) => ", right: true",
        (false, true) => ", double: true",
        (true, true) => ", right: true, double: true",
    }
}

/// Steps played in order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
// Built with `Script::new` or `default()`: it may grow (ADR-0039).
#[non_exhaustive]
pub struct Script {
    /// The steps, in order.
    pub steps: Vec<Step>,
}

impl Script {
    /// The script of `steps`, in order.
    pub fn new(steps: Vec<Step>) -> Self {
        Self { steps }
    }

    /// Whether every step can be played ([`Step::check`]), and each thing
    /// let go is down then; an error names the step (`step 3: keys: …`).
    pub fn check(&self) -> Result<(), String> {
        check_steps(&self.steps)
    }

    /// Plays the steps in `h`, as [`try_play`](Self::try_play) does: the
    /// form of a test, which a step that can't play fails.
    ///
    /// # Panics
    ///
    /// On the error [`try_play`](Self::try_play) answers, after `Harness: `.
    #[cfg(any(test, feature = "harness"))]
    pub fn play<G: shuyi_ui::GameData>(&self, h: &mut crate::harness::Harness<G>) {
        self.play_each(h, &mut |_| {});
    }

    /// As [`try_play_each`](Self::try_play_each), the form of a test.
    ///
    /// # Panics
    ///
    /// As [`play`](Self::play).
    #[cfg(any(test, feature = "harness"))]
    pub fn play_each<G: shuyi_ui::GameData>(
        &self,
        h: &mut crate::harness::Harness<G>,
        each: &mut dyn FnMut(&crate::harness::Harness<G>),
    ) {
        if let Err(e) = self.try_play_each(h, each) {
            panic!("Harness: {e}");
        }
    }

    /// Plays the steps in `h`, each frame [`FRAME_DT`] long: the frames of
    /// [`frames`] with the game's keymap and the Harness's pad, a crank
    /// step with `Harness::crank` and a drop with `Harness::drop_file`.
    /// What the script leaves down is let go in one more frame, also when
    /// a step can't play ([`still_down`]).
    ///
    /// # Errors
    ///
    /// A step that can't play, named (`step 3: drop: levels/one.txt: …`),
    /// with the steps before it played: a wait longer than
    /// `harness::MAX_WAIT` (before any step plays), a step [`Step::check`]
    /// refuses, an action the keymap in use as it plays binds to no key
    /// or button (a step before it may have switched layouts), something
    /// let go that isn't down, a pointer outside the console, a `click_text`
    /// or `click_hit` with nothing to click, and a file to drop that can't
    /// be read.
    #[cfg(any(test, feature = "harness"))]
    pub fn try_play<G: shuyi_ui::GameData>(
        &self,
        h: &mut crate::harness::Harness<G>,
    ) -> Result<(), String> {
        self.try_play_each(h, &mut |_| {})
    }

    /// As [`try_play`](Self::try_play), calling `each` with the Harness
    /// after every frame a key, a button, the pointer, an action or a wait
    /// plays, and after each crank, debug or drop step: what a clip paints
    /// its frames from.
    ///
    /// # Errors
    ///
    /// As [`try_play`](Self::try_play).
    #[cfg(any(test, feature = "harness"))]
    pub fn try_play_each<G: shuyi_ui::GameData>(
        &self,
        h: &mut crate::harness::Harness<G>,
        each: &mut dyn FnMut(&crate::harness::Harness<G>),
    ) -> Result<(), String> {
        check_waits(&self.steps, crate::harness::MAX_WAIT)?;
        // No console to measure while the game loads.
        let size = h.app().game().map(|game| game.buffer().spec().px());
        let mut so_far = plan::Planner::new(size, h.pointer_at());
        let mut played = Ok(());
        for (i, step) in self.steps.iter().enumerate() {
            played =
                play_step(&mut so_far, step, h, each).map_err(|e| format!("step {}: {e}", i + 1));
            if played.is_err() {
                break;
            }
        }
        // What is left down is let go, however the script ended.
        played.and(h.play_planned_each(&so_far.finish(), each))
    }
}

/// Plays one step of a script in `h`, the planner holding what it left to
/// the next frame.
#[cfg(any(test, feature = "harness"))]
fn play_step<G: shuyi_ui::GameData>(
    so_far: &mut plan::Planner,
    step: &Step,
    h: &mut crate::harness::Harness<G>,
    each: &mut dyn FnMut(&crate::harness::Harness<G>),
) -> Result<(), String> {
    match step {
        Step::Crank(degrees) => {
            step.check()?;
            h.crank_after(so_far.take_pending(), *degrees);
            each(h);
        }
        Step::Debug(channels) => {
            step.check()?;
            h.show_debug(channels);
            each(h);
        }
        Step::Drop(path) => {
            step.check()?;
            let bytes = read_dropped(path)?;
            h.drop_after(&so_far.take_pending(), path, bytes);
            each(h);
        }
        _ => {
            let pad = h.pad_kind();
            // Only an action needs the game: keys play while it loads.
            let planned = so_far.step(step, pad, &mut |name| {
                press_for(h.game().input().keymap(), name)
            })?;
            if planned.is_empty() && matches!(step, Step::Keys(_) | Step::Pad(_) | Step::Wait(_)) {
                each(h);
            }
            h.play_planned_each(&planned, each)?;
        }
    }
    Ok(())
}

/// The bytes of the file at `path` a [`Step::Drop`] drops; an error names
/// it.
#[cfg(any(test, feature = "harness"))]
fn read_dropped(path: &str) -> Result<Vec<u8>, String> {
    #[cfg(feature = "std")]
    let read = files::read(path);
    #[cfg(not(feature = "std"))]
    let read = Err(format!("drop: {path}: reading a file needs std"));
    read
}

/// Whether every wait and hold of `steps` is at most `max` seconds, the
/// most the player plays in one step; an error names the step.
pub fn check_waits(steps: &[Step], max: f32) -> Result<(), String> {
    for (i, step) in steps.iter().enumerate() {
        let (name, seconds) = match step {
            Step::Wait(seconds) => ("wait", seconds),
            Step::Hold { seconds, .. } => ("hold", seconds),
            _ => continue,
        };
        if *seconds > max {
            return Err(format!(
                "step {}: {name}: at most {max:.1} seconds in one step, not {seconds}",
                i + 1
            ));
        }
    }
    Ok(())
}

/// How many frames a wait of `seconds` takes: the seconds at 60 a second,
/// rounded up, a product within a thousandth of a whole number counting
/// as that number (0.5 s is 30 frames, 1/60 s is 1, 0.51 s is 31). A wait
/// above 0 is at least one frame; a wait of 0, or one that isn't a number
/// of seconds 0 or more, is none.
pub fn wait_frames(seconds: f32) -> u32 {
    if !(seconds.is_finite() && seconds > 0.0) {
        return 0;
    }
    // Thousandths of a frame, to the nearest: one over a whole number of
    // frames rounds down, two round up. `as` saturates past `u64::MAX`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let thousandths = (f64::from(seconds) * 60_000.0 + 0.5) as u64;
    let frames = thousandths.saturating_add(998) / 1000;
    u32::try_from(frames).unwrap_or(u32::MAX).max(1)
}

/// What presses an action: a key chord, or a button (or two together).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Press {
    /// The action's primary key chord.
    Keys(Chord),
    /// Its primary button, or button chord.
    Pad(ButtonChord),
}

/// What presses the game's action named `name` in `keymap`: its primary
/// key ([`Keymap::primary`]), else its primary button
/// ([`Keymap::primary_button`]). The one lookup of an action by name, so
/// every tool presses an action as a player would. An error names the
/// action: the game has none of that name, or it has neither a key nor a
/// button.
pub fn press_for<A: ActionSet>(keymap: &Keymap<A>, name: &str) -> Result<Press, String> {
    let Some(action) = A::from_name(name) else {
        let names: Vec<&str> = A::ALL.iter().map(|a| a.name()).collect();
        return Err(format!(
            "act: the game has no action {name:?}; its actions are {}",
            names.join(", ")
        ));
    };
    if let Some(chord) = keymap.primary(action) {
        return Ok(Press::Keys(chord));
    }
    keymap
        .primary_button(action)
        .map(Press::Pad)
        .ok_or_else(|| {
            format!("act: {name} has neither a key nor a button in the player's keymap now")
        })
}

/// The names of `keymap`'s actions that have a key or a button, in
/// [`ActionSet::ALL`]'s order: those an [`Step::Act`] can press.
pub fn pressable<A: ActionSet>(keymap: &Keymap<A>) -> Vec<String> {
    A::ALL
        .iter()
        .filter(|&&a| keymap.primary(a).is_some() || keymap.primary_button(a).is_some())
        .map(|a| a.name().to_owned())
        .collect()
}

/// Frames of a script's plan.
#[derive(Debug, Clone, PartialEq)]
// What a plan gives: it may grow (ADR-0039).
#[non_exhaustive]
pub enum Planned {
    /// One frame with these events, in order.
    Events(Vec<RawInputEvent>),
    /// That many frames with no input.
    Idle(u32),
    /// A click on what the frame shows when it is played: found then, the
    /// frames of the click are made from it.
    Click(Box<ClickAt>),
}

/// The frames `steps` give, each [`FRAME_DT`] long, with the game's
/// `keymap` (for an action by name) and buttons pressed on a pad of kind
/// `pad`: a key chord or a pad token down in one frame and up in the next,
/// an action as its key or its button, a wait as [`wait_frames`] frames
/// with no input (none for a wait of 0), what a held step leaves with the
/// frame after it, and what is left down let go in one more at the end. An
/// error names the step (`step 3: act: …`): one [`Step::check`] refuses, an
/// action that can't be pressed, something let go that isn't down, or a
/// crank, a debug step or a drop, which aren't played this way (the Harness
/// does those itself; the live link can't yet).
pub fn frames<A: ActionSet>(
    steps: &[Step],
    keymap: &Keymap<A>,
    pad: PadKind,
) -> Result<Vec<Planned>, String> {
    frames_in(steps, keymap, pad, None)
}

/// [`frames`], with the console's size in pixels when the player knows it:
/// a pointer outside it is an error.
pub(crate) fn frames_in<A: ActionSet>(
    steps: &[Step],
    keymap: &Keymap<A>,
    pad: PadKind,
    size: Option<(i32, i32)>,
) -> Result<Vec<Planned>, String> {
    let mut so_far = plan::Planner::new(size, None);
    let mut out = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        let planned = so_far
            .step(step, pad, &mut |name| press_for(keymap, name))
            .map_err(|e| format!("step {}: {e}", i + 1))?;
        out.extend(planned);
    }
    out.extend(so_far.finish());
    Ok(out)
}

/// The frames of `script`'s key chords, each down in one frame and up in
/// the next; an error is [`Chord::parse`]'s.
pub(crate) fn key_frames(script: &str) -> Result<Vec<Planned>, String> {
    let mut out = Vec::new();
    for token in script.split_whitespace() {
        out.extend(key_press(Chord::parse(token)?));
    }
    Ok(out)
}

/// The frames of `script`'s pad tokens on a pad of kind `pad`, each
/// token's buttons down together in one frame and up in the next; an
/// error is [`Button::parse`]'s.
pub(crate) fn pad_frames(script: &str, pad: PadKind) -> Result<Vec<Planned>, String> {
    let mut out = Vec::new();
    for token in script.split_whitespace() {
        out.extend(pad_press(&buttons(token)?, pad));
    }
    Ok(out)
}

/// The buttons of one pad token, `"South"` or `"South+East"`.
fn buttons(token: &str) -> Result<Vec<Button>, String> {
    token.split('+').map(Button::parse).collect()
}

/// `chord` down in one frame and its key up in the next.
fn key_press(chord: Chord) -> [Planned; 2] {
    [
        Planned::Events(vec![RawInputEvent::Down(chord)]),
        Planned::Events(vec![RawInputEvent::Up(chord.key)]),
    ]
}

/// `buttons` down together on a pad of kind `pad` in one frame, in the
/// order given, and up in the next.
fn pad_press(buttons: &[Button], pad: PadKind) -> [Planned; 2] {
    [
        Planned::Events(
            buttons
                .iter()
                .map(|&b| RawInputEvent::PadDown(b, pad, SCRIPT_PAD))
                .collect(),
        ),
        Planned::Events(
            buttons
                .iter()
                .map(|&b| RawInputEvent::PadUp(b, SCRIPT_PAD))
                .collect(),
        ),
    ]
}

#[cfg(any(test, feature = "harness"))]
mod files;
pub(crate) mod plan;
pub use plan::{At, ClickAt, check_steps, still_down};
#[cfg(test)]
mod tests;
