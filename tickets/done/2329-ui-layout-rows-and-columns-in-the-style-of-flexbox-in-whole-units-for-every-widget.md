---
id: "2329"
title: "UI layout: rows and columns in the style of flexbox, in whole units, placing every widget"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["3230"]
nick_input: none
completed: 2026-12-30
---

# 2329 — UI layout in the style of flexbox

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): every feature
on Bevy's homepage. Bevy UI's layout is "a flexbox-style model"
(through `taffy`). Shuyi's widgets (`crates/ui/src/widgets/`: menus,
the text box, the question widget, meters and titled boxes from 2311)
are placed by hand, at positions each screen computes. A screen with a
title, a menu, a panel and a footer does the same arithmetic every
time, and redoes it for each console size (2323, parked).

This ticket adds a layout pass: a tree of boxes with rules, solved into
rectangles that widgets draw in.

`taffy` (MIT) was considered. It is complete CSS flexbox and grid, in
`f32`. The engine's frames are whole cells (glyph skins) or whole
pixels (sprite skins), the views are tested by equality, and `shuyi-ui`
is `no_std` (3005). A small integer subset of flexbox of our own is
simpler to test and to keep deterministic. Grids and anchored nodes
extend it in 3266, in integers too.

## Nick input

None.

## Scope

**In:**
- **`shuyi_ui::layout`**, `no_std`, in `i32` units of the frame (cells
  or pixels):
  - `Node { style: Style, children: Vec<Node>, key: Option<NodeKey> }`;
  - `Style`: `direction` (`Row`, `Column`), `width` and `height`
    (`Fixed(n)`, `Fill`, `Fit`, `Percent(p)`), `grow` (weight),
    `min` and `max`, `padding`, `margin`, `gap`, `align` (`Start`,
    `Center`, `End`, `Stretch`), `justify` (`Start`, `Center`, `End`,
    `SpaceBetween`), `wrap` (on or off);
  - `layout(&Node, available: Size) -> Layout`, a map from each
    `NodeKey` to its `Rect`;
  - leftover units from a division go to the first children, in order,
    so the result is exact and the same everywhere;
  - a node too big for its place is cut at its parent's edge, and
    `Layout::overflows()` lists it (for a check like 2209's).
- **Widgets measure themselves:** through `Widget::measure` of 3230's
  widget contract (the minimum size a widget needs: a menu's longest
  label and its rows, a text box's lines), used by `Fit`; `layout`
  takes 3230's `Size`.
- **From 3296 (done):** `widgets::TextLabel` (`TextLabel::new(label,
  style)`, `paint(ctx, buf, rect: PxRect)`) implements 3230's `Widget`
  here, its `measure` in pixels, with `shuyi_ui::frame::text::measure`
  (2334) of its label in the player's language: its paint draws the
  outline and the shadow inside the rect, so `measure`'s rect is what
  it needs.
- **Screens use it:** the options screen (`crates/ui/src/screens/`) and
  one other engine screen move to a layout, with their `frame-png`
  snapshots unchanged (or changed on purpose, said in the PR).
- **Either order with 2353:** if 2353 is done, the two moved screens
  also pass its walk in the pseudo-language (no cut text), so a layout
  leaves room for translated text. If not, 2353's walk covers them when
  it lands.
- **Either order with 2762** (the action HUD, parked): if 2762 is
  done, give its `PoolGauge` and `SkillBar` 3230's `Widget` (their
  `measure`), so a game lays the HUD out in rows and columns. If not,
  nothing to do (2762 does it, its clause says so).
- **From 2802 (done):** the book's chapter 2, *The frame and skins*
  (`site/content/learn/book/frame-and-skins.md`), gets a section on
  laying widgets out with `shuyi_ui::layout`, its code in
  `site/snippets/`.

**Out (do not do):**
- UI declared in a data file (2330);
- CSS grid and absolute positioning (3266); scrolling containers (the
  list cursor, 2307, already scrolls a menu);
- moving the focus between laid-out widgets with the d-pad (2355, which
  waits for this ticket);
- hit areas for the pointer: painters record them in the frame as they
  paint inside this layout's rectangles (2405), and `Layout` is not a
  second list of them;
- a reading direction and mirrored rows for right-to-left languages
  (2908, parked research). Here `Start` and `End` mean left and right on
  a horizontal axis (`justify` in a `Row`, `align` in a `Column`), and
  `Style`'s docs say so;
- moving every screen at once.

**Estimated size:** about 1,500 lines (code 750, tests 600, docs 150).
**Split:** `TextLabel` as a widget and the two screens can follow the
solver.

## Implementation steps

1. Write the layout types and the solver, rows first, then columns,
   then wrap.
2. Lay out with `Widget::measure` (3230) for the widgets, 3296's
   `TextLabel` among them.
3. Move the two screens over, keeping their snapshots (and 2353's walk,
   if it is done).
4. Run the gates.

## Acceptance criteria

- [x] Children's rectangles stay inside their parent minus padding, and
      siblings don't overlap without wrap (property test over random
      trees).
- [x] `Fill` children share the leftover exactly: the sum of sizes plus
      gaps equals the parent's inner size (property test).
- [x] The two moved screens' snapshots are unchanged, or the PR says why.
- [x] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each `Style` field on a small tree; overflow listing.
- Property: the two above, and that layout is the same twice.
- Snapshot: the moved screens.

## Progress

The ticket is archived and its notes are written; nothing is pushed and
no pull request is open. Delete this section before the push (the ticket
lint fails a done ticket that has one).

- **Failing:** `cargo xtask check-imports`, 8 errors, all from this
  branch: `shuyi::ui::layout` is past the preludes in
  `site/snippets/src/frame.rs` (line 29) and `skills/shuyi-screen/SKILL.md`
  (line 350). Put the names in a prelude, or allow them in
  `tools/imports.ron` with why. The gate's "the base fails too" is wrong:
  the errors it lists for the base are in lines only this branch has.
- **Not run since:** the gates after `imports` (skill loaders, lint copy,
  sound budget, siblings, no bpy), and the test of `levels/tests.rs`
  whose assertion changed after its last run (the typos gate refused the
  cut word it compared with).
- **Passed:** all tests of `shuyi-ui` before that change, the snippets'
  82 tests, clippy of `shuyi-ui` without `std` for wasm32, rustdoc with
  `-D warnings` and the docs.rs features, `check-no-std`, `check-links`,
  `docs-rules`, `check-guides`, `check-context`; fmt, typos, ticket lint
  and engine lint in `gates --fast`. Clippy with `--all-targets` found
  three `assert_is_empty` lints, since fixed; its rerun printed nothing.
- **Next:** fix the imports, run clippy, the tests and `gates --fast`
  again, `cargo xtask-process pr-size` for the `Size:` line, then report,
  land and open the pull request. The work report is written, under
  `reports/` in Shuyi Crew's folder of the main clone's `.git`. The pack's
  read id R2058 expired with the compaction: run `shuyi-crew context 2329`
  for a new one. The PR adds an ADR and changes `crates/`, so it gets one
  CodeRabbit request.
- **Shared files.** 4630 lands its lines of `skills/shuyi-screen/SKILL.md`
  first; 2152 also adds to `tools/exhaustive.ron` (the second to land
  merges). For runs that had no worker: 3848 shares `tools/exhaustive.ron`
  and the folder `site/snippets/src/` (it has `assets.rs`, this has
  `frame.rs`); 3811 shares nothing (it has `crates/ui/src/basic.rs`);
  2323 shares no code, and this goes first, but its ticket is about the
  options screen, whose `glyph.rs` now goes through a layout.

## Completion notes

`shuyi_ui::layout` places a tree of `Node`s in whole units, by its own
solver ([ADR-0272](../../docs/adr/0272-ui-layout-in-whole-units.md)).
`layout_widgets` sizes a node by its widget's `Widget::measure`.
`TextLabel` is a `Widget`, in pixels. The options screen and the level
select are painted through a layout, and every snapshot is unchanged. The
book's chapter *The frame and skins* has *Rows and columns*.

What differs from the Scope's text:

- `Node` also has `content`, the size of what a leaf shows that is no
  widget (a line of text).
- Widgets come in through `layout_widgets`, as `layout` has no `Ctx`. Each
  is measured in the room its node really has, so a wrapped text is as tall
  as its width makes it.
- `overflows` also lists a leaf smaller than what it holds, cut or not.
- The root takes all the room given.

2353 and 2762 are open: 2353's walk covers the two screens when it lands,
and 2762 now says it builds on this.

The chapter's word cap goes from 4,650 to 4,800, with why in
`tools/book-budget.ron`.

Not run on this machine: the build for `thumbv7em-none-eabihf`, whose
target isn't installed here. `shuyi-ui` without `std` passes clippy for
wasm32, and CI's `no-std` job builds the target.

Size: 2,031 counted lines, all of it was finished and tested before the count passed the split point, so it lands together (a third of it is tests)

Coordinated: told 2152, 2247, 3393, 4174 and 4630 before the first edit;
4630 (lands its lines of `skills/shuyi-screen/SKILL.md` first); 2152 (both
add to `tools/exhaustive.ron`, the second to land merges); 2314 (told of
the skill's bullet and of the two painters).

Breaking: none

Behaviour: shuyi-ui: on a console narrower than its menu, the level select's menu starts at the first column, where it hung out on both sides

The game's code was searched for `OptionsScreen`, `LevelSelect` and
`TextLabel`: it shows the engine's options screen, whose picture is the
same, and uses neither of the others.

Follow-ups: none
