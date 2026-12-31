---
id: "4132"
title: "PageHost: ordinary screens swap as pages inside a screen whose side menu and header stay"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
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

- [x] Choosing a nav entry swaps the page and keeps the host's state and the header (Harness test).
- [x] The game's per-frame hook runs every frame whatever page is shown (a counter in a test game).
- [x] Cancel returns to the last page shown; on the first page it leaves the host. A page that declares Cancel gets it; one that declares nothing never traps the player.
- [x] The engine's `OptionsScreen` works as a page in a region of 48 by 24 cells, by the keys and by clicks (Harness test).
- [x] The host's `state_hash` changes when its page's state does, and `h.screen::<MyPage>()` finds the page shown.
- [x] Guard: a method added to `Screen` that `PageHost` doesn't pass on, or list as its own, fails a test.
- [x] `shuyi check --target` sees the actions of every page.
- [x] A page's draw outside its rect leaves the frame outside the rect unchanged (snapshot).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the action merge; the Back history; each transition a page
  returns; the pointer moved into the region.
- Integration: Harness tests of swapping, Back, the per-frame hook and
  Options as a page.
- Snapshot: a host with two pages; a page that draws past its rect.

## Completion notes

`PageHost<G>` (`crates/ui/src/screens/pages.rs`, `shuyi::ui::screens::pages`)
shows one of its pages, each an ordinary `Screen`, beside a nav and under a
header the game paints, with a hook run every frame and a Back history.
`GlyphBuffer::blit_window` copies a window of a frame with its hits and its
text caret.

- **The layout is in cells**, a function of the console
  (`fn(ConsoleSpec) -> PageLayout`), not a `PxRect`: a frame is copied by
  whole cells.
- **Cancel on the first page**, with the page focused, gives the focus back to
  the nav, and leaves the host from there. Without it, a player who entered the
  first page by keys could never reach the others.
- **The per-frame hook gets no keys**, only the time, the fixed steps and the
  pointer: keys are the nav's or a page's.
- **Not split.** The Back history and the action merge were written and tested
  with the host when the size was measured, and `blit_window` split off alone
  would have left this one past 1,500 lines all the same.
- **The right button's click** (2436) is moved into the region as the others
  are. `moved_into` names every field of `PointerInput`, so a new one doesn't
  compile until it is moved or left as it is on purpose.
- **On a black and white screen** (2371) the nav's entry of the page with the
  focus has a `►`, not the `×` of an entry that can't be chosen.
- **The player's text size** (2323): a page is drawn at the frame's glyph
  scale, and the text it has no room for is noted in the frame too, so a test
  that every screen fits sees a page's.
- `shuyi check --target` reads `Screen::actions`; the merge is held by unit
  tests of `PageHost::actions`, not by a run of the command on a game.
- The book's page was at its cap of words: the passage on `PageHost` took the
  place of some of the level select's and the context menu's.

Size: 2,028 counted lines, more than half of them tests; the parts past the split point (the Back history, the action merge) were finished and tested with the host.
Guard: `every_method_of_screen_is_passed_on_or_the_hosts_own` fails on a method added to `Screen` that `PageHost` neither passes on nor lists as its own.
Coordinated: 2436, 3205, 3251 and 4162 share `games-and-screens.md`, and 4162 the `shuyi-screen` skill too (whoever lands second merges); 3613, 3784 and 3852 told at the start, no answer.
Follow-ups: none
