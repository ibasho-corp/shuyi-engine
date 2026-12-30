---
id: "4640"
title: "A game may open in fullscreen the first time it is started"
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

# 4640 — A game may open in fullscreen the first time it is started

## Context

A request from a game on the engine.

1. **The game ticket:** game#0903. It is not a blocker of this one. Whether
   that game uses it is a question it asks its owner itself.
2. **The job in one sentence:** the first start fills the screen, so no
   row is hidden on a small laptop and the game isn't a stamp on a large
   monitor.
3. **No friction review:** a missing feature. Worked out, not seen: a
   window of about 1336 × 799 with its frame doesn't fit a 1366 × 768
   laptop.
4. **The generic shape:** `conf_from` (`crates/app/src/window.rs`) opens
   the window as its record says, and with no record always as a window.
   `Window` has nothing for a game to say otherwise.
5. **An example from another genre:** any action game or visual novel sold
   on a store, where fullscreen is what players expect.

## Nick input

None.

## Scope

**In:**
- `Window::with_fullscreen(bool)`, usable in a `const`, `false` by
  default: how the window opens when it has no record of the last time.
- **A record wins.** After the first run the window opens as the player
  left it. A record that can't be read counts as none.
- **The settings agree.** The player's fullscreen setting starts at what
  the window opened as, so the options screen tells the truth, and the
  first press of the row turns it off.
- Leaving fullscreen the first time gives the size the game asks for,
  centred.
- Never in a capture run, a test's window or `open_window`.
- **Linux keeps a window** and logs one line at the debug level: under X11
  the window library can't leave fullscreen again. The doc comment says it.
- On the web and the Playdate it does nothing.
- Additive: a field and a builder on a `#[non_exhaustive]` type. No
  dependency. The game's PR that moves the pin follows this one.

**Out (do not do):**
- Which monitor it fills: the main one, as 4616 says.
- A first window sized to the screen, and leaving fullscreen on Linux:
  3328.
- Opening every new game in fullscreen: a game asks for it.

## Implementation steps

1. The field and `conf_from`, with the platform's exception as an
   argument, so it is tested on any machine.
2. The setting's first value, from what `Opened` says.
3. `docs/platform-backends.md` (*The window and the cursor*), the
   `shuyi-ship` skill and the book.

## Acceptance criteria

- [x] `conf_from` with the flag and no record opens fullscreen; with a record that says windowed, windowed; with a damaged record, fullscreen and the warning.
- [x] With the platform given as Linux it opens windowed.
- [x] After such a start the settings say fullscreen, and one toggle gives a window of the size the game asked for.
- [x] A capture run with the flag gives the same pictures as without it.
- [x] Without the flag every existing test passes unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases of `conf_from`, and the setting's first value.

## Completion notes

`Window::fullscreen` and `Window::with_fullscreen`, `conf_from` taking what
the system may do with the wish (`Unrecorded`), and the mode the window
opened in handed to the game as `PlatformFacts::opens_fullscreen`, which
the Fullscreen setting starts at where none is saved.

Deviations:

- The setting's first value goes through a new platform fact, not a new
  `Setup` field: the facts are already noted in a session record, so a
  replay starts the setting as the recorded run did.
- A saved setting still wins over the window's mode, as before.
- The existing `conf_from` tests gained the new argument; none changed
  what it expects.
- Not tried in a real window: the cases are unit tests. A capture run is
  checked by `conf_from` answering windowed for it, not by comparing
  pictures.

Behaviour: shuyi-ui, shuyi-app: with no fullscreen setting saved, the setting now starts at the mode the window opened in, so a window its record opens fullscreen stays so instead of turning windowed at the game's first frame.

Skills: the `shuyi-ship` skill names `with_fullscreen`.

Game: game#0903

Coordinated: told 3852, 4132, 4162, 4627, 4628, 4632 and 4637 before the first edit; 2323, 3254, 3811 and 3848 not told (no live worker or finished).

Coordinated: 4162 and 4132 (they also edit `games-and-screens.md`, other paragraphs; the second to land merges).

Coordinated: 4627 and 4632 (they edit other sections of `docs/platform-backends.md`), 4637 (other parts of `lib.rs` and `ctx.rs`); 3852 (no shared file).

Follow-ups: none (leaving fullscreen on Linux is 3328, which now says so).
