---
id: "3469"
title: "A step waits until a condition, checks what must be true, and watches values change frame by frame; game events get their frames; a dry run checks it all first"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3469 — Wait until, expect and watch in a step

## Context

A session `step`, `run` or `scene` plays a script, then a fixed number
of idle frames. To wait for "the foe's turn is over" or "the title has
faded in", an agent guesses a number of frames, steps, reads the scene,
and steps again. To check a value it reads the scene and compares it
itself. To see a value move over 60 frames it steps 60 times.

- **bevy_mcp_harness** has `wait_until` (a condition, a timeout) and
  `game_assert`.
- **Vitric** checks per-tick assertions and gates on them; its
  `events/recent` gives a causal chain with each event's tick.
- **Bevy's `world_get_components_watch`** streams component changes.
- **Arcane's debug session** probes values per frame
  (`debugScript().measure()`, `detectJumps`).

Shuyi's scripts already compile to frames: `script::frames`
(`crates/platform/src/script.rs`) gives a list of `Planned` (one frame's
events, or idle frames), which `Harness::play_planned` plays. So the
session can play them a frame at a time and look at the scene after
each. Its game events, though, come as strings with no frame
(`session::Event::Game { text }`, from `Headless::with_events`), so an
agent can't tell when each happened.

**Either order with 4018:** if 4018 is done, `until` and the checks read its session cursors; if not, 4018 adds the cursors under `run_output`'s signature.

## Nick input

None.

## Scope

**In:**
- **`Condition`** (`crates/cli/src/contract/condition.rs`, new), JSON:
  - `{"path": "/outcome", "is": <JSON value>}`, `"is_not"`, `"exists":
    true|false`, and for integers `"lt"`, `"le"`, `"gt"`, `"ge"`: on the
    scene's data by JSON Pointer (the session's `scene --path` rule, its
    `SH0005` for a pointer that names nothing, except that `exists`
    never fails on it);
  - `{"top_screen": "stage"}`; `{"screen_open": "pause"}`;
  - `{"event": "Tripped"}`: a game event whose text contains the words
    happened since the step began;
  - `{"all": [...]}`, `{"any": [...]}`, `{"not": {...}}`, at most 16
    conditions in all.
  Integers only: no floats in a comparison (`AGENTS.md` rule 5 is the
  core's; the tool keeps the same habit). `Condition` is a
  `#[non_exhaustive]` enum (ADR-0039, kind 6).
- **`until`** on `StepInput`, `RunInput` and `scene`'s input: after the
  script, idle frames play one at a time until the condition holds, at
  most `frames` of them (the field that today plays that many). The
  answer gains `until: {met: bool, frame}`; not met is `ok: false` with
  no code and a limit naming the condition, like `replay`'s difference.
- **`checks`**, a list of conditions on the same inputs, checked once at
  the end (after `until`): each failed one in `expected`, with what was
  found (`{"path": "/hero/x", "is": 3, "found": 2}`), and `ok: false`.
  The game stays where it is.
- **`watch`**, a list of at most 8 JSON Pointers: while the step plays
  (the script's frames and the idle ones), each frame where a watched
  value changed adds `{frame, path, value}` to the answer's `watched`,
  at most 600 entries (`watched_dropped` counts the rest). The first
  entry of each path is its value before the step.
- **Frame by frame only when asked:** with `until`, `watch` or a game
  event condition, the session plays the script's `Planned` frames one
  frame at a time (an `Idle(n)` as n frames) and builds the scene after
  each; without them it plays as today, so nothing gets slower.
- **Game events with their frames:** while it plays frame by frame, a
  game event first seen after frame N gets `frame: N`
  (`session::Event::Game` gains `frame: Option<u32>`, left out when
  unknown; the enum is `#[non_exhaustive]`, so the variant's new
  optional field is additive in JSON, and step 1 checks the Rust side
  with `cargo xtask api`). `events_by_frame: true` on the input turns
  frame by frame on for this alone.
- **`dry_run: true`**: checks the script (`Step::check`,
  `run::check_actions`), each condition's pointers against the scene's
  data shape (`scene --shape`'s schema, when the game gives one) and
  the bounds, and answers what it would play (`frames`: the script's
  frames and the most `until` may add) without playing; a pointer the
  shape can't hold is `SH0005` (bevy_mcp_harness's `plan_check`, for
  one call).
- **Over the link:** refused with a limit (`until`, `checks` and `watch`
  need the scene). **Either order with 3474:** if 3474 is done, they
  work over the link on the scene it carries, with frames as the
  build's; if not, nothing to do (3474 adds it).
- **Either order with 2357:** if 2357 is done, `try` (its amendment)
  takes `until`, `checks` and `watch` too; if not, nothing to do.
- **From 3475 (done):** a `play.ron` scenario reads `until` as any RON
  value and refuses it (`verify::NEEDS_UNTIL`, "needs 3469's until
  step"; `crates/cli/src/contract/verify.rs`). Give `Scenario::until`
  the `Condition`'s shape, play it in `verify` as `step` plays `until`,
  and drop the refusal; `checks` may reuse `shuyi_cli::expect`
  (`crates/cli/src/expect.rs`), which 3475 moved there from xtask.
- **From 3467 (done):** `answer: "new"` (`crates/cli/src/mcp/news.rs`)
  leaves `watched` and `expected` as they are (they are this step's).
  `step` and `frame_png` already take `expect`, 3467's precondition
  (`{ run, frame }`, refused with `SH0009`): this ticket's conditions are
  `checks`, a key of their own, and `expect` stays as it is.
- Docs: `docs/contract.md` (a *Conditions* section, the inputs), the
  `shuyi-test` and `shuyi-debug-replay` skills (wait for a state, never
  guess frames; watch the value that jitters), the book's *Tools for
  agents*.
- **Either order with 4029:** if 4029 is done, add `until`, `checks` and
  `watch` steps to its MCP session state machine's generator; if not,
  nothing to do (4029 generates them when it lands).
- **Either order with 4031:** if 4031 is done, add this ticket's steps
  to its `Step` strategy (its exhaustive `match` fails to compile until
  you do); if not, nothing to do (4031 generates them when it lands).

**Out (do not do):**
- Conditions on pixels or sounds.
- A condition language beyond these (a query is 3470: **either order
  with 3470:** if 3470 is done, a condition may be `{"query": …,
  "count": {"ge": 1}}`; if not, nothing to do (3470 adds it)).
- Detectors (jumps, drift) over watched values: the agent reads
  `watched`.
- Assertions in a game's own code (the Harness has `assert!`).

**Estimated size:** about 1,300 lines (code 550, tests 550, docs 200).

**Split:** past 1,000 lines, split off `watch` and frames on game events
(steps 5–6) into a ticket of their own.

## Implementation steps

1. Read `crates/platform/src/script.rs` (`frames`, `Planned`,
   `Script::play`), `crates/platform/src/harness.rs` (`play_planned`),
   `crates/cli/src/contract/session.rs` (`Session`, `Headless`,
   `Event`), `contract/run.rs` (`RunInput`, `run_output`, `scene_answer`)
   and `mcp/host.rs` (`step`).
2. Add `Condition` with its parser and evaluation, and unit tests.
3. Add `Session::play_each(&mut self, script: &Script, after: &mut dyn
   FnMut(&dyn Session) -> Flow)` (defaulted to `play` then one call),
   and `Headless`'s frame-by-frame version over `script::frames`.
4. Add `until` and `checks` to `step`, `run` and `scene`.
5. Add `watch`.
6. Frames on game events.
7. `dry_run`.
8. Schemas, `versions.json`, docs, skills. Gates.

## Acceptance criteria

- [ ] Hello, Grid from `--stage --seed 0`: a `step` of one move with
      `until: {"path": "/side", "is": "Hero"}` and `frames: 600` stops
      on the first frame the hero's turn comes back, and `until.frame`
      is that frame (checked against a frame-by-frame walk in the test).
- [ ] An `until` that never holds plays `frames` frames and answers
      `ok: false` with the condition in a limit.
- [ ] `checks: [{"path": "/hero/x", "is": 99}]` answers `ok: false` with
      `found` the hero's x; the game stays on its frame.
- [ ] `watch: ["/hero/x"]` over three moves lists four entries: the
      value before and one per move, with their frames.
- [ ] With `events_by_frame: true`, Hello, Grid's game events each have a
      frame, and the frames rise.
- [ ] `dry_run` with a pointer the shape lacks is `SH0005`; with a good
      one it plays nothing (the next `scene`'s frame is the same).
- [ ] A step without the new fields plays exactly as before (the
      snapshot tests are unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Condition` parsing (each kind, nesting, the 16 cap, a float
  refused) and evaluation (pointer missing with `exists`, integer
  comparisons on a non-integer).
- Unit: `play_each` plays the same frames as `play` (same final
  snapshot and state hash) for a script of every step kind.
- Integration: the criteria above in `examples/hello-grid/tests/it/contract.rs`
  and `crates/cli/tests/it/mcp.rs`.

## Completion notes
