---
id: "4132"
title: "PageHost: pages with their own state and actions swap inside a screen whose side menu and header stay"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4132 — Pages swap inside a screen whose side menu and header stay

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

## Nick input

None.

## Open questions

- Q1 [technical] What do pages share and return? | default: `G`; `Transition<G>` | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) How does focus move between the nav and a page? | default: Confirm or Right enters; Cancel goes back | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) What are the history's rules? | default: each change, no repeat, 32 kept | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] What are `Screen::actions` and `blit_window`'s shapes? | default: as written there | settled by doc: `crates/ui/src/screen.rs`, `tickets/open/3234-toggle-slider-choice-scroll-tabs-tooltip-widgets.md`
- Q5 [look] Where do the nav and the header sit, and how big? | default: a left nav of fixed width, a top header, from a layout the game gives | open

## Scope

**In:**
- A `Page<G>` trait: `name`, `update(ctx, input, rect)`,
  `draw(ctx, buf, rect)`, `actions`, `covered` and `uncovered`, shaped
  like `Screen`'s where they overlap.
- `PageHost<G>`, a `Screen`: a nav widget (a `Menu` of the pages), the
  region its pages draw in, and a header callback the game gives. It
  calls the shown page's `update` and `draw` only, and the game's own
  per-frame hook every frame, so the simulation keeps running while
  pages swap.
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
  one.

- **Settled by the cold read:**
  - `G` is the shared game data, and `Page::update` returns the `Transition<G>` a `Screen` returns.
  - The nav has the focus first; Confirm or Right enters the page; Cancel goes back in the history, and from the first page leaves the host.
  - The history pushes each change of page, never the same page twice in a row, and keeps the last 32.

**Out (do not do):**
- A region placed by a layout (2329): the host takes a `PxRect` or a
  function of the frame's size.
- Docking and several windows (3023, parked).
- Overlay screens (2367).
- Transitions between pages (2339's transitions stay between screens).

**Estimated size:** about 1,400 lines (code 600, tests 550, docs 250).

**Split:** past 1,000 lines, split off the Back history and the action
merge (steps 4–5) into a new ticket.

## Implementation steps

1. Read `Screen`, `ScreenStack`, `Screen::actions` and 3038's checks,
   and `Menu`.
2. Write `Page` and `PageHost`, with the region and its clipping.
3. Add the nav and the game's per-frame hook.
4. Add the Back history.
5. Merge the actions for `Screen::actions`.
6. Add Harness tests, snapshots and a section in the book's UI chapter.

## Acceptance criteria

- [ ] Choosing a nav entry swaps the page and keeps the host's state and the header (Harness test).
- [ ] The game's per-frame hook runs every frame whatever page is shown (a counter in a test game).
- [ ] Cancel returns to the last page shown; on the first page it leaves the host.
- [ ] `shuyi check --target` sees the actions of every page.
- [ ] A page's draw outside its rect leaves the frame outside the rect unchanged (snapshot).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the action merge; the Back history.
- Integration: Harness tests of swapping, Back and the per-frame hook.
- Snapshot: a host with two pages; a page that draws past its rect.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
