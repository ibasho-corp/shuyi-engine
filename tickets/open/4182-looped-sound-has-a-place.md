---
id: "4182"
title: "A looped sound has a place: a waterfall or an engine's hum fades and pans as it or the listener moves"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2363"]
nick_input: none
completed:
---

# 4182 — A looped sound has a place

## Context

From the audit of 2026-12-22 (finding tick-008.1). 2363 gives a one-shot
sound a place, with its gain and pan fixed at the moment it plays. Its Out
leaves "a looped sound that moves with a thing (a waterfall, an engine's
hum)" to "a follow-up ticket after 2344, written when a game asks". 2344
is done, and nobody wrote it: 2387 and 2381 point back at that line, and a
search of `tickets/open` for `waterfall` finds only it.

No game has asked. The reason to write it now is parity
([decision of 2026-11-28](../../docs/decisions.md#2026-11-28-parity-with-the-other-engines-the-tiers-and-the-north-star)):
in the engines 2363's Context lists, a source that plays follows its
place. Here a game sets `set_sound_volume` itself each frame, and can't
pan a playing sound at all.

What it builds on: handles and their fades
(`crates/ui/src/audio/handles.rs`, ADR-0055), 2363's `SoundAt`,
`Listener`, `spatial_mix`, `pan_gains`, the cue's `Falloff` and
`Backend::set_pan`, and the mixer's `Remote::set_balance`
(`crates/sound/src/mix/queue.rs` line 474), which nothing calls yet.

An example outside tactics: a top-down town whose fountain grows louder as
the player walks up, and moves from the left ear to the right as they pass.

## Nick input

None.

## Scope

**In** (where 2363 shipped another name, the shipped one wins):

- **The queue:** `AudioQueue::start_sound_from(cue, at: SoundAt) ->
  SoundId` and `set_sound_place(id, at)`. The `Handle` keeps the place.
  `set_sound_place` on a handle started without one gives it one; on an
  unknown or stopped id it does nothing.
- **The distance's gain and pan are kept apart from the handle's own
  volume and fade.** What is sent is their product. So a fade from
  `stop_sound` goes on falling while the listener walks, and
  `set_sound_volume`, which a fading sound ignores, keeps its meaning.
- **`Game::collect_audio`** resolves each placed handle once a frame with
  `spatial_mix`, the cue's falloff and the frame's listener, before the
  fades are sent. It sends a `SoundVolume` only when the gain or the pan
  changed. `AudioRequest::SoundVolume` and `SoundRequest::Volume` gain
  `pan: f32`, as 2363's `PlaySound` has.
  - At or past `silent` the loop plays on at volume 0, so it comes back in
    step.
  - In a frame with no listener the last mix holds. A cue with no falloff
    plays centred at its own volume.
- **The device:** the player keeps each handled sound's pan and hands it
  to the backend with 2363's `set_pan`, now for a sound that plays, and
  only when it changed.
  - In-house: a `Kept` command for the balance, whose replacing rule is
    the volume's, sent through `deliver`
    (`every_command_to_a_voice_goes_through_what_keeps_it` counts
    `remote.set_balance(` and expects 0: it becomes 1). The balance moves
    over `VOLUME_RAMP_MS` in `shuyi-sound`'s voice, so a moving source
    doesn't crackle.
  - The Playdate: `sample_player_set_volume` writes one volume to both
    sides, so each slot keeps its pan and every volume change goes out
    through `pan_gains`.
- **The Harness and the contract** show a placed loop's volume and pan as
  2363 has them show a play's.
- **An ADR** (`write-adr`) extending 2363's and ADR-0055.
- **Either order with 2387:** if 2387 is done, a placed loop is heard for
  the listener that hears it loudest, as its plays are, and it changes
  listener only when another is louder for that frame; if not, there is
  one listener here (2387 resolves placed loops too).

**Out (do not do):**

- Doppler, a filter by distance, a muffle (4145 does it).
- 3D places (3167 does it).
- Music and voice clips: they stay centred, as in 2363.
- Which side a looped sound is on, in captions (2381 leaves it out).
- Stopping a loop that is far away to save a voice.

**Estimated size:** about 900 lines (code 350, tests 450, docs 100).

## Implementation steps

1. Read 2363's completion notes and what it shipped, then `handles.rs`,
   `Game::collect_audio` and `kept.rs`.
2. The queue and the resolution, with the Harness test.
3. The request's `pan`, the player, then the in-house balance with its
   ramp, then the Playdate.
4. Point 2387's and 2381's Out lines that name 2363 for this at what
   landed. The ADR and the docs (the page 2363 wrote).

## Acceptance criteria

- [ ] A Harness test: a listener walks past a loop from left to right. Its
      gain rises, then falls; its pan goes from above 0 to below 0; a
      frame in which nothing moved sends no request.
- [ ] A loop past `silent` is at volume 0, still live, and back at the
      right gain when the listener returns.
- [ ] A loop stopped with a 500 ms fade while the listener walks towards
      it never gets louder than its fade times its distance's gain, and
      ends on time.
- [ ] On the in-house test side, a pan from full left to full right over
      the ramp steps by no more than the ramp's step, and ends exactly on
      the new balance.
- [ ] The Playdate's fake gets the left and right volumes `pan_gains`
      gives, after a volume change too.
- [ ] `docs/ROADMAP.md`'s row and 2363's Out line name this ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the product of volume, fade and distance; `set_sound_place` on a
  plain, a fading and a stopped handle; the balance's ramp.
- Property: over random walks, a request is sent exactly when the mix
  changed, and the last one sent is `spatial_mix`'s for that frame.
- Integration: the Harness test; the in-house and the Playdate's sides.

## Completion notes

*(Filled in by the session that completes the ticket.)*
