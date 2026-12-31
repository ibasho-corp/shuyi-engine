---
id: "2438"
title: "A game says it takes no pointer: clicks then do nothing, end no 'press any key', and show no hand"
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

# 2438 — A game says it takes no pointer: clicks then do nothing, end no 'press any key', and show no hand

## Context

A request from a game on the engine.

1. **The game's ask:** a row of its friction list, from its pin move past
   the pointer work of 2415. No game ticket waits on this.
2. **The job in one sentence:** a game played with keys or a controller
   says so once, and a mouse click then does nothing in it.
3. **The friction numbers:** an estimate of 10 lines, 8 measured (0.8×),
   all of them a workaround that undoes the click. Outcome 4: accepted in
   the game until the engine has the generic form.
4. **The generic shape:** `Game::step` (`crates/ui/src/game.rs`, about
   line 776) ends the wait of "press any key" (`KeyPrompt::Waiting`) on
   `RawInputEvent::PointerDown`, and since 2415 the other mouse buttons
   arrive as key chords. The engine's own screens record hits and ask for
   the hand. A game whose own screens take no click can't switch that off,
   so a click starts the game and then nothing else answers it.
5. **An example from another genre:** a rhythm game or a roguelike played
   on the keys alone.

ADR-0246 is the pattern: a statement on the game's data
(`GameData::takes_controller`, `BasicGame::no_controller`), read by the
engine at run time.

## Nick input

None.

## Scope

**In:**
- `GameData::takes_pointer(&self) -> bool`, `true` by default
  (`crates/ui/src/ctx.rs`), with `BasicData::no_pointer()` and
  `BasicGame::no_pointer()` for a game on the short path.
- Under it, `Game` leaves out every pointer event before anything reads
  it: moves, presses, releases, the wheel, and the mouse buttons that
  arrive as chords. So no wait ends, no hit is found, no hand is shown and
  the engine's screens show no mark that is only for the pointer.
- **A platform with a touch screen and no keyboard or buttons** can't be
  played then: `shuyi check --target` refuses such a target for this game
  with a `FitRule` of its own, unless the target has a keyboard or a table
  of buttons.
- **Either order with 2432** (a game played with the pointer alone): if
  2432 is done, a game that says both is refused by `check`, with a message
  naming the two statements; if not, nothing to do (2432 adds that
  refusal).
- An amendment of ADR-0134 §7 and ADR-0246: the third statement of this
  kind.
- Additive: a provided method and two builders. No dependency. The game's
  PR that moves the pin follows this one.

**Out (do not do):**
- Hiding the system's cursor over the window: a game sets that already.
- A modifier key alone (Shift, Ctrl) ending "press any key": it is a key
  press, and stays one. A game that minds reads the chord.
- The Playdate, which has no pointer.

## Implementation steps

1. Add the method and the builders, as 2429 added `takes_controller`.
2. Drop the events at the top of `Game::step`, in one place.
3. Teach `GameControls` the statement, and add the rule to `fit`.
4. The ADR notes, the `shuyi-input` skill and the book's input chapter.

## Acceptance criteria

- [x] With `no_pointer()`, a left, right and middle click on a "press any key" screen each leave it waiting, and a key ends it.
- [x] With `no_pointer()`, a click on an engine menu's row picks nothing, and no frame asks for the hand.
- [x] Without the statement every existing test and snapshot passes unchanged.
- [x] `check --target` on a touch-only target fails for such a game, by the new rule, and passes on the desktop.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the events left out, one of each kind; the fit rule.
- Integration: a harness run of a toy game with and without the statement.

## Completion notes

- `GameData::takes_pointer`, `BasicData::no_pointer` and
  `BasicGame::no_pointer`. `Game` filters the pointer's events at the
  start of a frame's update, mouse-button keys included.
- `GameControls::with_pointer(false)` and `FitRule::TouchOnly`: a
  touch screen with no keyboard and no table of buttons. No problem code
  of its own (ADR-0288). A game that takes no controller either is still
  refused by `NoKeyboard` first.
- The engine's screens draw no mark that only the pointer uses, so no
  screen changed.
- The ADR notes are a new ADR, 0288: an accepted ADR isn't edited.
- 2432 is open, so it adds the refusal of a game that says both.
- Guides: none changed, no direction, module or move is added.
- A hit area is still recorded in such a game; nothing reads it.


Follow-ups: none
