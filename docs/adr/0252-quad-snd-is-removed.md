# ADR-0252: quad-snd is removed: one sound, a feature that keeps its name, and gates that hold the in-house sound alone

- **Status:** Accepted
- **Date:** 2026-12-22
- **Related tickets:** 3079 (this), 3084, 3942, 4222, 2272, 3325
- **Supersedes:** ADR-0068 (nothing is left to give up; its §8, the features'
  kept names, is said again here); ADR-0203 (one backend, no patch and no way
  back by features)
- **Amends:** ADR-0142 (no `quad-alsa-sys` patch: CPAL's `alsa-sys` is the one
  crate that links ALSA); ADR-0229 §3 (no platform has an `old_new` row, so every
  platform's decoders and mixer are judged on its own row); ADR-0152 §3 (every
  package keeps its lockfile, `shuyi-app`'s and `shuyi`'s too)
- **Extends:** ADR-0066 (its last step, the removal)
- **Governs:** `crates/app/Cargo.toml`, `crates/shuyi/Cargo.toml`, `Cargo.toml`,
  `crates/app/src/audio.rs`, `tools/sound-parity/`,
  `crates/xtask/src/sound_parity.rs`, `crates/xtask/src/sound_parity/`

## Context

ADR-0066 replaced quad-snd in stages, each proved beside it, and left its removal to
ticket 3079. Since then the in-house sound became the default (3084), its speed got
limits that need no quad-snd (3942, ADR-0229), and Visions of Shuyi's `main` plays on it
(game#1241).
Nick counts it as proven, and wants quad-snd gone before 0.1.0
([D-2026-12-21.2](../decisions.md#2026-12-21-quad-snd-goes-before-010-real-time-starts-after-it-and-one-blind-round-is-allowed)).

While both were there, three things cost every game: Cargo allows one crate of a build
to say `links = "alsa"`, so each game's root patched `quad-alsa-sys` (ADR-0142,
ADR-0203); `shuyi-app` and `shuyi` with their default features built nowhere without
that patch, crates.io and docs.rs among them; and CI recorded two backends.

## Decision

1. **quad-snd leaves whole.** `shuyi-app` depends on `shuyi-sound` and
   `shuyi-sound-out` plainly, the workspace's macroquad has no `audio` feature (it is
   quad-snd), and the `[patch.crates-io]` goes from the root and from the template, so a
   new game patches nothing. A test of the sound gates (`nothing_brings_quad_snd_back`)
   fails if quad-snd, `quad-alsa-sys` or `audrey` is in `Cargo.lock` again.
2. **`in-house-sound` stays a feature and does nothing.** `shuyi-app` and `shuyi` keep
   it, on by default, for good, so a game that names it still builds: a feature gone is
   a breaking release (Nick, 2026-11-14). `shuyi`'s still turns `app` on, as it did. The
   test `the_in_house_sound_feature_stays_and_does_nothing` holds its name. The semver
   check leaves it out: it builds a base's crate outside the workspace, and a base from
   before this ADR can't build the feature there.
   `sound-probe` stays the sound gates' own, hidden and outside semver.
3. **The gates hold the in-house sound alone.** `budget.ron` keeps the four `-in-house`
   platforms, now `Captured`, with `performance`, `own`, the decoders' and the mixer's
   shares and the device and latency cells, every cell mandatory. `old_new`, the four
   quad-snd rows, the decoder ratios and the `mute` scenario go, each number with its
   `raises` entry. `NewBackend` still reads as `Captured`, for the budget check's base.
   `capture.py` takes one `--probe`, or one `--page`. The platforms keep their names: a
   rename would read as every limit removed and set anew.
4. **The way back is one revert.** The removal is one commit that holds nothing else,
   and its revert passed CI on a scratch branch before the merge (ticket 3079's notes
   name the run). `give-up`, its footprint, its skill and CI's `sound-give-up` job go
   with it. After a squash merge, the way back is the revert of the merge, which opens
   ticket 3079 again too. A revert of the code alone fails `check-platform-facts` until
   quad-snd's two rows of `tools/platform-facts.ron` name an open ticket.

## Consequences

- Every engine crate builds from crates.io as it is, which the first release needs.
- A game that turned the default features off to stay on quad-snd now plays through the
  in-house sound, and its package grows by about 450 KB (ADR-0203's measure).
- A game with the `quad-alsa-sys` patch must delete it to move its pin: Cargo finds no
  such package at the engine's new commit, and stops.
- A new game's crates go from 230 to 225, and a sound pull request records four
  platforms' one backend, not two.
- Going back gets harder with each change to the sound, and ends in practice when
  macroquad's loader goes (3325 to 3333).
- Nothing compares the sound with another player's any more: the expected signals, which
  never came from quad-snd, are what is right.

## Alternatives considered

- **Taking the feature `in-house-sound` out too:** a break for a game that names it, for
  one line saved.
- **Keeping quad-snd as a test dependency, to go on comparing:** it keeps the patch and
  the `links` clash in the workspace, and `own` already holds the speed.
- **Vendoring quad-snd's source for the way back:** a disguised dependency. `Cargo.lock`
  in git's history names the exact version a revert returns to.
- **Renaming the platforms without `-in-house`:** the budget check would read 100 limits
  removed, for a name.
