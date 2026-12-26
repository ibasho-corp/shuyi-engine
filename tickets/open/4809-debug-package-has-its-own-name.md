---
id: "4809"
title: "A debug package never looks like a release one: its own name and folder, and the report says which it is"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/export.rs", "crates/cli/src/contract/export.rs", "crates/cli/src/bench.rs", "docs/contract.md"]
---

# 4809 — A debug package never looks like a release one

## Context

Found by the audit of 2026-12-21, and split off 4076 (done) on
2026-12-25: 4076 mends a web export's `wasm-opt`, which breaks nothing,
and this part is a breaking change.

`shuyi export` without `--release` makes a debug
package. `ExportCx::base` (`crates/cli/src/export.rs:488`) names it
`<bin>-<version>-<target>`, as it names the release one, in the same
`dist/export/<target>`. So a debug export replaces the release zip. The
answer's text (`crates/cli/src/contract/export.rs:887`) never says which
it was, and `export-report.json` has no field for it. A debug desktop
build is slow, opens a console window, and skipped the search for this
machine's paths.

Amended 2026-12-22 (audit): a debug export gets a folder of its own, so
that it and a release export don't refuse each other.

## Nick input

None.

## Scope

**In:**
- **The debug name.** A debug package and the folder in it end in
  `-debug` (`moon-1.0.0-windows-debug.zip`), and without `--out` a debug
  export goes in `dist/export/<target>-debug` (an edition's in
  `dist/export/<edition>/<target>-debug`; `ExportCx`,
  `crates/cli/src/export.rs:441-444`). So whoever uploads
  `dist/export/<target>` never uploads a debug build, and neither export
  refuses the other: for a game with a `disclosure` part, any file in the
  export's folder that the export didn't make is a `Beside` finding
  (`inspect`, `crates/cli/src/export/disclosure.rs:833-843`). Hello, Grid
  has such a part (`examples/hello-grid/shuyi.ron:144`). One `--out` for
  both still refuses the second.
- **`bench`.** `packages` (`crates/cli/src/bench.rs:921`) reads every
  `dist/export/*/export-report.json`: it skips one whose `release` is
  false. A report without the field reads as a release one
  (`#[serde(default = ...)]`, as `ExportOutput` denies unknown fields).
- **The answer and `export-report.json`** gain `release: true` or
  `false`. A debug export's text ends with one line: this build isn't for
  players, add `--release`.
- `docs/contract.md`'s `export` part, `docs/targets/desktop.md`, the
  book's export chapter and `skills/shuyi-ship/SKILL.md`.
- A `Breaking:` line for a debug package's new name and folder.
- **Either order with 4086:** if 4086 is done, a debug package's folder
  (`…-debug`) goes in its list of the folders an export made, like any
  other; if not, nothing to do (4086 lists it).

**Out (do not do):**
- Making `--release` the default: a quick local export stays quick.
- Refusing a recipient's copy of a debug build: it is refused today
  (`crates/cli/src/export/recipient.rs:150`).
- 3357's publish step, which exports with `--release` already.

**Estimated size:** about 220 lines (code 90, tests 90, docs 40).

## Implementation steps

1. Change `base()` and the default folder, then `bench`'s `packages`.
   Search `.github/workflows`, `templates/`, `skills/` and `tools/` for
   anything that builds a package's name itself. The export workflows run
   `--release`, so their names don't move.
2. Add `release` to `ExportOutput`, and the last line of a debug export's
   text.

## Acceptance criteria

- [ ] A debug and a release export of one game leave two packages, in `dist/export/<target>-debug` and `dist/export/<target>`, on a desktop target and on the web, also for a game with a `disclosure` part.
- [ ] `bench` measures the release package when a debug export is beside it.
- [ ] `export-report.json` and the JSON answer hold `release`, and a debug export's text ends with the line above.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `base()` for a debug and a release build, with and without an
  edition.
- Integration: the export text and report of a debug build.
- **Guard:** the test that a debug and a release package never share a
  name on any target the exporters list.

## Completion notes
