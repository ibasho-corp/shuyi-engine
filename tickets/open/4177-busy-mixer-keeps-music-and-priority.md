---
id: "4177"
title: "However many sound effects play, music and voice lines find a mixer voice, and the least important effect is dropped, not the newest"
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

# 4177 — A busy mixer keeps the music, the voice and the important sounds

## Context

From the audit of 2026-12-22 (findings src-045.0 and th-audio.1, found
apart). Read from the code, not reproduced. It takes 32 sounds at once,
so a small game seldom meets it; an action game's explosions do (two
seconds each, 16 a second).

[ADR-0139](../../docs/adr/0139-cue-rules-decided-once-in-app-before-every-backend.md)
§4 says of a backend's own voice maximum: "the rules admit no more than it
has, and it never drops or steals a sound on its own".
`docs/platform-backends.md` (*Stop one copy alone*) promises the same to
backend writers. The in-house backend breaks it in four ways:

1. **No limit by default.** A manifest's `max_voices` is optional, and
   without it `Cues::make_room` (`crates/platform/src/audio/cues.rs` line
   327) applies none. The mixer has `VOICES = 32`
   (`crates/app/src/audio/in_house.rs` line 56). The 33rd play gets `Full`
   and is skipped with a log line, whatever its `priority`: an alarm at
   255 loses to 32 footsteps. The rules have already counted it, so the
   Harness and `run` list a sound no player heard.
2. **Music and voice lines take from the same 32.**
   `Remote::free_voice` (`crates/sound/src/mix/queue.rs` line 402) gives
   the first free voice to `play` and `play_stream` alike. With all busy,
   `start_stream` says "no voice is free" and `Backend::play` answers
   `None`. `Player::music` and `Player::poll`
   (`crates/platform/src/audio/player.rs` lines 1011–1025 and 1094–1101)
   still set `started_at`, and `reached(&None)` answers `Some(true)`, so
   the clock runs on a silent track that nothing starts again.
3. **Handled loops, music and voices use voices the rules don't count**,
   so a manifest with `max_voices: 32` still runs out.
4. **A cut makes no room in time.** `Cues::cut` sends `StopCopy` and the
   new play in one held frame. The `Remote` marks a voice free only when
   the audio thread has reported it ended, so with all 32 busy the old
   copy stops and the new play is refused too.

2378 (done) wrote the limit and left `VOICES` at 32 (its notes, *From
3031*): it checked the rules against the manifest, never against the
mixer's own size, so nothing failed.

## Nick input

None.

## Scope

**In:**

- **A limit always holds.** `pub const MOST_COPIES: u16 = 32` in
  `shuyi_assets::audio`: the most copies of all cues at once.
  `Cues::make_room` uses the smaller of it and the manifest's
  `max_voices`. The manifest check refuses a `max_voices` over it, at its
  line, as it refuses 0: "max_voices is 48: at most 32 copies sound at
  once". Search the game for `max_voices` first, and say in the notes what
  was found.
- **Voices of their own for streams.** `mix::Config` (it is
  `#[non_exhaustive]`) gains `stream_voices: usize`, 0 by default, and
  `with_stream_voices(n)`: the mixer has `voices` for sounds and `n` more
  that only `play_stream` takes. With 0, both share, as today.
  `Remote::play`, `Remote::play_stream`, `Mixer::play` and
  `Mixer::play_stream` each look in their own part. `in_house.rs` asks for
  `STREAMS` (6), so a track that has a stream slot has a voice.
- **Room for what the rules don't count.** The in-house backend's voices
  for sounds go from 32 to 64: 32 counted copies, and 32 for handled
  loops, copies of unknown length, and voices stopped and not reported
  yet. An idle voice costs one branch a block. A `const` assertion holds
  it to at least twice `MOST_COPIES`.
- **The sound gate's scenario.** `voices_full`
  (`tools/sound-parity/scenarios.ron` line 121) plays 32 copies and holds
  that a 33rd is refused. Make it 64 copies at 0.025, so the levels it
  expects stay (64 × 0.025 = 32 × 0.05), and change its comment and
  `tools/sound-parity/README.md`'s line.
- **An ADR** (`write-adr`) amending ADR-0139 §4: the limit that holds
  without a manifest's, and what a backend must have beyond it.
- **Docs:** `docs/formats.md` (*Copies and voices*: what leaving
  `max_voices` out means now), `docs/platform-backends.md`, and
  `docs/targets/playdate.md`: the Playdate has eight sample players and
  still needs `max_voices: 8`.
- **From 3373 (done):** `Remote::reserve_voice`, which `Remote::play` and
  `Remote::play_stream` are built on, takes which part of the voices it
  reserves from (a sound's or a stream's), and the outbox's bound (`MOST`
  in `in_house/outbox.rs`) counts both parts.
- **Either order with 4178:** if 4178 is done, the test of a cut runs with
  the cut voices still in their ramp; if not, nothing to do.
- **Either order with 3017:** if 3017 is done, `make_room` takes the
  smallest of `max_voices`, the target's `channels` and `MOST_COPIES`; if
  not, nothing to do (3017 keeps the target's limit in its smaller-of).

- **Either order with 4635** (a looped cue that streams): if 4635 is done,
  such a cue plays on a voice for streams and isn't counted among the
  copies; if not, nothing to do (4635 takes one of those voices).

**Out (do not do):**

- A start while the command ring or the boxes are full: 3373 (done) keeps
  it.
- `STREAMS`, `COMMANDS`, `JOBS`, `SOUNDS`.
- Counting handled sounds: the game stops those itself (ADR-0055).

## Implementation steps

1. The tests of the criteria, which fail on today's code.
2. `shuyi-sound`: `Config::with_stream_voices` and the two searches.
   `Config::voices` keeps its meaning.
3. `MOST_COPIES`, `make_room`, the manifest check.
4. `in_house.rs`: the constants, `sides`, the comment at line 55. The two
   tests written against `VOICES` (`in_house/tests.rs` lines 166 and
   1093), and `KEPT` (`in_house/outbox.rs`), which follows the new total.
5. The scenario, the ADR and the docs.

## Acceptance criteria

- [ ] Through `Player` and `Cues` on the in-house backend's test side,
      with no `max_voices`: 40 copies of priority 10, a track and three
      handled loops, then a cue of priority 255. It is heard, exactly one
      `Cut` of a priority-10 copy is reported for it, and `backend.said`
      is empty.
- [ ] With the sounds' voices all busy, a track and a voice clip start and
      are in the mix.
- [ ] With `max_voices: 32` full, a play that cuts a copy is heard in the
      same frame's block.
- [ ] A manifest with `max_voices: 33` is refused at its line; one built
      in code is held to 32.
- [ ] Guard (AGENTS.md rule 14): a property over random plays of measured
      copies, with callbacks running, that counted copies never pass
      `MOST_COPIES` and the backend never says "no voice is free"; and the
      `const` assertion.
- [ ] `mix_golden` and the mixer's parity cells are unchanged.
- [ ] `Behaviour:` lines for shuyi-platform (past 32 copies a play is
      dropped or cuts one, by priority, in the Harness too) and
      shuyi-assets (a `max_voices` over 32 is refused).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the two parts of the voices, in `Mixer` and in `Remote`; the
  manifest check; `make_room` with no `max_voices`.
- Property: the guard above; `cues/tests.rs` line 729's, which now takes
  `MOST_COPIES` where it takes `usize::MAX`.
- Integration: `in_house/tests.rs`, the first three criteria; the sound
  gate's `voices_full`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
