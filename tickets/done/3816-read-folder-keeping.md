---
id: "3816"
title: A folder read into a layer, and watched, leaving out the files a filter refuses
type: feature
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3816 — A folder read into a layer, and watched, leaving out the files a filter refuses

## Context

1. **The game ticket:** game#1270
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1270-read-the-games-folders-through-a-read-folder-that-leaves-files-out.md`).
2. **The job:** read a folder of the game's files from disk, and watch it,
   without the files that are not the game's (a `README.md`, an editor's
   backup, a folder of test data).
3. **The friction numbers** (the game's `docs/engine/friction.md`, game
   ticket 1209): estimate 160, measured 180, 1.1×, with a workaround for
   an engine assumption. Under `cargo shuyi run --watch` the game reads
   its folders with `shuyi_app::read_folder`, which keeps every file; its
   builds embed no `README.md`, and one in the layer stops its content
   loading. So it keeps a second layer per folder without those files and
   copies each change across from the watched one (about 45 lines, marked
   `// engine-friction: 1270`).
4. **The generic shape:** `read_folder` with a filter of the paths to keep
   (a `fn(&str) -> bool` on the path in the layer), applied when the
   folder is read and each time the platform polls it
   (`crates/app/src/watch.rs`). A refused file is never in the layer and
   never reported as changed.
5. **A game that isn't tactics:** a farming game's mod loader that reads
   a player's mod folder and skips `README.md`, `.git/` and `*.bak`
   (2147's mods read each mod with `read_folder`); a platformer's level
   folder edited in an editor that leaves `~` backups beside each level.

ADR-0095 chose a new function over a flag on `read_folder` (its
*Alternatives*: a flag breaks every caller); this follows it.

## Nick input

None.

## Scope

**In:**
- `shuyi_app::read_folder_keeping(path, name, max_file_bytes, keep:
  fn(&str) -> bool) -> Result<Layer, FolderError>`: `read_folder`, with
  only the files whose path in the layer `keep` accepts. Watched exactly
  as `read_folder` is (a build with debug tools). Additive: no break.
- The `Poller` skips a path `keep` refuses: it is never read, put in the
  layer or reported in `Platform::changed_files`.
- A file `keep` refuses is never read, so one over the limit or
  unreadable there is no error.
- Docs: the book's *Assets and formats* page beside `read_folder`, and
  `docs/platform-backends.md`'s paragraph on the watched folders.

**Out (do not do):**
- A filter on `read_watched_folder` (no caller wants one yet; the
  internal `read` takes it, so it is a one-line addition later).
- Skipping a refused folder without walking it (the filter sees file
  paths only).
- Glob patterns or a filter type: a plain function is enough.

## Implementation steps

1. `crates/app/src/folder.rs`: `read` takes `keep: fn(&str) -> bool`;
   `read_folder` and `read_watched_folder` pass one that keeps all. The
   walk skips a file `keep` refuses before reading it. New public
   `read_folder_keeping`, re-exported in `crates/app/src/lib.rs` beside
   `read_folder`.
2. `crates/app/src/watch.rs`: `note_folder` and `Watched` keep `keep`;
   `Watched::poll` skips a path it refuses.
3. Docs as in Scope.

## Acceptance criteria

- [x] A folder read with a filter leaves the refused files out of its
      layer, and a refused file over the limit is no error.
- [x] A poll of such a folder neither reads, replaces nor reports a
      refused file that changed, and still reports a kept one.
- [x] `read_folder` and `read_watched_folder` behave as before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`folder.rs`): a filtered read leaves out `README.md` at any depth
  and a refused file over the limit.
- Unit (`watch.rs`): a poll over a fake disk with a refused and a kept
  file changed reports only the kept one.

## Completion notes

`shuyi_app::read_folder_keeping(path, name, max_file_bytes, keep)` reads a
folder as `read_folder` does with only the files whose path in the layer
`keep` accepts; the walk skips a refused file before it is read, and the
`Poller` (`watch.rs`, `Watched::keep`) skips one at each poll. The internal
`read` takes the filter, and `read_folder` and `read_watched_folder` pass
one that keeps every file, so they are unchanged. No ADR: it follows
ADR-0095's choice of a new function over a flag.

The game deletes its second layer and the copy of each change across
(game#1270, about 45 lines) once its pin passes this.

Book: `site/content/learn/book/assets-and-formats.md`, *Layers*.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no new direction, module or move.
Game: game#1270
Follow-ups: none
