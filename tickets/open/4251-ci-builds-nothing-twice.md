---
id: "4251"
title: "CI's test, bench and export jobs compile nothing twice: the tool builds share the test build's features, and an example's output folder rebuilds nothing"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4251 — CI's test, bench and export jobs compile nothing twice

## Context

CI's test, bench, export and `web-render` jobs compile the engine or
`shuyi-cli` a second time, by accident. The times are from CI run
50916380063 where no other run is named.

**One test takes 5 to 7 minutes.**
`the_workspaces_games_build_their_tools_from_its_test_build`
(`crates/cli/tests/it/builds.rs`, 3932) took 311 seconds of the Linux
test phase's 386, 364 of the first Windows leg's 365, and 432 of macOS's
511. It runs `cargo test --workspace --no-run` and expects to find that
build made: "the build exists already, so this only reads it". That
stopped being true with 4236, which made CI's step `cargo nextest run
--workspace --exclude xtask` (`.github/workflows/ci.yml:225`). Only xtask
turns on `serde_json`'s `raw_value` (`crates/xtask/Cargo.toml:24`). So
with xtask in the build, `serde_json` and all that uses it have other
features, and the test compiles the workspace again.

The test can't see it. `units()` returns the units it compiled, and the
test drops that list for its first build.

The second Windows leg never runs that test, and pays elsewhere: `mcp.rs`'
test that starts Hello, Grid builds its tools and took 160 seconds of that
leg's 215 (run 51199492650), against 32 on Linux and 61 on macOS, where
the guard test had compiled those units. That it is the same mismatch is
inferred. In that run the doctest step compiled `shuyi-cli`, the examples
and `book-snippets` again too: 28 seconds on Linux, 38 on macOS, under 1 on
Windows. Its cause isn't known.

**`Bench again` compiles `shuyi-cli` for 4 minutes 19 seconds**, with no
source changed. `crates/cli/build.rs` (`examples_text`, line 103) embeds
the text of `examples/` and prints `cargo::rerun-if-changed` for each
folder that `shuyi_embed::walk` entered (`crates/embed/src/lib.rs:146`).
Cargo scans such a folder whole, at every depth. The walk doesn't enter
`dist/`, but `examples/hello-grid/` holds it, so the first bench's report
in `examples/hello-grid/dist/bench/run-1` makes the build script stale.
The same happens to anyone who benches or exports an example here.

**The export jobs pay more, and don't show it**, as `cargo shuyi` is `run
-q`. Four commands of `tools/export-check/` each start just after a write
to `examples/hello-grid/dist/`: `ci.sh`'s second export, `recipient.sh`'s
two, and its first `--detect-recipient`. The seconds before each one's
first output, in run 51185651728:

| Job | Second export | `press-a` | `press-b` | First detect |
| --- | --: | --: | --: | --: |
| Windows | 73 | 75 | 97 | 79 |
| Linux | 51 | 55 | 62 | 69 |

The next two detects, with nothing written before them, take 0.6 seconds
each on Linux, and the game's own build says it is finished in under 0.3.
So the rest is `shuyi-cli`'s rebuild and a few seconds of real work
(inferred: `-q` hides the compiler's lines). `web-render`'s loop builds
each of the three examples for the web after the one before it wrote its
`dist/`, and pays the same.

`ci.sh`'s second export is also one too many. An export with `--recipient`
makes the public package and its exposure report again first
(`contract/export.rs`), so `recipient.sh`'s first one gives the report
that `ci.sh` compares.

**The toy's fixtures** in `bench` compiled shuyi-core, assets, ui, platform
and `shuyi-cli` a third time in run 51185651728, for 3 minutes 52 seconds.
Why isn't known.

**The eval's box-pushing leg probably pays the same rebuild.** It is graded
in `site/tutorial/10-ship/`, which `crates/cli/build.rs` watches through its
`tutorial` table. On run 51185651728 `Responds` and `Replay`, after the
exports wrote `dist/`, took 89 and 87 seconds, against under a second each
in the tic-tac-toe leg.

**The Windows export leg builds a test program for one file check.**
`tools/export-check/identity.sh:40-41` runs `cargo test -q -p shuyi-cli
--test it -- --ignored --exact
exported::the_exported_program_says_who_the_game_is`, which builds
`shuyi-cli` again with its dev-dependencies' features and links the whole
`it` program. The test only looks for `.rsrc`, four UTF-16LE strings and one
16-byte constant in a file (`crates/cli/tests/it/exported.rs:17-33`), and
nothing else in the job needs that build. What it costs was not measured:
the audit's job times suggest 0.5 to 1.5 minutes of a 15.5-minute leg.

**Either order with 3944:** if 3944 is done, its cuts stay and the times below are measured on top of them; if not, 3944 measures its phases again after this ticket.

Amended 2026-12-22 (audit): the export and `web-render` jobs, the second Windows leg, the doctests, the eval's leg and the Windows identity check joined the scope, xtask giving up `raw_value` is the chosen fix, and the first `dist/` of a clean checkout no longer costs a rebuild.

## Nick input

None.

## Scope

**In:**
- **xtask changes no shared crate's features.** The games' tool builds
  unify features over every member of the workspace, xtask included, so
  adding `--exclude xtask` to the test alone will probably fail it.
  `crates/xtask/src/changes.rs` alone uses `RawValue`: it does without
  `raw_value`, or that code goes behind a crate of its own. The other way,
  CI building `--workspace` with xtask's tests filtered out, is refused:
  it brings xtask's test binary back into every leg, which cost 1 minute
  43 seconds on Windows (3990, 2026-12-15).
- **The test sees a second build.** Its first `cargo test --no-run` takes
  CI's `--exclude xtask`, and it fails when that build compiled anything,
  naming the units.
- **The second Windows leg and the doctests.** Print what each compiles
  again (`CARGO_LOG=cargo::core::compiler::fingerprint=info`), and fix it
  if the features or the watched folders above explain it. If something
  else does, the notes say what, and a ticket takes it.
- **`shuyi_embed::walk` watches what it embeds.** A folder goes in
  `Walk::folders` only when no folder under it was skipped whole. For one
  that holds a skipped folder, its files and its clean subfolders are
  watched instead. `crates/cli/build.rs` and `Table` follow.
- **The examples' own folders are never watched whole.** In a clean
  checkout, as CI's is, `examples/hello-grid/` has no `dist/` yet, so by
  the rule above it would be watched and the first `dist/` would cost one
  more rebuild. So `examples_text` leaves out `examples/` and each folder
  that holds a `shuyi.ron`, and watches their files and subfolders. Don't
  make `walk` treat a missing `dist/` as present: `**/dist/**` can match
  under any folder, so none would be watched. Don't add a `mkdir` to
  `export.yml`: it is byte-equal to the template's.
- The docs of `walk` and `examples_text` say what that costs: a new file
  put directly in such a folder, or a new example, is seen at the next
  build that runs for another reason.
- **One export fewer.** `ci.sh`'s second export goes. It keeps the first
  report, and compares it after `recipient.sh`.
- **The Windows export leg compiles no test program.** An inline Python
  block in `identity.sh`'s `windows` case replaces the `cargo test`, as
  `check.sh` does for the web package. It asserts `b'.rsrc\0\0\0'`, each of
  `VS_VERSION_INFO`, `Lune Caf\u00e9`, `Shuyi Engine` and `1.2.3` as
  UTF-16LE, and `struct.pack('<4I', 0xFEEF04BD, 0x00010000, 0x00010002,
  0x00030004)`. Keep the `cygpath -w` path, find Python as `check.sh:32`
  does and fail when there is none, and print ASCII only. Delete
  `exported.rs` and its `mod exported;`, and fix `identity.sh`'s header
  comment. About 35 lines of Rust go for about 12 of Python.
- **The eval's `tutorial` folders.** The `walk` change below is to cover
  `site/tutorial/10-ship/` too. Check whether its `dist/` exists in a clean
  checkout; if not, it needs the examples' rule.
- **The toy's third build:** print why the four engine crates aren't
  reused from Hello, Grid's `shuyi-bench` build, and line them up if a
  feature or a flag does it. If not, the notes say why.

**Out (do not do):**
- Making the other tests do less work: 3944.
- The caches: 3965.

**Estimated size:** about 340 lines (code 140, tests 160, docs 40).

## Implementation steps

1. Make the test fail on a compiled unit first, and see it fail with CI's
   command. Then line the features up.
2. `walk`, with its unit tests, then `build.rs` and `Table`.
3. The scratch-crate test, then `ci.sh`: the check that `shuyi-cli` is
   fresh, and one export fewer.
4. The second Windows leg, the doctests and the toy, then CI's times.
5. `identity.sh`'s Python check in place of the Rust test.

## Acceptance criteria

- [ ] The guard test takes under 10 seconds on every leg of `ci.yml`'s
      `test` job.
- [ ] `Bench again` compiles nothing (its log on the PR's run).
- [ ] Guard: the test above fails, naming the units, when the workspace's
      test build and CI's step differ in features.
- [ ] Guard: a scratch crate that embeds a folder is built, a file is
      written to its existing `dist/`, and the next build is fresh. A
      file added to a clean folder makes it build again.
- [ ] Guard: right after `check.sh`, with the Export step's `dist/` new in
      a clean checkout, `ci.sh` runs `cargo build -p shuyi-cli
      --message-format=json` and fails when `shuyi-cli` isn't fresh.
- [ ] `ci.sh` and `recipient.sh` export the example three times in all with
      the Export step's, not four, and the exposure reports are still
      compared.
- [ ] In `eval (1/3)`'s log, `Responds` and `Replay` take under 10 seconds
      each, or the notes say what they compile.
- [ ] The Windows identity check builds no test program and fails once on an
      exe with no identity (shown in the notes), and the notes give its
      command's time from a run's log, before and after.
- [ ] The notes give, before and after: the three systems' test phases, the
      second Windows leg's Hello, Grid test, the doctest step, the `bench`
      and `web-render` jobs, and each export job's *Check the package*. If
      an export of an unchanged game still takes over 15 seconds, a ticket
      names the phase that does.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `walk`'s folders with a skipped folder at the first level, two
  levels down, and none.
- Integration: the scratch crate, and the two guards in CI.

## Completion notes

*(Filled in by the session that completes the ticket.)*
