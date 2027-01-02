---
id: "4619"
title: "Removing or replacing a run-time sound ends its handles in the queue, the player and the Speaker alike, and a long run's Speaker keeps no log"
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

# 4619 — Removing a run-time sound ends its handles everywhere

## Context

From the audit of 2026-12-22 (findings src-046.2 and src-041.1). Read from
the code, not run. Two small faults in who remembers a sound that has
gone.

**1. Three stores disagree after a `remove_sound`.**
`AudioQueue::remove_sound(cue)` (`crates/ui/src/audio/added.rs` line 160)
says it stops what plays the cue. After `let id =
q.start_sound("synth"); q.remove_sound("synth")`:

- the queue still has the handle: `sound_is_live(id)` is true, and a fade
  on it goes on sending a `SoundVolume` each frame. A `Handle`
  (`handles.rs` line 15) doesn't know its cue;
- `Player` drops the sound and keeps its entry in `handled` (`player.rs`
  lines 866–870), and sends its volume changes to a voice that has ended;
- the headless `Speaker` drops it (`headless.rs` line 343).

The same goes for `add_sound` of a cue added before, which "replaces it":
`Player::add_sound` (line 903) removes the old sound and so cuts what
plays it, while the queue, `handled` and the `Speaker` (line 340) all go
on counting it.

**2. The `Speaker` logs every play of an added sound for ever.**
`Harness::keep_logs(false)` promises that "a long run's driver then holds
the same amount however many frames it runs" (`harness.rs` line 360), and
ADR-0146 says "The driver holds a fixed amount once its logs are off".
`note_frame` clears the Harness's own logs, but `Speaker::added_plays`
(`headless.rs` line 293) only grows. So `shuyi bench --long` on a game
that plays added sounds can pass its 64 KiB of slack by the driver's own
doing.

A one-shot started with a handle also counts as live until it is stopped
or its screen leaves. That is ADR-0055's decision, not a fault, and stays.

## Nick input

None.

## Scope

**In:**

- **From 4635 (done):** `Handle` keeps its `cue`, and
  `AudioQueue::end_sounds_of(cue)` (`handles.rs`) stops each of a cue's
  handles, in id order, fading ones too. Use them below.
- **The handles end with their cue.** `remove_sound` ends each live handle of the
  cue first, fading ones too: a `StopSound` for each, in id order, then
  the `RemoveSound`. `add_sound` of a cue added before does the same
  before its `AddSound`. The `StopSound`s make the player and the
  `Speaker` forget the ids by the arms they have, so neither changes.
- **The doc comments** of `remove_sound`, `add_sound` and `sound_is_live`
  say so.
- **`Speaker::added_plays` holds the last frame's** while the Harness's
  logs are off: `note_frame`'s `!keep_logs` branch tells the `Speaker` to
  drop those of the frames before. `keep_logs`' doc names `added_plays`
  beside the others.

**Out (do not do):**

- Ending a one-shot's handle when its file has played out: it reverses
  ADR-0055, and a sound whose device wakes late would be cut by the
  queue's clock.
- `#[must_use]` on `start_sound`: a loop whose id is dropped ends with its
  screen, which is right.

## Implementation steps

1. The agreement test and the long-run test, which fail on today's code.
2. `remove_sound` and `add_sound`.
3. The `Speaker` and `note_frame`.

## Acceptance criteria

- [ ] After `start_sound`, then `remove_sound` of its cue,
      `sound_is_live(id)` is false, the requests are `StopSound` then
      `RemoveSound`, and a fade started before sends nothing more.
- [ ] After `add_sound` of a cue that plays, its old handle isn't live and
      the new samples' first `start_sound` is.
- [ ] A remove of a cue ends no handle of another cue.
- [ ] With `keep_logs(false)`, 10,000 frames that each play an added sound
      leave at most one frame's plays in `added_plays`.
- [ ] Guard (AGENTS.md rule 14): a property over random `start_sound`,
      `stop_sound`, `add_sound` and `remove_sound` calls that the queue's
      live ids, `Player`'s `handled` and the `Speaker`'s `sounds_playing`
      are the same set after each frame.
- [ ] A `Behaviour:` line for shuyi-ui: `remove_sound`, and an `add_sound`
      in its place, send a `StopSound` for each live handle of the cue.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`added/tests.rs`, `handles.rs`): the first three criteria.
- Property (`crates/platform`, which has all three stores): the guard.
- Integration (`crates/platform/tests/it/sounds.rs`, beside the test at
  line 267 that turns the logs off): the long run.

## Completion notes

*(Filled in by the session that completes the ticket.)*
