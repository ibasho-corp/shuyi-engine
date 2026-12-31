---
id: "4134"
title: "Every engine screen can be used and left with the pointer alone: a Back mark, yes/no answers to click, a volume box the pointer closes, and a capture a click backs out of"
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

- **Settled when worked** (technical; planned, not yet coded):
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

- [ ] On the toy's options screen, a Harness test with no key press (clicks only) changes a toggle, opens the volume box by a click, steps the volume with its `►`, keeps it with Done, answers Restore defaults' question with Yes, and leaves by the Back mark with Keep.
- [ ] On the Key bindings screen, clicks alone restore the defaults (Yes), back out of a capture, clear a filled slot through the `CHOICES`, and leave by the Back mark.
- [ ] The level select, the profiles screen and the cancellable layout picker each close on a click on their Back mark, as on Cancel.
- [ ] A click outside a yes/no answers No; a click outside the volume box keeps the volume as it was.
- [ ] Every flow above still works by keys alone (the existing Harness tests pass unchanged).
- [ ] With `PlatformFacts` of a target without pointer or touch, no Back mark is painted (the Playdate snapshots pass unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Ask::point` on a yes/no's answers and outside it; the volume
  box's pointer steps; `BackView` in each view.
- Integration (Harness): the clicks-only flows above.
- Snapshot: a yes/no with its answers; each screen with its Back mark;
  the volume box opened by a click.

## Progress

- **2026-12-31, checkpoint 1 (reading and design only).** No code is
  written; nothing has been built, linted or tested. The branch holds
  this ticket file alone, on f5166b047. **Next: step 2** (`Ask`).
- **Checked:** the names in the steps still exist. 3201, 3232, 3233 and
  3234 are open, so build on `NumberBox` and `OptionsScreen::point`. The
  ADRs that bear on it: 0134, 0266, 0276, 0288, 0289, 0039, 0254.
- **Step 2, plan.** `yes_no` holds `[(true, "ask.yes"), (false,
  "ask.no")]`, the cursor stays 0, and a separate `over` holds the
  hovered answer; `step` must do nothing for a yes/no. One private helper
  (an answer or outside) serves `point` and `ask/contract.rs`, whose
  `pointed` reads the cursor today. With both answers and keys the box is
  7 rows (question, answers, keys line); `glyph::HEIGHT` stays 6 for the
  others, and an `AskView` with keys and no answers paints as before.
  Tests that hold the old behaviour: `ask/pointer_tests.rs`
  (`a_yes_no_ignores_the_pointer`, `a_yes_no_records_its_box_alone`,
  `the_glyph_look_records_its_box_and_each_answer`), `ask/tests.rs`,
  `contract/tests.rs` (outside hits are allowed for `popup_menu` and
  `count` only), `options/pointer_tests.rs`
  (`a_yes_no_question_and_the_volume_box_take_no_pointer`), and
  `while_a_slot_waits_for_a_key_the_pointer_does_nothing` in
  `tests/it/pointer_screens.rs`.
- **Step 3, plan.** `BACK_WIDGET` is a high key that isn't
  `pages::NAV_WIDGET` (`u16::MAX`). A small shared state in `screens.rs`
  holds the hover, takes the pointer and gives an `Option<BackView>`; the
  screens hand it their pointer themselves (they aren't `Widget`s).
- **Step 4, plan.** `Question::ask()` is rebuilt each frame, so options
  must keep its `Ask` for the hover, under a widget key of its own (its
  key is 0 today, the rows'). The volume box needs its own key too, an
  outside hit, and a help line that suits a box opened by a click.
- **Step 5, plan.** Back out of a capture on the pointer's release, not
  its press, or the release's click opens the slot again. `restoring`
  needs its own widget key. A click on an empty slot still captures.
- **Not decided:**
  - Games that lack `screen.back`, `ask.yes` and `ask.no`: `ctx.text`
    panics in debug on a missing key, on screens they already ship.
    Either a `Breaking:` line with its migration, or a `lang().has`
    fallback, as PR 1237 has for its note. Read ADR-0254 first.
  - `screens/log_history.rs` (`LogHistory`, newer than this ticket) also
    closes on Confirm or Cancel alone. It isn't in Scope: add the mark
    there as a noted deviation, or write its ticket.
- **Language files with these screens' texts:** `crates/ui/src/toy/en.ron`,
  `examples/hello-grid/files/en.ron`, the template's, and
  `site/tutorial/06-levels` to `10-ship`, which are made by the patches in
  `site/tutorial-steps/patches/` (`cargo xtask tutorial-steps`).
- **Open PRs beside this one:** 1237 (3257: `screens/question.rs`,
  `screens/language.rs`), 1213 (4162: `OptionRow::theme`), 1225 (4163:
  language files' loading, the book). None traps the pointer; their
  options snapshots and `en.ron` lines will conflict.
- **Coordinated:** no session was told, by the conductor's instruction.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
