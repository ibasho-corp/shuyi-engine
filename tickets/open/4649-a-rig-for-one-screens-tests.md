---
id: "4649"
title: "A test drives one screen with a rig, and until runs frames up to a condition"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/screen.rs", "crates/platform/src/harness.rs"]
---

# 4649 — A test drives one screen with a rig, and until runs frames up to a condition

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. The game's follow-up deletes its copies
   once its pin has this.
2. **The job in one sentence:** a test opens one screen, presses a few
   actions, and reads what the screen answered, played and drew.
3. **The friction numbers:** no friction review; the audit counted. In the
   game's `crates/ui`, `FrameInput::new(actions.to_vec(), …)` stands 46 times
   in 35 files, nearly each time inside a helper named `press`, `step` or
   `frame` that the file writes for itself. Beside it stand 12 copies of "the
   cues played since the last call", 165 lines that make a `GlyphBuffer` to
   paint into, and about 111 loops of the form "run frames until X, but no
   more than N". The audit estimates 1,300 to 1,500 test lines gone, and no
   production lines.
   game#1237 (done) tried to share these helpers inside the game and
   could not: they differ in the time a frame takes, the keys held, what they
   are called on and what they return.
4. **The generic shape:** a rig that holds a context and one screen, with one
   method for each way to run a frame. The `Harness`
   (`crates/platform/src/harness.rs`) runs a whole game from key presses and
   has no way to drive a lone screen or to run until a condition.
5. **An example from a game that isn't tactics:** a farming game tests that
   its shop pops with the item bought, and that a refused purchase plays the
   refusal sound.

**This repository writes the same helper.** The same search finds 18 uses in
15 files of `crates/ui/src`, among them `screens/options/tests.rs`,
`screens/levels/tests.rs` and `debug/camera/tests.rs`. So the rig is in
`shuyi-ui`: the unit tests of that crate can't use `shuyi-platform`.

## Nick input

None.

## Scope

**In:**
- **`shuyi_ui::rig::ScreenRig<G, S>`** (`crates/ui/src/rig.rs`), behind a new
  feature `rig` of `shuyi-ui`, off by default, with no dependency. The
  crate's own tests have it without the feature, as they have `frame::raster`.
  - `ScreenRig::new(ctx: Ctx<G>, screen: S)`, with `ctx` and `screen` public
    fields. No `Deref`: `rig.screen.view(&rig.ctx)` borrows both.
  - `act(&mut self, actions: &[G::Action]) -> Transition<G>`: one frame of no
    time with these actions.
  - `each(&mut self, actions: &[G::Action]) -> Transition<G>`: a frame for
    each action. It stops at the first transition that isn't `None` and
    returns it.
  - `wait(&mut self, seconds: f32) -> Transition<G>`: frames of at most
    `1.0 / 60.0`, stopping in the same way.
  - `input(&mut self, input: &FrameInput<G::Action>) -> Transition<G>`: any
    other frame (held keys, a pointer, typed text).
  - `cues(&mut self) -> Vec<String>`: the cues asked for since the last call,
    music too (`AudioRequest::cue`). `Harness::sounds` leaves music out: the
    docs of both say so.
  - `draw(&self) -> GlyphBuffer`: the screen painted on the context's
    console over cells that hold a mark, so a cell the painter forgot shows
    in a snapshot. It never panics: an overlay leaves cells alone by design.
  - `until(&mut self, limit_s: f32, done: impl FnMut(&Self) -> bool)`: frames
    with no input until `done`. It panics past the limit with the screen's
    name, the seconds and the frame as text. It panics too when the screen
    answers a transition before `done`, naming it: a test that expects one
    uses `each` or `wait`.
  - `act_until(&mut self, action, times: u32, done)`: the same, pressing
    `action` once a frame.
- **`Transition::popped::<T>(self) -> Option<T>`** (`crates/ui/src/screen.rs`):
  the value of a `PopWith` that holds a `T`.
- **`GlyphBuffer::painted(spec, |buf| …) -> GlyphBuffer`**: a buffer of blank
  cells, painted by the closure, for a test of one painter.
- **`Harness::until` and `Harness::act_until`** with the same meaning. Their
  panic names every open screen.
- **The copies in `crates/ui/src`** move onto the rig, where the file gets
  shorter. List in the notes the ones left, and why.
- **Either order with 4115:** if 4115 is done, `cues` calls its
  `AudioQueue::take_cues`, and the rig's tests use its `toy::Probe`; if not,
  this ticket adds `take_cues` as 4115 describes it, and 4115 keeps it.
- Additive only: no API break. The game's PR that moves the pin follows.

**Out (do not do):**
- Reading rows and items of a frame: 3204.
- A snapshot of part of a frame: 4650.
- An `until` for the tool contract, as data: 3469.
- A stack of several screens: `ScreenStack` or the `Harness` does it.
- Tests written as data files.

**Estimated size:** about 900 lines (code 300, tests 450, docs 150), with about
150 test lines removed.

## Implementation steps

1. `Transition::popped` and `GlyphBuffer::painted`, each with its test.
2. The rig over the toy game, with its tests.
3. `until` and `act_until`, on the rig and then on the `Harness`.
4. Move the copies in `crates/ui/src`, one file at a time.
5. The book's testing chapter (`site/content/learn/book/testing.md`) and
   `skills/shuyi-test/SKILL.md`: when to use the rig, and when the `Harness`.

## Acceptance criteria

- [ ] A test of a toy screen opens it, presses an action, and reads the popped value, the cue and the drawn frame with no helper of its own.
- [ ] `until` past its limit panics with the screen's name and the frame.
- [ ] A cell that a painter leaves alone shows its mark in a snapshot of `draw`.
- [ ] `until` panics with the transition's name when the screen pops first.
- [ ] The search for `FrameInput::new(….to_vec()` in `crates/ui/src` finds only the files the notes name.
- [ ] A build without the `rig` feature has no `rig` module.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each method of the rig; `popped` with the right type, the wrong type
  and a plain `Pop`; both panics (`should_panic` with the text).
- Property: `wait(a)` then `wait(b)` passes the same time as `wait(a + b)`,
  within a frame.
- Snapshot / integration: `Harness::until` over the toy game in
  `crates/platform/tests/it`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
