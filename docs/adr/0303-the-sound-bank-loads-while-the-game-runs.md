# ADR-0303: The sound bank loads while the game runs: a thread decodes, or a share of each frame does

- **Status:** Accepted; §11's check is now `boot --max-frame 50`, which times the game's frames and not the gaps between them (ticket 4751)
- **Date:** 2026-12-31
- **Related tickets:** 4634 (this); 4173, 4174, 4618, 4635, 2424
- **Extends:** ADR-0063 (a provided `Backend` method, and a player that starts with nothing loaded)
- **Amends:** ADR-0128 §2 (sound effects are still decoded once and kept, but not before the game runs); ADR-0267 §2, §3 and §4 (the browser is asked as the files' turns come, and the game runs meanwhile); ADR-0271 §2 and §5 (the backend readies files before the player tries them, on every system, eight a frame); ADR-0269 §5 and ADR-0076 §4 (no frame holds its input for a later one any more); ADR-0053 §1 (`boot` can fail on a long gap between frames)
- **Governs:** `crates/platform/src/audio/player.rs`,
  `crates/app/src/audio/in_house.rs`, `crates/app/src/audio/in_house/loader.rs`,
  `crates/app/src/audio/in_house/loader/`, `crates/app/src/audio/in_house/vets.rs`,
  `crates/app/src/backend.rs`, `tools/web-check/check.py`

## Context

After its first frame `shuyi-app` loaded every sound of the game's manifest,
one after another, before the second. For a made-up game of 40 WAV files,
six of them 40 s long, a release build on Windows waited 161 ms there with no
input read and nothing drawn; with the long ones as Ogg files, 123 ms. A slow
disk or a larger game waits longer. On the web the page also waited for the
browser's word on the files (ADR-0267).

ADR-0271 had already given each sound file a slot that may wait, and said
what a cue asked for too early does. Loading could move behind that.

## Decision

1. **`Player::unloaded(manifest, music_dir, voice_dir)`** makes a player whose
   every file waits. `load_waiting`, once a frame, loads them. `Player::load`
   stays, for a backend that loads all at once.
2. **`Backend::load_ahead(wanted, files)`**, a provided method that does
   nothing: a frame's share of readying files. `wanted` is every file that
   waits, the most wanted first. Until the backend has readied one, its
   `still_arriving` says so.
3. **The order:** the files a screen has asked for, in the order it did; then
   those of `Player::load_first`, which `shuyi-app` gives the menus' five
   cues; then the manifest's order.
4. **`shuyi-app` decodes on one thread** where there are threads. The game's
   thread reads the files, as a game's `Files` hook may not be called from
   another (it isn't `Sync`), for about 4 ms a frame (`SHARE_S`); a read may
   run past it. The thread has eight files at most, and is given no more past
   1 MiB, so that one wanted suddenly is soon its turn. It ends when nothing
   is left to load. If it dies, the files it had fail with a warning each, and
   the frames decode the rest.
5. **On the web, or where no thread starts, the same 4 ms decode too,** 4,096
   samples between two looks at the clock. A file cut short goes on in the
   next frame, after any the player has come to want more.
6. **A game that closes during the load** tells the thread to stop and waits
   for it: one chunk, or the opening of one file.
7. **The sound output opens in the game's first frame,** as before, if the
   manifest has a sound (`InHouse::open_output`). It opened with the first
   sound to load, which would now fall in a frame after the title is up, and
   `new AudioContext()` alone took 180 to 240 ms in Chromium on Windows.
8. **A cue asked for before its file is there** follows ADR-0271 §3 and §4.
9. **Nothing the game reads says what has loaded.** The requests, the frames
   and a replay are the same whether the bank is full or empty; the Harness
   and a capture play no file at all.
10. **No frame runs without the game now,** so the input held for one
   (`Held`), and the press it could take back, are gone. A resting game keeps
   its full frame rate until its sounds are loaded.
11. **The guard:** `check.py boot --max-gap 100` in CI's `web-render`, on
    Snake with 40 made sound files, fails when over 100 ms lies between two
    frames after the game's first. That one's own time, in which the game
    loads and the output opens behind the loading card, is printed and isn't
    a gap.

## Consequences

- The game steps, draws and takes input from its first frame. The same 40
  files, on the same machine, now cost a frame 2.2 ms at most with the thread
  and 6.0 ms without it; the load takes 19 and 36 frames.
- A one-shot in a game's first frames may be silent, on every system, where
  the desktop used to play it. The menus' own sounds load first for that.
- The game's first picture still waits for the browser or the system to open
  the sound output.
- One slow read still makes one long frame, as does a decoder that opens a
  file slowly, or a `.sfx.ron`, which is rendered whole.
- FLAC and MP3 effects go to the mixer's decoders, no longer through a WAV.
- A decoder that panics on the thread no longer ends the game: its files are
  silent, with a warning.

## Alternatives considered

- **Reading on the thread too:** the hook would have to be `Sync`, which
  breaks every game whose hook isn't.
- **A pool of threads:** the wait is already no wait; one thread keeps the
  order simple and leaves the other cores to the game.
- **Only the slices, on every system:** simpler, but the desktop would spend
  a quarter of each frame for longer, for work another core can do.
- **Web workers:** a second wasm module and shared memory, which needs
  headers many hosts of games don't send.
- **Letting the game ask whether a sound is ready:** a rule could then read
  it, and a replay would differ from the run it records.
