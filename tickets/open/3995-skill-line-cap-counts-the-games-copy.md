---
id: "3995"
title: "A skill's 500-line cap is checked on the copy a game gets, which a template without worked examples makes two lines longer"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3995 — A skill's line cap counts the game's copy

## Context

Found by 4006 (#986). `check-skills` (`check_skill`,
`crates/cli/src/skills.rs`) fails a `SKILL.md` over `MAX_LINES` (500)
by counting the pack's own file. A game made without worked examples
gets each skill through `Skill::without_examples`
(`crates/cli/src/skills.rs:99`), which appends a blank line and the
`WITHOUT_EXAMPLES` note to `SKILL.md`: two lines more. So a skill of 499
or 500 lines passes the engine's `check-skills` and the `skills` tests,
then fails the `templates (grid)` CI job, which runs `check-skills` on
the new game's `.claude/skills/`. #986's `shuyi-dialogue` was 500 lines
and its copy 502; it was cut to 497 there, the instance, not the class.

## Nick input

None.

## Scope

**In:**
- `check_skill` counts a skill's `SKILL.md` lines as the longest copy a
  game can get: the pack's file, and the `without_examples` copy's when
  the skill has examples. The message says which copy is over.
- A test: a skill of `MAX_LINES` lines with a worked example fails the
  pack's check, and one of `MAX_LINES - 2` passes.

**Out (do not do):**
- Changing `MAX_LINES` or the note `without_examples` appends.

**Estimated size:** about 60 lines (code 20, tests 40).

## Implementation steps

1. In `check_skill`, count the lines of `skill.without_examples()`'s
   `SKILL.md` too, and take the larger.
2. The test above, in `crates/cli/src/skills.rs`'s tests.

## Acceptance criteria

- [ ] A skill whose game copy would pass 500 lines fails `check-skills`
      on the engine's pack, naming the copy.
- [ ] Every skill of `skills/` still passes.
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

Unit: the two skills above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
