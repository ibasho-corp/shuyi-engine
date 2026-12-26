---
id: "4277"
title: "The engine's own dev profile is set by measurement: no line tables the linker throws away, and optimized test code in CI where it is faster"
type: research
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4251"]
nick_input: none
completed:
---

# 4277 — The engine's own dev profile is set by measurement

## Context

From the audit of 2026-12-22. The root `Cargo.toml:92-103` sets how this
workspace builds in dev and test. Two of its settings were never measured
since what they were chosen for changed.

**1. Line tables are made and thrown away.** `[profile.dev]` has
`debug = "line-tables-only"` and, on the next line,
`strip = "debuginfo"`. Every workspace crate is compiled with line tables,
and the linker drops them from every program but `shuyi-cli`'s
(`strip = "none"`).
[ADR-0049](../../docs/adr/0049-fast-compiles-a-new-games-rebuild-timed-in-ci-against-a-budget-no-debug-info-in-dev-and-no-dynamic-engine.md)
§4 keeps them because "a backtrace's lines matter" in CI's logs. 2077
(done) then added the strip, and its notes show the result: a
`shuyi-core` test's backtrace has no `at file:line`. A panic's own
`file:line` is compiled in and stays either way. The readers left are
`shuyi-cli`'s crash-symbol tests
(`crates/cli/src/contract/crash/symbols/tests.rs`), which look up
functions of their own file.

The gain is unknown. ADR-0049 measured `debug = false` at about a third
off a small game's rebuild on Linux and MSVC and a sixth on Windows GNU,
but against a build that wasn't stripped.

**2. Every test runs unoptimized.** `[profile.dev.package."*"]
opt-level = 2` covers third-party crates only. The engine's crates, and
the generic code of others compiled in them, run at level 0 in CI.
2905's research (`docs/research/2905-code-reload.md:61-73`) replayed a
10-minute session in 13.3 s with the engine at 0 and 0.99 s in release,
and moving a game's own crates from 0 to 1, with the engine at 2, made it
about 3.4 times faster. In CI's logs of 2026-12-22, one test of Trails,
`a_record_replays_through_offline_to_the_same_hashes_twice`, takes 61 s
on Linux, 75 s on macOS and 36 s on Windows, and is the last to finish on
two of them. How much of the rest is computing, and how much is git,
cargo and other processes, isn't known.

2396 (done) turned down an optimized test profile as the fix of one flaky
test. This asks another question: the whole job's time.

**Blocked by 4251:** one test there builds the workspace a second time,
for 306 to 491 s of each leg, and hides both effects.

**The verdicts are scattered.** What was tried for faster builds is in
ADR-0049, 3932's notes and 2905's page, each true for the Rust of its
day, and the `bump-rust` checklist never asks what became usable.

## Nick input

None.

## Scope

**In:**
- **Line tables.** `debug = false` in the root `[profile.dev]`, the strip
  kept, and `debug = "line-tables-only"` in
  `[profile.dev.package.shuyi-cli]` beside its `strip = "none"`. Kept only
  if the Windows leg's build is at least 10 % shorter, or a clean
  `cargo test --workspace --no-run` on Windows GNU is. The one loss:
  frames of other engine crates in `shuyi-cli`'s own programs have no
  line.
- **Optimized tests, in CI alone.** `shuyi-core`, `shuyi-ui`,
  `shuyi-sound`, `shuyi-assets`, `trails` and `snake` at `opt-level = 1`,
  then the whole workspace at 1. Kept only where build plus tests is
  shorter over three runs with a warm cache. The setting goes in a cargo
  configuration file that the job writes, so that nextest, the doctests,
  the lint step and the cargo calls the tests make all read it. A
  `--config` on one command would compile the engine twice.
- **One table of verdicts**, `reference/build-speed.md` in the `bump-rust`
  skill: each feature, what it needs, its state, what was measured here,
  and what to do when it is stable. One line in the checklist: read the
  release's notes against the table, update it, and write a ticket for a
  row that became stable. Its rows: the parallel front end, Cranelift,
  `mold`, an engine `dylib`, sccache, `trim-paths`, build scripts without
  std's debug info, and this ticket's two results.
- ADR-0049 §4 amended with the numbers.

**Out (do not do):**
- A game's dev profile, and the crates only the build runs, such as `syn`
  (3384 does it).
- Making a slow test do less (3944 does it).
- Local builds at level 1: every edit's compile would grow.
- Nightly features, and moving the pin.

## Implementation steps

1. The baseline: three CI runs of one commit with a warm cache. For each
   `test` leg, cargo's `Finished` seconds, nextest's `Summary`, the summed
   test time and the 20 slowest tests. On Windows GNU, one clean
   `cargo test --workspace --no-run` and the size of `target/debug`.
2. The line tables alone: the crash-symbol tests on Linux and Windows,
   then step 1's numbers. Keep or drop.
3. The six crates at 1, then the workspace at 1. Check that the change
   gets its own cache key, and compare only warm runs.
4. Look at the tests that read speed or frames: the one-bit speed test's
   bar (`crates/ui/src/frame/onebit/speed_tests/timing.rs:16`, 3 times
   with debug assertions on) and the crash tests, whose functions could
   be inlined.
5. Write the table, the checklist's line and the ADR. Copy the skill with
   `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] The notes have both tables of numbers, with the runs' ids, and the
      verdict of each.
- [ ] A setting that lost is not in the PR, and its row says so.
- [ ] If the line tables go: `shuyi-cli`'s crash-symbol tests pass on
      Linux, macOS and Windows, and a failing test still prints its
      panic's `file:line`.
- [ ] If CI's tests are optimized: debug assertions and overflow checks
      stay on (a test that overflows panics), and the guard test in
      `crates/cli/tests/it/builds.rs` shows no crate compiled twice.
- [ ] **Guard:** a comment in the profile names the ADR's section, and the
      workflow step that writes the configuration is held by
      `check-workflows` or a test, so a new cargo step can't miss it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- CI's `test` job, three runs for each setting.
- The crash-symbol tests on the three systems.

## Completion notes

*(Filled in by the session that completes the ticket.)*
