//! The plan of a script's steps: the frames each gives, what a held step
//! leaves to the next one, and what is down, so that nothing stays down
//! when the script ends. The Harness, the live link and a capture plan all
//! play what this makes.

use crate::alloc_prelude::*;
use alloc::{boxed::Box, format, vec};

use shuyi_ui::RawInputEvent;
#[cfg(any(test, feature = "harness", feature = "link"))]
use shuyi_ui::frame::GlyphBuffer;
#[cfg(any(test, feature = "harness", feature = "link"))]
use shuyi_ui::frame::hit::Hit;
use shuyi_ui::frame::hit::WidgetKey;
use shuyi_ui::input::{Button, Chord, Key, PadKind};

use super::{Planned, Press, SCRIPT_PAD, Step, buttons, wait_frames};

/// The most hit areas an error lists.
#[cfg(any(test, feature = "harness", feature = "link"))]
const LISTED: usize = 40;

/// What a click made as it is played aims at.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum At {
    /// The first run of this text in the frame shown.
    Text(String),
    /// A widget's item (`GlyphBuffer::hit_center`).
    Hit(WidgetKey, u32),
}

/// A click whose place is found in the frame shown when it plays
/// ([`Planned::Click`]).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ClickAt {
    /// What it aims at.
    pub at: At,
    /// With the right button.
    pub right: bool,
    /// Twice.
    pub double: bool,
    /// What a held step before it left for this frame.
    pub lead: Vec<RawInputEvent>,
}

#[cfg(any(test, feature = "harness", feature = "link"))]
impl ClickAt {
    /// The frames of the click at `(x, y)`, the pointer now at `pointer`.
    pub(crate) fn frames(&self, x: i32, y: i32, pointer: Option<(i32, i32)>) -> Vec<Planned> {
        click_frames(self.lead.clone(), (x, y), pointer, self.right, self.double)
    }

    /// The pixel of its hit area in `buffer`; an error for text (the
    /// Harness finds that) or a hit area that isn't there, listing those
    /// that are.
    pub(crate) fn hit_in(&self, buffer: &GlyphBuffer) -> Result<(i32, i32), String> {
        let At::Hit(widget, item) = self.at else {
            return Err("click_text: not over the live link yet".to_owned());
        };
        buffer.hit_center(widget, item).ok_or_else(|| {
            format!(
                "click_hit: no hit area of widget {} item {item} is on the frame; {}",
                widget.0,
                listed(buffer.hits())
            )
        })
    }
}

/// The hit areas of a frame in words.
#[cfg(any(test, feature = "harness", feature = "link"))]
fn listed(hits: &[Hit]) -> String {
    if hits.is_empty() {
        return "it has none".to_owned();
    }
    let each: Vec<String> = hits
        .iter()
        .take(LISTED)
        .map(|h| {
            let item = h.item().map_or_else(|| "box".to_owned(), |i| i.to_string());
            let r = h.rect;
            format!("{}:{item} at {},{} {}x{}", h.widget.0, r.x, r.y, r.w, r.h)
        })
        .collect();
    let more = match hits.len().checked_sub(LISTED) {
        Some(n) if n > 0 => format!(" and {n} more"),
        _ => String::new(),
    };
    format!("it has (widget:item) {}{more}", each.join("; "))
}

/// Something held down.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Held {
    Key(Key),
    Button(Button),
    Act(String),
    Pointer,
}

impl Held {
    fn name(&self) -> String {
        match self {
            Held::Key(key) => Chord::plain(*key).to_string(),
            Held::Button(button) => button.name().to_owned(),
            Held::Act(name) => name.clone(),
            Held::Pointer => "the pointer".to_owned(),
        }
    }
}

/// What a step presses and lets go, by what it holds: the one reading of
/// the held steps, for a check and a plan alike.
fn press(down: &mut Vec<Held>, step: &Step) -> Result<(), String> {
    match step {
        Step::Down(script) => {
            for token in script.split_whitespace() {
                add(down, Held::Key(Chord::parse(token)?.key));
            }
        }
        Step::Up(script) => {
            for token in script.split_whitespace() {
                let held = Held::Key(Chord::parse(token)?.key);
                take(down, &held, "up", "down", token)?;
            }
        }
        Step::PadDown(script) => {
            for token in script.split_whitespace() {
                for button in buttons(token)? {
                    add(down, Held::Button(button));
                }
            }
        }
        Step::PadUp(script) => {
            for token in script.split_whitespace() {
                for button in buttons(token)? {
                    take(
                        down,
                        &Held::Button(button),
                        "pad_up",
                        "pad_down",
                        button.name(),
                    )?;
                }
            }
        }
        Step::ActDown(name) => add(down, Held::Act(name.clone())),
        Step::ActUp(name) => take(down, &Held::Act(name.clone()), "act_up", "act_down", name)?,
        Step::PointerDown => add(down, Held::Pointer),
        Step::PointerUp => {
            let at = down
                .iter()
                .position(|h| *h == Held::Pointer)
                .ok_or_else(|| {
                    "pointer_up: the pointer isn't down; write \"pointer_down\" before it"
                        .to_owned()
                })?;
            down.remove(at);
        }
        _ => {}
    }
    Ok(())
}

fn add(down: &mut Vec<Held>, held: Held) {
    if !down.contains(&held) {
        down.push(held);
    }
}

fn take(
    down: &mut Vec<Held>,
    held: &Held,
    up: &str,
    press: &str,
    name: &str,
) -> Result<(), String> {
    let at = down.iter().position(|h| h == held).ok_or_else(|| {
        format!("{up}: {name} isn't down; write {{\"{press}\": \"{name}\"}} before it")
    })?;
    down.remove(at);
    Ok(())
}

/// Whether every step of `steps` can be played, as [`Step::check`] says of
/// each, and lets go only of what is down; an error names the step.
pub fn check_steps(steps: &[Step]) -> Result<(), String> {
    let mut down = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        step.check()
            .and_then(|()| press(&mut down, step))
            .map_err(|e| format!("step {}: {e}", i + 1))?;
    }
    Ok(())
}

/// The names of what `steps` leave down at their end, which a player lets
/// go in one more frame: keys, buttons, actions and `the pointer`. Steps
/// that can't be read leave nothing to name.
pub fn still_down(steps: &[Step]) -> Vec<String> {
    let mut down = Vec::new();
    for step in steps {
        if press(&mut down, step).is_err() {
            break;
        }
    }
    down.iter().map(Held::name).collect()
}

pub(super) fn check_keys(step: &str, script: &str) -> Result<(), String> {
    for token in script.split_whitespace() {
        Chord::parse(token).map_err(|e| format!("{step}: {e}"))?;
    }
    some(step, script)
}

pub(super) fn check_buttons(step: &str, script: &str) -> Result<(), String> {
    for token in script.split_whitespace() {
        buttons(token).map_err(|e| format!("{step}: {e}"))?;
    }
    some(step, script)
}

pub(super) fn check_named(step: &str, name: &str) -> Result<(), String> {
    some(step, name)
}

fn some(step: &str, script: &str) -> Result<(), String> {
    if script.trim().is_empty() {
        return Err(format!("{step}: nothing named"));
    }
    Ok(())
}

pub(super) fn check_hold(keys: &str, pad: &str, act: &str, seconds: f32) -> Result<(), String> {
    let named = [keys, pad, act].iter().filter(|s| !s.is_empty()).count();
    if named != 1 {
        return Err("hold: name one of keys, pad and act, as in \
                    {\"hold\": {\"keys\": \"Right\", \"seconds\": 0.5}}"
            .to_owned());
    }
    if !keys.is_empty() {
        check_keys("hold", keys)?;
    }
    if !pad.is_empty() {
        check_buttons("hold", pad)?;
    }
    if !(seconds.is_finite() && seconds >= 0.0) {
        return Err(format!(
            "hold: {seconds} is not a number of seconds, 0 or more"
        ));
    }
    Ok(())
}

pub(super) fn check_place(step: &str, x: i32, y: i32) -> Result<(), String> {
    if x < 0 || y < 0 {
        return Err(format!(
            "{step}: ({x}, {y}) is outside the console; x and y count pixels from its top left, 0 or more"
        ));
    }
    Ok(())
}

/// The frames of a click at `(x, y)`: the pointer moved there when it is
/// elsewhere, then a press and a release, twice for a double click.
fn click_frames(
    lead: Vec<RawInputEvent>,
    (x, y): (i32, i32),
    pointer: Option<(i32, i32)>,
    right: bool,
    double: bool,
) -> Vec<Planned> {
    let mut frames = Vec::new();
    if pointer != Some((x, y)) {
        frames.push(vec![RawInputEvent::PointerMoved { x, y }]);
    }
    let button = Chord::plain(Key::MouseRight);
    let (press, release) = if right {
        (RawInputEvent::Down(button), RawInputEvent::Up(button.key))
    } else {
        (RawInputEvent::PointerDown, RawInputEvent::PointerUp)
    };
    for _ in 0..if double { 2 } else { 1 } {
        frames.push(vec![press]);
        frames.push(vec![release]);
    }
    if let Some(first) = frames.first_mut() {
        first.splice(0..0, lead);
    }
    frames.into_iter().map(Planned::Events).collect()
}

/// A script's plan as it is made, step by step.
#[derive(Debug, Default)]
pub(crate) struct Planner {
    /// The console's size in pixels, when the player knows it.
    bounds: Option<(i32, i32)>,
    /// Where the pointer is, when known.
    pointer: Option<(i32, i32)>,
    /// What goes with the next frame.
    pending: Vec<RawInputEvent>,
    /// What is down.
    down: Vec<Held>,
    /// What lets go of each thing down.
    releases: Vec<(Held, Vec<RawInputEvent>)>,
}

impl Planner {
    pub(crate) fn new(bounds: Option<(i32, i32)>, pointer: Option<(i32, i32)>) -> Self {
        Self {
            bounds,
            pointer,
            ..Self::default()
        }
    }

    /// What the held steps left for the next frame, which the caller
    /// plays.
    #[cfg(any(test, feature = "harness"))]
    pub(crate) fn take_pending(&mut self) -> Vec<RawInputEvent> {
        core::mem::take(&mut self.pending)
    }

    /// The frames of `step`, an action pressed as `act` says. An error
    /// doesn't name the step, and leaves what is down as it was.
    pub(crate) fn step(
        &mut self,
        step: &Step,
        pad: PadKind,
        act: &mut dyn FnMut(&str) -> Result<Press, String>,
    ) -> Result<Vec<Planned>, String> {
        step.check()?;
        let mut down = self.down.clone();
        press(&mut down, step)?;
        let mut out = Vec::new();
        match step {
            Step::Keys(script) => out = super::key_frames(script)?,
            Step::Pad(script) => out = super::pad_frames(script, pad)?,
            Step::Act(name) => {
                let (downs, ups) = events_of(act(name)?, pad);
                out = vec![Planned::Events(downs), Planned::Events(ups)];
            }
            Step::Wait(seconds) => {
                let n = wait_frames(*seconds);
                if n > 0 {
                    out.push(Planned::Idle(n));
                }
            }
            Step::Down(script) | Step::Up(script) => {
                self.keys_held(script, matches!(step, Step::Down(_)))?;
            }
            Step::PadDown(script) | Step::PadUp(script) => {
                self.buttons_held(script, pad, matches!(step, Step::PadDown(_)))?;
            }
            Step::ActDown(name) => self.action_held(name, events_of(act(name)?, pad)),
            Step::ActUp(name) => self.let_go(&Held::Act(name.clone())),
            Step::PointerDown => {
                self.releases.retain(|(h, _)| *h != Held::Pointer);
                self.releases
                    .push((Held::Pointer, vec![RawInputEvent::PointerUp]));
                out.push(Planned::Events(vec![RawInputEvent::PointerDown]));
            }
            Step::PointerUp => {
                self.releases.retain(|(h, _)| *h != Held::Pointer);
                out.push(Planned::Events(vec![RawInputEvent::PointerUp]));
            }
            Step::Hold {
                keys,
                pad: held,
                act: name,
                seconds,
            } => {
                let events = if !keys.is_empty() {
                    key_events(keys)?
                } else if !held.is_empty() {
                    button_events(held, pad)?
                } else {
                    events_of(act(name)?, pad)
                };
                out = hold_frames(events, *seconds);
            }
            Step::Point { x, y } => {
                self.inside("point", *x, *y)?;
                self.pointer = Some((*x, *y));
                out.push(Planned::Events(vec![RawInputEvent::PointerMoved {
                    x: *x,
                    y: *y,
                }]));
            }
            Step::Click {
                x,
                y,
                right,
                double,
            } => {
                self.inside("click", *x, *y)?;
                out = click_frames(Vec::new(), (*x, *y), self.pointer, *right, *double);
                self.pointer = Some((*x, *y));
            }
            Step::ClickText {
                text,
                right,
                double,
            } => return Ok(vec![self.found(At::Text(text.clone()), *right, *double)]),
            Step::ClickHit {
                widget,
                item,
                right,
                double,
            } => {
                let at = At::Hit(WidgetKey(*widget), *item);
                return Ok(vec![self.found(at, *right, *double)]);
            }
            Step::Wheel(notches) => {
                out.push(Planned::Events(vec![RawInputEvent::Wheel(*notches)]));
            }
            Step::LeavePointer => {
                self.pointer = None;
                out.push(Planned::Events(vec![RawInputEvent::PointerLeft]));
            }
            Step::Crank(_) => return Err("crank: not over the live link yet".to_owned()),
            Step::Debug(_) => return Err("debug: not over the live link yet".to_owned()),
            Step::Drop(_) => return Err("drop: not over the live link yet".to_owned()),
        }
        self.down = down;
        Ok(self.lead(out))
    }

    /// The keys of `script` left down for the next frame, or let go there.
    fn keys_held(&mut self, script: &str, down: bool) -> Result<(), String> {
        for token in script.split_whitespace() {
            let chord = Chord::parse(token)?;
            let held = Held::Key(chord.key);
            if down {
                let up = RawInputEvent::Up(chord.key);
                self.hold(held, RawInputEvent::Down(chord), &[up]);
            } else {
                self.let_go(&held);
            }
        }
        Ok(())
    }

    /// As [`keys_held`](Self::keys_held), for buttons.
    fn buttons_held(&mut self, script: &str, pad: PadKind, down: bool) -> Result<(), String> {
        for token in script.split_whitespace() {
            for button in buttons(token)? {
                let held = Held::Button(button);
                if down {
                    let up = RawInputEvent::PadUp(button, SCRIPT_PAD);
                    self.hold(held, RawInputEvent::PadDown(button, pad, SCRIPT_PAD), &[up]);
                } else {
                    self.let_go(&held);
                }
            }
        }
        Ok(())
    }

    /// The action `name`, pressed by `downs`, left down for the next frame.
    fn action_held(&mut self, name: &str, (downs, ups): (Vec<RawInputEvent>, Vec<RawInputEvent>)) {
        let held = Held::Act(name.to_owned());
        if !self.down.contains(&held) {
            self.pending.extend(downs);
            self.releases.push((held, ups));
        }
    }

    /// `frames` with what was left for them in their first.
    fn lead(&mut self, mut frames: Vec<Planned>) -> Vec<Planned> {
        if self.pending.is_empty() {
            return frames;
        }
        match frames.first_mut() {
            Some(Planned::Events(events)) => {
                let lead = core::mem::take(&mut self.pending);
                events.splice(0..0, lead);
            }
            Some(Planned::Idle(n)) => {
                let rest = n.saturating_sub(1);
                let first = Planned::Events(core::mem::take(&mut self.pending));
                if rest == 0 {
                    frames[0] = first;
                } else {
                    *n = rest;
                    frames.insert(0, first);
                }
            }
            Some(Planned::Click(_)) | None => {}
        }
        frames
    }

    /// A click found when it plays: it takes what is pending with it, and
    /// leaves the pointer's place unknown to the plan.
    fn found(&mut self, at: At, right: bool, double: bool) -> Planned {
        self.pointer = None;
        Planned::Click(Box::new(ClickAt {
            at,
            right,
            double,
            lead: core::mem::take(&mut self.pending),
        }))
    }

    fn inside(&self, step: &str, x: i32, y: i32) -> Result<(), String> {
        match self.bounds {
            Some((w, h)) if x >= w || y >= h => Err(format!(
                "{step}: ({x}, {y}) is outside the {w}x{h} console; x is 0 to {}, y 0 to {}",
                w - 1,
                h - 1
            )),
            _ => Ok(()),
        }
    }

    fn hold(&mut self, held: Held, down: RawInputEvent, up: &[RawInputEvent]) {
        if !self.releases.iter().any(|(h, _)| *h == held) {
            self.pending.push(down);
            self.releases.push((held, up.to_vec()));
        }
    }

    fn let_go(&mut self, held: &Held) {
        if let Some(at) = self.releases.iter().position(|(h, _)| h == held) {
            let (_, ups) = self.releases.remove(at);
            self.pending.extend(ups);
        }
    }

    /// The script's last frames: what is left for one, and the release of
    /// all that is still down in one more.
    pub(crate) fn finish(&mut self) -> Vec<Planned> {
        let mut out = Vec::new();
        if !self.pending.is_empty() {
            out.push(Planned::Events(core::mem::take(&mut self.pending)));
        }
        let ups: Vec<RawInputEvent> = self.releases.drain(..).flat_map(|(_, ups)| ups).collect();
        if !ups.is_empty() {
            out.push(Planned::Events(ups));
        }
        self.down.clear();
        out
    }
}

/// Keeps `held`, the events that let go of what `events` leave down: what a
/// player that drops a play half way sends.
#[cfg(feature = "link")]
pub(crate) fn track(held: &mut Vec<RawInputEvent>, events: &[RawInputEvent]) {
    for event in events {
        let (up, down) = match *event {
            RawInputEvent::Down(chord) => (RawInputEvent::Up(chord.key), true),
            RawInputEvent::Up(key) => (RawInputEvent::Up(key), false),
            RawInputEvent::PadDown(button, _, id) => (RawInputEvent::PadUp(button, id), true),
            RawInputEvent::PadUp(button, id) => (RawInputEvent::PadUp(button, id), false),
            RawInputEvent::PointerDown => (RawInputEvent::PointerUp, true),
            RawInputEvent::PointerUp => (RawInputEvent::PointerUp, false),
            _ => continue,
        };
        held.retain(|h| *h != up);
        if down {
            held.push(up);
        }
    }
}

/// The events that press the key chords of `script` together, and let them
/// go.
fn key_events(script: &str) -> Result<(Vec<RawInputEvent>, Vec<RawInputEvent>), String> {
    let chords: Vec<Chord> = script
        .split_whitespace()
        .map(Chord::parse)
        .collect::<Result<_, _>>()?;
    Ok((
        chords.iter().map(|&c| RawInputEvent::Down(c)).collect(),
        chords.iter().map(|c| RawInputEvent::Up(c.key)).collect(),
    ))
}

/// As [`key_events`], the buttons of `script` on a pad of kind `pad`.
fn button_events(
    script: &str,
    pad: PadKind,
) -> Result<(Vec<RawInputEvent>, Vec<RawInputEvent>), String> {
    let mut all = Vec::new();
    for token in script.split_whitespace() {
        all.extend(buttons(token)?);
    }
    Ok((
        all.iter()
            .map(|&b| RawInputEvent::PadDown(b, pad, SCRIPT_PAD))
            .collect(),
        all.iter()
            .map(|&b| RawInputEvent::PadUp(b, SCRIPT_PAD))
            .collect(),
    ))
}

/// A hold's frames: down in one, that long, and up in the next.
fn hold_frames(
    (downs, ups): (Vec<RawInputEvent>, Vec<RawInputEvent>),
    seconds: f32,
) -> Vec<Planned> {
    let mut out = vec![Planned::Events(downs)];
    let n = wait_frames(seconds).max(1);
    if n > 1 {
        out.push(Planned::Idle(n - 1));
    }
    out.push(Planned::Events(ups));
    out
}

/// The events that press `press` and those that let it go.
fn events_of(press: Press, pad: PadKind) -> (Vec<RawInputEvent>, Vec<RawInputEvent>) {
    match press {
        Press::Keys(chord) => (
            vec![RawInputEvent::Down(chord)],
            vec![RawInputEvent::Up(chord.key)],
        ),
        Press::Pad(chord) => {
            let buttons = match chord.buttons() {
                Some((a, b)) => vec![a, b],
                None => vec![chord.first()],
            };
            (
                buttons
                    .iter()
                    .map(|&b| RawInputEvent::PadDown(b, pad, SCRIPT_PAD))
                    .collect(),
                buttons
                    .iter()
                    .map(|&b| RawInputEvent::PadUp(b, SCRIPT_PAD))
                    .collect(),
            )
        }
    }
}
