# ADR-0271: A sound file that is late waits in the player and loads while the game runs

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 4174 (this); 4173, 3373, 3318, 4634, 3845
- **Extends:** ADR-0063 (a provided `Backend` method)
- **Amends:** ADR-0267 §2 (a sound file still missing at the start is asked about once it is there); ADR-0128 §2 (a sound effect that arrives after the start is decoded then)
- **Governs:** `crates/platform/src/audio/player.rs`,
  `crates/app/src/audio/in_house.rs`, `crates/app/src/audio/in_house/vets.rs`,
  `crates/app/src/backend.rs`

## Context

On the web the page streams a release's pack, and a file whose bytes haven't
come reads as missing for now (ADR-0128 §2). A game with a load of its own
waits only for what its first frame reads. Its sounds were read once, right
after that frame, so a sound late by one frame was silent for the whole run,
with a warning that it was "not in the asset bundle". Pictures had the same
fault, and are read again on the next frame that draws them (3317).

The player can't tell a late file from a missing one: the read says `None`
for both. Only the backend knows whether more bytes are to come.

## Decision

1. **`Backend::still_arriving(file, files) -> bool`**, a provided method that
   answers `false`: whether a sound file that can't be loaded now may be
   later. `Player::load` asks it only of a file that failed to load. On `true`
   the file's slot waits, and nothing is warned.
2. **`Player::load_waiting(backend, files, most)`** tries the waiting files
   that are no longer on their way, `most` at a time, and answers how many
   still wait. One that fails then gets the warning it always had.
   `PlayerDevice::load_waiting` forwards to it and logs.
3. **A sound played once while its file waits plays nothing**, then or later:
   a late click is worse than none.
4. **A sound started with a handle is kept by its id** and starts at the
   first `play` after its file has loaded, at the volume, gain and rate of
   that moment. A stop, or `stop_all`, drops it. One that waited when
   `PauseSounds` came starts at `ResumeSounds`, and one that becomes ready
   while the system holds the game starts when that ends. One asked for after
   `PauseSounds` is a menu's own and isn't paused, as for a loaded sound.
5. **`shuyi-app` on the web** answers `true` while the page still streams the
   pack, or while the browser hasn't said whether it reads the file
   (`Vets::still_out`, which asks once the file is there). `run` calls
   `load_waiting` after each frame, for two files at most, until none waits.
   Where every file is there at the start it is never called.

## Consequences

- A late sound plays from the frame after it arrives, and a file that is in no
  pack is still said once, when the stream is over.
- Decoding a late file is on the game's thread, two files a frame. A long
  effect can still make a long frame: 4634 slices it.
- While files wait, each frame looks for each of them in the pack, which
  costs an allocation of its stored size on a miss.
- 4634 builds its loading in the background on the same slots.

## Alternatives considered

- **A field on `Files` that says a file is late:** every game that makes a
  `Files` would have to fill it, and the hook of a game's own can't know.
- **Waiting for every sound before the start:** a game with a large pack
  shows nothing until most of it has arrived, which is what `first` avoids.
- **Reading a sound again when it is played:** the first play of each late
  sound would be lost or late, and the browser's word takes a frame at least.
- **Queueing one-shots to play once ready:** a click or a hit would sound with
  nothing on the screen to match it.
