---
id: "4807"
title: "The Playdate's system menu follows the language the player picks"
type: bug
milestone: "Engine: Playdate"
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/playdate/src/backend.rs", "crates/playdate/src/sdk.rs", "crates/playdate/src/fake.rs", "crates/playdate/src/device/mod.rs", "crates/playdate/shim/shim.c"]
---

# 4807 — The Playdate's system menu follows the language

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.2): the Playdate ships later than the releases lined up so far. A game needs this ticket (game#1170), and the request was questioned (D-2026-12-30.5).

## Context

Found by the audit of 2026-12-22, by reading the engine's Playdate backend
beside the first game's own.

`Playdate::start` (`crates/playdate/src/backend.rs:113-138`) adds the system
menu's items once, when the game has loaded. Each title is the text
`system_menu.<Action>` in the language of that moment. When the player picks
another language in Options, the items keep the old one until the game is
started again. The `Sdk` trait has no way to rename an item
(`crates/playdate/src/sdk.rs:85`), and the shim drops the item the SDK gives
back (`crates/playdate/shim/shim.c:95`).

The first game's own front end renames them
(`github.com/ibasho-corp/visions-of-shuyi`, `crates/playdate/src/pd/entry.rs`
and `menu.rs`: it keeps the item and calls `setMenuItemTitle` when a title
changed). It is to move onto the engine's backend (game#1170), and would lose
that.

**This ticket lands before game#1170**, whenever that one starts: moving to
after 0.3.0 doesn't change the order. If game#1170 is to start sooner, this
ticket goes first.

`tickets/done` has no earlier fix of this.

## Nick input

None.

## Scope

**In:**
- **The shim** keeps the item of each slot in a small static array, and gains
  `pd_set_menu_item_title(slot, title)`, which calls the SDK's
  `setMenuItemTitle` and does nothing for a slot with no item.
- **`Sdk::set_menu_item_title(&self, slot: u8, title: &str)`**, on the device
  and on `FakeSdk`. If the trait is public API, a provided method that does
  nothing keeps other implementations building; check with `cargo xtask api`.
- **`Playdate`** remembers each item it added (slot, action's name, title).
  After a frame it works the titles out again when the language text is shown
  in differs from the one it last used, and renames those that changed. In
  every other frame it compares one language and nothing else.
- One function gives an item's title, for `start` and for this.
- A `Behaviour:` line for shuyi-playdate.

**Out (do not do):**
- Items added or taken away while the game runs: a rebound action keeps its
  item's slot until the next start.
- A redraw of one-bit pictures when a look changes: the audit found no case a
  player can see in the first game, whose style changes on a screen that
  draws none.
- Checkmark and options items.

## Implementation steps

1. The failing test, on `FakeSdk`: a toy with two items, `system_menu.*`
   texts in two languages, the language changed between frames.
2. The title's function, then what `Playdate` remembers.
3. The rename, called from `Driver::after_frame`
   (`crates/playdate/src/driver.rs:287`), which has the game at hand.
4. The trait, the fake and the shim. `add_menu_item`
   (`crates/playdate/src/device/mod.rs:212`) frees its text at once, as "the
   SDK copies the title": check in the SDK's documentation that
   `setMenuItemTitle` copies too, and keep the text alive if it doesn't.
5. Build for the device or the simulator as `docs/targets/` says. If the SDK
   isn't at hand, say in the notes that only the fake ran.

## Acceptance criteria

- [ ] Changing the language renames exactly the items whose text changed, at
      the next frame, and an item whose text is the same in both isn't sent.
- [ ] An item with no text keeps its action's name.
- [ ] An item the SDK refused at the start is never renamed.
- [ ] A hundred frames with no change send nothing to the SDK. **Guard:** these
      tests, in `crates/playdate/src/driver/tests.rs`.
- [ ] A choice of a renamed item still reaches the game as its action.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-playdate`'s clippy and tests pass locally.

## Tests required

- Unit: the cases above on `FakeSdk`, which lists each rename.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
