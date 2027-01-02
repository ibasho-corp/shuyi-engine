---
id: "4922"
title: "Sliders in the page while a game is made: its numbers change by hand and show within a second"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2528", "3628"]
nick_input: none
completed:
---

# 4922 — Sliders in the page while a game is made: its numbers change by hand and show within a second

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

Of the later requests behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md) that needed no server, one in four was a
number: faster, bigger, less shaking. Each went through an agent and took
minutes. The person could have moved it themselves. 4154 plans sliders for a
desktop game's balance knobs. A first game is played in the page.

## Nick input

`None.`

## Scope

**In:**
- A *Tune* button in the development page, which lists the numbers of
  `files/tuning.ron` as sliders, from the least to the most in each comment.
- Letting go writes the file and shows it, with *Undo*.

**Out (do not do):**
- Numbers in code. Keeping the run across the reload (3725).
- The desktop window: 4154, which reads the same file and ranges.

**Estimated size:** about 500 lines (code 280, tests 150, docs 70).

## Implementation steps

1. `crates/cli/web/dev.js`: the panel, closed until asked for.
2. `POST /__shuyi/tune {path, value}` in 2528's server, under its Origin rule, for that one file only. It writes with the code behind `shuyi patch`, so comments stay.
3. 2528's step for text files then shows it without a build.
4. 4154: one line that its page takes its ranges from this file too.
5. `skills/shuyi-balance-bots/SKILL.md`: "Feel is the person's to set: name the slider."

## Acceptance criteria

- [ ] From letting go to the running page: at most 1 s at the median of 5.
- [ ] A value outside its range, another path and another Origin are each refused.
- [ ] An exported folder holds nothing of it.
- [ ] *Undo* gives back the file byte for byte.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: a headless browser moves a slider and reads the new number from the running game.
- Unit: a number with no range gets no slider, and `check` names it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
