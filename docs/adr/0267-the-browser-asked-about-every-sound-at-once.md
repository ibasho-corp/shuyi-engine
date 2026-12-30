# ADR-0267: The browser is asked about every sound at once, and never about a WAV the engine wrote

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related tickets:** 4173 (this); 4174, 4175, 4618, 4167
- **Amends:** ADR-0075 (its *What the web hands the adapters*: which files are asked about, and when); ADR-0053 §1 (`boot` can fail on a black frame, and fails on a decode with no answer)
- **Governs:** `crates/app/src/audio/in_house/vets.rs`,
  `crates/app/src/audio/in_house.rs`, `tools/web-check/check.py`

## Context

A library's panic stops a wasm program, so ADR-0075 has each sound file go
to the browser's `decodeAudioData` before a library reads it. The answer is
a promise's, which can't settle inside the wasm call that asked: each file
took a frame at least, one after another, inside `Macroquad::start`. In
those frames nothing drew, over a canvas macroquad had cleared to black.

Measured with `check.py boot --no-black` on the release pages, three runs
each, all the same: Hello, Grid (four sounds) showed 4 black frames after
its first picture, and Snake (two) showed 2.

Every one of those sounds is a `.sfx.ron`, which reaches the mixer as a WAV
our own code rendered. Asking the browser about it protects nothing.

## Decision

1. **What is asked about:** a file played from its own bytes (`.wav`,
   `.ogg`). A name that `shuyi_assets::audio::decodes_to_wav` says is made
   into a WAV (`.sfx.ron`, `.flac`, `.mp3`) never is.
2. **When:** once the game has loaded, and before anything is loaded into
   the bank, `Macroquad::ask_sounds` asks about every such file of the
   manifest, at most 16 at a time, as each ask copies the file's bytes in
   the page (`Vets`, over a small `Browser` trait, so native tests run it).
3. **While answers are out,** `run` shows the game's last picture again each
   frame, holds the input for the game's next frame and copies the pack's
   chunks. The game steps nothing, so no sound or music it asks for in its
   first frames is lost. A file that wasn't there when its turn came is
   looked for again each frame, and asked about if it came. One still
   missing when the last answer is in is not waited for.
4. **Then the sounds load in one go**, by those answers, from the very bytes
   the browser was asked about: a game's own hook may hand over others the
   next time. A refused file is the player's warning, as before, and so is
   one that wasn't there. No sound of the manifest is asked about after this
   point; another caller's file, that nobody asked about, waits for its own
   answer.
5. **One place per file:** `InHouse` keeps the place in the bank of each
   sound file it loaded, and the cues that name one file share it, each with
   a rate and voices of its own.
6. **The guard:** `check.py boot --no-black` reads the canvas after each
   frame that painted it, and fails on one of a single colour in the three
   seconds after the first picture (or in its first ten painted frames, on
   a runner too slow for that). The `web-render` job boots every example
   with it. As a game that waits for the browser now shows a picture, every
   `boot` also fails while a decode the page asked for has no answer.

## Consequences

- No black frame while a game's sounds load. With only `.sfx.ron`, `.flac`
  and `.mp3` sounds there is no wait at all; with others it is the slowest
  answer of each 16, not the sum of all.
- **The risk taken:** a game whose own sound hook hands back a damaged WAV
  under a `.sfx.ron`, `.flac` or `.mp3` name isn't checked by the browser
  first. If the WAV reader panicked on it, the program would stop. That
  takes a hook that writes broken WAVs, and the engine's own doesn't.
- A game that opens on a picture of one colour fails `--no-black`, which is
  a flag for that reason.
- Music tracks and voice clips are still asked about one by one as they
  load, off the game's loop (4175).

## Alternatives considered

- **Presenting the last picture inside the old loop, file by file:** no
  black, but the wait stays the sum of all files, a second for sixty.
- **Loading sounds while the game runs:** a sound asked for in the first
  frames would be lost or late, which is 4174's question for files that
  haven't arrived.
- **Asking about all of them with no limit:** a game of hundreds of sounds
  would hold a second copy of each in the page at once.
- **Not asking at all:** a corrupt `.ogg` that a library panics on would
  stop the program, where today it is a warning.
