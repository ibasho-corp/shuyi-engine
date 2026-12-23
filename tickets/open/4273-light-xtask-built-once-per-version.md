---
id: "4273"
title: "The light xtask is built once per version of its sources, and every worktree's hooks run that copy"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4280"]
nick_input: none
completed:
---

# 4273 — The light xtask is built once per version of its sources, and every worktree's hooks run that copy

## Context

From the audit of 2026-12-22. The git hooks, Claude Code's hooks and
Shuyi Crew run `cargo xtask-process`, the light xtask (3963,
[ADR-0236](../../docs/adr/0236-xtask-light-build-xtask-process.md)). It
builds in each worktree's own `target/process`. 3963 measured that build
cold: 67 units, 105 s on Nick's machine, "most of it is xtask itself
(about 96,000 lines)". A seed can't help with that part: it leaves every
path package out, because such a unit has its worktree's paths compiled
in.

Yet most worktrees build the same program. Counted on 2026-12-22:

- 80 worktrees under `.claude/worktrees` have a `target/process`, about
  0.7 GB each (file lengths, incremental caches included).
- 123 worktrees were made in the nine days before, about 14 a day.
- In 14 days, 105 of `main`'s 331 commits changed a path the light build
  reads: about 7.5 versions a day.

So, at worst, about half of the 14 cold builds a day make a program that
exists already. It is more when several worktrees start from one commit,
and a merge of `main` into an old branch pays again too. The build runs
inside a session's first commit or push, where the session waits.

One thing ties the program to its worktree: `repo_root()`
(`crates/xtask/src/main.rs:749`) compiles in
`env!("CARGO_MANIFEST_DIR")`. A copy run elsewhere would read the tickets
of the checkout that built it. **Why it needs 4280:** that ticket makes
`repo_root()` find the root from the working folder.

## Nick input

None.

## Scope

**In:**
- **A launcher**, `scripts/xtask-process.sh <args…>`:
  1. The key: `git rev-parse HEAD:<path>` for each path of its list, in
     one call, then hashed (`git hash-object --stdin`). The list is
     `crates/xtask`, `crates/guard`, `Cargo.toml`, `Cargo.lock`,
     `.cargo`, `rust-toolchain.toml`, and any path crate the light build
     has on the day.
  2. When `git status --porcelain -- <the list>` is empty and
     `<git common dir>/shuyi-tools/xtask-<key>[.exe]` exists, `exec` it.
  3. Otherwise `cargo xtask-process <args…>`, as now. When the tree was
     clean, copy the built program to a temporary name in `shuyi-tools/`
     and `mv` it to its key. A failed copy is no failure of the command.
  4. On a publish, keep the 20 newest copies and delete the others,
     ignoring one in use.
  `sh scripts/xtask-process.sh --paths` prints the list, for the guard.
- **Its callers:** `scripts/git-hooks/post-commit` and `pre-push`, and the
  `cargo xtask-process … --hook` entries of `.claude/settings.json` that
  exist on the day. `shuyi-crew.ron`'s commands only if step 5 shows that
  Shuyi Crew, which starts them without a shell, can run `sh scripts/…`
  on the three systems; else they stay.
- An amendment of ADR-0236 (§4 and §5).

**Out (do not do):**
- The command guard's own program (3962 does it). If
  `scripts/guard-hook.sh` publishes copies already, share its publish and
  clean-up functions in one sourced file instead of writing a second set.
- CI: its workflows keep `cargo xtask-process`, whose cache they hold.
- The full `cargo xtask`, and the alias, which people keep.
- Seeding `target/process` (4214 does it): it still helps the worktrees
  that change xtask.

**Estimated size:** about 480 lines (code 130, tests 250, docs 100).

## Implementation steps

1. Measure first, on Nick's machine: `cargo xtask-process tickets show
   2005` in a new worktree with no `target/process`, then again; three
   runs of the second.
2. Find what else compiles a path in, now that `repo_root()` doesn't:
   `cargo build --bin xtask --no-default-features --target-dir
   target/process` and read its dep-info (`xtask.d`) for
   `# env-dep:CARGO_MANIFEST_DIR`. `crates/xtask/src/ci_reuse.rs:40`,
   `pr_title_rerun.rs:33` and `game_green.rs:518` name it too: check
   whether each is only built for tests.
3. The launcher, tried by hand: clean, dirty, no copy, a copy running on
   Windows while a new one is published.
4. The callers.
5. Shuyi Crew's commands, then the ADR and the run-gates skill's
   `reference/hooks.md` and `reference/build-folders.md`.

## Acceptance criteria

- [ ] In a new worktree at a commit whose version was built before, the
      first `git commit` starts no `rustc` and its hook takes under 2 s
      on a quiet machine (105 s cold today); both times in the notes.
- [ ] The program run from another worktree reads that worktree's
      tickets (a test with two scratch checkouts and one program).
- [ ] With a changed file under `crates/xtask`, the launcher runs cargo,
      and publishes nothing.
- [ ] Two launchers publishing one key at once both answer, on Windows
      too, and leave one whole program.
- [ ] **Guard:** a test reads the light build's dep-info and fails when a
      workspace file in it is under no path `--paths` prints, or when it
      names `CARGO_MANIFEST_DIR`.
- [ ] **Guard:** a test fails a git hook or a `.claude/settings.json`
      entry that calls `cargo xtask-process` instead of the launcher.
- [ ] The time of a later call, before and after, is in the notes. No
      gain is promised there: the launcher starts a shell and two gits
      where cargo checked its fingerprints.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the launcher in scratch checkouts with a stand-in `CARGO`
  that records each start: clean with a copy, clean without, dirty, the
  clean-up past 20 copies.

## Completion notes

*(Filled in by the session that completes the ticket.)*
