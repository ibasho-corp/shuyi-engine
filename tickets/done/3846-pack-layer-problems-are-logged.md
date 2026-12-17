---
id: "3846"
title: "A game's pack layer logs each file it refused, once, on desktop and the web"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 3846 — A game's pack layer logs each file it refused

## Context

From 3842 (done): a native game's pack beside the program now opens by
its index ([ADR-0234](../../docs/adr/0234-a-pack-read-whole-opens-by-its-index.md)),
and a file changed since the bake reads as missing when the game first
asks for it. The web's stream (ADR-0128 §2) did so already.
`Layer::problems` (`crates/assets/src/bundle.rs`) lists each such file
once, with why (`FileError::Pack(PackError::Checksum)`, say), "for the
backend to log", but nothing calls it outside tests: checked on
2026-12-16, `grep -rn "\.problems()" crates` finds only
`crates/app/src/pack_file.rs`'s and `pack_file/stream.rs`'s tests.

So a player whose pack was damaged sees a missing-file error from the
game's load, and the log never says the pack's file was refused, nor
that baking it again fixes it.

## Nick input

None.

## Scope

**In:**
- `shuyi-app` logs each problem of the layer `OpenedPack::into_layer`
  makes, once, at `warn`, as `<file>: <error>: bake it again with the
  game's export` (the wording `PackFileError` uses), on desktop and the
  web.
- When to look: after each frame's loads, or where the app already
  reads the bundle between frames (`pack_file::pump` on the web); a
  problem already logged is not logged again.

**Out (do not do):**
- The Playdate's source (3315 does its own).
- Changing what a refused file reads as (missing stays).

**Estimated size:** about 120 lines.

## Implementation steps

1. In `crates/app/src/pack_file.rs`, keep the layer `OpenedPack`
   made where `shuyi-app` can read it each frame, and the paths of the
   problems logged so far (by path, not a count: a pack read whole lists
   its problems in path order, not in the order they were found).
2. After each frame, read `Layer::problems()` and log those not logged
   yet, through the app's log (`log_sink`).
3. Say so in `docs/formats.md`'s *The pack* (the paragraph on a file
   changed since the bake).

## Acceptance criteria

- [x] A pack beside the program with one file's bytes flipped logs one
      warning naming that file and "bake it again", however often the
      file is read.
- [x] The web's stream logs the same for a refused file.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/app/src/pack_file.rs`): the flipped file is logged
  once after three reads; a pack with no problem logs nothing.

## Completion notes

- `OpenedPack::into_layer` puts the layer it makes in a process-wide
  watch (`pack_file::WATCH`, a `Mutex`: `Layer` is `Send + Sync`, and
  Hello, Grid keeps its pack's layer in a `static OnceLock`, so a game may
  lay its pack on any thread). After each frame `run`'s loop calls
  `pack_file::log_problems`, which logs at `warn` (target `assets`) each
  problem whose path it hasn't logged yet: `<file>: <why>: bake it again
  with the game's export` for a file whose bytes are refused
  (`FileError::Pack`), on desktop and the web.
- Deviation: a file the web's stream couldn't read because the page's
  fetch broke (`FileError::Source`) is logged once too, but with what the
  page said and without "bake it again": baking again doesn't fix a
  network error.
- Deviation: what was logged is kept by path, not by a count (step 1):
  `LazyPack::problems` lists its problems in path order, so a count
  would miss a file read later whose path sorts first.
- Tests: `a_refused_file_is_logged_once_however_often_it_is_read` and
  `a_pack_with_no_problem_logs_nothing` (`pack_file.rs`, through
  `OpenedPack::into_layer`);
  `a_streamed_file_changed_since_the_bake_is_logged_once_with_bake_it_again`,
  and the broken-stream test now checks its one line (`pack_file/stream.rs`).
- `docs/formats.md`'s *The pack* says so, for desktop and the web.

Breaking: none (no public item changed).
Behaviour: shuyi-app: a game whose pack beside the program has a file changed since the bake logs one warning for it, `<file>: <why>: bake it again with the game's export`, after the frame that first read it; on the web, a file past where the page's fetch broke logs one warning with what the page said. Searched the game: `gh search code --repo ibasho-corp/visions-of-shuyi 'pack_beside_program'` (its `startup` and the story preview lay the pack with `into_layer`; nothing reads the log's warnings).
Book: none, no public API changed and the book has no chapter on a damaged pack; `docs/formats.md`'s *The pack* is the home.
Skills: none, no schema, template, format or problem code changed; the log line is not a problem code.
Guides: none, no new direction, module or move.
Follow-ups: none
