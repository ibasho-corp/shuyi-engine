---
id: "3781"
title: "A step that can't play fails its answer in run, scene, clip and the session's step, and a dropped file is the project's wherever the tools run"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3781 — A step that can't play fails its answer

## Context

Found in the review of 3475 (#908). A script's steps are checked before
they play (`frame_png::check`, `run::check_actions`), but two can still
fail while playing, and then the Harness panics
(`crates/platform/src/script.rs`, where `Script::play` reads a dropped
file and looks each action up):

- a `drop` of a file that is there but can't be read (no permission);
- an `act` of an action that the layout a step switched to doesn't bind
  (the check saw the first layout's keymap).

`run`, `scene`, `clip`, `compare` and MCP's `step` then panic out of the
operation, with no answer. And a `drop` path is read from the process's
folder, not the project's: a game's tool program run in a folder below
the project's (the CLI runs some operations in process) finds the
project's `shuyi.ron` but refuses a good `drop("levels/one.txt")`.

3475's `verify` guards its own scenarios: it catches a panic as the
scenario's failure (`contract::replay::caught`) and roots each `drop`
path at the project (`verify::rooted`). This ticket makes the playing
itself fallible and gives every operation that plays a script the same
root.

## Nick input

None.

## Scope

**In:**
- `Script::play` (or a new `try_play`) answers an error naming the step
  (`step 3: drop: levels/one.txt: permission denied`, `step 2: act: no
  key for Jump in the layout now in use`) instead of panicking; the
  Harness keeps its panicking form for tests, if any test needs it.
- `Session::play` passes it on, and `run`, `scene`, `clip`, `compare`
  and MCP's `step` answer it as `SH0001` with the frame it stopped on
  in the limits. `verify` reports it as its scenario's failure and drops
  its `caught` around the play.
- Every operation that plays a script roots a relative `drop` path at
  the project's folder (move `verify::rooted` to `frame_png`, and call
  it where `frame_png::check` is called with a root at hand), and
  refuses one that leads outside it through a link, as `verify` does
  (`verify::inside`, by the path's real place).
- The guard: a test per operation with an unreadable dropped file and
  with an action a layout switch unbinds, and one from a folder below
  the project's.

**Out (do not do):**
- New steps (3472).

**Estimated size:** about 350 lines (code 150, tests 200).

## Implementation steps

1. Read `crates/platform/src/script.rs` (`Script::play`, `read_dropped`,
   the action lookup), `crates/cli/src/contract/session.rs` (`Headless`),
   `contract/run.rs` (`played`), `contract/clip.rs`, `mcp/host.rs`
   (`step`) and `contract/verify.rs` (`play`, `rooted`).
2. The fallible play and its errors; then each operation's answer.
3. The rooted drop path everywhere.
4. Tests; docs (`docs/contract.md`'s *Steps*).

## Acceptance criteria

- [ ] `run` with a `drop` of an unreadable file answers `SH0001` naming
      the step, and doesn't panic; the same for `scene`, `clip`,
      `compare` and MCP's `step`.
- [ ] A script that switches layouts and then acts on an action the new
      layout doesn't bind answers the same way.
- [ ] `run` from a folder below the project's plays
      `drop("levels/one.txt")` from the project's folder.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the fallible play's errors per step kind.
- Integration: each operation's answer on the two failures, and the
  rooted drop.

## Progress

- Steps 1–3: `Script::try_play`, `Session::play` returns it, run/scene/clip/compare/step/verify/bench answer it; `frame_png::{rooted, inside, check_at}` root drops everywhere. Existing tests pass. Next: step 4's new tests and docs.

## Completion notes
