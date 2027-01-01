---
id: "4065"
title: "shuyi monkey also reports dead actions and silent cues: an action that changes nothing on a screen that lists it, and a cue played that names no sound or a silent one"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3479"]
nick_input: none
completed:
touches: ["crates/cli/src/contract", "docs/contract.md"]
---

# 4065 — shuyi monkey also reports dead actions and silent cues

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It names the gap: no playtester that ships with the engine. This is one of the pieces (with 3479, 3481, 3482, 3485 and 4065).

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 5) found that Talos Engine's `critic.play` walks a game with the
real controller and reports, beside stuck players and soft locks, **dead
controls** and **silent audio**
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

`shuyi monkey` (ticket 3479) plays random actions through every screen
and reports crashes, error lines and stuck screens, each shrunk to a
short script. A stuck screen is one that ignores every action. It
doesn't find the smaller faults: one action a screen offers that never
does anything there, or a sound the game asks for and never makes.
3482 (what no playtest try reached, and where tries stalled) and 3485
(the playtest-agent skill) are about the game's goals, not its controls.

Amended 2026-12-22 (audit): the answer says where a dead action can't be
seen, and an action that changes data but shows nothing is named as out.

## Nick input

None.

## Scope

**In:**
- Two new kinds of finding in `monkey`'s answer, beside 3479's:
  - `dead_action`: on a screen whose help or action list names an
    action (what 3479's step 1 reads, `Session::actions()`), the action
    was pressed at least 5 times across the run and the screen's
    snapshot and the scene's data never changed after it. The finding
    names the screen and the action, with a shrunk script that presses
    it. On a screen that changes by itself (an animation, a tick game) no
    action can be judged this way: a `limits` line names each screen whose
    snapshot or data changed during a `wait`.
  - `silent_cue`: an event the run logged that plays a cue, where the
    cue names no sound in the game's `audio.ron`, or names a sound whose
    decoded samples are all zero. It names the cue, the screen and the
    step.
- A screen may say an action is meant to do nothing there (a list
  `quiet_actions` in `play.ron`'s monkey section, or 3479's options
  file if it adds one): those aren't reported.
- Both are warnings: they don't fail the run unless `--strict`.
- **Either order with 4082** (an unknown cue is an error line, not a
  panic): if 4082 is done, `silent_cue` reads a cue that `audio.ron` lacks
  from the log line 4082 writes; if not, a debug build panics on such a
  cue first (`crates/ui/src/game.rs`, `collect_audio`), so test the
  all-zero sound alone, and 4082 adds the unknown cue here.

**Out (do not do):**
- Judging whether a sound is too quiet, or whether music fits: only
  none and all-zero.
- Changing how 3479 picks actions or shrinks scripts.
- An action that changes the data and shows or plays nothing: it counts as
  alive here. Finding it needs a frame hash for each of the idle frames
  after a press, which 3479's walk doesn't take, and a rule for state a
  game hides on purpose.

## Implementation steps

1. Read 3479's `monkey` code once it is done, and its per-step record.
2. Track, per screen and action, the presses and whether any changed
   the snapshot or the scene's data.
3. Read the run's events for cue plays, and resolve each through the
   game's audio table (`audio.ron` as `bake` reads it) to its sound and
   samples.
4. Shrink a `dead_action` as 3479 shrinks a stuck screen.
5. `--strict`, `quiet_actions`, the answer's fields and the text form.
6. `docs/contract.md`'s `monkey` section.

## Acceptance criteria

- [ ] A test game with a screen whose help lists `Confirm` that does
  nothing reports one `dead_action` naming that screen and `Confirm`.
- [ ] Listing it in `quiet_actions` silences it.
- [ ] A cue whose sound file is all zero samples, and a cue naming no
  sound, each report one `silent_cue`.
- [ ] A screen that animates while idle reports no `dead_action`, and
  `limits` names it.
- [ ] The run stays ok without `--strict` and fails with it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the two test games above, headless.
- Property: a game where every action changes the scene reports no
  `dead_action` over any seed.

## Completion notes
