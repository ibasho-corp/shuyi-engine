---
id: "4811"
title: "A web export with music kept in another folder ships it once, matched by the name it ships under"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] With the two settings above and a track in `private/files/music`, a
      web export has the track once, at `music/`, and a desktop export has
      it at `music/` too.
- [ ] The same with `web.voice`.
- [ ] The folder missing and not `optional`: the web export is refused,
      naming it. `optional: true`: it exports, with an empty folder.
- [ ] `beside: [(path: "music")]` with `web.music: "music"` exports as
      today, byte for byte.
- [ ] A `beside` file or folder that ships under any other name the
      package holds is still refused.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the function over both folders, with a `name`, without one, with
  an edition's `beside`, and with none.
- Integration: a web package's file list for each case above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
