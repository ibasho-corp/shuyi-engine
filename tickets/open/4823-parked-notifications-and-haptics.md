---
id: "4823"
title: "Parked: A game asks the system for a notification at a later time and for a light tap of the phone's motor, and permission is asked at the first use"
type: feature
milestone: "Parked: export targets"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["4818", "4822"]
nick_input: none
completed:
---

# 4823 — A game asks the system for a notification at a later time and for a light tap of the phone's motor, and permission is asked at the first use

> **Parked**: phones are parked (`docs/decisions.md`, D-2026-11-08.8 and
> D-2026-11-28.29). Nick asked for this ticket to be written, not started.
> Whoever unparks it, on his word, sets `status: todo` and drops `Parked:`
> from the title. Nothing in the release under way waits for it.

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.7): phones are in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), played with the pointer
   alone on the desktop and the web, which wants to ship on iPhone first
   and Android second. The request is this engine ticket, one of the seven
   that split 3015 (parked): 4817, 4818, 4819, 4820, 4821, 4822 and 4823.
2. **The job:** the player closes the game, and the phone tells them when
   something they are waiting for is ready.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** two services of the platform that a game asks for as
   data: a text to show after some time, and a short tap to feel. The engine
   knows neither the reason nor the words.
5. **An example from another genre:** a farming game whose crop is ripe in two
   hours; a puzzle game's tap when a piece fits.

3015 (parked) leaves a phone's vibration to its split. 2408 (parked) is about
a controller's motors, played from cues.

## Nick input

None.

## Scope

**In:**
- **Notifications:** a screen asks through `Ctx` for a notification with an id
  of its own, a title, a text and a time from now. The same id again replaces
  it. It can cancel one or all. The texts come from the language pack, in the
  player's language at that moment.
- **From now, not at:** the time is a duration. The backend adds the clock, and
  the rules read none (ADR-0002).
- **Permission at the first use:** the engine asks the system the first time
  the player turns on something that needs it, inside that press, never at the
  start. The answer (allowed, refused, not asked) reaches the game as a system
  event and as a fact it can read. After a refusal the engine doesn't ask
  again, and a game can open the system's settings page for the app.
- **Off by default:** an option row, `OptionRow::notifications()`, that a game
  adds. Turning it off cancels all.
- **Quiet while playing:** nothing shows while the app is in front, and
  starting the game takes away what is still showing.
- **The systems' limits** are in one place and documented. iOS keeps 64
  waiting notifications, so the soonest are kept. Android's come at about the
  time asked, without the permission for exact alarms, and are set again after
  the phone restarts.
- **Haptics:** three strengths, asked for as data beside the frame's sounds,
  with an option row to turn them off. A phone without them does nothing.
- **Both shells** (4817, 4822) through 4818's messages. Elsewhere the facts
  say there are none, and the option rows leave themselves out.
- **The headless backend** records each request, and a script can give the
  permission's answer, which a session record holds.
- New public types follow ADR-0039.

**Out (do not do):**
- messages from a server, and notifications on the desktop;
- a controller's motors (2408, parked);
- when a game should notify, and its words.

**Estimated size:** about 1,000 lines (code 550, tests 330, docs 120).

**Split:** past 900 lines, split off haptics into a new ticket.

## Implementation steps

1. The types, `Ctx`'s calls, the facts and the event; the headless backend.
2. The messages, then the iOS shell, then the Android one.
3. The option rows, haptics, and an example.

## Acceptance criteria

- [ ] In the harness, asking twice with one id leaves one notification, and turning the option off leaves none.
- [ ] In a script that plays the example from its start, no permission is asked before a press that needs it.
- [ ] After a refusal the game hears it, and nothing asks again.
- [ ] In a simulator and an emulator, a notification asked for one minute ahead shows with the app closed, and not with it in front.
- [ ] With 65 waiting on iOS, the 64 soonest are kept.
- [ ] On the desktop and the web both services say they are absent, and nothing else changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: replacing, cancelling, the 64 soonest; a duration to a time.
- Integration: the harness's scripts; the simulator and emulator cases above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
