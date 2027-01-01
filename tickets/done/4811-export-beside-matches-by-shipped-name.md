---
id: "4811"
title: "A web export with music kept in another folder ships it once, matched by the name it ships under"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4811 — A web export with music kept in another folder ships it once, matched by the name it ships under

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`,
   "`export.beside` and `web.music` are told apart by path, not by name").
   It works around it, so it doesn't wait.
2. **The job:** a game whose tracks lie outside the folder players get
   them in ships them on the desktop and on the web with one setting.
3. *(No friction review: a bug.)*
4. **The generic shape:** `shuyi.ron` says twice where music goes.
   `web.music` (and `web.voice`) is a folder of the project that the web
   build copies to the same path beside the page. `export.beside` has a
   `path` and an optional `name` to ship it under. A web export leaves out
   a `beside` item the web build ships already, but `in_web_build`
   (`crates/cli/src/export.rs`) compares only the item's `path`. With
   `beside: [(path: "private/files/music", name: "music")]` and
   `web.music: "music"`, the web build makes `music/`, empty when the
   project has no such folder, and `copy_beside` then refuses the export:
   "`export.beside` ships … which the package already holds" (`SH1002`).
5. **An example from another genre:** a visual novel whose voice clips are
   kept in `recordings/final/` and played from `voice/`.

**Leaving the item out by its name alone isn't enough:** the web build
would then ship the empty folder, and a game with no music would export
with an ok answer.

No earlier ticket fixed this: 3075 (done) added `beside` and wrote the
comparison by path.

## Nick input

None.

## Scope

**In:**
- One function that says, for a project, which folder the web build's
  music and voice come from: the `beside` item that ships under the
  folder's path (`beside_name`), else the project's folder of that path,
  as today. The edition's own `beside` counts where an edition is
  exported.
- The web build copies from that folder, by its own rules (`.ogg` for
  music, `.ogg` and `.ron` for voice), and the item is left out of
  `copy_beside`. Its `optional` keeps its meaning: a missing folder that
  isn't optional refuses the export, on the web too.
- `cargo shuyi web` uses the same function, so a debug page plays the same
  music.
- The exposure report names the folder the files came from.
- `docs/contract.md`'s `export` part and the `shuyi-ship` skill say it.

**Out (do not do):**
- A change of `shuyi.ron`'s fields. No public API breaks; a new argument
  to a public function of `shuyi-cli` is a new function beside it.
- Matching anything but the music and voice folders.
- Music formats on the web (3352).

## Implementation steps

1. Write the failing test first: the fixture of
   `crates/cli/src/export/tests.rs` (near `in_web_build`'s own test) with
   the two settings above.
2. Add the function beside `in_web_build` and use it there, in
   `copy_music` and `copy_voice`'s callers and in `game_files`
   (`crates/cli/src/web.rs`).
3. The exposure report's source line (`crates/cli/src/export/web.rs`,
   `shipped`).
4. The docs.

## Acceptance criteria

- [x] With the two settings above and a track in `private/files/music`, a
      web export has the track once, at `music/`, and a desktop export has
      it at `music/` too.
- [x] The same with `web.voice`.
- [x] The folder missing and not `optional`: the web export is refused,
      naming it. `optional: true`: it exports, with an empty folder.
- [x] `beside: [(path: "music")]` with `web.music: "music"` exports as
      today, byte for byte.
- [x] A `beside` file or folder that ships under any other name the
      package holds is still refused.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the function over both folders, with a `name`, without one, with
  an edition's `beside`, and with none.
- Integration: a web package's file list for each case above.

## Completion notes

A web export, and `shuyi web`, now copy `web.music` and `web.voice` from
the folder `export.beside` ships under that path, once
(`crates/cli/src/export/web_folders.rs`). An edition's `beside` counts.
The exposure report names that folder (`export.beside: <folder>/<file>`).

Choices the ticket left open:

- Two files under one name are refused, naming both: two `beside` folders
  under it, and a track or voice file of the project's own folder that the
  shipped folder doesn't hold under the same name with the same bytes
  (before, the web export refused any project's folder there). A folder
  whose files are all in the shipped one is accepted.
- A name that differs from the web folder's by case alone is refused on
  every system; Windows already refused it, Linux shipped two folders.
- A missing `optional` folder leaves the project's own folder to ship:
  empty for music if there is none; no `voice/` at all, as before.
- A `web.music` of two or more folders (`assets/music`) is matched by no
  `beside` row, whose name is one plain name; nothing changes for it.
- `beside: [(path: "./music")]` with `web.music: "music"` was refused and
  now exports: the two are compared as package paths.

The criteria were checked by the tests of
`crates/cli/src/export/tests/web_folders.rs` (web packages' file lists with
a stand-in binary; the desktop copy by `copy_beside`). No export of a
real wasm build and no `shuyi web` run was made.

Breaking: none
Behaviour: shuyi-cli: a web export and `shuyi web` copy music and voice from the folder `export.beside` ships under `web.music`'s or `web.voice`'s path, instead of refusing the export (or, for `shuyi web`, copying the project's folder)
Behaviour: shuyi-cli: a web export refuses a `beside` folder named as the web folder but for case, and `shuyi web` refuses what an export would of those folders
Book: none, the chapter's words on `beside` stay true; the site's llms-full.txt is over its budget, and docs/targets/desktop.md and docs/contract.md say the new match
Web: none, the web shell's files didn't change, only which folder the export copies sounds from
Playdate: none, only a test's context gained the new field; the Playdate export is unchanged
Follow-ups: none
Guard: `a_web_package_holds_tracks_and_voices_kept_elsewhere_once` and `a_track_of_the_projects_folder_is_never_left_out_without_a_word` (`crates/cli/src/export/tests/web_folders.rs`)
