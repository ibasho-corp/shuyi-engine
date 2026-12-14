---
id: "3794"
title: "MCP's `expect` refuses a plan made before a step that changed the game without a frame"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] A `step` of `debug("grid")` and then a `step` that `expect`s the
      answer before it is refused `SH0009`.
- [ ] A `step` that stops at an unreadable drop after a `debug` step, then
      a call that `expect`s the answer before it, is refused `SH0009`.
- [ ] After a `step` that stopped part way, a refusal names the frame it
      stopped on.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `moved` with the new count, on each side.
- Integration: the host's two cases above.

## Completion notes
