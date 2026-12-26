---
id: "4602"
title: "A game ships the FLAC or MP3 decoder only when it turns the format on, with one feature of shuyi for the check and the player"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/Cargo.toml", "crates/shuyi/Cargo.toml", "crates/app/src/audio/in_house.rs", "crates/assets/src/audio/decode.rs", "crates/xtask/src/api.rs"]
---

# 4602 — One feature turns FLAC or MP3 on, and without it no decoder ships

## Context

Found by the audit of 2026-12-22, by three auditors.

FLAC and MP3 each have a switch that is off by default: the `flac` and
`mp3` features of `shuyi-assets`. It covers the check of the file and a
sound effect's decoding (`audio::decode_to_wav`). It doesn't cover the
player. `shuyi-app` always builds `shuyi-sound` with both
(`crates/app/Cargo.toml:118`), and `decode`, `track_source` and
`Track::new` in `crates/app/src/audio/in_house.rs` reach `FlacSource` and
`Mp3Source` from any file. So:

- every desktop and web game links `claxon` and `nanomp3`, also one with
  no such file;
- a game without the feature is told "a .flac file needs the flac feature
  of shuyi-assets" (`crates/assets/src/audio/decode.rs:102`) by a program
  that already holds the decoder.

This was not decided. ADR-0066 (lines 32-33) has the two adapters
"optional … with defaults off". 2275 (done) turned them on inside a sound
backend that was itself off by default. 3084 and 3079 then made that
backend the only one. `AGENTS.md` rule 13 wants a toggle and its size.

**The size.** `docs/formats.md:994-995` measured 17,124 bytes (FLAC) and
55,639 (MP3) of Wasm for `shuyi-assets`' part, which reads headers only:
72,763 bytes together, 1.5 % of Hello, Grid's 4,931,064. The player's
adapters decode samples and are not measured. Expect a small saving, and
one switch where there are two halves today.

**Why now.** Off by default breaks a game that plays FLAC or MP3 music
without naming the new feature. Before 0.1.0 that is a line in the notes.

## Nick input

None. (ADR-0066 and rule 13 decide it.)

## Scope

**In:**
- **`shuyi-app`:** features `flac` and `mp3`, off by default, each turning
  on `shuyi-assets/<f>` and `shuyi-sound/<f>`. The dependency on
  `shuyi-sound` keeps `wav` and `vorbis` only.
- **`shuyi`:** `flac = ["shuyi-assets/flac", "shuyi-app?/flac"]`, and
  `mp3` alike, so a game writes `features = ["flac"]` on its `shuyi` line
  and nothing on a `shuyi-assets` line. Without `app` it is the check
  alone. The comment beside each gives the measured size, as
  `system-languages` does.
- **`in_house.rs`:** `Kind::of` still knows both formats by their bytes.
  With the feature off, a track or a sound of that kind is an error that
  names the feature of `shuyi` to turn on, never silence and never
  `UNREAD`.
- **`needs_feature`** in `decode.rs` names `shuyi`'s feature, and
  `shuyi-assets`' for a program that uses that crate alone.
- **Every list of features:** the API gate (`crates/xtask/src/api.rs`),
  both crates' `package.metadata.docs.rs`, the comment in
  `crates/shuyi/Cargo.toml` on which features are no modules (`cargo xtask
  check-modules`), and the dev-dependencies whose tests play these files.
- **Either order with 4721** (a crate's checked features are written in its
  manifest alone): if 4721 is done, `api.rs` needs no edit, and the docs.rs
  tables are the one list; if not, add the features to both, and 4721 takes
  `api.rs`' away.
- **Docs:** `docs/formats.md` 852-893 (today it says no feature of
  `shuyi-app` is needed) and its size table; the book and the skills
  wherever they show the `shuyi-assets` line for sound.
- A `Breaking:` line with its `migration` block. The worker searches the
  game for `.flac`, `.mp3` and the `shuyi-assets` features first.
- **Either order with 4618** (an effect's own bytes go to the mixer): if
  4618 is done, its way is taken only with the feature on, and without it
  an effect goes the trait's default way, as a WAV; if not, nothing to do
  (4618 does it).

**Out (do not do):**
- Shipping such tracks with the web build (3352 does it), and seeking in
  them (3806).
- A switch for WAV or Ogg Vorbis: every game's sound uses them.
- The picture formats: their features already decide what is linked.

## Implementation steps

1. Measure before: the release `.wasm` of a new grid game (raw after
   `wasm-opt`, and gzipped) and its stripped Windows or Linux program.
2. The features and the `cfg`s. Keep each format's arms together, so the
   file has one `cfg` for a use and one for its import where it can.
3. The two errors; then the lists, until `cargo xtask api` and
   `check-modules` pass.
4. Measure after, with none, each and both. Write the numbers beside the
   features and in `docs/formats.md`.

## Acceptance criteria

- [ ] **Guard:** a check in CI (a test over `cargo tree`, or beside the
      existing feature checks) finds neither `claxon` nor `nanomp3` in the
      normal dependencies of a new game for the desktop and for
      `wasm32-unknown-unknown`.
- [ ] With `shuyi`'s `flac` on and nothing else, `shuyi check` accepts a
      `.flac` track and a `.flac` sound, and the backend's tests play both;
      the same for `mp3`.
- [ ] With only `shuyi-assets/flac` on, a FLAC track is a logged error
      that names `shuyi`'s feature; a FLAC sound effect still plays.
- [ ] With neither, the error for an `.mp3` names `shuyi`'s `mp3`.
- [ ] The completion notes and the `Cargo.toml` comments hold the four
      sizes of step 4.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `in_house` built with and without each feature (the errors, a
  decode); `needs_feature`'s text.
- CI: the dependency check; `cargo xtask api`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
