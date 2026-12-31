---
id: "4801"
title: "The Playdate export works with cargo's target folder on another drive, and a stopped audio bake never leaves a cut track for the next export"
type: bug
milestone: "Engine: Playdate"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/export/playdate.rs", "crates/cli/src/export/playdate/audio.rs", "docs/targets/playdate.md"]
---

# 4801 — The Playdate export's moves and its audio cache

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

Found by the audit of 2026-12-22, by reading the code. None of it was run.

**1. The export can't cross drives.** The bake writes `game.pack` and
`baked-audio` in the export's folder, inside the project
(`playdate::bake_input`, `crates/cli/src/export/playdate.rs:319`). The
export then moves them into `<cargo's target folder>/playdate/…`
(`Dirs::of`, `:402`) with `fs::rename` (`:747` and `:930`). A rename can't
cross drives or file systems. So when `CARGO_TARGET_DIR` names another
drive, every Playdate export fails with `move the pack …`, after the bake.
`place_audio` also walks the folder with `names.flatten()` (`:745`), which
drops an entry it can't read, so a sound could be missing with no error.

The other renames of `crates/cli/src` stay inside one folder:
`ExportCx::place_pack` (`export.rs:620`), `web.rs:449` and `:725`,
`contract/patch.rs:686`, `contract/voice.rs:432`,
`worktrees/seed.rs:455` and `mcp/aside.rs:209`.

**2. A stopped bake poisons the cache.** `playdate::audio::bake`
(`crates/cli/src/export/playdate/audio.rs:314-333`) writes each converted
track straight to its cache name and later trusts it because the file is
there (`cached.is_file()`). A bake stopped in the middle of that write
(Ctrl+C, a tool's time limit, a full disk) leaves a cut WAV. Its name
holds the source's checksum, so every later export of that source ships
the cut track until someone deletes the folder.

**3. The tracks are converted one after another**, though each is
independent and `pool::run` (`crates/cli/src/pool.rs:27`) exists. The
module's own docs say decoding music takes seconds. Only a source's first
bake pays, as later ones hit the cache.

Also, `docs/targets/playdate.md:245` says the cache is in cargo's target
folder. It is in the project's `target/shuyi/audio-v<FORMAT>`
(`contract/bake.rs:429`).

## Nick input

None.

## Scope

**In:**
- One move for what crosses from the project into cargo's folder: rename,
  and if that fails, copy (a folder with `web::copy_tree`) and then remove
  the source. If both fail, the error gives both reasons. Both renames of
  `playdate.rs` use it.
- `place_audio` fails, naming the folder, on an entry it can't read.
- The cache is filled by a write to a temporary name in the cache folder
  and a rename into place, so a file under a cache name is always whole.
- `FORMAT` goes up by one, so tracks already cut are never read again.
- The missing tracks are converted on `pool::cores()` threads, 8 at most.
  A stereo track of 3 minutes is about 32 MB decoded (180 s × 44,100 × 2
  channels × 2 bytes) and half that again as mono, so 8 threads hold about
  380 MB at worst.
- The sentence in `docs/targets/playdate.md`.
- **Either order with 3395** (one helper that waits out a short Windows
  hold): if 3395 is done, `moved` lives in its `held.rs`, its first try is
  `held::replace`, and the cache's rename is `held::replace`; if not,
  nothing to do (3395 moves them there).
- **From 3393 (done):** the bake reads with `shuyi-sound`, and `FORMAT` is
  2. This ticket raises it by one more, since it changes what a cached track
  holds.

**Out (do not do):**
- Loop tags in a baked track, resampling, or any change to the WAV's
  bytes.
- Voice clips.
- Moving the cache.
- `bake`'s signature: `export::playdate::audio` is used outside this
  repository. The worker searches the game for it first, to confirm which
  functions it calls.
- Building the Simulator's part alone for `--run`.

## Implementation steps

1. In `export.rs`, add `moved(from, to)` over an inner function that takes
   the rename as an argument, so a test can make it fail. Use it at
   `playdate.rs:747` and `:930`, and replace `flatten()`.
2. In `audio.rs`, split `bake` in two passes:
   - list the cache keys the jobs need, each once (two jobs with the same
     bytes share one), keep those not in the cache, and convert them with
     `pool::run`. Each writes `<key>.<process id>.tmp`, then renames it to
     its key. If the rename fails and the key is there now, another
     process made it: go on;
   - copy every job's file from the cache into `into`, in the jobs' order,
     on this thread.
   The first error in the jobs' order is the one answered, as `pool::run`
   gives it.
3. Remove a leftover `.tmp` of this process when a conversion fails.
4. Raise `FORMAT`.
5. Time the audio bake of the largest example with music, before and
   after, with an empty cache, and write both in the completion notes. If
   no example has more than one track, say so and give the one number.

## Acceptance criteria

- [ ] With a rename that always fails, the pack and a folder of sounds
      still arrive in the build's folder with the same bytes, and the
      sources are gone (unit tests).
- [ ] An export with `CARGO_TARGET_DIR` on a second drive gets past the
      moves (by hand on a machine that has one and the SDK; say in the
      completion notes if it couldn't be tried).
- [ ] **Guard:** a test puts a cut file under a temporary name in the
      cache; the bake ignores it and ships the whole track. Another makes
      a conversion fail and finds no file under a cache name.
- [ ] **Guard:** a test reads `crates/cli/src/export/playdate.rs` and
      fails on a bare `fs::rename`.
- [ ] The files baked on 1 and on 4 threads are byte-equal, and so is the
      error when two jobs fail.
- [ ] Two jobs with the same bytes are converted once.
- [ ] `docs/targets/playdate.md` names the cache's real folder.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `moved` for a file and for a folder, with the injected failure;
  the audio cases above, beside
  `the_bake_is_cached_by_what_the_source_holds`
  (`playdate/audio/tests.rs:338`), which must still pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
