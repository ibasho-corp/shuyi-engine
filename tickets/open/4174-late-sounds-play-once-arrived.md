---
id: "4174"
title: "A sound whose bytes arrive after a web game has started plays from then on, in place of staying silent for the whole run"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: ["4173", "3373"]
nick_input: none
completed:
---

# 4174 — A sound whose bytes arrive after a web game has started plays from then on, in place of staying silent for the whole run

## Context

Found by the audit of 2026-12-22, by reading the code; not reproduced in a
browser.

On the web the page streams a release's pack, and a file whose bytes
haven't arrived "reads as missing for now" (`crates/app/src/pack_file.rs`,
its module doc, 3318, ADR-0128 §2). A game with its own load waits only for
what its first frame reads (`Bundle::arrived`) and starts while the rest is
still on its way.

Sounds are read once, at that moment:

- `run` calls `Macroquad::start` once, after the first frame that has a game
  (`crates/app/src/lib.rs:705-710`).
- `Player::load` (`crates/platform/src/audio/player.rs:571-593`) reads each
  sound of the manifest. A read of `None` is the error "not in the asset
  bundle": the slot stays `None`, with one warning, and nothing reads it
  again.

So a sound that is late by one frame is silent for the whole run. Hello,
Grid, the model for this kind of load, is exposed: `FIRST`
(`examples/hello-grid/src/lib.rs:259-267`) names seven entries and none is
under `sfx/`, and its manifest names four files there. Its pack is small, so
it will rarely lose the race. A game with a large pack will.

**The same class was fixed for pictures.** 3317 made a picture's texture
when it is first drawn, and one whose bytes haven't arrived is read again on
the next frame that draws it (`crates/app/src/image_textures.rs`, its module
doc). 3318 then made the pack stream, and sounds got no such handling.

A game on the short path can't lose a sound today: `BasicData::load` reads
every sound through the manifest's check, or fails.

**Why it needed 3373 (done):** today every sound is in the bank before the
first play, while the mixer is still on the game's thread. A late sound goes
through the 64 boxes of the hand-over, and while the audio device sleeps
the backend's outbox (`in_house/outbox.rs`) keeps it. **Why it needs 4173:** it gives a sound file's browser check that is
asked in one frame and answered in a later one, without an await in the
game's loop.

**Either order with 3845** (a packed start reads no media bytes): if 3845 is
done, a short-path game can start before its sounds arrive too, so step 6's
test runs on one as well; if not, nothing to do (3845 keeps the short path
waiting for its sounds).

## Nick input

None.

## Scope

**In:**

- The shared player tells a file that failed from one that may still
  arrive, and reads the second kind again.
- `shuyi-app` tries the waiting files after each pump of the pack, at most
  two loads a frame, so decoding never makes a long frame.
- Once the stream is over (`Stream::over`: every byte came, or the fetch
  broke), a file still missing gets today's warning, once.
- A cue played once while its file waits plays nothing, with no warning. A
  sound started with a handle (`SoundRequest::Start`, a looped bed) starts
  when its file is ready, unless it was stopped meanwhile.
- `docs/platform-backends.md`'s list of `Backend` methods.

**Out (do not do):**

- `FIRST` of Hello, Grid: it stays as it is, since it is the case.
- The short path's wait for its whole pack (3390 does it).
- Queueing one-shot sounds to play late. A late click is worse than none.
- The Playdate and the desktop: their files are all there at start. The new
  method's default keeps them as they are.
- Any new field on `shuyi_assets::audio::Files`.

## Implementation steps

1. **The test first** (`player.rs`'s tests): a `Files` hook that answers
   `None` for the first N reads of one file and its WAV after. On `main` the
   cue never plays.
2. **`Backend::still_arriving(&mut self, file: &str, files: &Files<'_>) ->
   bool`**, a provided method that answers `false`: whether a sound file
   that can't be loaded now may be loaded later. Additive, as the trait's
   doc asks.
3. **`Player`** (`player.rs`): `sounds` holds a private `enum Slot<S> {
   Ready(S), Failed, Waiting }` in place of `Option<B::Sound>`.
   - `load`: on an error, if `backend.still_arriving(file, files)`, the slot
     is `Waiting` and nothing is warned.
   - `pub async fn load_waiting(&mut self, backend, files, most: usize) ->
     usize`: for each waiting slot, skip it while `still_arriving`, else
     load it with `load_sound_file` (`Ready`, or `Failed` with today's
     warning), up to `most`. It answers how many still wait.
   - `start_sound` on a waiting file keeps the request by its `SoundId`:
     `Stop` and `stop_all` drop it, `Volume` changes it, and one waiting when
     `PauseSounds` comes starts at `ResumeSounds`. One asked for after it is a
     menu's own, and isn't paused, as a loaded one isn't.
   - `set_rate` on a waiting slot is kept and applied when it is ready.
   - Update the doc of `play_sound` ("a file that failed to load").
4. **`PlayerDevice::load_waiting(&mut self, files, most)`** forwards to the
   player, says its warnings, and answers 0 with no player.
5. **`shuyi-app`:**
   - `pack_file::streaming() -> bool`: on wasm32 whether a stream was opened
     and isn't `over()`, elsewhere `false`. `Stream::over` becomes
     `pub(crate)`.
   - `InHouse::still_arriving` on wasm32: with no bytes, `streaming()`. With
     bytes, a file that needs the browser's word is asked about through
     4173's `Vets`, and it answers whether that word is still out.
   - `run`: once started, while the last answer wasn't 0, call
     `platform.load_waiting(&config.sounds)` after the frame. With all files
     there at start it is never called.
6. **A test over the real stream** (`pack_file/stream.rs`'s tests build a
   fake `Page` natively): a pack whose `sfx/` lies last, opened with only
   its first folder arrived. The player loads, then the rest is pushed. The
   cue plays after it, and the log has no "not in the asset bundle". The
   same with a stream that fails gives one warning for each file.
7. The docs: `platform-backends.md`'s provided methods, and
   `crates/app/src/lib.rs`'s module doc where it describes the streamed
   pack.

## Acceptance criteria

- [ ] **Guard:** the player's test (a file missing for N reads plays from
      then on) and step 6's test over the stream. Both fail on `main`.
- [ ] A file never in the pack is warned of once, after the stream is over,
      with the text it has today.
- [ ] A sound started with a handle while its file waits is heard once it
      is ready. One stopped meanwhile never is.
- [ ] At most two sounds are loaded in one frame after the start.
- [ ] With no stream (desktop, Playdate, an embedded build) the calls to the
      backend are the same as before, by the existing tests.
- [ ] `cargo xtask api` shows additions only.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally, `cargo clippy -p shuyi-app --target wasm32-unknown-unknown` included.

## Tests required

- Unit (`player.rs`): waiting then ready; waiting then missing; a handle
  started, stopped, paused and turned down while waiting; the rate kept;
  `most` held.
- Integration (`pack_file/stream.rs`): step 6's two cases.

## Open questions

- [technical] A sound started after `PauseSounds`, its file still waiting:
  paused, or a menu's own? settled by agent: a menu's own, as the player's
  test `a_pause_mutes_the_sounds_playing_and_its_resume_restores_them` holds
  for a loaded one (step 3).

## Progress

- Steps 2 to 5 and 7 written, the player's tests pass. Next: `shuyi-app`'s
  tests, clippy on both targets, the notes, the gates.

## Completion notes

*(Filled in by the session that completes the ticket: a `Guard:` line, a
`Behaviour:` line for shuyi-app and shuyi-platform (a late sound plays once
it is there, and its warning comes when the stream is over), `Follow-ups:`.)*
