---
id: "3794"
title: "MCP's `expect` refuses a plan made before a step that changed the game without a frame"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3794 — MCP's `expect` refuses a plan made before a step that changed the game without a frame

## Context

Found in the review of 3781 (#933, CodeRabbit's architecture finding).
MCP's session tools take an `expect` (the last answer's `run` and
`frames`), and refuse a call when the session moved since
(`mcp::news::moved`, `SH0009`). The server keeps `run` (a start or reset
raises it), and the host checks `frames` against `Session::frame_count`.

Two things change the game without a frame passing:

- a `debug` step that played: it turns channels on and draws the frame
  again, and no frame passes (ADR-0085);
- since 3781, a `step` whose script stops at a step that can't play: the
  steps before it played (a `debug` step among them), and the answer is
  `SH0001`, not a new `run`/`frames` to expect.

After either, a plan made against the earlier answer still passes both
checks and plays against a view it never saw. Before 3781 the second case
panicked the tool program, so the session was lost instead.

## Nick input

None.

## Scope

**In:**
- The session keeps a count of what changed it that frames don't count
  (a `debug` step played, a script stopped part way), and `expect`
  carries it with `run` and `frames`, so a call made before either is
  refused `SH0009`. A failed `step` answers what to expect from now on in
  its error's answer (or its `limits`), so a client can go on without a
  `scene` first, and the server refreshes the run and frame it keeps from
  it: today a later refusal (`SH0009`, a wrong `run`) can quote the frame
  of the last answer that passed, not the frame the failed step stopped on
  (CodeRabbit on #933 at `ebee9ad`).
- `mcp::news::moved` and `moved_error` name it; the session tools'
  schemas and `docs/contract.md`'s session section say so.

**Out (do not do):**
- Changing what a step plays, or `debug`'s own behaviour.

**Estimated size:** about 200 lines (code 90, tests 110).

## Implementation steps

1. Read `crates/cli/src/mcp/news.rs` (`Expect`, `moved`, `moved_error`),
   `mcp/host.rs` (`step`, `Carried`), `mcp/server.rs` (where `run` is
   checked) and the session tools' schemas.
2. The count, kept by the host, raised by a played `debug` step and by a
   `step` that stopped; `Expect` and the answers carry it.
3. Tests; `docs/contract.md`.

## Acceptance criteria

- [x] A `step` of `debug("grid")` and then a `step` that `expect`s the
      answer before it is refused `SH0009`.
- [x] A `step` that stops at an unreadable drop after a `debug` step, then
      a call that `expect`s the answer before it, is refused `SH0009`.
- [x] After a `step` that stopped part way, a refusal names the frame it
      stopped on.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `moved` with the new count, on each side.
- Integration: the host's two cases above.

## Completion notes

The session keeps `unframed`, its changes that no frame counts since its
run started: the host raises it at each `step` whose script played a step
that changes the game with no frame (`Step::changes_with_no_frame`, today
`debug`) or stopped at a step that can't play. `Expect` takes it beside
`run` and `frame`, and each session answer (`start`, `step`, `scene`,
`frame_png`, `events`, `perf`) says it; one left out of `expect` isn't
checked, as `run` and `frame` aren't. A `step` that stops part way now
answers `SH0001` with what the steps before it played as its `result`
(the frames, `unframed`, the scene and the news, the cursors moved, no
idle frame or `until`), its stop first in the limits. The server keeps the
frames and `unframed` of every answer, a failed `step`'s too, so its own
refusal (a wrong `run`) names where the session stopped. Over the live
link answers carry no `unframed`.

Deviations:
- `Step::changes_with_no_frame` (in `shuyi-platform`) is new: `Step` is
  `#[non_exhaustive]`, so the CLI couldn't match every kind, and a step a
  later engine adds that passes no frame would slip past a check of
  `debug` alone. Its exhaustive match makes the author of a new step
  decide, and a Harness test plays one of each kind.
- The fake session plays a `debug` step with no frame, as the Harness
  does (it counted one).
- `Expect`'s field descriptions were shortened to stay under the tool
  list's budget (`TOOLS_LIST_BUDGET`); what each moves on is in the code's
  comment and the contract.

Guard: `a_step_passes_no_frame_only_when_it_says_it_changes_the_game_with_none` plays every kind of step on the Harness against `Step::changes_with_no_frame`, whose exhaustive match a new kind must answer; the host's `step` raises `unframed` from it and on every stop (`a_plan_made_before_a_debug_step_is_refused_though_no_frame_passed`, `a_step_that_stops_after_a_debug_step_answers_what_to_expect_from_now_on`, `a_refusal_after_a_step_that_stopped_names_the_frame_it_stopped_on`)
Follow-ups: none
No break: `cargo xtask contract` finds none against `origin/main`'s schemas; the contract stays 62, `versions.json` has the new fingerprint.
Behaviour: shuyi-cli: MCP's session `step` that stops at a step that can't play answers its `result` (what played, `ok: false`, `SH0001`) where it answered none, and its limits keep the stop first, then the answer's own
Behaviour: shuyi-cli: every MCP session answer says `unframed`, and `expect` refuses (`SH0009`) a plan whose `unframed` is not the session's
Game: nothing to adopt, the game reads no session answer; its copy of the skill pack (`shuyi-test`, `shuyi-debug-replay`) takes the new words at its next pin move (`gh search code --repo ibasho-corp/visions-of-shuyi 'SH0009'`, `'"expect"'`, `'StepOutput'`).
Coordinated: 3791 (#950 lands first; both edit `skills/shuyi-test` and `skills/shuyi-debug-replay`, other lines; this changes no `description:`; the second merges main and keeps both)
Coordinated: 3792 (#949 and this edit other paragraphs of the book's *Tools for agents*; the second merges main and keeps both)
Coordinated: 3795 (#943 and this edit other lines of `crates/cli/src/mcp.rs`, `docs/contract.md` and *Tools for agents*; the second merges main and keeps both)
Coordinated: 3796 (#951 and this edit other paragraphs of `docs/contract.md` and *Tools for agents*; the second merges main and keeps both)
