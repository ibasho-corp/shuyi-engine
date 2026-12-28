---
id: "3399"
title: "shuyi export says everything that will stop it before it bakes or compiles: the wrong system, every missing tool, a stale file beside the package, a bad web.dist"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/export.rs", "crates/cli/src/contract/export.rs", "crates/cli/src/export/desktop.rs", "crates/cli/src/export/web.rs", "crates/cli/src/export/playdate.rs", "crates/cli/src/export/disclosure.rs"]
---

# 3399 — An export says everything that will stop it before it builds

## Context

Found by the audit of 2026-12-22, by four reviewers. `build`
(`crates/cli/src/contract/export.rs:566-575`) runs `live_link::refuse`
(a `cargo tree` for each build), then `Exporter::prepare` (the bake and
its proof), then `Exporter::export`. Almost every reason an export can't
finish is only looked for inside `export`, one at a time.

**Found after the whole release build:**

| What | Where |
| ---- | ----- |
| `objcopy` missing (Windows, Linux) | `export/desktop.rs:364`, in `pack` |
| `web.dist` is a folder that may not be replaced | `web.rs:354`, in `package` |
| two `export.beside` items under one name, or one the package holds | `export.rs:835`, in `copy_beside` |
| the Playdate's `pdc` missing (`find_sdk` looks only for `pd_api.h`) | `export/playdate.rs:142`, `:555` |
| with a `disclosure` part, a file beside the package that this export didn't make | `export/disclosure.rs:833-843`, in stage 3 |

The last one hits every such game at each new version: the package's name
holds the version, so the old zip is such a file. The export builds
everything, refuses, and deletes the new package. ADR-0070 wants the
refusal; only its moment is wrong. (The template ships no `disclosure`
part, so a new game doesn't meet it.)

**Found after the bake, before the game compiles:** the wrong system
(`desktop.rs:182`: `export macos --release` on Windows bakes first), a
missing Rust target (`export.rs:739`, `export/web.rs:88`), `windres`
(`desktop.rs:586`), and the Playdate's SDK, arm gcc and missing `app`
part (`playdate.rs:906-912`). These waste a `cargo tree` and the bake:
little for a small desktop game, but the Playdate's bake decodes the
game's music, and an edition's compiles the tool program.

CI's cold `Export` step takes 2.9 to 5.3 minutes a target
(`ci-times.txt` of the audit, measured from its runs), the most a late
refusal costs. A warm local export loses less. An agent that lacks three
tools on Windows makes three such trips today.

`shuyi doctor` reports a missing `objcopy`, `windres` or wasm target, for
whoever runs it first.

## Nick input

None.

## Scope

**In:**
- **`Exporter::ready(&self, cx: &ExportCx) -> Vec<ExportError>`**, empty
  by default, so an exporter written elsewhere still compiles.
  `contract::export::export` calls it right after `ExportCx::of`, before
  `live_link::refuse`. Everything it returns goes in one answer: one
  problem reads as today; several are listed a line each, under the first
  one's code, ending "nothing was baked or built".
- **What each looks for:**
  - desktop: the system (alone: on the wrong one, the tools don't
    matter), the Rust target, `objcopy --version` for a release on
    Windows and Linux, `windres` with an `app` part on Windows, and the
    version numbers a resource or an `Info.plist` refuses
    (`Identity::numbers`, `short_version`);
  - web: the Rust target, the export's folder inside `web.dist`
    (`export/web.rs:93`), and `refuse_dist`, which takes the wasm's path
    and reads no build, so it runs as it is;
  - Playdate: the edition and the `playdate` feature (now in `prepare`),
    the `app` part, the SDK, `pdc`, arm gcc and the device's Rust target;
  - every target: names of `export.beside` that clash with each other, or
    with a file the package always holds.
- **`Exporter::outputs(&self, cx: &ExportCx) -> Vec<String>`**: the names
  this export will write in `cx.out` (the folder, the archive, the
  release's `.debug`, the pack between bake and package, the Playdate's
  `baked-audio`). Empty by default, which means "doesn't say", and skips
  the next check.
- **`disclosure::beside(cx, exporter, part)`**: with a part, every file in
  `cx.out` that is under none of those names and is neither report is
  refused with `SH3012`, all named at once. The package already there
  and both reports stay as they were.
- The late checks all stay. They are the proof, and a file may appear
  meanwhile.
- An amendment of ADR-0070 (§1 and §6: the files beside the package are
  looked at before the build too, and that refusal removes nothing).
- `docs/contract.md`'s `export` part, `crates/cli/errors/SH3012.md`, and a
  `Behaviour:` line.

**Out (do not do):**
- `--run` on a target with no run step. The package is made and kept, and
  `SH3010` says so: no work is lost.
- Running `doctor` from `export`, or installing anything.
- `codesign`: it comes with macOS. Check that on the CI runner; if it
  doesn't, add it to the desktop list.
- Undeclared files inside the package: they need the build.
- Reordering `check --target` or `recipient::refuse`, which already run
  before the bake.

**From 4076 (done):** the web exporter's `prepare` tries `wasm-opt` first
(`needs_wasm_opt`, `crates/cli/src/export/web.rs`). Move that into its
`ready`, so its failure is listed with the others.

**Either order with 4595** (`beside` by target): if 4595 is done, the
clash of names is looked for in the list that applies to the target; if
not, nothing to do (4595 changes which list the check reads).

**Either order with 4086:** if 4086 is done, `ready` also asks
`contract::paths::emptiable` of each folder the export will replace, so
its refusal comes before the build; if not, nothing to do (4086 asks it
there).

**Either order with 3335:** if 3335 is done, its protocol gains `ready`
and `outputs`, and its proxy passes them on; if not, nothing to do (3335
adds them to its first version).

**Estimated size:** about 650 lines (code 280, tests 290, docs 80).

**Split:** past 900 lines, split off step 5 (`outputs` and the files
beside the package) into a new ticket.

## Implementation steps

1. Add `ready` to the trait, a function that joins several `ExportError`s
   into one answer, and the call in `contract::export::export`. Test it
   with a fake exporter.
2. Desktop: `ready` from `System::here`, `installed`, `runs` and
   `windres`, which all exist in `desktop.rs` and `export.rs`.
3. Web: make `web::refuse_dist` reachable (`pub(crate)`), given the path
   `wasm_artifact_path` names.
4. Playdate: split `tools_here` into the part that finds tools, which
   `ready` calls, and the release remaps, which stay. `find_sdk` keeps its
   signature; `ready` looks for `bin/pdc` beside it.
5. `outputs` for the three exporter types, from `base()`, and
   `disclosure::beside`. List with `archive::entries(&cx.out, …)`, as the
   late check does, so an empty folder is no finding in either.
6. The clash of `export.beside` names: on the web, against
   `web::current_files` and the pack's name; on a desktop, against the
   program, the notices, the players' note, the pack and `share`.
7. The ADR, the docs and the skill `skills/shuyi-ship/SKILL.md`.

## Acceptance criteria

- [ ] An export for a system other than this one answers with a
      `GameTools` fake whose `bake` panics, and starts no `cargo tree`.
- [ ] With the Rust target, `windres` and `objcopy` all missing, one
      answer names all three, each with how to install it.
- [ ] A game with a `disclosure` part and last version's zip in
      `dist/export/<target>` gets `SH3012` naming it. Nothing is built,
      and the old files and reports are unchanged.
- [ ] The same game with no part exports as before.
- [ ] Two exports in a row of one version work on every target, with and
      without `--release` and with an edition.
- [ ] A `web.dist` that holds the project, and two `export.beside` items
      with one name, are refused with nothing built.
- [ ] A Playdate SDK without `bin/pdc` is refused before the bake.
- [ ] **Guard:** a test over `exporters()` checks that the tree, the
      archive and the debug file each exporter's `shipped` names are all
      in its `outputs`, so a new file beside a package can't be refused by
      its own early check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a fake exporter whose `ready` fails and whose `prepare` and
  `export` panic; the joined answer for one and for several problems; each
  exporter's `ready` with the finder of tools passed in, as `windres`
  already takes one; `disclosure::beside` over a scratch folder.
- Integration: the wrong-system export through `contract::export::export`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
