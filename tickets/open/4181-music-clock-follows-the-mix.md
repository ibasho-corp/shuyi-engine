---
id: "4181"
title: "The music clock follows the frames the mixer really played, so a slow frame on the web doesn't leave it ahead of the music"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4181 — The music clock follows the frames the mixer really played

## Context

From the audit of 2026-12-22 (finding th-audio.2). Worked out from the
code, not recorded: step 1 proves it or ends the ticket.

`Player::music_playing` (`crates/platform/src/audio/player.rs` line 794)
answers the wall clock less the track's start. Since 3369 (done) the start
waits for `Backend::reached`. After that nothing corrects it. The mixer
does the opposite: an underrun "delays a stream, and loses and repeats
nothing" (`crates/sound/src/mix/stream.rs` line 11). So whenever the mix
stands still, the clock runs ahead of what is heard and stays ahead for as
long as the track plays.

- **On the web** the mix runs on the page's thread, when the worklet asks
  (`top_up`, `crates/cli/web/sound.js` line 169), and the worklet holds 4
  to 16 blocks of 256 frames: 23 to 93 ms at 44.1 kHz. A page blocked for
  300 ms, as while a level loads, plays the track 207 to 277 ms later from
  then on (300 less 93, and less 23). The errors of several such frames
  add up.
- **On the desktop** it is rarer: a feeder's ring that runs dry, and the
  half second to two seconds before the output notices a stream that
  stopped calling back. While there is no stream at all the mix goes on at
  the clock's rate (`Quiet`, `crates/sound-out/src/system.rs` line 1003),
  so a lost device mostly keeps the clock true.

What reads the clock: `Ctx::music_clock`, cinematics timed to a cue, and
the beats 2365 plans (parked). At 120 beats a minute a beat is 500 ms, so
one such frame puts a game about half a beat out.

3369 fixed the clock's start and not its running, so this is the rest of
the same class: a clock that counts time nobody heard.

## Nick input

None.

## Scope

**In:**

- **The mixer counts, for each voice, the output frames it mixed**: the
  frames of `Voice::mix` that weren't an underrun. The count goes to the
  `Remote` through a fixed array shared by both ends, one pair of
  `AtomicU32` a voice (its generation and its frames), written in
  `Inbox::apply_with`'s last loop. No lock, no allocation, no
  compare-and-swap. It stops at `u32::MAX`, a day at 48 kHz.
  `Remote::played_frames(voice) -> Option<u64>`: `None` for a voice whose
  place has another tenant.
- **`player::Backend::played(&mut self, playing) -> Option<f64>`**, a
  provided method (ADR-0063 §3): the seconds of the output `playing` has
  sounded for, `None` by default. The in-house backend answers the frames
  over the mix's rate. The other backends keep today's clock.
- **The player corrects a clock that runs ahead**, for each playing track
  and for the voice clip, once a frame after `hold_unheard`:
  - `ahead` is the clock's seconds less `played`. The smallest `ahead` of
    the last 10 frames counts, because one frame's jumps by a block, and
    right after a slow frame the mix hasn't had its turn yet.
  - Under 50 ms nothing is done. The web's lead alone moves by 23 ms (from
    8 blocks to 4) as it settles, and a block is 6 ms.
  - Past it, the clock stands still (`started_at` moves on with the frame)
    until the difference is made up. It never goes back.
- **An ADR** (`write-adr`) amending ADR-0063 §6: the clock is still the
  player's, corrected by what the backend says it played.
- **Docs:** `docs/platform-backends.md` (the provided methods).
- **Either order with 3389:** if 3389 is done and sends music far ahead of
  what is heard, `played` leaves out what the worklet hasn't played yet;
  if not, nothing to do (3389 keeps `played` true to what is heard).
- **Either order with 3381:** if 3381 is done, its model gains a backend
  whose `played` falls behind; if not, nothing to do (3381's backend
  answers `None`, and its properties hold as written).

**Out (do not do):**

- The gap itself, that the music stops during a slow frame (3389 does it).
- A position reported for each handle in the scene (2296 does it).
- Counted copies and handled sounds: an effect is in memory, and nothing
  reads its clock but the end of its count.

## Implementation steps

1. **Prove it first, in two tests.** (a) Extend
   `a_track_run_dry_by_a_burst_of_the_mix_is_heard_again`
   (`crates/app/src/audio/in_house/tests.rs` line 204) through `Player`:
   run the ring dry and compare `music_playing` with the frames mixed. (b)
   In a browser, with `tools/web-check`: play a track, block the page's
   thread for 300 ms, and compare the clock with the worklet's `played`
   count over the next second. If (b) shows under 50 ms, write the numbers
   in the notes, keep (a)'s test for what holds, and close.
2. The mixer's count and `Remote::played_frames`.
3. `Backend::played`, in-house.
4. The player's correction, on the `Fake` backend.
5. The ADR and the docs.

## Acceptance criteria

- [ ] The notes give the clock's error after a 300 ms block of the page,
      before and after.
- [ ] On the in-house test side: after an underrun of 300 ms, the clock is
      within 50 ms of the frames mixed once 10 frames and the difference
      have passed.
- [ ] `music_playing` never goes back, over random frame times and stalls
      (a property).
- [ ] With no stall, `music_playing` is what it was, to the bit: a backend
      whose `played` is never more than 50 ms behind changes no
      `started_at`.
- [ ] A pause and a resume are no stall: a held track isn't corrected.
- [ ] `mix_golden` is unchanged and `mix_alloc.rs` finds no allocation.
- [ ] Guard (AGENTS.md rule 14): the property, and the browser check in CI
      beside `tools/web-check`'s others.
- [ ] `Behaviour:` line for shuyi-platform: the music clock waits for music
      that fell behind.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the count over an underrun, a pause and a voice's next tenant; the
  50 ms threshold on both sides.
- Property: the clock never goes back and ends within the threshold.
- Browser: the blocked page.

## Completion notes

*(Filled in by the session that completes the ticket.)*
