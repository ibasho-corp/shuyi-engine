---
id: "4133"
title: "A pop-up menu opens beside a hit or the pointer, flips to stay in the frame, and opens from a key too"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4133 — A pop-up menu opens beside a hit or the pointer

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game whose
   entries (in a storage grid, on a page) open a short menu of what can
   be done with them. The request is this engine ticket.
2. **The job:** a right-click (or a key on the focused entry) opens a
   short menu beside it; a choice, a click outside or Cancel closes it.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 2415 (done) gave the right, middle and side
   mouse buttons and modifier-clicks, and left "a context menu widget"
   out. `Menu` (`crates/ui/src/widgets/menu.rs`) is laid out by its
   screen; nothing measures a menu, places it beside a rectangle, and
   flips it to stay in the frame.
5. **An example from another genre:** an RTS unit's right-click orders;
   a file list's context menu in an editor; a card game's "play,
   discard, inspect".

## Nick input

None.

## Open questions

- Q1 [technical] What does it answer? | default: `Chosen(T)` or `Closed` | settled by agent: Scope, *Settled by the cold read*
- Q2 [fact] Which hit wins? | default: the later; the pop-up records last | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] What opens it from a key? | default: `open_at`, from the game's action | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] How does it measure? | default: glyph cells | settled by agent: Scope, *Settled by the cold read*
- Q5 [look] What gap from the anchor, and what if neither side fits? | default: one cell; clamp to the frame | settled by agent: Scope, *Settled by the cold read* (no gap: it touches the anchor's corner, as an operating system's context menu does; a side that fits neither way is clamped into the frame)

## Scope

**In:**
- `PopupMenu<T>`: built from `MenuItem`s, it measures itself and sits
  beside an anchor `PxRect` (below and right first), flipping to the
  other side on an edge so it stays in the frame.
- It records a `Hit::AREA` covering the frame (so a click outside is
  seen) and one hit per row.
- A click outside or Cancel closes it with `Closed`; a row's click or
  Confirm closes it with the row's value.
- It opens from a key on the focused item as well as from a click, so
  it is never pointer-only (ADR-0134 §7).
- It is painted by the screen that owns it, after the screen's own
  paint, so the screen keeps updating below it.
- New public types follow ADR-0039.

- **Settled by the cold read:**
  - `PopupMenu<T>` answers `Option<Popup<T>>`, a `#[non_exhaustive]` enum of `Chosen(T)` and `Closed`.
  - The pop-up records its area hit after the screen's own hits, so its hits win.
  - The key path is `PopupMenu::open_at(anchor)`, which a game calls from its own action; no new `UiAction`.
  - It touches the anchor's corner (no gap) and is clamped into the frame when neither side fits.
  - It measures in glyph cells, the widest label, with a picture row's height when a row has one.

**Out (do not do):**
- Nested sub-menus.
- Overlay screens (2367).
- The widget contract (3230) and grid layouts (3266): `PopupMenu` is
  built as `Menu` is today.

**Estimated size:** about 800 lines (code 300, tests 350, docs 150).

## Implementation steps

1. Read `Menu`, `Hit` and 2415's tests of the right button.
2. Write `PopupMenu`, its measure and its placement rule.
3. Add its hits, its close rules and the key path.
4. Add Harness tests, snapshots and a section in the book's UI chapter.

## Acceptance criteria

- [x] A pop-up anchored at the frame's right edge opens to the left of the anchor; at the bottom edge, above it.
- [x] A click outside gives `Closed`, and the click doesn't reach the screen below.
- [x] A right-click on an entry, then a click on a row, gives that row's value (Harness test).
- [x] The key path opens the same menu on the focused entry, and Cancel closes it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: placement at each edge and corner.
- Integration: Harness right-click then a choice; Cancel; a click
  outside.
- Snapshot: a pop-up flipped at a corner.

## Completion notes

Done: `PopupMenu<T>` (`crates/ui/src/widgets/popup.rs`) wraps a `Menu`, is closed until `open_at`, `open_at_hit` or `open_at_pointer`, and answers `Popup::Chosen(T)` or `Popup::Closed` once, closing itself. `place_beside` places a box beside an anchor one axis at a time (after, else before, else clamped). `popup::glyph::paint` records a frame-sized hit (`PopupMenu::OUTSIDE`) and then the menu's own, so a click outside is the pop-up's. Tests: placement at each edge and corner, answers, the glyph hits, a flipped-corner snapshot, and Harness tests (right click, row choice, click outside not reaching the screen below, key path, Cancel).

Deviations: Q5 (gap) settled as no gap, clamp: a gap of one cell would leave a seam beside a pointer-sized anchor. The pop-up does not paint or capture input by itself: the owning screen checks `is_open()` and gives it the frame's input first, as the module docs and the book say.

Game search: nothing in the game uses a `PopupMenu`; the type is new, so nothing there changes.

Follow-ups: none
Coordinated: 4153 (4153 adds `mod shake_flash;` to `crates/ui/tests/it/main.rs` and a section to `games-and-screens.md`, and lands first; this ticket adds `mod popup;` and one paragraph and keeps both on its merge of main; the page's word cap in `tools/book-budget.ron` is raised again then, if the count needs it)
Breaking: none, a new widget only.
Book: the games-and-screens chapter's widgets section gains a paragraph on `PopupMenu`.
Skills: none, no schema, template, format or problem code changed.
Contract: none, `PopupMenu` is a widget of `shuyi-ui`; no contract operation or field changed.
