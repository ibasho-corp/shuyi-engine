---
id: "3846"
title: "A game's pack layer logs each file it refused, once, on desktop and the web"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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
   made (or its `Files`) where `shuyi-app` can read it each frame, and
   a count of the problems logged so far.
2. Each frame (beside `pump`), read `Layer::problems()` and log those
   past the count, through the app's log (`log_sink`).
3. Say so in `docs/formats.md`'s *The pack* (the paragraph on a file
   changed since the bake).

## Acceptance criteria

- [ ] A pack beside the program with one file's bytes flipped logs one
      warning naming that file and "bake it again", however often the
      file is read.
- [ ] The web's stream logs the same for a refused file.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/app/src/pack_file.rs`): the flipped file is logged
  once after three reads; a pack with no problem logs nothing.

## Completion notes

*(Filled in by the session that completes the ticket.)*
