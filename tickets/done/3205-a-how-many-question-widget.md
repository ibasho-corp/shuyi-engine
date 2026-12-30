---
id: "3205"
title: "A how-many question widget beside Ask: a number from 1 to a most, set and answered by the keys or by the pointer alone"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3205 — A how-many question widget, by keys or by pointer

## Context

A request from the game.

1. **The game ticket:** game#1215, the game's shops ask how many with
   this widget
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1215-shops-ask-how-many-with-the-engines-question.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** ask the player "how many?" over the
   screen, a number from 1 to a most that up and down change, Confirm
   takes and Cancel backs out of.
3. **The friction numbers:** no friction review. The game/engine boundary
   audit of 2026-11-03 found the game's three copies of the stepping
   (about 20 lines each), its own view and a painter of 26 lines, none
   of them naming anything of the game; about 40 game lines go.
4. **The generic shape:** `widgets::Count`, next to `widgets::Ask` and
   built like it: a question by text key, a value in `1..=max` that
   doesn't wrap, a view of plain data, and a glyph painter.
5. **Examples from games that aren't tactics:** a farming game's "Sell
   how many turnips?", a survival game's "Drop how many arrows?", a
   crafting bench's "Make how many?".

`Ask` has moved on since this ticket was written on 2026-11-03: it takes
the pointer (`Ask::point`, `Ask::keyed`, 2409), and its `paint_in` takes
the `Ctx` and asks the game for the box's look
(`ctx.panel_look(PanelKind::Question, ..)`,
`crates/ui/src/widgets/ask/glyph.rs:85`). A box built as `Ask` was then
would trap a player with a mouse or a finger alone, and would keep plain
double lines in a game with frames of its own.

Amended 2026-12-22 (audit): the widget takes the pointer and the game's
panel look from the start, with Done and Cancel marks to click.

## Nick input

None.

## Scope

**In:**
- `crates/ui/src/widgets/count.rs` with `count/view.rs`,
  `count/glyph.rs` and `count/tests.rs`, re-exported from `widgets.rs`
  (`Count`, `CountEvent`, `CountView`) and its module doc listing it.
- `Count` has private fields and constructors, as `Ask` does.
  `CountView` is `#[non_exhaustive]` with public fields and a `new`, so
  a game's own painter tests can build one (ADR-0039). `CountEvent` is a
  closed enum of two answers.
- The keys and the pointer beside them: the arrows step, the wheel steps,
  a Done and a Cancel mark answer, and a click outside the box cancels.
- Two engine text keys, `count.done` and `count.cancel`, their English in
  `crates/ui/src/toy/en.ron`.
- Additive: no break, no `Breaking:` line. The game's PR that moves the
  pin follows this one (game#1215). It adds the two texts to its
  languages, and hands its painter the `Ctx`.
- **From 3230 (done, ADR-0266):** `Count` implements its `Widget` over
  `handle`, `point` and `paint_in`.
- The widget lists in `skills/shuyi-screen/SKILL.md` (*The engine's own
  screens and widgets*) and the book's
  `site/content/learn/book/games-and-screens.md`.

**Out (do not do):**
- Wrapping round, a step of more than one (left and right do nothing),
  typing the number in, and a lowest value other than 1.
- A line naming the keys inside the box (the screen's help line says
  them, as the game's does).
- A one-bit painter: this ticket adds only the glyph one.

## Implementation steps

1. **Read** `widgets/ask.rs`, `ask/view.rs`, `ask/glyph.rs` and
   `ask/tests.rs`; copy their shape.
2. **`Count`** (`count.rs`): `Count::new(key: &'static str, max: usize)`
   starts at 1, a `max` of 0 counting as 1; `at(n)` clamps to
   `1..=max`; `keyed(WidgetKey)` and `widget()` as `Ask` has them;
   `key()`, `value()`, `max()`; `ACTIONS = crate::input::NAVIGATION`.
   `handle<A: ActionSet, V>(&mut self, action: A, audio: &mut
   AudioQueue<V>) -> Option<CountEvent>`: `Up` adds 1 and `Down` takes 1,
   playing `MenuSound::Move` when the value changes and nothing at an
   end. `Confirm` gives `CountEvent::Chosen(value)`, `Cancel`
   `CountEvent::Cancelled`, and both leave their sound to the screen, as
   `Ask::handle` does. Anything else gives `None`.
   `point<V>(&mut self, pointer: Option<&PointerInput>, audio: &mut
   AudioQueue<V>) -> Option<CountEvent>`:
   - a press on an arrow (`pointer.pressed`, `over` the arrow) steps once,
     and each of `pointer.repeats` steps once more. Never on `clicked` as
     well: that would count one too many;
   - a notch of the wheel over the box steps once, away from the player
     adding, with the same sounds;
   - a click on Done gives `Chosen(value)`, one on Cancel `Cancelled`;
   - a click outside the box gives `Cancelled`: a click on the hit area
     `Count::OUTSIDE`, which the painter lays under the box over the whole
     frame, as `PopupMenu::OUTSIDE` does (`widgets/popup.rs:73`). So the
     click never reaches a row of the screen beneath.
3. **The view** (`count/view.rs`): `CountView { text, value, max, note:
   Option<String>, marks: Option<[String; 2]>, widget: WidgetKey }`, with
   `at_min()`, `at_max()` and `noted(note)`
   (the screen's line under the number: a total price, say). `marks` are
   Done and Cancel, there where `ctx.platform.pointer ||
   ctx.platform.touch`. `view(ctx)`
   and `view_with_keys(ctx, keys, args)` fill the question as
   `Ask::view_with_keys` does.
4. **The glyph look** (`count/glyph.rs`): `rect(view, buf)` (the widest
   line plus a margin of two either side, centred) and one painter,
   `paint_in(ctx, view, rect, buf)`, in that box or one the screen places.
   Its look is `ctx.panel_look(PanelKind::Question,
   ask::glyph::look(&ctx.palette))`: double lines in `Focus` on `Panel`
   where the game names no frame. From the second row inside it prints,
   each centred: the question in `Highlight`, `▲` (`TextDim` at the
   most, `Text` otherwise), `n / max` in `Text`, `▼` (`TextDim` at 1),
   the note, if any, in `Text`, and the marks, if any, on one line. It
   records `OUTSIDE`, the box as `Hit::AREA`, then the up arrow, the down
   arrow, Done and Cancel as items 0 to 3, under `view.widget`; the
   module's doc says so for a game's own painter. But for the marks' line this is the game's
   look today.
5. **Expected size:** about 260 production lines (with docs), judged by
   `ask.rs` with its view and glyph; about 220 lines of tests.

## Acceptance criteria

- [x] `Count` steps 1 to `max` without wrapping; Move sounds only when
      the value changes (a test reading `AudioQueue::pending`).
- [x] Confirm gives `Chosen(value)` and Cancel `Cancelled`, neither with
      a sound; other actions give `None`.
- [x] `new` with a `max` of 0, and `at` beyond either end, clamp (tests).
- [x] With clicks alone, a Harness test on a toy screen sets 3 of 5 and
      takes it with Done; another backs out by Cancel, and a third by a
      click outside the box.
- [x] One press on an arrow, let go before the repeat's delay, steps
      exactly once; a press held for the delay and one interval steps
      three times (press, delay, interval).
- [x] A game whose `panel_look` gives `PanelKind::Question` a look of its
      own gets it round this box (a test).
- [x] Snapshots of the glyph look at 1, in the middle and at the most,
      with and without a note, and with no marks on a target without a
      pointer or touch; the arrows dim at the ends (a test).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: stepping, the ends, the events, the sounds, `point` on each hit
  and outside, the wheel, the view's text with its placeholders filled.
- Integration: the clicks-only Harness tests.
- Snapshot: `paint_in`, centred and in a box the screen places.

## Completion notes

Done as written: `shuyi_ui::widgets::{Count, CountEvent, CountView}`, its glyph
look (`widgets::count::glyph::{rect, paint_in}`), its `Widget`, and the two text
keys `count.done` and `count.cancel`.

Deviations, none in what ships:

- ADR-0276 records that `Count`, like the pop-up menu, has a hit area outside its
  rectangle (it amends ADR-0266 §7). The ticket asked for the behaviour.
- `CountView::new` takes the text and the most, and `value` is assigned, as a
  constructor takes no two neighbouring numbers (ADR-0151).
- The number's line is measured at its widest, so the box keeps its size while
  the number changes. An arrow's and a mark's hit area has a cell either side.
- As a `Widget`, a number taken is `WidgetEvent::Done`, a step is `Changed`.
- `Count` joined the contract's tests over every engine widget.

Follow-ups: none

Game: game#1215

No break: the change only adds.

Coordinated: told 2580, 2766, 2794, 3207 and 3251 before the first edit; 2766
(both add to `widgets.rs`, `toy/en.ron`, the skill and the book: keep both
sides) and 3254 (both add to the skill: keep both sides). The course's other
runs, finished or without a live worker, were not told, as the conductor said.
