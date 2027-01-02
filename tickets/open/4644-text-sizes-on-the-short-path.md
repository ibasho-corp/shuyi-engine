---
id: "4644"
title: "A game on the short path offers text sizes: BasicGame::text_sizes"
type: feature
milestone: "Engine: accessibility"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2323"]
nick_input: none
completed:
---

# 4644 — A short-path game offers text sizes

## Context

Found while working 2323. That ticket lets a game offer text sizes with
`GameData::text_sizes`, and gives the options screen a row for them. A
game on the short path (`shuyi new`, `BasicGame`) writes no `GameData`:
the engine's `BasicData` is it (`crates/ui/src/basic.rs`), and gives the
default, the console's own size alone. So most small games can't offer
bigger text, though their screens draw in the same buffer.

## Nick input

None.

## Scope

**In:**
- `BasicGame::text_sizes(self, sizes: Vec<TextSize>) -> Self`
  (`crates/platform/src/basic.rs`), beside `BasicGame::console`, and the
  field it fills in `BasicData`, which `GameData::text_sizes` returns.
  Without it, one size, as now.
- `TextSize` in the prelude the short path's games use, if `ConsoleSpec`
  is there.
- `docs/accessibility.md`, *Text size*, and
  `skills/shuyi-screen/SKILL.md`, which says a `BasicGame` offers one
  size: both show the method.

**Out (do not do):**
- sizes in the templates or the examples: a screen must be laid out for
  them first (`harness::check_text_sizes`, from 4643, checks it);
- `BasicGame::aspect`. From 2376 (done): it is there.

## Implementation steps

1. Add the field and `GameData::text_sizes` to `BasicData`, then the
   method, as `BasicGame::console` is done.
2. A Harness test: a short-path game with two sizes and `text_size: 1`
   saved starts on the second size's console.
3. The docs, `cargo xtask api`, and the gates.

## Acceptance criteria

- [ ] A `BasicGame` given two sizes shows the Text size row, and the row
      changes the next frame's console.
- [ ] One given none draws the same frames as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack's line on `BasicGame` is updated.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Harness: the two criteria above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
