---
id: "4648"
title: "The options skin cuts a value too wide for its column, so the value and its arrows stay inside the panel"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4648 — The options skin keeps every value and its arrows inside the panel

## Context

Found working 3257, which added a machine-made pack's note after its name
in the Language row. The values' column starts at column 30 of the panel or
later (`value_dx`, `crates/ui/src/screens/options/glyph.rs`), and
`paint_row` prints the value uncut. On a narrow console the panel is the
console's width, so a value of more than a few cells runs over the right
border: the toy's 40-column snapshot
`it__screens__options_with_the_language_row.snap` shows
`◄ Debug (ma▼`. 4109 is the same for labels, and doesn't cut values.

## Nick input

None.

## Scope

**In:**
- A value wider than its column is cut with `…`, its `►` inside the panel,
  for every value kind that is text.
- A test over values of many widths on the 100- and 40-column consoles.

**Out (do not do):**
- Labels (4109) and other screens' rows.

## Implementation steps

1. In `paint_row` (`crates/ui/src/screens/options/glyph.rs`), cut a text
   value to the panel's inner right edge less the arrow's two cells
   (`crate::screens::cut`).
2. Add the test beside the module's tests, and bless the snapshot.

## Acceptance criteria

- [ ] No value or arrow is painted on or past the panel's right border, at
      any value width.
- [ ] A value that fits paints as before.
- [ ] Guard (AGENTS.md rule 14): the test over value widths.
- [ ] The completion notes have a `Behaviour:` line.
- [ ] `gates --fast` and the touched crate's clippy and tests pass.

## Tests required

- Unit: values of 1 to 60 cells on both consoles, wide characters too.

## Completion notes

*(Filled in by the session that completes the ticket.)*

## Progress

- The skin cuts values to the border, tests and snapshots done (`cargo test -p shuyi-ui` green). Next: notes, gates, PR.
