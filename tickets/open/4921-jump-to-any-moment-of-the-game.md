---
id: "4921"
title: "Jump to any moment: the debug menu lists the game's scenarios, plays one and hands over the controls"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3285"]
nick_input: none
completed:
---

# 4921 — Jump to any moment: the debug menu lists the game's scenarios, plays one and hands over the controls

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

Checking one change costs minutes of playing up to it. On the streams behind
[`docs/research/first-hour.md`](../../docs/research/first-hour.md) a game of thirteen events had to get a panel of its own to reach them,
and another went out broken past the part its maker had played. Our `play.ron`
already describes such moments as scenarios, and only tools can play them.

## Nick input

`None.`

## Scope

**In:**
- A debug entry *Scenarios* from `play.ron`: the steps run without drawing, then
  the person plays on from there.
- `cargo shuyi run --at <scenario>`, and `shuyi web --serve` with `#at=<name>`
  in the page's address, so an agent can hand over a link to the change.
- Debug builds only.

**Out (do not do):**
- Resuming the player's own session over a code change (3724).
- New conditions in scenarios (3469).

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Share the scenario player of `verify` between the tool program and a debug build.
2. The entry, through 3285's `BasicGame::debug_entries`, in every new game.
3. `run --at` and the page's address.
4. `skills/shuyi-test/SKILL.md`: "End each finished change with the command or the link that opens it."

## Acceptance criteria

- [ ] Five minutes of play open in at most 10 s after the build, on the desktop and in the page.
- [ ] The state's hash there equals the one `verify` has at the scenario's end.
- [ ] A scenario that fails on the way stops there, says which step, and still hands over the controls.
- [ ] A release build holds neither the entry nor the scenarios.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: each scenario of the arena start is opened this way, and its hash compared.
- The export test that looks for debug parts looks for these too.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
