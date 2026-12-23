---
id: "2270"
title: A desktop development build reads the game's files from disk, and an export bakes its pack without timing its loads
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2270 — A desktop development build reads the game's files from disk, and an export bakes its pack without timing its loads

## Context

A game's files are always embedded in a development build. The template's
`crates/game/src/lib.rs` has `static FILES: Embedded =
shuyi::files!("$SHUYI_FILES")`, a table of `include_bytes!` of every file
(ADR-0138). Its `build.rs` prints `cargo:rerun-if-changed` for the whole
`files/` folder, and `shuyi-embed`'s `Table::write` prints one for every
file it embeds (`crates/embed/src/lib.rs`, `write_and_report`). So
changing one byte of one picture recompiles the game crate, re-embeds
every file and relinks both the window program and the tool program
(`examples/tools.rs`).

`cargo shuyi run --watch` doesn't avoid this. It lays the folder on disk
*over* the embedded files (`crates/cli/src/watch.rs`,
`shuyi_app::watched_layer`, `BasicGame::over` in
`crates/platform/src/basic.rs`), so the embedded copy is still built. Only
the `packed` feature of the template embeds nothing, and it reads the pack
beside the program (`shuyi::app::pack_beside_program`): a release export's
build, not a development one.

This is fine today. The largest game measured is the game's public assets,
813,487 bytes (`docs/formats.md`, *Measurements*). A game with hundreds of
MB of art and sound would wait on that relink at every asset edit: the
loop ticket 2009's compile-time gate protects, which times only a one-line
code change (`crates/xtask/src/compile_times.rs`). Godot, Bevy, Defold and
LÖVE all read loose files from disk in development and pack them only at
export.

**An export also decodes every asset many times over.** `bake` ends with
a stage that times the loads (`load_time` in
`crates/cli/src/contract/bake.rs`): `LOAD_RUNS` = 5 loads of every baked
asset from the sources, then 5 from the pack. `ExportCx::bake_pack`
(`crates/cli/src/export.rs`) reads only `ok` and the errors, so an export
throws the times away. Counted from the code, a packed desktop or web
export decodes every baked asset 13 times: 1 for the bake, 10 for the
timing, 2 for `bake --check`. The Playdate's `prepare` runs no check and
does 11. Without the timing they are 3 and 1. That is the decoding only:
encoding and compressing aren't timed and may cost more. Today the ten
loads take about 10 ms for the game's public assets (5 × 1.15 ms and
5 × 0.85 ms, from `docs/formats.md`'s table), so this matters at a larger
size only.

The pieces this builds on exist: `shuyi_app::read_folder` reads a folder as
a `Layer::owned` and watches it in a debug build (2207, 2220). ADR-0128 §4
keeps decoding on one thread; this ticket doesn't change that.

From the engine blind-spot audit of 2026-11-23 (assets: "Development
builds embed every file", "`shuyi bake` has no cache").

Amended 2026-12-22 (audit): the bake cache leaves this ticket for one
written only if step 7's numbers ask for it, the timed loads leave the
exports, and step 7 also measures a packed export.

## Nick input

None.

## Scope

**In:**
- A `disk-files` feature of the template's game crate. With it the build
  embeds none of the game's files nor its private files, and its build
  script watches neither folder. The program reads `files/` (and
  `private/files/` when the checkout has it) from disk at start, watched,
  through `shuyi_app::read_folder`.
- `disk-files` is a debug feature: an export refuses it, as it refuses
  `link` and `debug-tools` (`DEBUG_FEATURES` in `crates/cli/src/export.rs`).
  It is native only: a web build of it fails with a message saying so.
- `cargo shuyi run --watch` builds with `disk-files` when the game's
  package has the feature. The template's `shuyi.ron` names it in
  `game.features`, so the tool program (`run`, `scene`, MCP `start`) reads
  from disk too.
- **No timed loads in an export.** `BakeInput` gains `no_times: bool`
  (`--no-times`, `#[serde(default)]`), which skips the timing stage.
  `bake_pack` and the Playdate's `bake_input` set it, and `content_args`
  passes it to the game's own tool program. `load_sources_us` and
  `load_pack_us` are then 0, their docs say so, and the text leaves the
  `load:` line out. A plain `shuyi bake` still times.
- A measurement: `cargo xtask asset-times`, which makes a game with a
  synthetic folder of about 300 MB (noise PNG and WAV files), and times the
  clean build, the rebuild after one PNG changed, and the start-up, each
  embedded and with `disk-files`, plus the program's peak memory; and
  `shuyi bake --no-times`, whole and by its `bake_us`, with the bake's
  peak memory. It also makes a packed export of that game and records its
  start-up and peak memory: the pack is read whole and kept
  (`crates/app/src/pack_file.rs:297`), an LZ4 file is kept again once
  read (`crates/assets/src/pack/lazy.rs:16`), and the bake copies each
  file it keeps as it is (`crates/assets/src/pack/bake.rs:535`). ADR-0128
  §7's row *Desktop reads its pack file by file* has never had these
  numbers. Its numbers go in `docs/formats.md`, *Measurements*. It is run
  by hand, not in CI.
- An ADR (the `write-adr` skill): the development build that embeds
  nothing. It amends ADR-0138.

**Out (do not do):**
- The bake cache. *After the measurement* below says when it becomes a
  ticket, and what that ticket must get right.
- Decoding on worker threads, or splitting one large file's decode
  (ADR-0128 §4). If the measurement shows a hitch, write a ticket with
  its numbers. 3344's worker pool runs a game's `Think` jobs only, not
  loads or decoding.
- A disk layer over the embedded files for the tool program and the MCP
  session when the game has no `disk-files` feature, and telling the MCP
  session its build is stale. That is 3414's (see the clause below).
- Moving Hello, Grid, the tutorial's crates (`site/tutorial/`) or the
  game to `disk-files`. Each may later, in its own change.
- Reading the desktop's pack file by file (ADR-0128 §7). The synthetic
  folder is over that row's trigger on purpose; write the ticket only when
  a real game's pack passes about 80 MB. That ticket lists 3845 in its
  `blocked_by`, as a packed start reads every picture and sound today.
- A disk layer that reads each file on first use. *After the measurement*
  says when it becomes a ticket.

**Either order with 3414:** if 3414 is done, a `disk-files` build lays no
second disk layer on the headless path: its own files layer is already
the folder on disk, and 3414's reload and stale answers read it as they
read the overlay; add a test that a `disk-files` tool program reports an
edited file as reloaded. If not, nothing to do (3414 lays its overlay over
whichever layer the game has, and handles a `disk-files` build there).

**Either order with 4559:** if 4559 is done, the template's `files()`
functions and `build.rs` are the engine's `shuyi::game_files!` and
`shuyi_embed::game_build()`: add the `disk-files` branch there, and steps 1
to 3 change only the template's feature list; if not, do steps 1 to 3 as
written, and 4559 moves the branch into the macro.

**Either order with 3877:** if 3877 is done, `files()` of a `disk-files`
build reads the folder with its tolerant read, so one file over the limit
or held by an editor doesn't stop the game from starting; if not, nothing
to do (3877 moves this build onto it).

**After the measurement.** If the bake of about 300 MB takes more than 10
seconds (a limit chosen here, not measured), write a ticket for a cache of
the baked files, with these numbers and these rules:
- An entry's key holds the file's path, kinds and format ids,
  `pack::VERSION`, the bake's stamp, `ENGINE_VERSION`, and the bytes of
  every path its encode found or asked for
  (`shuyi_assets::bundle::recording`).
- An entry's file is named by its path, target and stamp together. Named
  by the path alone, two targets baked in turn overwrite each other.
- It must know the code that encoded it, but not by the tool program's
  length and time: a game that embeds its files relinks that program at
  each asset edit, so the cache would never hit there. A fingerprint of
  the sources on disk isn't enough either: an older program, or an MCP
  server that has run since before an edit, would store old output as
  new. So the fingerprint is written into the program at build time, or
  the cache is skipped when a source is newer than the program.
- `--content` bakes run a second program, which must not empty the first
  one's entries.
- `shuyi check --baked` and `bake --check` never read it.
- Its tests run the real command on a game with embedded files: one PNG
  changed bakes one file again, and targets A, B, A reuse every file the
  third time.

**A slow start too.** `read_folder` reads every byte and keeps it
(`crates/app/src/folder.rs:164-169`), and `BasicGame::start` then
fingerprints every shipped byte through `made()`
(`crates/platform/src/basic.rs:457`). Both were read in the code, not
measured. If the 300 MB game with `disk-files` takes more than 2 seconds to
start (a limit chosen here, not measured), write a ticket with the numbers
and these notes:
- A lazy disk layer holds path, size and time from one walk of the folder,
  and reads a file on its first use, through a trait `shuyi-app` implements
  (`shuyi-assets` does no I/O). A file edited between the walk and its first
  read is read at its new bytes and stamp.
- It gains little while the load itself reads every picture
  (`ImageTable::load_with`) and every sound. A criterion such as "the first
  answer reads under 5% of the folder's bytes" holds only with 3845's work,
  so that ticket lists 3845 in its `blocked_by` if it states one.
- A lazy fingerprint is a separate change, and helps embedded builds too.
  `Start::made(Made)` and the field `Start::made` are public, so add a
  second method and don't change them. `Recorder::new` takes the stamp when
  it is made (`crates/platform/src/app.rs:1500`), so it must accept a late
  one. A record made after a hot reload hashes the bytes it was played with.

**Estimated size:** about 950 lines (code 450, tests 350, docs 150).

## Implementation steps

1. `templates/shuyi-default/base/crates/game/Cargo.toml.tmpl`: add
   `disk-files = []` beside `packed`, with a comment in the style of
   `packed`'s. The template is checked by CI's template job, not by
   `cargo fmt --all`.
2. `templates/shuyi-default/base/crates/game/build.rs`: when
   `CARGO_FEATURE_DISK_FILES` is set, still set `SHUYI_FILES` and
   `SHUYI_PRIVATE_FILES`, but print no `rerun-if-changed` for either
   folder (else a file edit reruns the build script, which rebuilds the
   crate). Keep `rerun-if-env-changed=SHUYI_CONTENT`.
3. `templates/shuyi-default/base/crates/game/src/lib.rs`: gate `FILES`
   and `PRIVATE` on `not(any(feature = "packed", feature = "disk-files"))`.
   Add a `disk-files` `files()` that reads `env!("SHUYI_FILES")` with
   `shuyi::app::read_folder` once (a `OnceLock`, as the packed one does)
   and returns why on failure, so `BasicGame::files_unreadable` shows it.
   The private files likewise, laid as `BasicGame::private`. A
   `compile_error!` for `disk-files` on `wasm32`. When `run --watch`
   also lays its watched layer over them, the same folder is read twice;
   make `files()` use `shuyi::app::watched_layer()` when it gives one, so
   the folder is read and watched once.
4. `crates/cli/src/export.rs`: add `("disk-files", "the development
   build that reads the game's files from disk")` to `DEBUG_FEATURES`.
   It has no engine package of that name, so `ENGINE_DEBUG_FEATURES`'
   test is kept equal by leaving it out there; say so in a comment.
5. `crates/cli/src/watch.rs`: when the game package's manifest has a
   `disk-files` feature, add it to the build's features. The template's
   `shuyi.ron`: `game: (…, features: ["tools", "disk-files"])`. The `cargo
   shuyi` alias in the template's `.cargo/config.toml` names it too
   (`--features tools,disk-files`), and so does the game crate's
   dev-dependency on itself in `Cargo.toml.tmpl`: without the alias every
   one-off command still embeds the files, and with only one of the two
   `cargo xtask tools-reuse` fails, as the tools' units aren't in the test
   build.
6. `crates/cli/src/contract/bake.rs`: `no_times`, its argument, its usage,
   the skipped stage and the text; set it in `export.rs`'s `bake_pack` and
   `export/playdate.rs`'s `bake_input`. Regenerate the schemas and add
   their line to `versions.json`.
7. `crates/xtask/src/asset_times.rs` (new; registered in `main.rs`): make
   a game with `shuyi new grid` in `target/asset-times/` (as
   `compile_times` does with `make_game` and `Runner`), write the
   synthetic folder of about 300 MB into its `files/` from a fixed seed,
   and time with cargo's `Finished … in` line: the clean build, then the
   rebuild after one PNG changed (three times, the median), each with and
   without `disk-files`; and the tool program's start-up to its first
   answer. Report the peak working set (Windows) or max RSS (Linux).
   Then the bake and its peak memory, and the packed export's start-up and
   peak memory. `--mb <n>` sets the size. Write its numbers in
   `docs/formats.md`, *Measurements*, with the machine they ran on, and
   write the cache's ticket if they ask for it.
8. Docs: `docs/formats.md` (*Hot reload*: a `disk-files` build),
   `docs/contract.md` (the new input field), the new ADR, and the book's
   `site/content/learn/book/assets-and-formats.md`.

## Acceptance criteria

- [ ] A game made by `shuyi new grid`, built with `disk-files`, has none of
      its `files/` in its binary: the binary of a game with a 1 MB file of
      noise added is less than 1 MB larger than without it.
- [ ] In that build, a PNG changed in `files/` and a second `cargo build`
      compile nothing (`Fresh` for the game's package), and the running
      program shows the new picture under `run --watch`.
- [ ] After a file in `files/` changes, the build behind `cargo shuyi check`
      compiles no unit, and `cargo xtask tools-reuse` passes.
- [ ] A `disk-files` program whose `files/` can't be read shows the
      unreadable-files problem naming the folder, and doesn't panic.
- [ ] `cargo shuyi export` of a package built with `disk-files` is refused,
      naming the feature; a web build of it fails at compile time with the
      message from step 3.
- [ ] `bake_pack` decodes each baked asset 3 times (the bake, then the
      check's source and pack) and the Playdate's bake once, counted by a
      test kind whose format counts its decodes. `--content` with
      `--no-times` passes the flag on.
- [ ] A plain `shuyi bake` still gives both load times; with `--no-times`
      both are 0 and the text has no `load:` line.
- [ ] `cargo xtask asset-times` runs at about 300 MB, and
      `docs/formats.md` holds its numbers for both modes, the bake and the
      packed export. The completion notes name the cache's ticket and the
      slow start's, or say why there is none.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `DEBUG_FEATURES` refuses `disk-files`. `watch.rs` adds the feature
  only when the package has it (with the faked cargo the tests already
  use). The decodes counted, `--no-times` parsed and passed on.
  `asset_times` with the faked `Runner`, as `compile_times`' tests do.
- Snapshot / integration: CI's template job builds a new game with
  `disk-files` and runs its tool program once; the contract schema
  snapshot holds the new field.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
