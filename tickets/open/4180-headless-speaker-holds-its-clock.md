---
id: "4180"
title: "The headless Speaker holds its music and voice clocks through a suspend, as every real backend does"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4180 — The headless Speaker holds its clocks through a suspend

## Context

From the audit of 2026-12-22 (finding adr-002.1). Read from the code, not
run.

[ADR-0056](../../docs/adr/0056-sounds-paused-under-a-menu-by-the-screen-that-paused-the-audio-held-on-suspend-and-a-mute-where-a-backend-cant-pause.md)
§5 said `shuyi-app` mutes its sounds on a suspend, as quad-snd couldn't
pause, and §6 had the headless `Speaker` do as `shuyi-app` does: "its
music clock runs on while suspended". quad-snd left the engine on
2026-12-22 (3079, ADR-0252). Both backends that remain pause for real:
`InHouse::pause` (`crates/app/src/audio/in_house.rs` line 1421) and the
Playdate's (`crates/playdate/src/audio.rs` line 330) return `Ok`, and
`Player` then holds the track's clock (`held_at`, `release_clocks`).

The `Speaker` (`crates/platform/src/headless.rs`) still says "Like
`shuyi-app`, it mutes rather than pauses" (line 173), and its `suspend`
only sets a flag (line 416). So a track started at 0 s, with a suspend at
2 s and a resume at 12 s, is at 12 s in the Harness and at 2 s in the
window and on the Playdate. A test of a screen that keeps time with the
music across a suspend checks something no player gets, and
`the_speaker_pauses_what_plays_and_mutes_on_suspend_with_its_clock_running`
(`headless/tests.rs` line 193) pins the wrong answer.

3031 (done) made the desktop pause and changed neither the `Speaker` nor
the ADR. No test compares the two, which is how it drifted.

## Nick input

None.

## Scope

**In:**

- **The `Speaker` holds.** It keeps the last frame's time (`now`, set in
  `play`). `suspend` keeps it in `held_at: Option<Millis>` if it isn't
  suspended already. While that is set, `music_playing` and
  `voice_playing` answer as of it. The first `play` after `resume` takes
  it and moves the track's and the voice clip's starts on by the time
  held, as `Player::release_clocks` does. `App` reads both clocks before
  it calls `play` in the first frame back, so the order matters.
- **A session record's answers** (`recorded`) stay as they are.
- **A parity test:** one script of music, a voice clip, a suspend and a
  resume through the `Speaker` and through `Player` over its tests'
  backend that pauses, comparing `music_playing` and `voice_playing` at
  each frame.
- **An ADR** (`write-adr`) amending ADR-0056 §5 and §6: `shuyi-app`
  pauses, and so does the `Speaker`. The mute of §4 stays the rule for a
  backend that can't pause.
- **Docs:** the `Speaker`'s doc comment, and `docs/platform-backends.md`'s
  "`shuyi-app` pauses, and the headless `Speaker` mutes" (*Holding a
  sound*).
- **Either order with 2393:** if 2393 is done, each track its `Speaker`
  keeps is held and moved on; if not, the one `started` track is, and 2393
  keeps the hold on each of its tracks.

**Out (do not do):**

- Making `pause` and `resume` required methods, or removing the mute:
  ADR-0063 rejected "Required `pause` for all", and parked backends (3024,
  3027) are planned on the provided methods.
- A game paused by a lost focus (3358 does it).
- A load delay that stops counting while suspended: a real load goes on.

## Implementation steps

1. The parity test, which fails on today's code.
2. The `Speaker`, and its unit test's new expectation and name.
3. The ADR and the docs.

## Acceptance criteria

- [ ] A track started at 0 s, suspended at 2 s and resumed at 12 s is at
      2 s in the first frame back and at 3 s a second later, in the
      Harness.
- [ ] A voice clip of a set length ends later by the time held.
- [ ] Two suspends in a row, and a resume with no suspend, change nothing.
- [ ] A session recorded before this plays back the same (the session
      tests pass unchanged).
- [ ] Guard (AGENTS.md rule 14): the parity test between the `Speaker` and
      `Player` over a backend that pauses.
- [ ] A `Behaviour:` line for shuyi-platform: in the Harness, the music
      and voice clocks hold through a suspend.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`headless/tests.rs`): the holds above, with a load delay too.
- Integration: the parity test; one Harness run with
  `system(SystemEvent::Suspend)` and `Resume`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
