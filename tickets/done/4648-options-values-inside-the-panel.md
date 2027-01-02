---
id: "4648"
title: "The options skin cuts a value too wide for its column, so the value and its arrows stay inside the panel"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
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

- [x] No value or arrow is painted on or past the panel's right border, at
      any value width.
- [x] A value that fits paints as before.
- [x] Guard (AGENTS.md rule 14): the test over value widths.
- [x] The completion notes have a `Behaviour:` line.
- [x] `gates --fast` and the touched crate's clippy and tests pass.

## Tests required

- Unit: values of 1 to 60 cells on both consoles, wide characters too.

## Completion notes

`paint_row` (`crates/ui/src/screens/options/glyph.rs`) cuts a value to the
cells left of the panel's right border, through `GlyphBuffer::cut_text`, so
a frame that watches for lost text hears of it. A value the cursor changes
keeps two cells for its `►` whether or not its row is focused, so it reads
the same either way: one that fitted only without the arrow's cells is
now cut too. Tests: values of 1 to 60 cells, narrow and wide, on
the 100- and 40-column consoles, and a volume on 40 columns. Two snapshots
on 40 columns changed. No docs page says how a long value is painted.

Deviation: a volume's bar, which is no text value, also ran past the border
on 40 columns. Where the bar has no room, the row shows its number alone
(a bar cut with `…` would lose the number).

Labels long enough to push the values' column to the border stay 4109's.

Behaviour: shuyi-ui: on the Options screen a text value too wide for its column is cut with `…`, and on a narrow console (40 columns) a volume shows its number in place of the bar.

Guard: `a_value_of_any_width_stays_inside_the_panel` paints every width from 1 to 60 cells on both consoles.

Follow-ups: none

Coordinated: no peers told (the conductor's instruction)
