---
id: "4077"
title: "shuyi bake --audio empties only a folder an earlier bake made, and removes nothing before its arguments are checked"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-22
touches: ["crates/cli/src/contract/bake.rs", "crates/cli/src/reveal/kit.rs", "crates/cli/src/web.rs", "crates/cli/src/private_assets.rs", "crates/cli/src/export/playdate.rs"]
---

# 4077 — bake --audio empties only its own folder

## Context

Found by the audit of 2026-12-21, by reading the code.
`shuyi bake --audio <folder>` deletes the folder it is given, whatever is
in it. `clear_audio` (`crates/cli/src/contract/bake.rs:458`) checks that
some `--target` was given, then runs
`fs::remove_dir_all(project.root.join(folder))` (line 469).

- `--audio .` deletes the whole game. `--audio crates/game/files` deletes
  its data. An absolute path deletes that folder, since `join` takes an
  absolute path as it is.
- `bake` calls it first (line 478), before it looks at `--content`, at
  the target's name, or at `--check`. So `--target playdat --audio files`
  deletes `files` and then says there is no such target. `--check`, which
  should write nothing, deletes too.
- An agent can do it over MCP. 3761 (done) refuses only an output path
  that leaves the project (`crates/cli/src/contract/paths.rs`), so
  `audio: "src"` passes. That is why this one was left: 3761 asked where
  a path leads, not what is already there.

The same act is written three more times, each with its own rule:

| Place | What it empties | Its rule today |
| ----- | --------------- | -------------- |
| `reveal/kit.rs:303` `ready` | `reveal`'s `out` | only a folder with a kit's manifest |
| `web.rs:392` `refuse_dist` | `web.dist` | not one that holds the project, a source, `.git` or a `Cargo.toml` |
| `private_assets.rs:215` `copy_out` | a `private_assets` copy's `to` | none |

## Nick input

None.

## Scope

**In:**
- **One helper** that readies an output folder. It refuses an empty path,
  `.`, and any folder that is or holds the project, a `.git` or a
  `Cargo.toml`. It refuses a folder that isn't empty unless the caller's
  own proof says an earlier run made it. The error names the folder and
  the fix.
- **`bake --audio`** leaves a small marker file in its folder, and that
  is its proof. The rule holds on the command line and over MCP.
- **Nothing is removed early.** The target, the content root and the
  arguments are checked first. `--check` never removes anything.
- **The other three use the helper**, each with a proof that fits it: the
  kit keeps its manifest. `web.dist` keeps its list of sources and needs
  no marker, since its files are shipped as they are and a folder from an
  older build has none. `copy_out` gets the project, `.git` and
  `Cargo.toml` refusals.
- **The Playdate export** bakes into its own `baked-audio` folder and then
  moves every file of it into the package (`place_audio`,
  `export/playdate.rs:737`). The marker must not go along.
- `docs/contract.md`'s `--audio` line, and a `Behaviour:` line: an audio
  folder made before the marker existed is refused once. Delete it by
  hand, and the next bake marks its own.

**Out (do not do):**
- Outputs that overwrite one file (`--out`, `--sheet`).
- How the command line reads paths in general: a person may still name a
  folder outside the project.

**Estimated size:** about 250 lines (code 110, tests 120, docs 20).

## Implementation steps

1. Write the helper beside `inside` in `contract/paths.rs`, reusing
   `web.rs`'s `resolved` and `is_under`.
2. Move `clear_audio` to just before the audio is written. With
   `--content`, the tool program that is built does the bake with the same
   arguments (`bake.rs:350`), so check that it readies the folder once and
   that the second pass isn't refused.
3. Move the other three to the helper.

## Acceptance criteria

- [x] `--audio .`, `--audio crates/game/files`, an absolute path to a folder with files in it, and an empty path are each refused, and every file is still there.
- [x] `--audio out --target playdat` and `--check --audio out` leave `out` as it was.
- [x] A second bake into the folder the first one made works, and leaves no file of the first that the second didn't write.
- [x] MCP's `bake` with `audio: "src"` is refused.
- [x] A Playdate export's package holds no marker file.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the helper on each refused kind of folder, an empty one, a missing
  one and one with a proof.
- Integration: the cases above through `bake`, on the command line's
  parser and through MCP.
- **Guard:** a test reads `crates/cli/src` outside its tests and fails on
  a `remove_dir_all` in a file that isn't on a short list, each with why
  it is safe (a temporary folder, a staging folder of its own). A new
  whole-folder removal of a given path then has to go through the helper.

## Completion notes

`contract::paths::{emptiable, readied}` is the one place a folder someone
names is emptied for output, used by `bake --audio`, `reveal`, `web.dist`
and a `private_assets` copy (ADR-0253). `bake --audio` marks its folder
with `.shuyi-bake-audio` and removes nothing until its arguments are
checked; `--check` removes nothing; the Playdate package leaves the mark
out. `docs/contract.md` and the book's web section are updated.

No deviation from the steps.

No break: nothing public changed.

Behaviour: shuyi-cli: `bake --audio` refuses (`SH3004`) a folder with files in it that no earlier bake marked, an empty path, and one that is or holds the project, a `.git` or a `Cargo.toml`; an audio folder made before this is refused once: delete it by hand, and the next bake marks its own.
Behaviour: shuyi-cli: an output folder named through a link and a `..` after it is refused; an empty one is kept as it is.
Behaviour: shuyi-cli: a web build, or a `private_assets` copy, that would hold a `.git` or a `Cargo.toml` is refused before it replaces anything.
Behaviour: shuyi-cli: `bake --audio` with `--check`, or with a wrong target or content root, removes nothing.
Behaviour: shuyi-cli: a `private_assets` copy's `to`, `reveal`'s `out` and `web.dist` are refused when they are or hold the project, a `.git` or a `Cargo.toml`, at any depth.

The game's one copy (`voice`) and its `web.dist` (`dist/web`) are not
refused (its `shuyi.ron`, read with `gh api`; `gh search code` for
`--audio` found no use).

Skills: none, no schema, template, format or problem code changed; no skill names `--audio`.

Playdate: none, the package holds what it held: the audio bake's mark stays out of it

Guard: `a_whole_folder_is_removed_only_where_the_list_says_why_it_is_safe` reads every source of `shuyi-cli` outside its tests

Follow-ups: 4086

Coordinated: 3747 (shares `docs/contract.md` on other lines; whoever lands second merges `main`)
Coordinated: 3079 (shares the book's `targets-and-export.md` on other lines; this ticket lands after it)
Coordinated: told 3240, 4248 and 4250; no overlap answered
