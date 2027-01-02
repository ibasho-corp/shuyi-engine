---
id: "4924"
title: "Choose a look before you play: a picker over a sheet's pictures and colours"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2299", "3628"]
nick_input: none
completed:
---

# 4924 — Choose a look before you play: a picker over a sheet's pictures and colours

> **For 0.4.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

A garage of ten cars in ten colours each was the largest single request of the
video in [`docs/research/first-hour.md`](../../docs/research/first-hour.md) [37:46], and players liked it most. 2299 draws such a sheet
from text. Nothing shows it to the player.

## Nick input

`None.`

## Scope

**In:**
- `shuyi_ui::screens::look_picker`: left and right through the pictures, colours
  below, *Random*, kept in the profile.

**Out (do not do):**
- Bodies put together from parts (`crates/assets/src/parts.rs`): a later ticket.
- Looks that are bought or unlocked.

**Estimated size:** about 450 lines (code 250, tests 150, docs 50).

## Implementation steps

1. The screen: plain view, glyph painter and sprite skin. By keys, pad and mouse.
2. It reads 2299's `stages` and `schemes`.
3. The arena start's title opens it, with three looks.

## Acceptance criteria

- [ ] It costs a game one line.
- [ ] Each of keys, pad and mouse can choose.
- [ ] The choice is there after a restart.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Scene tests for the three kinds of input, and a golden in each skin.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
