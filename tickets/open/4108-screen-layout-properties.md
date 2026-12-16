---
id: "4108"
title: "Every ready-made screen's layout holds as a property over console sizes and row counts, and Profiles no longer overflows on a 50 by 15 console"
type: bug
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4108 — Every ready-made screen's layout holds as a property over console sizes

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The Options panel's layout was fixed five times, each for one console
size and row count: 3210 and 3212 (rise only when the message wouldn't
fit, 22 to 25 lines on 100 by 32), 3225 (scroll at 30 lines), 3813 (the
title plate stays on screen) and game#1155 (the 48-cell small view).
Each left examples, not a property, and no screen under
`crates/ui/src/screens` has a proptest (`grep -rl proptest
crates/ui/src/screens` finds nothing).

The class is live in Profiles. `crates/ui/src/screens/profiles/glyph.rs:33`
sets `PANEL_Y = 5`, and line 49 builds `Rect::new(.., PANEL_Y, w,
rows + 5)` with no clamp. The message goes at `panel.y + panel.h + 1`
and the help line at `height - 1`. With 3 rows (2 profiles and Add),
`h = 8` and the message lands on row 14: the help row of a 15-row
console. `examples/hello-grid/src/lib.rs:331` sets
`PLAYDATE_CONSOLE = ConsoleSpec::text(50, 15)`, and
`examples/hello-grid/src/screens.rs:97` opens `ProfilesScreen`, so
every 50 by 15 game that opens Profiles shows the overlap.

Options' `panel()` and `top_min()` (`crates/ui/src/screens/options/glyph.rs:106`)
are pure, so the property can call them directly. The dialogue
preview keeps its own 15-line copy of the scroll window, `first_shown`
(`crates/ui/src/dialogue/preview/glyph.rs:200`). The finder compared it
with `window_for(..).start` (`crates/ui/src/widgets/list.rs`) over
300,000 cases and found no difference, so it goes, under an equality
property.

## Nick input

None.

## Scope

**In:**
- A `cfg(test)` module of layout properties over Options, Profiles, Key
  bindings and the layout picker.
- Profiles rises to its top and then scrolls, as Options does.
- The dialogue preview's `first_shown` replaced by `window_for`.
- A source scan so a new screen's painter must join the property.
- **Either order with 2371:** if 2371 is done, generate its one-bit
  look too and keep Key bindings' size floor as 2371 left it; if not,
  Key bindings' fixed 96 by 29 panel is held only at or above a
  documented size floor, written in the property (2371 lifts the floor
  and widens the generator).
- **Either order with 3293:** if 3293 is done, the generator uses its
  title plates and its plate rule; if not, generate an optional
  `TitlePlate` here and 3293 reuses this generator.
- **Either order with 4109:** if 4109 is done, add its options-row
  generator to this module's Options case; if not, nothing to do (4109
  adds its row property beside this module).

**Out (do not do):**
- The label and arrow overflow inside Options' rows (4109).
- A grid cursor for Key bindings (2354).
- The one-bit look (2371).

**Estimated size:** about 1,100 lines (code 150, tests 850, docs 100).

**Split:** past 900 lines, split off Key bindings and the layout picker
(steps 1 and 2 for those two screens) into a new ticket.

## Implementation steps

1. Add `crates/ui/src/screens/layout_props.rs` (`#[cfg(test)]`, declared
   in `screens.rs`). Generator: consoles `20..=200` by `8..=64`; `0..=60`
   rows with group starts; an optional `TitlePlate`; `1..=MAX_PROFILES`
   profiles; a focus index; an optional message. Paint Options,
   Profiles, Key bindings and the layout picker into a `GlyphBuffer`.
2. Properties, for each screen:
   - every border and label is inside the buffer, or the list scrolls
     and the focused row shows;
   - the message row is below the panel's bottom and above the help row;
   - a plate's top is `>= 0`;
   - Options' `y` never rises while its lines fit (3212), and never goes
     down as lines are added.
3. Fix Profiles (`profiles/glyph.rs`) the way Options does: the panel
   rises to a top minimum, then the rows scroll with the focus in view
   (`window_for` with `Scroll::KeepInView`).
4. Replace the dialogue preview's `first_shown` with
   `window_for(..).start`, and delete `first_shown` (about 15 lines). A
   proptest asserts the preview's first item equals the deleted
   function's answer, kept in the test as the oracle, over 10,000 cases.
5. Keep a `REGRESSIONS` table in the module, run as fixed cases: 22, 23,
   24 and 25 lines on 100 by 32 (3210, 3212); 30 lines (3225); the
   plates of 3813; the 48-cell small view (game#1155); 2 profiles on
   50 by 15.
6. Add a source-scan test: every `crates/ui/src/screens/*/glyph.rs` with
   a `fn paint` has an entry in the property's screen list.

## Acceptance criteria

- [ ] 2 profiles on 50 by 15: the message and the help line are on
      different rows, and the property passes over 256 cases per screen.
- [ ] The property fails on today's Profiles (checked before the fix).
- [ ] The `REGRESSIONS` table's cases pass.
- [ ] `first_shown` is gone, and the preview's snapshots are unchanged.
- [ ] Guard (AGENTS.md rule 14): the layout property with its
      `REGRESSIONS` table, and the source scan that fails when a screen's
      `glyph.rs` paints and isn't in the property's list.
- [ ] The completion notes have a `Behaviour:` line (Profiles rises and
      scrolls on a small console).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the layout properties (steps 1 and 2); the preview window
  equality (step 4).
- Unit: the `REGRESSIONS` table; the source scan.
- Snapshot: Profiles on 50 by 15, before and after.

## Completion notes

*(Filled in by the session that completes the ticket.)*
