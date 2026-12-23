---
id: "4086"
title: "shuyi export and bench empty only the folders an earlier run of theirs made"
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

# 4086 — export and bench empty only what they made

## Context

Found while working 4077, by reading the code. `export` and `bench` take a
folder from `--out` and remove a whole folder inside it under a name they
compose, without asking what is there:

| Where | What it removes |
| ----- | --------------- |
| `export/desktop.rs` (`pack` for each desktop system, through `export.rs`'s `fresh`) | `<out>/<bin>-<version>[-<edition>]-<target>` |
| `export/web.rs` (`fresh`) | the same, for the web |
| `export/playdate.rs` (the `.pdx` it is about to make) | `<out>/<name>.pdx` |
| `bench.rs` (`Built::play`) | `<out>/runs/<run's folder>` |
| `bench.rs` (`Built::play_long`) | `<out>/long-runs/<scenario>-<1 or 2>` |

A folder of the maker's under one of those names is deleted. It takes that
exact name, so it is far less likely than 4077's `--audio .`, but it is the
same class (`AGENTS.md` rule 14). 4077 left it out: its Scope names four
places, and these need a proof chosen for each, since a marker in a package's
folder would ship with it.

Not in the class: `export`'s folders under Cargo's target directory and its
recipients' copies under `dist/recipients`, which are the tool's own.

**`export-report.json` is too late a proof.** `export` writes it last
(`crates/cli/src/contract/export.rs:510`), after `pack` has filled the
folder, and it holds one export only. An export that fails or is killed
part way leaves a folder no report names. So does the first of two packages
in one `<out>`: another version, or another target with the same `--out`.
With that proof the next export would be refused, and someone would have to
delete the folder by hand.

**The refusal must not come after the build.** `pack` calls `fresh`
(`crates/cli/src/export/desktop.rs:356`) after `cx.build`, and the
Playdate's `.pdx` is removed (`crates/cli/src/export/playdate.rs:949`)
after the bake. A refusal asked only there costs the whole release build.

Amended 2026-12-22 (audit): `export`'s proof is a list written before a folder is filled, in place of the report written after it, and the folders are asked about before anything is baked or built.

## Nick input

None.

## Scope

**In:**

- Each removal in the table goes through `contract::paths::readied`
  (ADR-0253), with a proof that an earlier run made the folder and that
  ships nothing extra.
- **`export`'s proof**, the `.pdx` included: a small list in `<out>`, beside
  the packages and never inside one, of the folders an export made there. A
  name goes in after `readied` allows the folder and before anything is
  written in it. A later export of another name keeps it. An export that
  removes its own folder (`remove_package`, and `web.rs`'s refusal) takes
  its name out, and the file too when no name is left.
- The disclosure gate knows the list: `inspect` in `export/disclosure.rs`
  adds it to `known`. Any other file in `<out>` is a `Beside` finding, which
  refuses the export of a game with a `disclosure` part.
- **`bench`'s proof:** a marker in `runs` and in `long-runs`, written before
  the first folder in them is filled.
- A folder left by an older version is accepted if `export-report.json`
  names its package; else it is refused once. A `Behaviour:` line says so.
- **The question is asked before the export bakes or builds**, with
  `contract::paths::emptiable`, and `readied` asks it again when it empties
  the folder.
- **Either order with 3399:** if 3399 is done, ask `emptiable` in each
  exporter's `ready`; if not, ask it before `live_link::refuse` in
  `contract::export`'s `build`, and 3399 moves it.
- **Either order with 4076:** if 4076 is done, a debug package's folder
  (`…-debug`) goes in the list like any other; if not, nothing to do (4076
  puts it there).

**Out (do not do):**

- `web.dist`, `bake --audio`, `reveal` and `private_assets` (4077).

## Implementation steps

1. Write the list's reader and writer, and add it to the disclosure gate's
   known files.
2. Give each place in the table its proof and call `readied`. Ask
   `emptiable` with the same proof before the export bakes or builds.
3. Lower the counts, and rewrite the reasons, in `contract/paths.rs`'s
   `REMOVES_FOLDERS`.

## Acceptance criteria

- [ ] A folder of files under each name in the table, which no run made, is refused and keeps every file.
- [ ] An export refused for such a folder bakes and builds nothing.
- [ ] A second `export` and a second `bench` into the same `--out` work.
- [ ] An export that fails after its folder is made can be run again.
- [ ] For a game with no `disclosure` part, exports of two targets into one `--out`, then of the first again, work.
- [ ] A game with a `disclosure` part exports twice, and the list isn't a finding.
- [ ] A package holds no file it didn't hold before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: each name in the table, unproven and proven; an export
  stopped after `readied`, then run again.
- Unit: a name kept by a later export of another name, and taken out with
  its folder.
- **Guard:** 4077's `REMOVES_FOLDERS` test, with each entry's reason true.

## Completion notes
