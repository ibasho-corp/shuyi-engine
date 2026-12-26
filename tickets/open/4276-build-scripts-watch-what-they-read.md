---
id: "4276"
title: "Each build script watches what its crate embeds and nothing else: an added file is never missed, and a test edit recompiles no library"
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

# 4276 — Each build script watches what its crate embeds and nothing else

## Context

From the audit of 2026-12-22. A build script that prints no
`rerun-if-changed` runs again when any file of its package changes, and
then the package's library compiles again. One that prints any such line
is watched by those lines alone. `shuyi::files!` embeds a folder with a
procedural macro, which can't tell Cargo to watch the folder's list of
files, so the build script must
([ADR-0138](../../docs/adr/0138-a-games-files-embedded-as-a-table-of-our-own-shuyi-embed.md)
§4). The workspace's scripts are wrong in both directions.

**Too little: an added file is silently missing.**
`examples/snake/build.rs:8` and `examples/trails/build.rs:8` print only
`cargo:rerun-if-changed=build.rs`, and both crates embed
`$CARGO_MANIFEST_DIR/files` (`examples/snake/src/lib.rs:34`,
`examples/trails/src/lib.rs:46`). Add `files/sfx/new.sfx.ron` to Snake
and build: no file Cargo tracks changed, so the program runs with the old
table. A changed or removed file does rebuild, through `include_bytes!`.
Read from the code; step 1 reproduces it.

**Too much: every edit recompiles the library.** These print nothing:

| Script | What it needs watched |
| --- | --- |
| `examples/hello-grid/build.rs` | itself, `files`, `files@playdate` |
| `site/snippets/build.rs` | itself, `files` |
| `crates/app/build.rs` | itself |
| `crates/playdate/build.rs` | itself |

So a one-line edit in `examples/hello-grid/tests/it/pointer.rs`, or a
snapshot that insta writes, recompiles Hello, Grid's library, its two
programs, two examples and test programs: about ten units where one
changed, counted from its targets, not timed. Hello, Grid is the example
most tickets' tests run on. An edit under `crates/app`'s tests rebuilds
`shuyi-app` the same way.

**It was fixed before, for one instance.** 3082 (done) gave the template's
script its lines ("so it no longer reruns on every change in the
package"), and ADR-0138's *Consequences* describe the first trap for the
template. Neither looked at the examples. Nothing checks it.

## Nick input

None.

## Scope

**In:**
- The lines of the table above, and `cargo:rerun-if-changed=files` in
  Snake's and Trails' scripts.
- `examples/hello-grid/build.rs`'s module doc (lines 9-11), which says why
  it prints none. ADR-0138 §4's sentence about Hello, Grid.
- `site/snippets/build.rs` is the `build.rs` that the book's web chapter
  shows (`ANCHOR: build`): the shown code gains the two lines and one
  sentence why.
- `shuyi_assets::files!`'s doc (`crates/assets/src/bundle.rs:113-116`)
  says that a script which prints any other `rerun-if-changed` turns off
  Cargo's own watch, so it must name the folder.
- **The guard**, for the whole class: a test in xtask over the build
  scripts of the workspace's members and of the template.
  - Each prints at least one `rerun-if-changed`, or writes its tables with
    `shuyi_embed::Table`, which prints them.
  - When the crate's sources call `files!` with a folder, its script
    prints a line for that folder, or for the variable the template uses.

- **Either order with 4559** (a new game's `build.rs` is one call,
  `shuyi_embed::game_build()`): if 4559 is done, the guard passes a script
  that makes that call, which prints the lines, and reads its sources for
  `game_files!` beside `files!`; if not, nothing to do (4559 adds both).

**Out (do not do):**
- The tutorial steps' scripts (`site/tutorial/*/crates/game/build.rs`):
  they print nothing, which is right for a reader's first game, if slow.
  They aren't members of the workspace.
- `crates/cli/build.rs` and the `dist/` folder (4251 does it).
- A game that reads its files from disk (2270 does it).

## Implementation steps

1. Reproduce both on the pinned cargo, with the output in the notes:
   - build Snake, add `files/zz.txt`, build again: `Fresh`;
   - `cargo test -p hello-grid --no-run`, touch
     `examples/hello-grid/tests/it/pointer.rs`, run it again with `-v`:
     the units compiled, and the seconds.
2. Check that every file a script leaves unwatched is no input of its
   crate, or is one rustc tracks: search each crate for `include_str!`,
   `include_bytes!`, `include!` and `files!`.
3. The scripts, their docs, the book's page.
4. The guard, seen failing on today's six scripts.
5. Step 1 again.

## Acceptance criteria

- [ ] A file added to `files/` of Snake, Trails and Hello, Grid is in the
      next build's table.
- [ ] After touching `tests/it/pointer.rs`, `cargo test -p hello-grid
      --no-run` compiles only the `it` test program, and after touching a
      file in `crates/app`'s tests, `shuyi-app`'s library stays `Fresh`.
      Both times, before and after, are in the notes.
- [ ] **Guard:** the test fails for a script that prints nothing, and for
      one that embeds a folder and doesn't watch it (a fixture each), and
      names the script and the missing line.
- [ ] The web chapter's code block shows the new script, and says why it
      watches `files`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard's reader on fixtures (nothing printed, `cargo:` and
  `cargo::` forms, a `Table`, a folder embedded and not watched, a crate
  with no build script, which ADR-0138 §4 allows).

## Completion notes

*(Filled in by the session that completes the ticket.)*
