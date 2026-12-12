---
id: "3932"
title: "The tests that build a game share the workspace's test build, so Windows' test phase is 40% shorter"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 3932 — The tests that build a game share the workspace's test build, so Windows' test phase is 40% shorter

## Context

3925 moved CI's `test` job to nextest (ADR-0206). On PR #872 the test
phase (nextest's `Summary [` seconds, without the compile) was, against
3925's figures from `cargo test` (Windows 554 s, Linux 312 s, macOS
443 s):

| Leg | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| Windows | 397 s | 499 s | 386 s |
| Linux | 184 s | 169 s | 153 s |
| macOS | 327 s | 130 s | 540 s |

Windows stayed 10–30% shorter, not 40%, and macOS ranged from 71%
shorter (run 2, its compile mostly cached) to 22% longer (run 3, a slow
runner: its compile 771 s, and the hello-grid build below 394 s on 3
cores). Their cores are full: the
summed test time over the cores equals the phase (run 1: 1583 s over 4,
396 s against 397 s). So the phase shortens only if the tests do less
work. On run 1 the largest shares were:

- `shuyi-cli::it`, 533 s: three tests that play hello-grid through
  `shuyi` (`mcp::an_agent_starts_hello_grid_steps_into_the_stage_and_looks_at_it`,
  `preview::a_visitor_plays_hello_grid_in_a_worker_of_its_own`,
  `preview::a_visitor_plays_hello_grid_over_http_as_pictures_and_text`)
  build hello-grid's tools (`cargo build -p hello-grid --example tools
  --features tools`). That build has 22 units whose features differ from
  the workspace's test build (`shuyi`, `shuyi-core`, `shuyi-ui`,
  `shuyi-platform`, `shuyi-assets`, `shuyi-app`, `shuyi-cli`, `syn`,
  `serde_json`, `object`, the `windows` crates, …; compared from
  `--message-format json` of both builds, 2026-12-11), so it compiles
  them and all that sits on them again: about 170 s on Windows, 296 s
  on run 2. 3925's `hello-grid-build` test group already runs the three
  one at a time, so the other two no longer wait holding a thread.
- `shuyi-cli`'s unit tests, 360 s (660 s on run 2's slower runner):
  `export::tests` 65 s, `export::disclosure` 41 s, `export::live_link`
  34 s, `private_assets::tests` 42 s, `refs::tests` 21 s, most of it
  child processes (`cargo`, `git`).
- `xtask`'s unit tests, 186 s: `ids::git_tests` 58 s (git).

## Nick input

None.

## Scope

**In:**
- Measure, for each test that runs `cargo build` (or `cargo run`) in a
  test of `shuyi-cli` and `xtask`, which units it compiles that the
  workspace's test build has with other features.
- Make the in-test builds compile none of the workspace's units again:
  for example the workspace builds the features those builds need
  (`[workspace.dependencies]` features, or a dev-dependency that turns
  them on), or the builds use the units' features as the workspace
  resolves them. A guard: a test that compares the two builds' units
  and fails on a unit built twice.
- Measure each leg's test phase over three runs, beside the table.

**Out (do not do):**
- The compile's cache (3923).
- Bigger runners, splitting the matrix, moving tests elsewhere.

**Estimated size:** about 250 lines (code 100, tests 100, docs 50).

## Implementation steps

1. List the in-test builds and the units each compiles again (`cargo
   build --message-format json`, `"fresh": false` after the workspace's
   `cargo nextest run --no-run`).
2. Make them reuse the workspace's units, and write the guard.
3. Measure three CI runs.

## Acceptance criteria

- [x] No in-test build of hello-grid's tools compiles a unit the
      workspace's test build has (the guard).
- [ ] ~~Windows' and macOS' test phases are each at least 40% shorter
      than 3925's (554 s and 443 s), over three runs, written in the
      notes~~ (not done: moved to 3944; Windows was 41–62% shorter on
      each run, macOS 53%, 35% and 32%).
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The guard over the two builds' units.
- CI: three runs, measured.

## Completion notes

What was done:

- Measured (step 1, Windows, 24 cores, 2026-12-11): after `cargo test
  --workspace --no-run`, hello-grid's tools built as `shuyi` built them
  (`cargo build -p hello-grid --example tools --features tools`)
  compiled 60 of their 194 units again in 66 s: the engine's crates
  (`shuyi-core`, `shuyi-ui`, `shuyi-platform`, `shuyi-assets`,
  `shuyi-app`, `shuyi-sound`, `shuyi-sound-out`, `shuyi-cli`, `shuyi`,
  hello-grid), and `serde`, `syn`, `serde_json`, `object`, `insta`,
  `macroquad`, `cpal`, the `windows` crates and what sits on them.
- `shuyi.ron`'s `game` part has a `workspace` field
  (`GameProgram::workspace`): the folder of the cargo workspace the
  program is a member of. `shuyi` then builds and runs it from that
  workspace's `Cargo.toml` with no `-p` (`--manifest-path
  ../../Cargo.toml --example tools --features hello-grid/tools`), so
  cargo resolves the features over the whole workspace, as `cargo test
  --workspace` and nextest do. Built so after the same test build, the
  tools compiled 0 of 250 units (0.43 s). hello-grid, snake and trails
  set it (`workspace: "../.."`); the three hello-grid tests ran in 20 s
  together locally.
- The guard, `builds::the_workspaces_games_build_their_tools_from_its_test_build`
  (`crates/cli/tests/it/builds.rs`): for every workspace member whose
  `shuyi.ron` names itself as the tool program, it asserts the field is
  set and that every unit of the program's build is one of
  `cargo test --workspace --no-run`'s, by the files each unit makes,
  whose names carry its hash: a unit built again with other features or
  other dependencies fails it, naming the unit. It fails with the field
  taken off hello-grid. It runs in nextest's `hello-grid-build` group
  (`.config/nextest.toml`), as it runs cargo too.
- CI's first run showed a second cause: cargo hands a program it runs
  its package's variables (`CARGO_PKG_NAME`, `CARGO_MANIFEST_DIR`,
  `OUT_DIR`, …), and a cargo build started from it inherits them. Its
  build scripts' inputs then differ, and it compiles again 47 units of
  the workspace (`ring` and what sits on it) that the build without them
  made, overwriting them in place: the guard's first version spent
  118 s on Windows and 150 s on macOS rebuilding them, and every
  `cargo shuyi` (a `cargo run`) did the same. `shuyi` now starts each
  cargo build through `shuyi_cli::cargo_command`, which takes those
  variables off (`clear_crate_env`): the tool program's run and build,
  `bench`, `bake`, `export` (the desktop, the web, the live link and the
  Playdate's steps), `web` and `run --watch`. `cargo metadata` and
  `locate-project` read and build nothing, and keep the plain command.
  The guard runs both builds through it and also fails when the tools
  build compiles any unit at all after the test build;
  `builds::shuyi_runs_cargo_without_the_variables_cargo_set_for_it`
  holds the helper. Locally the guard takes 2 s, and finds 0 units
  compiled.
- The book's chapter *Tools for agents* says what the `game` part holds
  and when to set `workspace`.

Deviations:

- The ticket's first idea, the workspace turning on the features the
  in-test build needs, can't make the two builds equal: the in-test
  build would then have to turn on everything every member turns on.
  Cargo's own `resolver.feature-unification = "workspace"` needs
  `-Zfeature-unification` on 1.100. Building from the workspace's
  manifest gives the same resolve on stable.
- xtask's in-test cargo runs (`exercises`, `modules`, `compile_times`,
  `tries`) build small workspaces of their own in their own target
  folders, sharing no unit with the engine's test build: nothing to
  reuse, so none changed.
- Once, locally, the guard failed in a whole `cargo nextest run -p
  shuyi-cli` right after an edit, and its message was lost; six runs
  after it (two after forced rebuilds) passed. A first sighting, so no
  `tools/flaky.ron` entry (its rule: a second sighting gets one).
- From CodeRabbit's review of #888: `workspace` applies only when the
  program is named (`bin` or `example`), since without `-p` cargo could
  pick another member's program (and `bench` run it); unnamed, the
  package builds alone as before. A workspace with `default-members`
  can't use it (cargo would select those members only): the field's
  rustdoc and the book say so.
- The toy game (`crates/cli/toy/shuyi.ron`) runs in-process in the
  tests, and `binary.rs` copies its `shuyi.ron` into a workspace of its
  own, so it keeps `-p`.

CI's test phase (nextest's `Summary [` seconds), three runs on this PR,
against 3925's `cargo test` (Windows 554 s, Linux 312 s, macOS 443 s):

three attempts of CI run 48920911461, on c50e39062:

| Leg | Run 1 | Run 2 | Run 3 | Shorter by |
| --- | --- | --- | --- | --- |
| Windows | 212 s | 287 s | 326 s | 62%, 48%, 41% |
| Linux | 234 s | 145 s | 195 s | 25%, 53%, 38% |
| macOS | 210 s | 287 s | 300 s | 53%, 35%, 32% |

The three hello-grid tests and the guard took 0.5–6 s each (the build
in them about 170 s on Windows before). Windows met the 40% on each run;
macOS on run 1 only. Its three cores are full (run 3: 886 s of tests,
295 s a core, against the 300 s phase), so it shortens only with less
work: `shuyi-cli`'s `export` tests (95 s), xtask's `conflict_report`
(70 s, new since 3925), trails' `props` (64 s) and `shuyi-cli`'s
`contract` (51 s) are the largest shares, and 3944 takes them. The
title says Windows only.

Before the second fix (e7cb59e8a, one run): Windows 235 s, Linux 149 s;
before either (a55f25297): Windows 385 s, Linux 172 s, macOS 395 s.

CI's other failures on these runs were not this PR's: `compile-times
(windows-latest)` failed run 2 (a rebuild 1.96 times the reference, its
three samples 2.33–5.88 s on one runner) and passed runs 1 and 3 on the
same commit, a first sighting: no `tools/flaky.ron` entry.

No break: `GameProgram` is `#[non_exhaustive]`, and a project without
`workspace` builds as before. Added: `GameProgram::workspace`,
`shuyi_cli::cargo_command`, `shuyi_cli::clear_crate_env`.

Behaviour: shuyi-cli: the cargo builds `shuyi` starts no longer see the
variables cargo set for `shuyi` (`CARGO_PKG_*`, `CARGO_MANIFEST_DIR`,
`OUT_DIR`, …); a game's build script that read them under `cargo shuyi`
now sees what it sees under `cargo build`.

Book: `site/content/learn/book/tools-for-agents.md`, the `game` part and
`workspace`.

Playdate: none, the Playdate exporter's steps only start cargo without
the variables cargo set for `shuyi`; what it builds and how is unchanged.

Skills: none, no schema, template, format or problem code changed: the
field is optional, and a new game's template doesn't set it (3943 decides
that).

Follow-ups: 3943, 3944
