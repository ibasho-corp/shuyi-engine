---
id: "2766"
title: "A message log widget: event lines with colour roles, repeats folded, a few lines on screen, and a history screen"
type: feature
milestone: "Engine: roguelikes"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 2766 — A message log widget

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`: "our next example game I want is a MUD type game, but first person and with graphics"): delve (3601–3609) needs it, after trails. It is tier 2 (`docs/decisions.md`, 2026-11-28, *the tiers*).

## Context

Found on 2026-10-22 when the backlog was checked for roguelike gaps
([ADR-0033](../../docs/adr/0033-dungeon-crawlers-a-labyrinth-of-cells-and-walls-a-view-as-plain-data-skins-from-lines-to-3d-and-a-party-of-any-size.md)
§17's bar). A roguelike tells the player what happened in a few lines
under the map ("The rat bites you. ×3"), with older lines in a history
screen. The engine's `shuyi_ui::log` is the developer's log
(ADR-0030), not the player's; 2749's battle log paces one battle's lines
and doesn't keep a history.

**Who uses it**: roguelikes, crawlers outside battle, tactics games'
battle logs, survival and colony games' event feeds, text adventures.

It builds on text by key and styled text in lines (2347, done; see
below), and the engine's text box and list cursor (done).

**From 2347 (done, ADR-0122):** a line holds a `StyledText`
(`shuyi_ui::text`), so it may hold colour roles inside it
(`TextRole::Engine`, `TextRole::Palette`), and this ticket wraps a line
over its spans, each span keeping its role (the wrapping of a
`StyledText` that 2347's Out leaves to the box that needs it); the
widget and the history screen paint with `GlyphBuffer::print_styled`.

3252 builds the talk's backlog; 2723's stays its own.

## Nick input

None.

## Open questions

- Q1 [technical] Is "a cap (a setting)" a player's option or the game's? | default: the game's, `MessageLog::with_cap`, 200 | settled by agent: Scope, *Settled*
- Q2 [technical] What is a colour role for a line? | default: `LogColor`, an engine colour or a palette name, saveable | settled by agent: Scope, *Settled*
- Q3 [technical] How does a creature's name in a line stay translatable? | default: an argument may be a text key | settled by agent: Scope, *Settled*
- Q4 [technical] Do repeats on different turns fold? | default: yes, when they are the newest line; the entry takes the newer turn | settled by agent: Scope, *Settled*
- Q5 [technical] Who says what turn it is now? | default: the log, `set_turn` | settled by agent: Scope, *Settled*

## Scope

**In:**
- **`MessageLog`** in `shuyi_ui::message_log`: lines of a text key with
  arguments (formatted through the language pack, so a log stays
  translatable), a colour role, and the turn or step it came on; a cap
  on lines kept (a setting); repeats of the same line in a row folded
  into one with a count (`×3`); serialisable, so a save keeps it if the
  game wants.
- **The widget**: the last N lines in a rectangle, newest at the
  bottom, word-wrapped (2209), lines from this turn bright and older
  ones dimmed by a role; scrolls by whole lines.
- **The history screen**: every kept line, with the list cursor's
  scroll window, pops back (ADR-0018). Actions only.
- Harness test and `frame-png` snapshots.

**Settled** (the question pass): the cap is the game's
(`MessageLog::with_cap`, 200 by default), not a player's option; a line's
colour is a `LogColor` (an engine colour or a palette name), its bright
colour without one; a placeholder's value is a number, text shown as
typed, or a text key; a line equal to the newest (key, values, colour)
folds into it, whatever its turn, and takes the new turn; the log holds
the current turn (`set_turn`).

**Out (do not do):**
- 2749's paced battle log (it may later push its lines here too);
- speech bubbles in the world;
- 2723's visual novel backlog.

## Implementation steps

1. `MessageLog` and folding.
2. The widget and the history screen.
3. Tests and snapshots.

## Acceptance criteria

- [ ] Repeats fold with a count; a different line between them breaks
      the fold (tests).
- [ ] The log keeps at most its cap.
- [ ] A Harness test opens the history and scrolls to the oldest line.
- [ ] `frame-png` snapshots of the widget and the screen.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: folding, the cap, formatting by key.
- Integration: the Harness test.
- Snapshot: widget and screen.

## Progress

- Code and tests of steps 1-3 are in `shuyi-ui` (`message_log`,
  `widgets::LogBox`, `screens::log_history`, `text/wrap.rs`); next: the
  `frame-png` pictures, the book and skill, the gates.
- Shared files, for the runs with no live worker or waiting on a merge
  (2323, 3811, 3848; 4630, 2247, 2152, 2314, 2437):
  `crates/ui/src/{lib,widgets,screens,text}.rs`,
  `crates/ui/src/toy/en.ron` (new `log.*` and `toy.log.*` keys),
  `crates/ui/src/frame/color.rs` (serde derives on `EngineColor`),
  `crates/ui/tests/it/main.rs` (one `mod` line), `skills/shuyi-screen`,
  `site/content/learn/book/games-and-screens.md`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
