# ADR-0285: A frame cap for a window without focus, beside the player's and under its serial

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 4627 (this), 3043 (the player's Mute in background),
  3345 (a resting game)
- **Amends:** ADR-0077 §1 (`Background` has a frame cap, and `()` sets one); ADR-0050 (the cap applied may be the background's, under the player's serial)
- **Governs:** `crates/ui/src/settings.rs`, `crates/platform/src/app.rs`,
  `crates/app/src/pacing.rs`, `crates/app/src/pacing/web.rs`

## Context

ADR-0077's policy says whether a game pauses or mutes without the focus,
not how many frames it shows: a paused game drew 60 a second too. A game
left open beside other work all day (the request from the game Tarrowby
Idle) heats the machine for nothing. The player's cap (ADR-0050) is saved
and confirmed by a serial, so previewing a lower one on focus loss, the
game's workaround, moves state that is the player's.

## Decision

1. `Background` gains `frame_cap: Option<FrameCap>` and
   `with_frame_cap(cap)`. `None` is as before. `()`'s
   `GameSettings::BACKGROUND` sets 30 frames a second; the trait's default
   stays `KEEP_RUNNING`.
2. `App` owns when it holds: `Frame::background_cap` is the policy's cap on
   each game frame while the window has no focus, else `None`. A card's
   and the errors' frames carry none, so a load isn't slowed.
3. A backend that paces applies the lower of the two (`Off` is no limit),
   and keeps the player's serial: a game's request stays `Applied`. When
   the field is `None` again the next frame is due at once.
4. The report says so: `Pacing::background` is true where the cap applied
   is the background's in place of the player's. It is read with a default,
   so a session record written before it loads.
5. Steps follow the time, as at any cap. A resting rate (3345) joins as a
   third input to the same lower-of.

## Consequences

- A game on the short path, with no policy of its own, shows 30 frames a
  second without the focus. A policy given with `BasicGame::background`
  replaces `()`'s whole, the cap included.
- On the web the focus's return is heard in the next frame that runs, so up
  to one background period passes before the full rate.
- A backend without focus (the Playdate) never sees a cap here.

## Alternatives considered

- **The backend reads its own focus and the game's policy** — `App` owns
  the policy (`set_background` changes it) and the focus; each backend would
  repeat the rule.
- **Put the lower cap in `Frame::frame_cap`** — the report couldn't say
  which cap it is, and every backend would lose the player's.
- **A new serial as the focus goes and comes** — a game waiting for its own
  request would be told it was superseded.
