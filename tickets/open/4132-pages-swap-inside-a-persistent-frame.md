---
id: "4132"
title: "PageHost: ordinary screens swap as pages inside a screen whose side menu and header stay"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4132 — Ordinary screens swap as pages inside a screen whose side menu and header stay

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played on
   one screen: a side menu of many pages and a header of totals stay,
   while the page in the middle changes, and the game keeps running
   whatever page is shown. The request is this engine ticket.
2. **The job:** a game declares pages, each with its own state, input
   and actions, and a host screen swaps them in a region, keeps a Back
   history, and keeps the frame around them.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `ScreenStack` (`crates/ui/src/screen.rs:329`)
   updates and draws whole screens: a pushed screen covers the frame,
   and the screen below gets `covered` and `uncovered`. 3234's `TabBar`
   swaps child nodes of one screen, not pages with their own state and
   actions. A hub with a persistent frame is written by hand in each
   game today, with its own action merging for `shuyi check` (3038's
   declared actions, `Screen::actions`).
5. **An example from another genre:** a city builder's ledger, policies
   and map pages; an RPG's menu (party, items, skills, settings); a
   settings hub.

A page is a `Screen`, not a second trait like it. A page trait would be a
hand-kept copy of `Screen`: it would leave out `state_hash`, `debug_draw`
and `debug_readout`, so a session playback couldn't find the frame where
a page's state moved, a test couldn't find a page by its type, and the
engine's own Options and Key bindings couldn't be pages of a settings
hub. The engine's painters size themselves from the buffer they are
given, so a buffer the size of the region is enough.

Amended 2026-12-22 (audit): pages are `Screen`s drawn into the region,
where the ticket had a `Page` trait of its own.

## Nick input

None.

## Open questions

- Q1 [technical] What is a page, and what do pages share and return? | default: a `Screen<G>`; `G`; `Transition<G>`, read by the host | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) How does focus move between the nav and a page? | default: Confirm or Right enters; Cancel goes back | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) What are the history's rules? | default: each change, no repeat, 32 kept | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] What are `Screen::actions` and `blit_window`'s shapes? | default: as written there | settled by doc: `crates/ui/src/screen.rs`, `tickets/open/3234-toggle-slider-choice-scroll-tabs-tooltip-widgets.md`
- Q5 [look] Where do the nav and the header sit, and how big? | default: a left nav of fixed width, a top header, from a layout the game gives | settled by agent: Scope, *Settled before the code*: the game gives the layout and paints its header, so the engine fixes no look

## Scope

**In:**
- `PageHost<G>`, a `Screen`: a nav widget (a `Menu` of the pages), the
  region its pages draw in, and a header callback the game gives. A page
  is a `Box<dyn Screen<G>>` with a nav label (a text key). The host
  calls the shown page's `update` and `draw` only, and the game's own
  per-frame hook every frame, so the simulation keeps running while
  pages swap.
- **Drawing.** The page draws into a buffer the size of the region,
  which the host copies in. The host keeps that buffer between frames
  (in a `RefCell`, as `Screen::draw` takes `&self`). A page's
  `is_overlay` is ignored: the region is cleared first.
- **Input.** The page gets its frame's input with the pointer moved into
  the region: its points (`at`, `down_at`) and its hits' rectangles
  (`over`, `clicked`, `double_clicked`). The nav takes a `WidgetKey` of
  its own, a public constant, since the engine's screens use
  `WidgetKey(0)` to `WidgetKey(4)`.
- **Transitions.** `Replace` puts the new screen in the page's place;
  `Pop` and `PopWith` go back in the history (the value is dropped);
  `Push` and `Quit` go on to the stack.
- **What a page answers, the host passes on:** `state_hash`,
  `debug_draw` (its gizmos moved by the region's origin),
  `debug_readout`, and the stack's `covered` and `uncovered`. A swap of
  pages calls `covered` on the page left and `uncovered` with no result
  on one shown again.
- A Back history: Cancel returns to the last page shown, and from the
  first page leaves the host as a screen does.
- Each page's actions merge with the host's for `Screen::actions`, so
  `shuyi check --target` sees every page's (3038).
- The region is clipped: a page can't paint or record hits outside its
  rect.
- New public types follow ADR-0039.
- **Either order with 4130:** if 4130 is done, the nav menu shows each
  page's picture (`MenuItem::with_picture`); if not, it shows labels,
  and 4130 adds the pictures to the nav when it lands.
- **Either order with 3234:** if 3234 is done, the region is clipped
  through its `GlyphBuffer::blit_window`; if not, write `blit_window`
  here with the name and signature 3234 gives it, and 3234 uses this
  one. Either way the page's text caret comes along, moved.
- **Either order with 4114:** if 4114 is done, `held` and `held_mut`
  return the page shown, so `find::<MyPage>()` finds it and
  `find::<PageHost<G>>()` the host; if not, `as_any` and `as_any_mut`
  return the page's, as the template's `Flow` does, and 4114 turns them
  into `held` and `held_mut`.
- **Either order with 3294:** if 3294 is done, its probe screen and its
  listing of `Screen`'s methods cover `PageHost` too; if not, write both
  here, and 3294 uses them for its `Holder`.

- **Settled by the cold read:**
  - `G` is the shared game data, and a page returns the `Transition<G>` any `Screen` returns.
  - The nav has the focus first; Confirm or Right enters the page. While the nav has it, the page is still updated, with no actions.
  - Cancel goes to the page when the page has the focus and its `actions()` name it, and its `Pop` then means back. Otherwise the host takes it: back in the history, and from the first page out of the host. A page that declares no actions (`None`) counts as not reading Cancel here, so it can't trap the player.
  - A page learns its size from the buffer it draws in. `Screen::update` has no rectangle, so a page that moves by the rows it shows asks the function that gives the region, which is the game's own.
  - The history pushes each change of page, never the same page twice in a row, and keeps the last 32.

- **Settled before the code:**
  - The layout is a function of the console (`fn(ConsoleSpec) -> PageLayout`): the cell the nav's box starts at, and the region in **cells**, not a `PxRect`, as a frame is copied by whole cells. The header is a painter the game gives, drawn before the nav and the page, so the game decides where everything sits.
  - Choosing an entry (Confirm, Right or a click) shows its page and enters it; a press in the region enters the page too. Going back gives the focus to the nav.
  - Cancel the host takes on the first page, with the page focused, gives the focus back to the nav, and leaves the host from there: without it, a player who entered the first page by keys could never reach the others.
  - The per-frame hook gets the frame's time, fixed steps and pointer, and no keys: keys are a page's or the nav's.
  - The page's pointer is `None` while it is outside the region, unless its press began inside, as a frame's is outside the frame.
  - A page's backdrop comes along. Its veil, shake and transition note, which are a whole frame's, don't.

**Out (do not do):**
- A region placed by a layout (2329): the host takes a `PxRect` or a
  function of the frame's size.
- Docking and several windows (3023, parked).
- Overlay screens (2367).
- Making an engine screen fit a region narrower than it fits as a
  console: Options is laid out for 48 cells and wider.
- Transitions between pages (2339's transitions stay between screens).

**Estimated size:** about 1,250 lines (code 500, tests 550, docs 200).

**Split:** past 1,000 lines, split off the Back history and the action
merge (steps 4–5) into a new ticket.

## Implementation steps

1. Read `Screen`, `ScreenStack`, `Screen::actions` and 3038's checks,
   `Menu`, and the template's `Flow` (a screen that holds a screen).
2. Write `PageHost`: the region's buffer and its copy, the pointer moved
   into the region, the transitions, and what it passes on.
3. Add the nav and the game's per-frame hook.
4. Add the Back history.
5. Merge the actions for `Screen::actions`.
6. Add Harness tests, snapshots and a section in the book's UI chapter.

## Acceptance criteria

- [ ] Choosing a nav entry swaps the page and keeps the host's state and the header (Harness test).
- [ ] The game's per-frame hook runs every frame whatever page is shown (a counter in a test game).
- [ ] Cancel returns to the last page shown; on the first page it leaves the host. A page that declares Cancel gets it; one that declares nothing never traps the player.
- [ ] The engine's `OptionsScreen` works as a page in a region of 48 by 24 cells, by the keys and by clicks (Harness test).
- [ ] The host's `state_hash` changes when its page's state does, and `h.screen::<MyPage>()` finds the page shown.
- [ ] Guard: a method added to `Screen` that `PageHost` doesn't pass on, or list as its own, fails a test.
- [ ] `shuyi check --target` sees the actions of every page.
- [ ] A page's draw outside its rect leaves the frame outside the rect unchanged (snapshot).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the action merge; the Back history; each transition a page
  returns; the pointer moved into the region.
- Integration: Harness tests of swapping, Back, the per-frame hook and
  Options as a page.
- Snapshot: a host with two pages; a page that draws past its rect.

## Progress

- Done, with passing tests: `GlyphBuffer::blit_window`
  (`glyph_buffer/window_tests.rs`), `PageHost` (`screens/pages.rs`, its
  unit tests in `pages/tests.rs`: the probe screen and the listing of
  `Screen`'s methods), the Harness tests and two snapshots
  (`crates/ui/tests/it/pages.rs`), and `Toy::console` for them.
- Done, unmerged neighbours: the clauses in 3234, 3294, 4114 and 4130 say
  what holds from this ticket. 3614 needs none (it only names it).
- Written: the `shuyi-screen` skill's bullet, `docs/guides/idle.md`, and a
  passage in the book's `games-and-screens.md`.
- **Failing: `cargo xtask check-book`**: that page is 4,410 words, its cap
  4,400. Cut ten words more; don't raise the cap.
- The passage's code is a bare `rust` block, the book's only one. Move it
  to `site/snippets/src/screens.rs` between anchors, compiled and tested
  there (its text keys in `site/snippets/files/en.ron`), and show it with
  the `snippet` shortcode. An import new there may need its file listed in
  `tools/imports.ron`.
- Passed on this tree: `check-context`, `check-links`, `check-imports`,
  `check-pins`. `pr-size`: 1,952 lines (code 772, tests 1,124, docs 56),
  so the notes need a `Size:` line (code finished and tested past the
  split point) with the number measured at the end.
- Not run yet, or not seen to finish: `api-text --check`, `docs-rules`,
  `api` (it may ask for `PageLayout` in `tools/exhaustive.ron` or
  `tools/constructors.ron`), clippy with `--all-targets`, the crate's
  whole test run and doctests after the last edits, rustdoc with
  `-D warnings`, `gates --fast`.
- Next: the two book points, those checks, the acceptance criteria ticked,
  the completion notes (deviations: the layout is in cells and a function
  of the console; Cancel on the first page goes to the nav, then leaves;
  the hook gets no keys), the move to `done/`, then the brief's report,
  `land` and the pull request.
- Shared files: `games-and-screens.md` with 2436, 3205, 3251 (waiting to
  merge) and 4162 (told: a paragraph on `PageHost` here, one bullet in
  `shuyi-screen`; whoever lands second merges). 3613, 3784 and 3852 were
  told at the start; no answer. For the `Coordinated:` lines.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
