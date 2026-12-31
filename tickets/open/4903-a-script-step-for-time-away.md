---
id: "4903"
title: "The script's `away` step: a plan, a scenario and a capture let the computer sleep"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4903 — The script's `away` step

## Context

3386 tells a running game the time it missed (`FrameInput::away`,
[ADR-0308](../../docs/adr/0308-the-time-a-running-game-missed.md)), and a
test fakes it with `Harness::away(Duration)`. The contract's script
(`shuyi_platform::script::Step`, ADR-0082) can't, so an idle game keeps a
debug switch of its own to test it in `play.ron` (Tarrowby Idle,
https://github.com/ibasho-corp/tarrowby-idle, `docs/architecture.md`).
Split from 3386 at its **Split:** line, as that change passed 1,000 lines.

3472 adds steps to the same enum: whichever lands second merges the other's.

## Nick input

None.

## Scope

**In:**
- `Step::Away(u32)`, last in the enum: whole seconds, JSON
  `{ "away": 3600 }`, RON `away(3600)`, 0 refused by `Step::check`. The
  Harness plays it with `Harness::away`: one frame.
- Accepted by `run`, `scene`, `verify`, MCP's `step` and capture plans.
  A capture plan's backend is the real one, so `shuyi-app`'s capture mode
  adds the time to its `time_slept`.
- Refused by the live link (`link::check_play`, `script::frames`) with the
  next free `SH` code, in `crates/cli/src/contract/codes.rs` with its page
  in `crates/cli/errors/`.

**Out (do not do):**
- Changing how the time missed is counted (ADR-0308).
- The other steps the live link refuses.

## Implementation steps

1. Add the variant, its `check`, `Display`, play and refusals
   (`crates/platform/src/script.rs`, `link.rs`, `capture.rs`), with a short
   schema text (`shuyi_cli::mcp::TOOLS_LIST_BUDGET`).
2. Follow the compiler and `Step::Drop`'s uses through `crates/cli/src`
   (`fake.rs`, `verify.rs`, `frame_png.rs`).
3. The code, its page, the schemas, the contract's version, the book's list
   of steps and the skills that name them.

## Acceptance criteria

- [ ] `shuyi run --plan` with `{ "away": 3600 }` gives the game one `Away` of 3,600,000 ms; the live link refuses the step with its code.
- [ ] A scenario in `play.ron` with an `away` step of an hour passes `shuyi verify`, and the game gets one `Away` there.
- [ ] A capture plan with the step gives the game one `Away`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the step's check, text, JSON and RON; the link's and the capture
  plan's answers.
- Integration: a run, a scenario and a refused play.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
