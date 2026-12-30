---
id: "2436"
title: "The pointer reports a right click on a hit area as data, as it does the primary click, with no action bound"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2436 — The pointer reports a right click on a hit area as data, as it does the primary click, with no action bound

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "The
   pointer has no right button and no modifier"), a game played with the
   pointer alone that binds no action of its own.
2. **The job:** right-click an item to open its menu, in a game where
   everything is clicked.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `PointerInput::clicked` says on which hit area
   the primary button was pressed and let go. The other buttons are keys
   ([ADR-0213](../../docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md)),
   so a screen hears a right click only as an action the keymap binds, on
   the press, wherever it lands. It has to join that to the pointer's
   place itself, and gets no "pressed and let go on the same thing". A game
   with no action of its own can't hear it at all: Tarrowby reads any
   mouse key among `pressed_chords`, so a middle click opens its menu too.
5. **An example from another genre:** a strategy game's orders on a unit,
   an inventory's item menu, a point-and-click adventure's "look".

**Why it doesn't break rule 8.** The primary click is no action either
(ADR-0134): both are the pointer's own gestures, named by what they do
and never by a key. The screen still names no button.

**The backend needs nothing.** A right press inside the frame already
comes as `RawInputEvent::Down` of `Key::MouseRight` and its release as
`Up`, in one ordered stream with the pointer's own events (2421, done),
and `Pointer::frame_after` (`crates/ui/src/input/pointer.rs`) is handed
the frame's events.

## Nick input

None.

## Scope

**In:**
- `PointerInput::secondary_clicked: Option<Hit>`: on the release of the
  right button, the hit area its press began on, if the release is over
  the same widget's same item. The rule is `clicked`'s. `PointerInput` is
  `#[non_exhaustive]`, so it is additive.
- The primary button's press and the secondary's are apart: neither
  changes the other's `clicked`, `repeats`, `double_clicked`, `down_at` or
  `held`.
- A focus loss forgets a held secondary press, as it does the primary's.
- The keymap is untouched: a game that binds `MouseRight` to an action
  still hears it, and a screen that reads both decides which it uses.
- Session records need nothing: they hold the events.
- An ADR amending ADR-0213 §1: the right button is a key, and also the
  pointer's secondary click.
- The book's `actions.md` (its part on the mouse's buttons), its
  `PopupMenu` paragraph in `games-and-screens.md` (open at
  `secondary_clicked`), and the `shuyi-input` skill.

**Out (do not do):**
- **Shift, Ctrl or Alt as fields of the pointer.** ADR-0213 refused that:
  a screen would name a key, and the player couldn't move it. A
  shift-click is an action bound to `Shift` in the keymap and read from
  `PointerInput::held`. The docs say so beside the new field.
- The middle and side buttons as clicks.
- A long press as a secondary click: 2416 gives a long press.
- Ctrl-click on macOS.
- A script's right click (3472).

## Implementation steps

1. Read ADR-0134, ADR-0213 and `crates/ui/src/input/pointer.rs` with its
   tests.
2. Keep a second, smaller press in `Pointer` (its hit area), filled by the
   two key events in `frame_after`, dropped with no pointer in the frame at
   the press.
3. The field, its doc with a snippet, and `Pointer::forget`'s case.
4. Tests, the ADR, the docs.

## Acceptance criteria

- [x] `Harness::right_click` on an entry gives `secondary_clicked` that
      entry's hit on the frame of the release, and `clicked` stays `None`.
- [x] A right press on one row let go on another gives `None`, and so does
      one let go outside the frame.
- [x] A press and a release in one frame still give the click.
- [x] A middle click gives neither.
- [x] A primary press held during a whole right click still ends in its own
      `clicked`, with the repeats it has today.
- [x] A screen that declares no action opens a `PopupMenu` with a right
      click (a Harness test).
- [x] A game that binds `Cancel` to `MouseRight` still cancels.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Pointer` over each case above.
- Property: taking the right button's events out of any script changes no
  other field of `PointerInput`.
- Integration: the Harness tests.

## Completion notes

`PointerInput::secondary_clicked` is read by `Pointer::frame_after` from
`Down` and `Up` of `Key::MouseRight`, with a press of its own beside the
primary's (ADR-0274, amending ADR-0213 §1). The book's `actions.md` and
`games-and-screens.md`, the `shuyi-input` skill and the doc of
`Harness::right_click` say so. No guide changes: no direction, module or
move is added.

Deviations:

- `PointerInput::held` is the primary press's alone, as the Scope's "apart"
  asks. So the docs say a shift-click is read from it, and a modifier with a
  secondary click from the frame's held actions.
- A frame whose pointer has left still answers when it has a secondary
  click, as a tap's frame keeps its `clicked`. The property test names that
  one case.
- The backend changes after all: a right press whose release `shuyi-app`
  makes up on a focus loss would count as a click, so it sends
  `PointerLeft` before that release.
- `pointer.rs` joins `shuyi.ron`'s `key_files`: reading the right button's
  events is part of the key pipeline, and the gesture it gives names no key.

Behaviour: shuyi-ui: a frame with a secondary click whose pointer has left answers a `PointerInput` from `Pointer`, where it answered none.

Behaviour: shuyi-app: a window that loses focus with the right button held sends `PointerLeft` before the key's release, so that release is no click.

Follow-ups: none
