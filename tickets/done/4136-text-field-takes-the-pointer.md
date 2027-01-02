---
id: "4136"
title: "A text field takes the pointer: a click focuses it and places the caret, a drag selects, and a click outside leaves it"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3232"]
nick_input: none
completed: 2027-01-02
---

# 4136 — A text field takes the pointer

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone, as its owner decided (the game's pull request
   https://github.com/ibasho-corp/wurmvor-idle/pull/18, "Mouse only: no
   keyboard shortcuts"), which keeps typing into a search box and a
   name box. The request is this engine ticket.
2. **The job:** a player clicks a search box to type in it, clicks
   between two letters to put the caret there, drags across a word to
   select it, and clicks elsewhere to leave the box.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 3232 gives every text field one editing core
   (`TextField`: a caret, a selection, undo; 2441 brings copy and paste), and its
   Out says "The pointer placing the caret or dragging a selection: keys
   answer a text box, as 2409's Out says of the name box". The name box
   today takes no pointer (`NameBox`, `crates/ui/src/widgets/name_entry.rs`
   line 144; its letter grid does, `point` at line 425). So a game whose
   player holds a mouse can't focus a field or place its caret without
   keys.
5. **An example from another genre:** a city builder's search of its
   build menu; a card game's deck name; a chat box in any online game.

## Nick input

None.

## Open questions

- Q1 [technical] How is a click mapped to a caret place? | default: the character cell under the pointer, the caret before it, or after the last character past the end | settled by agent: Scope, *Settled when written*
- Q2 [technical] Does a click outside a focused field also act on what it hits? | default: yes: it leaves the field and the click goes on to its hit | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- `TextField` (3232) takes the pointer, through the painter's hit for
  the field (one item a character cell): a click focuses the field and
  places the caret before the character under it (after the last, past
  the end); a press held and moved selects from the press's place to
  the pointer's; a click outside a focused field leaves it (as the
  field's Done does not: nothing is confirmed, the text stays).
- The name box and the volume box, which 3232 puts on `TextField`, get
  it through the core, and their painters record the hit.
- The Harness: `click_text_field(at)` is not needed; the existing
  `click`, `point` and `hold` drive it.
- New fields are additive on `#[non_exhaustive]` types (ADR-0039).
- **From 2431 (done):** a double click selects the word under the
  pointer: `PointerInput::double_clicked` is the hit area both presses
  are on, set on the second press's frame. The Harness's
  `double_click(x, y)` drives it.
- **From 3230 (done, ADR-0266):** the field's pointer input comes
  through `WidgetInput`'s pointer.

- **Settled when written:**
  - A click maps to the character cell under it; the caret goes before
    that character, or after the last one when the click is past the
    end.
  - A click outside a focused field leaves it and still reaches what it
    hits, so a player clicks straight from a search box to a card.

**Out (do not do):**
- Typing without a keyboard: the system's keyboard is 2380, and the
  letter grid takes the pointer already.
- Multi-line fields: 3268.
- A right-click menu of cut, copy and paste: a follow-up if a game asks.

**Estimated size:** about 600 lines (code 250, tests 250, docs 100).

## Implementation steps

1. Read 3232's `TextField` and its painter, `name_entry.rs`, and
   `crates/ui/src/input/pointer.rs`.
2. The field's hit per character cell, the click, the held-press
   selection and the click outside.
3. Harness tests and the book's UI chapter.

## Acceptance criteria

- [x] A Harness click on the third character of a field holding "copper" focuses it with the caret before "p"; typing "x" gives "coxpper".
- [x] A press on the first character held to the fourth selects "copp".
- [x] A click outside a focused field leaves it with its text unchanged, and the click reaches the hit under it.
- [x] Every field still works by keys alone (the existing tests pass unchanged).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a click's caret place at each cell and past the end; a drag's
  selection both ways.
- Integration (Harness): the criteria above on the name box.

## Completion notes

`TextField::point` takes the frame's pointer: a press places the caret, a
held press selects from the character pressed to the one under the pointer,
a double click takes the word, and it answers `FieldPress::Inside` or
`FieldPress::Outside` on the frame of a press. `NameBox::point` is the same
for a name box, and the profiles screen calls it. Both glyph looks record
the hits, one item a character (`grid_item(first shown, character)`), and
both widgets take the pointer through `Widget::handle`.

Deviations:
- A field is left on the press outside it, as the systems' own boxes are,
  not on the release: the click still reaches what it hits. Leaving is the
  screen's move, on `FieldPress::Outside`: the field holds no focus of its
  own, and `WidgetEvent` got no variant.
- The profiles screen's typing box is modal, and stays so: a click outside
  it still does what Cancel does and reaches no row under it (ADR-0134).
  The criterion on a click reaching the hit under it is tested on a name box
  on a screen of the test's own.
- The volume box holds an `end_only` field, which shows no caret (ADR-0337
  §1), so a pointer has no place to put one and nothing was added to it: its
  box already records its hit, and a click outside it already cancels. The
  dialogue preview's line box is the same kind.
- A text wider than its field doesn't scroll while a press is held, so what
  was pressed stays under the pointer; a drag selects among what shows.
  No ticket: Home, End and Shift reach the rest, and a game can ask.
- No ADR: the hits through the painter are ADR-0134's, and the item's
  meaning is in the docs of `TextField::point`.

Breaking: none.
Behaviour: shuyi-ui: in the profiles screen's name box a click places the caret, a drag or a double click selects, and the system's cursor is an I-beam over the name
Behaviour: shuyi-ui: `text_field::glyph::paint` and `name_entry::glyph::paint_typing` record hit areas, which they didn't
Behaviour: shuyi-ui: a `TextField` or a titled `NameBox` held as a `Widget` takes the pointer: a press on it is `Handled::Used`
Book: `games-and-screens.md` updated.
Skills: `skills/shuyi-input/SKILL.md` updated.
Follow-ups: none
Coordinated: no peers told (the conductor's instruction)
