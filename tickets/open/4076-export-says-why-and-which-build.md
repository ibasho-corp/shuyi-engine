---
id: "4076"
title: "An export says why wasm-opt failed and retries it on one core, doctor checks wasm-opt, and a debug package never looks like a release one"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/web.rs", "crates/cli/src/export.rs", "crates/cli/src/contract/export.rs", "crates/cli/src/contract/doctor.rs", "crates/cli/src/bench.rs", "docs/contract.md"]
---

# 4076 — An export says why it failed and which build it made

## Context

Found by the audit of 2026-12-21. An export hides two things.

**Why it failed.** `wasm-opt` 133 crashes on Nick's Windows machine
unless it is held to one core. On an empty module of 8 bytes:

```text
$ wasm-opt -Oz -o out.wasm empty.wasm
Segmentation fault, exit 139 (3 runs of 3)
$ BINARYEN_CORES=1 wasm-opt -Oz -o out.wasm empty.wasm
exit 0 (3 runs of 3)
```

So `shuyi export web --release` can't work there, and nothing says why:

- `RealWasmOpt::optimize` (`crates/cli/src/web.rs:694`) keeps only
  `status.success()`. The export's whole error is `wasm-opt failed, and a
  release export needs it` (`web.rs:500`).
- `wasm-opt` first runs after the game has compiled, minutes in.
- `shuyi doctor` doesn't look for `wasm-opt` at all, broken or missing.
- The one-core way round is written only in a research page
  (`docs/research/3034-replacing-macroquad.md:487`).

3099 (done) made a release export need `wasm-opt`, and tested it missing,
not crashing.

**Which build it made.** `shuyi export` without `--release` makes a debug
package. `ExportCx::base` (`crates/cli/src/export.rs:488`) names it
`<bin>-<version>-<target>`, as it names the release one, in the same
`dist/export/<target>`. So a debug export replaces the release zip. The
answer's text (`crates/cli/src/contract/export.rs:887`) never says which
it was, and `export-report.json` has no field for it. A debug desktop
build is slow, opens a console window, and skipped the search for this
machine's paths.

**Either order with 3395:** if 3395 is done, `run_wasm_opt`
(`crates/cli/src/web.rs:722`) has an outcome of its own for an optimized
binary that couldn't be put in place: keep it apart from the new
`wasm-opt` error, and don't retry `wasm-opt` for it; if not, nothing to do
(3395 adds that outcome).

Amended 2026-12-22 (audit): a debug export gets a folder of its own, so
that it and a release export don't refuse each other.

## Nick input

None.

## Scope

**In:**
- **One retry.** When `wasm-opt` starts and fails, run it once more with
  `BINARYEN_CORES=1`. If that works, the export goes on, with a line
  saying the retry was needed.
- **A real error.** If the retry fails too, the error names the command,
  the exit status or signal, and the last lines the tool printed.
- **Checked first.** A release web export tries `wasm-opt` on a tiny
  module before it compiles the game, so a broken or missing tool stops
  it in about a second. `wasm_opt: optional` still only warns.
- **`shuyi doctor`** gets an optional check, `wasm-opt`: missing (with
  `WASM_OPT_HELP`), crashing, or working on one core only. Each says what
  to do. It never fails `doctor`, as the other optional checks don't.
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
- `docs/contract.md`'s `export` and `doctor` parts, `docs/targets/desktop.md`,
  the book's export chapter and `skills/shuyi-ship/SKILL.md`.
- A `Breaking:` line for a debug package's new name and folder.
- **Either order with 3399:** if 3399 is done, the early try of `wasm-opt`
  goes in the web exporter's `ready`, so its failure is listed with the
  other missing tools; if not, put it before `live_link::refuse` in
  `contract::export::build`, and 3399 moves it.
- **Either order with 4086:** if 4086 is done, a debug package's folder
  (`…-debug`) goes in its list of the folders an export made, like any
  other; if not, nothing to do (4086 lists it).

**Out (do not do):**
- Shipping or downloading `wasm-opt`, or an optimizer of our own.
- Making `--release` the default: a quick local export stays quick.
- Refusing a recipient's copy of a debug build: it is refused today
  (`crates/cli/src/export/recipient.rs:150`).
- 3357's publish step, which exports with `--release` already.

**Estimated size:** about 350 lines (code 170, tests 130, docs 50).

## Implementation steps

1. Let the `WasmOpt` trait give back the exit status and the output. Put
   the retry above it, so a fake can test it.
2. Change `base()` and the default folder, and `bench`'s `packages`.
   Search `.github/workflows`, `templates/`, `skills/`
   and `tools/` for anything that builds a package's name itself. The
   export workflows run `--release`, so their names don't move.

## Acceptance criteria

- [ ] With a fake that crashes unless `BINARYEN_CORES=1` is set, a release web export succeeds and says it retried.
- [ ] With a fake that always fails, the error holds the command, the exit status and the tool's last output line, and the game wasn't compiled.
- [ ] `doctor` tells the three states apart, and none of them fails it.
- [ ] A debug and a release export of one game leave two packages, in `dist/export/<target>-debug` and `dist/export/<target>`, on a desktop target and on the web, also for a game with a `disclosure` part.
- [ ] `bench` measures the release package when a debug export is beside it.
- [ ] `export-report.json` and the JSON answer hold `release`, and a debug export's text ends with the line above.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the retry, the error's text and the early check, over a fake
  `WasmOpt`; the `doctor` check over a fake `Probe`; `base()` for a debug
  and a release build, with and without an edition.
- Integration: the export text and report of a debug build.
- **Guard:** the fake that crashes on more than one core, and the test
  that a debug and a release package never share a name on any target
  the exporters list.

## Completion notes
