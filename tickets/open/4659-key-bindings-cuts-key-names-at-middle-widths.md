---
id: "4659"
title: "The Key bindings screen shows each key's whole name on every console from 40 columns up, not only on the narrowest and the widest"
type: bug
milestone: "Engine: accessibility"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4643", "2376"]
nick_input: none
completed:
---

# 4659 — Key bindings cuts key names at middle widths

## Context

Found by 2376, which looks at every engine screen on consoles between the
two sizes 4643 checked (80 × 40 cells, and 40 × 20). On the toy, with both
its key columns shown, `check_text_sizes` finds on a 60-column console:

- `Shift+Space` and `Press a key…` cut on the keyboard's side;
- `L-stick ↑` and the other three stick names cut on the controller's;

and `Shift+Space` cut once on 40 × 30 cells, in the narrow layout.

`Layout::new` in `crates/ui/src/screens/key_bindings/glyph.rs` puts the
slots beside the labels while a slot has room for `SLOT_LEAST_W` (3) cells,
and goes to the narrow layout (slots under their label) only below that. So
a console a little too wide for the narrow layout cuts most names.

A game meets it with a console of its own between about 41 and 99 columns,
with a text size that gives one, or with a console that grows
(`Aspect::expand`, 2376).

The same kind of gap was looked for in the other engine screens: they fit
60 × 20, 40 × 30 and 60 × 30 cells at the large size, and 120 × 40, 80 × 60
and 120 × 60 at the normal one.

## Nick input

None.

## Scope

**In:**
- The layout is picked by what the view's names need: beside the labels
  where every slot's name and the prompt (`key_bindings.press_a_key`) fit
  whole, else under them.
- In the narrow layout, a name too wide for its slot has somewhere to go
  (the slots on a row each, say).
- The layout of a 100-column console doesn't change.

**Out (do not do):**
- The wheel and the kept window (4198), the grid cursor (2354).
- The layout picker.

## Implementation steps

1. Take `KeyBindingsScreen` back into
   `every_engine_screen_fits_a_console_that_grows`
   (`crates/ui/tests/it/text_sizes.rs`) and see it fail.
2. `Layout::new`: measure the widest slot's text with `widths`, and use it
   where `SLOT_MIN_W` and `SLOT_LEAST_W` decide.
3. Look at each snapshot that changes.

## Acceptance criteria

- [ ] `every_engine_screen_fits_a_console_that_grows` leaves no screen out.
- [ ] **Guard:** a test looks at the screen on every width from 40 to 120
      columns (`Game::set_frame_cells`) and finds no key name cut.
- [ ] The completion notes have a `Behaviour:` line for the widths whose
      layout changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the layout picked for a view of short names and one of long names.
- Integration: the two above, with the keys of the pointer's and the
  controller's columns shown.
- Snapshot: the screen at 60 columns.

## Completion notes

*(Filled in by the session that completes the ticket.)*
