---
id: "4656"
title: "The slots screen paints its rows with TextColumns"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3276", "4652"]
nick_input: none
completed:
touches: ["crates/ui/src/screens/save_slots/"]
---

# 4656 — The slots screen paints its rows with TextColumns

## Context

3276 adds the slots screen (`shuyi_ui::screens::save_slots`), and 4652
adds `TextColumns` and `PanelPen::columns`, which line up a list's rows in
cells. Neither had the other on `main`. The slots screen is a list of a
few facts a row, with rows that are one text (an empty or an unreadable
slot): what `TextColumns` is for.

## Nick input

None.

## Scope

**In:**
- The slots screen's skin paints its rows with `TextColumnsView`: the
  focus and the window from the screen's own list, an empty or unreadable
  slot as a row across the columns.
- Its snapshots unchanged, or each change named in the notes.

**Out (do not do):**
- Any change to what the screen does, or to `saves`.
- A new column or fact.

## Implementation steps

1. Build the view from the screen's view in `save_slots/glyph.rs`.
2. Paint it with `PanelPen::columns`, and compare the snapshots.

## Acceptance criteria

- [ ] The rows are painted by `PanelPen::columns`, in both looks.
- [ ] Clicking a row still gives that slot.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Snapshot: the screen's own, looked at again.

## Completion notes

*(Filled in by the session that completes the ticket.)*
