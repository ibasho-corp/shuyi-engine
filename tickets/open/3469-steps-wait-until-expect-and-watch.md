---
id: "3469"
title: "A step's until takes more conditions than equality, works in run, scene and scenarios, and checks what must be true at the end; a dry run checks it all first"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3469 — Wait until and check in a step

## Context

A session `step`, `run` or `scene` plays a script, then a fixed number
of idle frames. **From 3790 (done):** `step` waits for
one thing, a value of the scene's data equal to another: `until: {path,
equals}` (`Until`, `crates/cli/src/mcp.rs`, about line 330) with
`max_frames`, answered as `until: {met, frame}`; after it, `frames` idle
frames play. Its doc says it may grow other conditions. It can't wait for
a screen, an event or a number passing a bound, and `run`, `scene` and a
`play.ron` scenario don't have it. To check a value it reads the scene
and compares it itself.

- **bevy_mcp_harness** has `wait_until` (a condition, a timeout) and
  `game_assert`.
- **Vitric** checks per-tick assertions and gates on them; its
  `events/recent` gives a causal chain with each event's tick.

A script can already be played with a look at the game after each frame:
`Script::try_play_each` (`crates/platform/src/script.rs`) calls back after
every frame and after each crank, debug or drop step, and
`Session::play_painting` uses it. `script::frames` can't do it: it is the
live link's, and refuses those three steps ("not over the live link
yet").

**Either order with 4018:** if 4018 is done, `until` and the checks read
its session cursors, and `run_until` keeps its stop at the quit when it
moves; if not, 4018 adds the cursors under `run_output`'s signature, and
the stop.

Amended 2026-12-22 (audit): watching values and the events' frames went to
3480, which planned the same input, and frame-by-frame play builds on
`Script::try_play_each`.

## Nick input

None.

## Scope

**In:**
- **3790's `Until` grows; there is no second type of condition.** It
  moves to `crates/cli/src/contract/condition.rs` for the other inputs to
  share, and what it reads today still reads the same. JSON:
  - `{"path": "/outcome", "equals": <JSON value>}` as today, and in place
    of `equals`: `"is_not"`, `"exists": true|false`, and for integers
    `"lt"`, `"le"`, `"gt"`, `"ge"`: on the scene's data by JSON Pointer (the session's `scene --path` rule, its
    `SH0005` for a pointer that names nothing, except that `exists`
    never fails on it);
  - `{"top_screen": "stage"}`; `{"screen_open": "pause"}`;
  - `{"event": "Tripped"}`: a game event whose text contains the words
    happened since the step began;
  - `{"all": [...]}`, `{"any": [...]}`, `{"not": {...}}`, at most 16
    conditions in all.
  Integers only: no floats in a comparison (`AGENTS.md` rule 5 is the
  core's; the tool keeps the same habit), except that `equals` still
  takes any JSON value. `Until` has public fields and is
  `#[non_exhaustive]`: step 1 checks with `cargo xtask api` what changes
  for Rust code that builds it with `Until::new`.
- **`until` on `RunInput` and `scene`'s input too**, with 3790's
  meaning: after the script, frames play one at a time until the
  condition holds, at most `max_frames` of them, then `frames` idle ones.
  The answer is 3790's `until: {met, frame}`, and a condition not met
  answers as it does in `step` today.
- **`checks`**, a list of conditions on the same inputs, checked once at
  the end (after `until`): each failed one in `expected`, with what was
  found (`{"path": "/hero/x", "equals": 3, "found": 2}`), and `ok: false`.
  The game stays where it is.
- **Frame by frame only when asked:** with a game event condition, the
  session looks at the game's events after each frame of the script too,
  through a new `Session::play_each`; without one it plays as today, so
  nothing gets slower. 3480 reuses `play_each` for its values.
- **Either order with 4533** (the session keeps the game's own events,
  each with its frame): if 4533 is done, an `{"event": …}` condition and
  the `frame` of 3480's events are read from its log, and neither
  `events_by_frame` nor a frame-by-frame play for events alone is needed;
  if not, nothing to do (4533 gives the frame from its log when it
  lands).
- **`dry_run: true`**: checks the script (`Step::check`,
  `run::check_actions`), each condition's pointers against the scene's
  data shape (`scene --shape`'s schema, when the game gives one) and
  the bounds, and answers what it would play (`frames`: the script's
  frames, `max_frames` and `frames`) without playing; a pointer the
  shape can't hold is `SH0005` (bevy_mcp_harness's `plan_check`, for
  one call).
- **Over the link:** refused with a limit (`until` and `checks` need the
  scene). **Either order with 3474:** if 3474 is done, they
  work over the link on the scene it carries, with frames as the
  build's; if not, nothing to do (3474 adds it).
- **Either order with 2357:** if 2357 is done, `try` (its amendment)
  takes `until` and `checks` too; if not, nothing to do.
- **From 3475 (done):** a `play.ron` scenario reads `until` as any RON
  value and refuses it (`verify::NEEDS_UNTIL`, "needs 3469's until
  step"; `crates/cli/src/contract/verify.rs`). Give `Scenario::until`
  the grown `Until`'s shape, play it in `verify` as `step` plays `until`,
  and drop the refusal; `checks` may reuse `shuyi_cli::expect`
  (`crates/cli/src/expect.rs`), which 3475 moved there from xtask.
- **From 3467 (done):** `answer: "new"` (`crates/cli/src/mcp/news.rs`)
  leaves `expected` as it is (it is this step's).
  `step` and `frame_png` already take `expect`, 3467's precondition
  (`{ run, frame }`, refused with `SH0009`): this ticket's conditions are
  `checks`, a key of their own, and `expect` stays as it is.
- Docs: `docs/contract.md` (a *Conditions* section, the inputs), the
  `shuyi-test` and `shuyi-debug-replay` skills (wait for a state, never
  guess frames), the book's *Tools for agents*.
- **Either order with 4029:** if 4029 is done, add `until`'s new
  conditions and `checks` to its MCP session state machine's generator;
  if not, nothing to do (4029 generates them when it lands).

**Out (do not do):**
- Watching values over frames, and the frame of each game event (3480
  does it).
- New script steps: `until` and `checks` are fields of the input, so
  4031's `Step` strategy needs nothing from here.
- Conditions on pixels or sounds.
- A condition language beyond these (a query is 3470: **either order
  with 3470:** if 3470 is done, a condition may be `{"query": …,
  "count": {"ge": 1}}`; if not, nothing to do (3470 adds it)).
- Assertions in a game's own code (the Harness has `assert!`).

**Estimated size:** about 900 lines (code 380, tests 370, docs 150).

## Implementation steps

1. Read `crates/platform/src/script.rs` (`Script::try_play_each`),
   `crates/cli/src/contract/session.rs` (`Session`, `Headless`,
   `play_painting`), `contract/run.rs` (`RunInput`, `run_output`, `scene_answer`)
   and `mcp/host.rs` (`step`).
2. Move and grow `Until` (3790's `check_until` and `run_until` in
   `mcp/host.rs`, about lines 375–413) with its evaluation, and unit
   tests.
3. Add `Session::play_each`, which plays a script and calls back once for
   each new frame with its number and a way to read the scene and the
   game's events then (the Harness is borrowed while the script plays, so
   the callback can't take the session itself). `Headless` does it over
   `Script::try_play_each`, as `play_painting` does; the default plays the
   script and calls back once.
4. Add `until` to `run`, `scene` and a scenario, and `checks` to `step`,
   `run` and `scene`.
5. `dry_run`.
6. Schemas, `versions.json`, docs, skills. Gates.

## Acceptance criteria

- [ ] Hello, Grid from `--stage --seed 0`: a `step` of one move with
      `until: {"path": "/side", "equals": "Hero"}` and `max_frames:
      600` stops
      on the first frame the hero's turn comes back, and `until.frame`
      is that frame (checked against a frame-by-frame walk in the test).
- [ ] The same `until` in `run`, `scene` and a `play.ron` scenario stops on
      the same frame. `{"path": "/hero/x", "ge": 3}`, `{"top_screen":
      "stage"}` and an event each stop a step too.
- [ ] An `until` that never holds plays `max_frames` frames, or stops on
      the frame the game quits (where `run_until` has that stop), and
      answers as 3790's does today, naming the condition.
- [ ] 3790's own tests pass unchanged.
- [ ] `checks: [{"path": "/hero/x", "equals": 99}]` answers `ok: false` with
      `found` the hero's x; the game stays on its frame.
- [ ] A game event that happens during the script, not after it, meets an
      `{"event": …}` condition.
- [ ] `dry_run` with a pointer the shape lacks is `SH0005`; with a good
      one it plays nothing (the next `scene`'s frame is the same).
- [ ] A step without the new fields plays exactly as before (the
      snapshot tests are unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Until` parsing (each kind, nesting, the 16 cap, a float
  refused) and evaluation (pointer missing with `exists`, integer
  comparisons on a non-integer).
- Unit: `play_each` plays the same frames as `play` (same final
  snapshot and state hash) for a script of every step kind, `crank`,
  `debug` and `drop` too.
- Integration: the criteria above in `examples/hello-grid/tests/it/contract.rs`
  and `crates/cli/tests/it/mcp.rs`.

## Completion notes
