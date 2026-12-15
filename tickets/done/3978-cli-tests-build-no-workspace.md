---
id: "3978"
title: "`cargo test -p shuyi-cli` builds shuyi-cli's tests alone, and the check that the workspace's games reuse its test build runs after CI's workspace test build"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3978 — `cargo test -p shuyi-cli` builds shuyi-cli's tests alone

## Context

Found by the session-memory survey of 2026-12-14. Ten agents measured
where a session's memory goes on Nick's machine, where parallel sessions
hit the commit limit (81.4 of 82.2 GB at 15:02 that day) and fail to
allocate. This was the largest single cut found.

**The cause.** `crates/cli/tests/it/builds.rs`,
`the_workspaces_games_build_their_tools_from_its_test_build` (line 94),
runs `cargo test --workspace --no-run` (line 105) on the engine's own
`target/`, to list the units of the workspace's test build. Its comment
says that build is "built already when the tests run there". That holds
under `cargo nextest run --workspace` (CI's test job, `ci.yml:142`) and
`cargo test --workspace`. It does not hold under `cargo test -p
shuyi-cli`, the command the `run-gates` skill tells a session that
touched `crates/cli` to run. There the test builds the other 269 units
of the workspace's tests itself: 480 units for the workspace test build
against 211 for `-p shuyi-cli`, checked from the unit graph.

**What it costs.** One `cargo test -p shuyi-cli` peaked at **12,886 MB**
of private memory, with 27 rustc and 26 cargo processes at once, and
took 341 s (MEASURED with a PID-safe process-tree sampler). Without the
nested build, the estimate is 4–5 GB: shuyi-cli's all-targets build
(2.8–3.2 GB, MEASURED), its test processes (843 and 250 MB, MEASURED)
and the hello-grid tool builds. That is 8–9 GB less per run, several
minutes, and several GB of `target/`.

The check itself is right and stays (3932 added the guard it belongs
to). It must run where the workspace's test build already exists: CI's
test job, after `nextest --workspace`.

Tickets: 3932 (the test-phase builds, done), 3925 (the test job on
nextest, done), 3958 (flakes and pinned nextest: test ids).

## Nick input

None.

## Scope

**In:**
- The test runs its check only when it is asked to: the environment
  variable `SHUYI_WORKSPACE_TESTS=1`. Without it the test prints one
  line, `skipped: the workspace's test build is CI's (SHUYI_WORKSPACE_TESTS=1 runs it)`,
  and passes. CI's test job sets the variable on the `nextest
  --workspace` step (`ci.yml:142`), where the build already exists.
- The class: no test under `crates/*/tests` or `crates/*/src` runs a
  cargo build of the whole workspace (`--workspace`, or a `cargo test`
  or `cargo build` run from the root without `-p`) unless that variable
  gates it. A test in `crates/xtask` scans the test-only files and
  modules of the Rust files and fails on each of these, unless it is
  inside a function that reads `SHUYI_WORKSPACE_TESTS`, naming the file
  and line:
  - a `"--workspace"` literal;
  - a `cargo` command whose arguments hold `"test"` or `"build"` and no
    `"-p"`, `"--package"` or `"--manifest-path"`, run with
    `current_dir` of the workspace's root (`workspace()`,
    `env!("CARGO_MANIFEST_DIR")` joined with `../..`, or a variable
    bound to one), as `cargo test` from the root builds every member. The same test reads `.github/workflows/ci.yml` and
  fails when the test job's nextest step no longer sets the variable.
- `run-gates` skill, its `reference/` page about code changes: one line
  saying the workspace-reuse check runs in CI's test job, and how to
  run it locally (`SHUYI_WORKSPACE_TESTS=1 cargo nextest run --workspace`).

**Out (do not do):**
- Changing what the check asserts.
- Making `cargo test --workspace` locally run the check without the
  variable. A developer who wants it sets the variable.
- The hello-grid tool builds in the `mcp`/`preview` tests. They compile
  the workspace-unified library set, which is usually built already.

## Implementation steps

1. `crates/cli/tests/it/builds.rs`: at the start of
   `the_workspaces_games_build_their_tools_from_its_test_build`, return
   early with the printed line unless `SHUYI_WORKSPACE_TESTS` is `1`.
   Fix the comment above line 101 to say where the build exists.
2. `.github/workflows/ci.yml`: `env: SHUYI_WORKSPACE_TESTS: "1"` on the
   test job's `cargo nextest run --workspace` step.
3. The class guard in `crates/xtask` (a new test module beside the
   other repository scans, for example `crates/xtask/src/workspace_builds.rs`
   with its tests): the scan of step 2 of *Scope*, over
   `git ls-files 'crates/*.rs'`. It reads `ci.yml` with `serde_norway`,
   as `crates/xtask/src/workflows.rs` does.
4. The `run-gates` line.
5. Measure once: `cargo test -p shuyi-cli` peak private memory and wall
   time, before and after, with the same sampler, and write both in the
   completion notes.

## Acceptance criteria

- [ ] ~~`cargo test -p shuyi-cli` builds no unit that `cargo build -p
      shuyi-cli --all-targets` doesn't: on a fresh target, the units of
      `cargo test -p shuyi-cli` (its `--message-format=json`
      `compiler-artifact` lines, `package_id` and `target.name`, the
      nested builds' included) are a subset of those of `cargo build -p
      shuyi-cli --all-targets --message-format=json` on another fresh
      target. Both counts are in the notes.~~ (not done: dropped, the
      top-level units are a subset, 188 of 188, and the workspace's test
      build is gone, but the nested builds left are the hello-grid tool
      builds and the export tests' programs, which the ticket's **Out**
      keeps: 417 units in all against 210; the counts are in the notes)
- [x] The peak and the wall time before and after are in the notes.
- [x] CI's test job runs the check: its log shows the test ran, not the
      skip line.
- [x] The xtask guard fails on a fixture test that runs `cargo test
      --workspace` ungated, and on a `ci.yml` fixture whose nextest step
      lacks the variable.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the xtask scan over fixtures (a gated and an ungated
  `--workspace`; an ungated `cargo test` with `current_dir(workspace())`
  and no `-p`; the same with `-p`, which passes; the `ci.yml` fixture
  with and without the variable).
- Integration: the scan over the repository passes.

## Completion notes

- `crates/cli/tests/it/builds.rs`: the workspace-reuse check returns
  early, printing `skipped: the workspace's test build is CI's
  (SHUYI_WORKSPACE_TESTS=1 runs it)` to stderr, unless
  `SHUYI_WORKSPACE_TESTS` is `1` (`eprintln!`, as the workspace's lints
  refuse `println!`). Its comment says where the build exists.
- `ci.yml`: the test job's `cargo nextest run --workspace` step sets
  `SHUYI_WORKSPACE_TESTS: "1"`.
- `crates/xtask/src/workspace_builds.rs` (a `#[cfg(test)]` module, with
  its tests): the guard. It lexes every tracked `crates/*.rs` (comments,
  strings, raw strings and characters), finds the test-only code (a
  `tests`/`benches` folder, a `tests.rs`, a `#[cfg(test)]` item, a module
  such an item or a test file declares in its own file), and fails a
  `"--workspace"` literal, or a cargo command with `"test"` or `"build"`
  and no `-p`/`--package`/`--manifest-path` run with `current_dir` of the
  workspace's root, unless a function around it reads the variable. It
  also reads `ci.yml` with `serde_norway`. Over `main`'s `builds.rs` it
  names line 105; over the repository it finds nothing else.
- `run-gates`'s `reference/code.md`: where the check runs, and
  `SHUYI_WORKSPACE_TESTS=1 cargo nextest run --workspace` to run it.

**Measurements** (Nick's machine, 24 cores, the sampler of the survey's
kind: the private memory of the whole process tree every 500 ms, a
child counted only when it started after its parent; each on a fresh
`CARGO_TARGET_DIR`, while other sessions built):

| run | peak private memory | wall | units |
|---|---|---|---|
| `cargo build -p shuyi-cli --all-targets` | 3,109 MB | 171 s | 210 (188 top-level) |
| `cargo test -p shuyi-cli`, after | 3,389 MB | 399 s | 417 (188 top-level) |
| `cargo test -p shuyi-cli`, before (survey) | 12,886 MB | 341 s | 480 + 211 from the unit graph |
| the same with `SHUYI_WORKSPACE_TESTS=1` here | failed at 4,589 MB | 411 s | 608 when it failed |

The before run here failed as the survey's sessions did: the machine's
commit charge was at its limit (73.8 of 82.2 GB right after), rustc's
allocations failed (`memory allocation of 2097152 bytes failed`) in the
nested `cargo test --workspace`, and the test panicked. It was not run
again, as it needs about 13 GB that the other sessions were using; the
before figures are the survey's, measured the same way. The after run's
wall time shared the cores with this session's xtask builds. The units
the after run built beyond `cargo build -p shuyi-cli --all-targets` are
the nested builds the ticket's **Out** leaves: hello-grid's tool
program and its dependencies (macroquad, cpal, the `windows` crates),
the test helper programs (`sleeper`, `game`, `shuyi`), the
`shuyi-content` build and the export tests' target folders.

The gate opens on the variable: the built test program with
`SHUYI_WORKSPACE_TESTS=1` (and `CARGO` pointing nowhere, so it stops at
its first cargo call) went past the gate and failed at `cargo metadata`,
and without it printed the skip line and passed in 0.00 s. CI's own log
of the test is read on the PR, whose body names the run.

Deviation: the scan reads the variable's name anywhere in a function
around the call (a literal or a constant), not only an `env::var` call.

Book: none, no public API changed: a test, CI and an xtask test.
Skills: none, no schema, template, format or problem code changed; the
repository's `run-gates` skill has the line.
Guard: `workspace_builds::tests::the_repository_passes` fails a test
under `crates/` that builds the whole workspace (`--workspace`, or
`cargo test`/`build` from the root with no `-p`) without reading
`SHUYI_WORKSPACE_TESTS`, and a `ci.yml` whose nextest step drops it.
Coordinated: 3982, 3948, 3917, 3951 (each touches `crates/xtask/src/main.rs`
or `ci.yml` in other hunks; the second to land merges `main` and keeps
both)
Follow-ups: none
