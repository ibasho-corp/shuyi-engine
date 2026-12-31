---
id: "4653"
title: "A page is built in Rust from live values, with the nodes and the painter of a .ui.ron"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2330", "4652"]
nick_input: none
completed:
touches: ["crates/ui/src"]
---

# 4653 — A page is built in Rust from live values, with the nodes and the painter of a .ui.ron

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet; step 1 says whether one is worth writing.
2. **The job in one sentence:** a screen that shows what the game knows now
   (a unit, a tally, a shop) says what is on the page and in what order, and
   the engine places and paints it.
3. **The friction numbers:** no friction review. The game's screens outside
   its battle are about 12,600 lines, and much of each painter is columns,
   rows and widths as constants. The audit guesses 300 to 400 net lines gone
   past what 4651 and 4652 give. That is a judgment with no trial port
   behind it, so step 1 is the trial.
4. **The generic shape:** 2330 declares a page in a file. Its text is always
   a text key, and its lists are written in the file, so a page of live
   values can't be written there. The tree of nodes, the layout (2329) and the
   painter are the same thing; only where the tree comes from differs.
5. **An example from a game that isn't tactics:** a fishing game's page of
   today's catch: a heading, a list with sizes, a total.

## Nick input

None.

## Scope

**In:**
- **2330's node types can be built in Rust**, with a `with_` method for each
  field, and take ready text beside a text key. A ready text in a `.ui.ron`
  stays an error: the file's reader refuses it, not the type.
- **`LivePage`**: a tree built by a function of the screen's view on each frame,
  laid out by 2329 and painted by 2330's painter, in either look. It keeps
  nothing between frames but the focus, which stays on the widget with the same
  `id`, as `DocScreen`'s does.
- **A node that 2330 lacks**, in Rust and in the file: `TextColumns` (4652). In
  a file it holds the columns and the heading's text keys, and the game's
  code gives the rows by the node's `id`.
- **2330's `Slot(id)`** hands its closure a `PanelPen` (4651) on its rectangle,
  beside the buffer.
- One engine screen, or one page of an example, moves to a `LivePage` with its
  snapshot unchanged, and its painter goes.
- Additive only: no API break. The game's PR that moves the pin follows.

**Out (do not do):**
- A second tree, layout or painter beside 2330's.
- Values bound inside a `.ui.ron`: the ticket that 3235's step 1 writes.
- Pages that keep state between frames, or that repaint only what changed.

**Estimated size:** about 950 lines (code 400, tests 400, docs 150).

## Implementation steps

1. **The trial, before any other code.** On a branch, write the game's
   results page (`crates/ui/src/screens/results/glyph.rs`) as a tree on what
   2330, 4651 and 4652 give, with just enough of steps 2 and 3 to run it, to
   be thrown away. Count both pages. If the new one isn't at least a third
   shorter, stop: close this ticket as dropped, with the numbers in its notes.
2. Open the node types to Rust, with ready text.
3. `LivePage`, its focus, the node and the `Slot`'s pen.
4. Move the engine's screen or the example's page.
5. The book's chapter, and `skills/shuyi-screen`: when to use a file, a `LivePage`
   or a painter.

## Acceptance criteria

- [ ] The notes have the trial's two counts.
- [ ] A tree built in Rust and the same tree read from a `.ui.ron` paint the same frame.
- [ ] A `.ui.ron` with a ready text is still an error with its node path.
- [ ] The focus stays on its widget when a row above it goes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each `with_` method; the reader's refusal of ready text.
- Property: a tree of the file's nodes gives the same layout from Rust and
  from its file.
- Snapshot / integration: the moved page in both looks.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
