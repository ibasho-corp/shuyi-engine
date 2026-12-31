---
id: "4134"
title: "Every engine screen can be used and left with the pointer alone: a Back mark, yes/no answers to click, a volume box the pointer closes, and a capture a click backs out of"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4134 — Every engine screen can be used and left with the pointer alone

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone, as its owner decided (the game's pull request
   https://github.com/ibasho-corp/wurmvor-idle/pull/18, "Mouse only: no
   keyboard shortcuts"). Until this lands the game shows neither the
   engine's Options nor its Key bindings screen, and rebuilds the rows
   it needs on a page of its own. The request is this engine ticket.
2. **The job:** a player holding only a mouse, or only a finger on a
   touch screen, opens any of the engine's own screens, does everything
   on it, and leaves it, without a key.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 2405 and 2409 (done) put the pointer beside the
   keys on the engine's screens (ADR-0134), and left four things to keys,
   which trap a player with no keyboard:
   - **Leaving.** The options screen, the Key bindings screen, the level
     select, the profiles screen and the layout picker (opened from
     Options) close only on Cancel (`OptionsScreen::leave`,
     `KeyBindingsScreen::leave`, `MenuEvent::Cancelled` in
     `crates/ui/src/screens/levels.rs` and `layout_picker.rs`; the
     profiles screen's doc, "Cancel closes it"). None paints a control
     to click for it. The pause menu and the end of a run have a row for
     each way out, so they are not trapped.
   - **Yes/no questions.** `Ask::yes_no`
     (`crates/ui/src/widgets/ask.rs`, line 233) "shows no answers and
     takes no pointer": the options screen's questions (`Question::ask`,
     `crates/ui/src/screens/options.rs` about line 303, Restore defaults
     among them) and the Key bindings screen's "restore the defaults?"
     (`KeyBindingsScreen::restore_ask`, about line 488) answer Confirm
     and Cancel only. 2409's Out: "The pointer on … a yes/no question:
     keys answer them."
   - **The volume box.** A click on a volume row's label does what
     Confirm does (`OptionsScreen::point`, about line 1167): it opens the
     number box (`open_box`, `NumberBox`), empty, to type in, which closes
     only on the text keys Done or Cancel (`type_number`, about line
     1022). A pointer player who clicks the row is stuck in it.
   - **Capture.** A click on a slot of the Key bindings screen starts a
     capture (`confirm`, about line 623), which waits for a key or a
     button; "while a slot waits … the pointer does nothing" (the
     module's doc). Clearing a slot is a key (`is_clear_slot`), or a
     line of the `CHOICES` offered only when a controller was used last.

   The screens' looks are skins (each `*View`, painted by its `glyph`
   module); each painter records its hits under a `WidgetKey`.
5. **An example from another genre:** any game shipped on a touch
   screen, or played with the mouse alone: a point-and-click adventure's
   settings, a solitaire's options, a city builder on a tablet.

## Nick input

None.

## Open questions

- Q1 [technical] Is the Back mark shown to every game? | default: where the platform has a pointer or a touch screen (`PlatformFacts::pointer`, `touch`), hidden elsewhere (the Playdate) | settled by agent: Scope, *Settled when written*
- Q2 [look] Where does the Back mark sit and how is it drawn in the glyph skin? | default: the top-left cell of the screen's panel, `◄` with the engine's text key `screen.back` beside it, in the focus style when hovered | settled by agent: Scope, *Settled when worked*
- Q5 [technical] Does the Back mark show in a game whose data takes no pointer (`GameData::takes_pointer`, ADR-0288, newer than this ticket)? | default: no, no click would reach it | settled by agent: Scope, *Settled when worked*
- Q3 [technical] Do the yes/no answers show to a game played with keys? | default: yes, always: the keys line stays under them | settled by agent: Scope, *Settled when written*
- Q4 [technical] What does a click outside a question or a box do? | default: what Cancel does | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- **A Back mark** on each screen left only by Cancel: options, Key
  bindings, level select, profiles, and the layout picker when it is
  cancellable. A shared `paint_back_mark` and `BACK_WIDGET`
  (`crates/ui/src/screens.rs`, beside `paint_scroll_marks`), a `back`
  field on each screen's view (`hovered`), and the engine text key
  `screen.back` in the template's and the toy's language files. A click
  on it does what Cancel does on that screen, so the options screen
  with changes asks Keep / Discard / Back, and the Key bindings screen
  with a required action unbound shows its blocked message. A game's
  own painter records the same hit (each `glyph` module's doc says so).
  The layout picker is cancellable when its `cancellable` field is set
  (`crates/ui/src/screens/layout_picker.rs`, line 85: opened from
  Options, not as the first run's picker).
- **Yes/no answers to click.** `Ask::yes_no` shows two answers, the
  engine's text keys `ask.yes` and `ask.no`, over its keys line, records
  them as hits, and `Ask::point` answers them; a click outside the box
  answers what Cancel answers. Its `handle` is unchanged. The options
  screen's `point` and the Key bindings screen's `point` pass the
  pointer to the open question instead of ignoring it.
- **The volume box by pointer.** A box opened by a click opens holding
  the volume, as the controller's does (`NumberBox { pad: true }`), and
  its painter records four hits: `◄` and `►` (one step down and up), Done
  (keep) and Cancel; a click outside it cancels. Keys still type digits
  into a box opened by Confirm.
- **Capture by pointer.** A click while a slot waits for a key backs
  out of the capture, as an abort key does. A click on a filled slot
  opens the `CHOICES` (change it or clear it), as a controller's Confirm
  does, so the pointer can clear a slot.
- Snapshots of the changed views are updated in the same PR, each named
  in the completion notes.
- New public items follow ADR-0039: `view::BackView` is
  `#[non_exhaustive]` plain data (kind 4) with a constructor for tests;
  new view fields are additive.
- **From 3230 (done, ADR-0266):** the yes/no answers and the Back mark
  come in through its widget input (`WidgetInput`'s pointer), and
  `Ask`'s widget paint records the answers.
- **Either order with 3232:** if 3232 is done, the volume box's pointer
  hits and steps go on the box its editing core gives the volume row;
  if not, build them on `NumberBox`, and 3232 keeps them when it moves
  the box.
- **Either order with 3234:** if 3234 is done, the volume row is its
  `Slider`: open the box from the `Slider`'s click; if not, open it from
  `OptionsScreen::point`, and 3234 carries that into the `Slider` with
  the rest of the row's pointer handling.
- **Either order with 3201:** if 3201 is done, its credits screen gets the
  Back mark with the others, and a click on it pops as Cancel does; if
  not, nothing to do (3201 paints the mark itself).

- **Settled when written:**
  - The Back mark shows where `ctx.platform.pointer ||
    ctx.platform.touch`, so a target without either (the Playdate) is
    painted as before, and every game with a mouse gets it: ADR-0134
    puts the pointer beside the keys for every game, not only one that
    asks.
  - The yes/no answers show always, over the keys line: one look for
    keys and pointer, as `Ask::new`'s answers already are.
  - A click outside an open question or box does what Cancel does there
    (the leave question's Back, a yes/no's No, the box's Cancel), as a
    touch screen's player expects.

- **Settled when worked** (technical):
  - **Where the mark sits:** ` ◄ Back `, all of it the hit, a focus bar
    when hovered. Options and profiles: the blank panel row under the
    title (`panel.y + 1`, `panel.x + 1`). Key bindings: screen row 0 over
    the panel's left edge, as its row `PANEL.y + 1` holds the switch.
    Level select and layout picker: the screen's top left, row 0.
  - **When it shows:** `(platform.pointer || platform.touch) &&
    ctx.game.takes_pointer()`. The second half is a deviation (ADR-0288).
  - **A yes/no's highlight** is the answer hovered, none by default:
    Confirm always answers yes, so a click or a hover never moves what
    the keys answer.
  - **The click outside** a question is a hit over the whole frame
    recorded first, `Ask::OUTSIDE` (`u32::MAX - 1`), as `Count`'s.
    ADR-0276 says "`Ask` stays as it is", so this needs a new ADR
    amending it.

**Out (do not do):**
- Typing a name with the pointer: the profiles screen's typing box
  takes keys and its letter grid takes the pointer already; asking the
  system's keyboard is 2380.
- Dragging the volume bar: 3233.
- A game's own screens: a game paints and hits its own.
- The debug screens (`crates/ui/src/debug*`): developer tools, played
  with the keyboard.
- Saying that a game is played with the pointer alone, and its actions
  needing no key: 2432.
- Swipes (2407, parked) and a long press (2416).

**Estimated size:** about 1,400 lines (code 600, tests 600, docs 200).

**Split:** past 900 lines, split off the Back mark on the level select,
the profiles screen and the layout picker (the last three
screens of step 3) into a new ticket; options and Key bindings stay here.

## Implementation steps

1. Read ADR-0134, 2409 (done), `crates/ui/src/widgets/ask.rs` and its
   `glyph` and `pointer_tests`, `crates/ui/src/screens/options.rs`,
   `key_bindings.rs`, `levels.rs`, `profiles.rs`, `layout_picker.rs`,
   their `glyph` painters and `pointer_tests`, and
   `crates/ui/src/screens.rs` (`paint_scroll_marks`).
2. `Ask::yes_no`'s answers, their paint and hits, `Ask::point` for
   them, and the click outside.
3. `BACK_WIDGET`, `paint_back_mark`, `BackView`, and the Back mark on
   options, Key bindings, the level select, profiles and the layout
   picker.
4. The volume box opened by a click, its hits and the click outside.
5. Capture backed out by a click; `CHOICES` on a click on a filled slot.
6. Text keys, snapshots, Harness tests, and the book's UI chapter.

## Acceptance criteria

- [x] On the toy's options screen, a Harness test with no key press (clicks only) changes a toggle, opens the volume box by a click, steps the volume with its `►`, keeps it with Done, answers Restore defaults' question with Yes, and leaves by the Back mark with Keep.
- [x] On the Key bindings screen, clicks alone restore the defaults (Yes), back out of a capture, clear a filled slot through the `CHOICES`, and leave by the Back mark.
- [x] The level select, the profiles screen and the cancellable layout picker each close on a click on their Back mark, as on Cancel.
- [x] A click outside a yes/no answers No; a click outside the volume box keeps the volume as it was.
- [x] Every flow above still works by keys alone (the existing Harness tests pass unchanged).
- [x] With `PlatformFacts` of a target without pointer or touch, no Back mark is painted (the Playdate snapshots pass unchanged).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Ask::point` on a yes/no's answers and outside it; the volume
  box's pointer steps; `BackView` in each view.
- Integration (Harness): the clicks-only flows above.
- Snapshot: a yes/no with its answers; each screen with its Back mark;
  the volume box opened by a click.

## Completion notes

Every engine screen that Cancel leaves is used and left by clicks alone
([ADR-0294](../../docs/adr/0294-the-pointer-leaves-every-engine-screen.md)):
the Back mark (`paint_back_mark`, `BACK_WIDGET`, `BackView`), a yes/no with
its answers, the volume box stepped by a click, and the Key bindings'
capture and choices.

- **The Back mark hides in a game that takes no pointer** too (ADR-0288,
  newer than the ticket): no click would reach it.
- **The whole class** (rule 14): the message history (`LogHistory`) has the
  mark, and a click outside the profiles' actions menu and name boxes
  closes them. A `PageHost` has a mark where its layout places one
  (`PageLayout::with_back`), none by default: the frame is the game's, and
  a host may be the game's root, which Back would quit.
- **`Hit::OUTSIDE`** is the one item of a click outside an open box;
  `Count::OUTSIDE` and `PopupMenu::OUTSIDE` are it. A question laid out
  among other widgets records none, so they keep their clicks.
- **A text a game lacks shows as a mark** (`√`, `◄`) instead of a panic, so
  a game that has not added the five keys is not broken.
- **The template's language file has no new key**: a new game opens none of
  these screens. Hello, Grid and the book's project from step 06 have them.
- **Snapshots changed**, each read: the options (`the_toys_options_with_the_row`,
  `options_normal`, `options_large`, `the_options_page_snapshot`,
  `options_with_the_language_row`), the profiles (`profiles_large`,
  `place_line`, `delete_question`, `name_grid`, `one_profile`,
  `profiles_screen`), the levels (`levels_large`, `level_select_snapshot`,
  `level_select_view`), the history (`history`, `history_oldest`) and the
  Key bindings (`the_snapshot_of_a_game_that_takes_no_controller`): each
  gains ` ◄ Back ` and nothing else, the later colours' letters moving by
  one. New: `a_yes_no_question_with_its_no_hovered`,
  `the_volume_box_opened_by_a_click`.
  Hello, Grid's `options` and `shots/options.png` gain the mark, and
  `options_question_playdate` the two answers. Its golden table and its
  session name the new `en.ron`. Six pictures of the book's project
  (levels, options, key bindings) are rendered again.
  Two pictures of `shuyi-cli`'s tests gain it too: `message_log_history`,
  and `lobby_dissolve_half_way` in the Key bindings' half.
- **Hello, Grid's Playdate tests** ran with a desktop's pointer; they now
  have none, as the Playdate, so `options_playdate` is unchanged.
- **Existing tests:** those by keys pass unchanged but for the new fields and
  answers in the views they compare. The two that held the old pointer rules
  (a click in a capture does nothing, one on a yes/no does nothing) now hold
  the new ones.

Size: 2,136 counted lines, 900 of them tests; the screens past the split point were finished and tested when the size was measured, and share the mark and its guard.
Guard: `a_click_on_its_back_mark_leaves_every_screen_that_cancel_leaves` clicks the mark of each engine screen in one list; a new screen joins the list by hand, as ADR-0294 says.
Behaviour: shuyi-ui: a yes/no question (`Ask::yes_no`) shows `ask.yes` and `ask.no` to click over its line of keys (`√` and `◄` in a game without those texts), its box a row taller, and its view's `answers` is no longer empty.
Behaviour: shuyi-ui: a question painted by `ask::glyph::paint`, `paint_in`, `paint_at` or `paint_in_look` records a hit over the whole frame, and a click there answers what Cancel does.
Behaviour: shuyi-ui: the options, Key bindings, level select, profiles, message history and cancellable layout picker screens show `◄ Back` where a pointer or a touch screen can click it (the text key `screen.back`).
Behaviour: shuyi-ui: a click on a volume row opens its box holding the volume, stepped by arrows, not empty to type in; a click on a filled slot of the Key bindings opens Change and Clear, not a capture; a click during a capture backs out.
Game: nothing to adopt but the texts `screen.back`, `ask.yes`, `ask.no`, `count.done` and `count.cancel`, as its save, shop, class change and dialogue screens ask with `Ask::yes_no` (searched for `Ask::yes_no`, `AskView` and `ask::glyph`); their snapshots change at the pin move.
Coordinated: none, by the conductor's instruction; #1237, #1213 and #1225 touch the same screens and files.
Follow-ups: none
