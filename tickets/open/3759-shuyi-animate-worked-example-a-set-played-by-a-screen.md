---
id: "3759"
title: "The shuyi-animate skill's worked example: a new game reads an animation set beside its picture and a screen plays a clip by frame_at"
type: feature
milestone: After MVP
tier: 1
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3759 — The `shuyi-animate` skill's worked example

## Context

2231 (done) built animation clips: `shuyi_assets::anim`, with
`AnimationClip`, `frame_at`, the `AnimationSet` kind and its RON format
`AnimationSetRon` (`animation-set`), a set file beside its picture.
2231's Scope also planned the `shuyi-animate` skill's worked example,
`skills/shuyi-animate/example.ron`. 2231 split it off here: its PR was
past 1,000 counted lines before the example, and the example is a game's
code (a stage that loads the set and draws its clip), run by CI's
`skills` job on a fresh `shuyi new` game, not by the engine's tests.

2231 wrote the skill's text: its *Animation clips* section (a set file
beside its picture, `AnimationSet::clip`, `frame_at`, a tick game's
`ms_from_steps`) and took 2231 out of its `waits_for`. The skill's
*Worked example* still says none yet.

The other skills' examples are the pattern: `skills/shuyi-cinematic/
example.ron` (a file of the game's, read and checked, played by a stage,
looked at by its time with `frame-png`, then broken and fixed) is the
nearest.

## Nick input

None.

## Scope

**In:**
- **`skills/shuyi-animate/example.ron`**, a script of contract
  operations on a game made with `shuyi new <dir> --template blank`, and
  its files under `skills/shuyi-animate/example/`:
  - a picture `crates/game/files/anim/coin.png` (a small sheet, made by
    the script's own files, no bought art) and `anim/coin.ron`, a set of
    two clips (`spin`, a loop; `pop`, `Once`);
  - a stage that loads the set through the game's formats
    (`Formats::load::<AnimationSet>`), keeps the millisecond its clip
    started, and draws `frame_at(clip, elapsed_ms)` as a `Sprite` of the
    picture (`ImageTable::id(&set.image_path("anim"))`);
  - `shuyi check` passes; `frame-png --every … --count …` draws the
    spin's frames at known times;
  - the format's checks, each broken and fixed: a frame outside the
    picture, a 0 ms frame, a misspelt field (its line);
  - the game's gates (fmt, clippy, tests, `check-keys`), as the other
    examples end.
- **The skill's** *Worked example* section names it in place of "None
  yet".
- **Either order with 2103:** if 2103 is done, the example gains a step
  with an emitter (an `EmitterDef` file beside the set, drawn by
  `particles_at`), as 2103's Scope planned for an example that existed;
  if not, nothing to do (2103 adds the step to this example).
- **From 2173 (done):** the stage draws `frame_at`'s rectangle as a
  sprite's `src` through `Rect::from` and reads `ctx.clock_ms()`, with
  no unit conversion (ADR-0198).

**Out (do not do):**
- Particles in the example, unless 2103 is done (the **Either order**
  clause above).
- Any change to `shuyi_assets::anim`: 2231's. A gap the example finds
  is its own ticket.
- State machines over clips (2104), animated tiles in the grid kit
  (2359).

## Implementation steps

1. Read `skills/shuyi-cinematic/example.ron` and its `example/` files,
   `crates/cli/src/skills.rs` (how an example runs) and 2231's
   `crates/assets/src/anim.rs`.
2. Write the set, the picture's bytes and the stage; run the example
   with the `skills` job's command locally on one fresh game.
3. Point the skill's *Worked example* at it.

## Acceptance criteria

- [ ] CI's `skills` job runs `skills/shuyi-animate/example.ron` on a
      fresh game and passes.
- [ ] The example breaks the set three ways (a frame outside the
      picture, a 0 ms frame, a misspelt field) and `shuyi check` names
      the set file each time, then the fix passes.
- [ ] A frame drawn at a known time shows the clip's frame for it
      (`run --wait` or `frame-png`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the example itself, in CI's `skills` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
