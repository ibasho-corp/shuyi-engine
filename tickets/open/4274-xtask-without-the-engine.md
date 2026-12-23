---
id: "4274"
title: "An engine edit no longer recompiles xtask: the commands that need the engine move to a crate above it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4274 — An engine edit no longer recompiles xtask: the commands that need the engine move to a crate above it

## Context

From the audit of 2026-12-22. `crates/xtask/src` holds 112,910 lines in
one binary crate. By default its `engine` feature
(`crates/xtask/Cargo.toml:58`) makes it depend on `shuyi-cli`,
`shuyi-sound` and `shuyi-embed`. So it is the last unit of the longest
chain (core, assets, ui, platform, cli, xtask), and an edit in any of
those recompiles all of xtask at the next `cargo xtask`, workspace clippy
or workspace test.

Only the modules behind `#[cfg(feature = "engine")]` in
`crates/xtask/src/main.rs` need that edge: `compile_times`, `eval`,
`imports`, `locks`, `script`, `skills`, `sound_parity`, `template_lines`,
`tools_reuse`, `trim`, `tutorial_steps` and `update_locks`. They are about
11,700 source lines and 7,300 test lines: 19,000 of 112,910, 17 %.

CI pays too. `xtask-tests` (`.github/workflows/ci.yml:2199` and `:2207`)
runs `-p xtask` with the default features. Its Linux leg runs on every
push, so a PR that changes only tickets compiles the whole engine,
instrumented, to test the ticket lint. The jobs take up to 6.7 and
5.8 minutes (Windows and Linux, CI logs of 2026-12-22). 3963 counted 67
cold units for the light build and 142 for the full one.

[ADR-0236](../../docs/adr/0236-xtask-light-build-xtask-process.md) turned
down a second package for the **light** commands, because of the moves,
and says that cutting further means moving commands into crates of their
own. Moving the few **engine** commands is the smaller move, and it
wasn't weighed.

## Nick input

None.

## Scope

**In:**
- `crates/xtask` loses the `engine` feature and every engine dependency.
  It becomes a library with the `xtask` binary over it.
- A new crate `crates/xtask-engine` (`publish = false`, binary
  `xtask-engine`) holds the modules that are behind the feature on the
  day, moved with `git mv`. It depends on xtask's library and the engine
  crates, runs its own commands first, then the library's.
- The `cargo xtask` alias runs `xtask-engine`; `cargo xtask-process` runs
  `xtask`, with no feature flag. Every command keeps its name, output and
  exit codes, and the light program still refuses a command marked
  `| engine` in `usage.txt` with exit 2.
- The light files with an engine edge: the trim after the gates
  (`gates.rs:796`, `:809`, `:1227`, `:1504`) becomes a function the caller
  passes in; `main.rs`'s `refused`; `context.rs`'s new-game rows;
  `ci_reuse.rs:832` on; `install_lines.rs:301`; `llms/tests.rs:355` and
  `:1757` on; `usage/tests.rs:319`.
- **CI:** `xtask-tests` runs `-p xtask`, now without the engine.
  `xtask-engine`'s tests run in the `test` job, whose `--workspace
  --exclude xtask` takes them in by itself. The sound budget's step must
  not bring the engine back to `xtask-tests`: it runs on docs-only pushes,
  as it reads `tickets/` (4239). If `sound-parity budget` is still marked
  `| engine`, first move `DecoderLimit`, `MixerLimit` and `MixerMemory`,
  the three types `sound_parity/budget.rs` takes from modules that use
  `shuyi-sound`, so that it runs light.
- An ADR that amends ADR-0236 §1 to §4.

**Out (do not do):**
- Moving the engine lint, `worktrees` and `expect` out of `shuyi-cli`
  (4203 and 4208 do it). Each module they free stays in `crates/xtask`.
- The light pre-push hook (4208 does it).
- Which CI jobs an xtask-only change starts (4201 does it).
- Merging `target/process` into `target/`: with two program names it may
  be possible now, but it also keeps the hooks off the build's lock.
  Measure it, write the numbers in the notes, and change nothing.

**Estimated size:** about 900 lines (code 400, tests 250, docs and
workflows 250), renames not counted.

**Split:** past 900 lines, split off the CI change (step 5) into a new
ticket.

## Implementation steps

1. The baseline: after `cargo clippy --workspace --all-targets` and
   `cargo build --bin xtask`, touch `crates/core/src/lib.rs` and time each
   again with `--timings`. Note xtask's own seconds. If xtask adds under
   10 % to both, stop, write the numbers here and ask in the PR whether
   CI's gain alone is worth the move.
2. `crates/xtask/src/lib.rs` over today's modules, with the binary a few
   lines. Items the other crate needs become `pub`, the rest
   `pub(crate)`, or the dead-code lint stops seeing them.
3. The new crate and the moves; the dispatch; the two aliases;
   `tools/layers.ron` if `check-layers` asks for a line.
4. The light files of *Scope*, one by one.
5. CI: `xtask-tests`, `sound-parity.yml:68`, `agent-eval.yml` (three
   `cargo build -p xtask` lines), the `--exclude xtask` of the `msrv` job
   (add the new crate) and of `coverage`, and `tools/ci-jobs.ron`. A test
   that moved and reads `docs/`, `tickets/`, `.claude/` or `site/` must
   still run on a docs-only push (ADR-0243): list them, and keep such a
   test in `crates/xtask` when it needs no engine.
6. `scripts/git-hooks/post-checkout` runs the main checkout's
   `target/debug/xtask.exe seed-target`: keep that true, or change the
   name there.
7. The ADR, and the docs that name the feature (`usage.txt`'s head, the
   run-gates skill's references).

## Acceptance criteria

- [ ] **Guard:** a test over `cargo metadata` fails when `xtask` reaches
      any engine crate, dev-dependencies included.
- [ ] After touching `crates/core/src/lib.rs`, `cargo clippy --workspace`
      doesn't check `xtask` again (cargo's output), and the notes give the
      times of step 1 before and after.
- [ ] `cargo xtask help` lists the same commands as before, and each
      command of `usage.txt` runs from the program it is marked for (the
      existing test of the dispatch, in both programs).
- [ ] On a tickets-only push, CI's `xtask-tests` compiles no engine crate;
      both legs' times before and after are in the notes.
- [ ] No test was lost: the number of tests nextest lists over both crates
      equals the number before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The moved modules' tests, unchanged.
- The metadata guard; the dispatch test in both programs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
