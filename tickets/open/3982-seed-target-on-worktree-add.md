---
id: "3982"
title: "A new worktree's `target/` is seeded from the main checkout when the worktree is made, before its first build"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3982 — Seed a new worktree's `target/` when it is made

## Context

Found by the session-memory survey of 2026-12-14 (see 3978's Context).

`cargo xtask seed-target --into <worktree>` (ticket 2078,
`crates/xtask/src/main.rs:437`, `shuyi_cli::worktrees::seed`, ADR-0121)
hard-links the main checkout's third-party build output into a
worktree's `target/`. The `work-ticket` skill, §2 (*In a new worktree,
seed its build before the first one*), asks the session to run it by
hand. By then the session's MCP server has usually started a build of
`shuyi` in that `target/` (ADR-0035, the forwarded server), so the seed
comes too late for the first build and is often skipped.
`scripts/git-hooks/post-checkout` only compresses `target/` (ticket 2075).

What the seed saves on a fresh worktree's first build (MEASURED, own
target folders, a PID-safe sampler):
- Peak: the same (1,668 MB cold against 1,691 MB seeded). rustc of the
  workspace crates sets it.
- Memory over time: 2.5 GB·min to 1.4 GB·min (-44%), and wall time 203 s
  to 93 s. The seed removes the dependency phase, where up to 24 rustc
  run at once for about 70 s (0.9–1.4 GB). That phase is what overlaps
  with other sessions' builds when Nick starts several at once.
- Later test and clippy builds reuse the third-party units too
  (ADR-0121: 174 to 17 units for `cargo test --workspace --no-run`).
- The seed takes about 4 s (ADR-0121: 3.8 s for 622 files).

3414's *Out* lists running `seed-target` from the post-checkout hook as
not its work; this ticket does it.

## Nick input

None.

## Scope

**In:**
- `scripts/git-hooks/post-checkout`: on a worktree add or clone (the old
  HEAD all zeros, as today) on Windows, after the `compact` line, seed
  the new `target/` from the main checkout:
  - the main checkout is the first `worktree` line of `git worktree
    list --porcelain`; when it is this checkout, do nothing;
  - run the main checkout's **already built** `target/debug/xtask.exe
    seed-target --keep-lock --into "$PWD"` from the main checkout's
    folder (the flag: below). Never
    `cargo xtask`, which could start a build. When that program is
    missing, do nothing;
  - its output goes nowhere the checkout shows, and the hook still
    exits 0 whatever it does, as today. `seed-target` already refuses
    while a cargo build holds either `target/`;
  - **the outcome is recorded**: the hook writes `target/.shuyi-seed`,
    one line, `seeded` or `not seeded: <why>`, so a session can tell a
    refused seed from a done one. `<why>` is the seed's first stderr
    line that starts `error: `, without that prefix (`report` in
    `crates/xtask/src/main.rs` prints each error so, then the count
    line `seed-target: N error(s)`, which says nothing of why); with no
    such line, `exited <code>`; with no donor program, `no donor
    program`.
- **An empty seed is no seed.** When the donor keeps its `xtask.exe`
  but its third-party units are gone (a trimmed or cleaned `target/`),
  `seed-target` visits no eligible donor file and still exits 0 today.
  It now fails when the donor has none: `seed::Report`'s `linked`,
  copied **and `kept`** counts all 0 (`crates/cli/src/worktrees/seed.rs`;
  each eligible donor file lands in exactly one of them, and a file the
  worktree already has counts as `kept`, `seed.rs:369-370`, so a repeat
  seed, which links and copies nothing, is not empty). The error is
  `nothing to seed: the donor's target/ has no third-party units`, so
  the record says `not seeded: …` and the session's fallback runs.
  Tests: a seed over an empty donor `target/` fails; a second seed
  right after a successful one succeeds.
- **The donor's `Cargo.lock` is never written.** `seed-target` asks
  `cargo metadata` in the donor (`path_packages_of`,
  `crates/cli/src/worktrees/seed.rs`), which may rewrite the donor's
  tracked `Cargo.lock` when its manifests changed. It passes `--locked`,
  so a lock that would change fails the seed (reported in the record
  above) instead. A test of `path_packages_of` over a scratch workspace
  whose manifest no longer matches its lock: the seed fails and the
  lock's bytes are unchanged.
- **An older donor program is refused, not run.** The donor's
  `xtask.exe` may predate the `--locked` change. `seed-target` gains a
  flag, `--keep-lock` (in `usage.txt`'s synopsis, `cargo xtask
  seed-target [--keep-lock] --into <worktree>`, and accepted by
  `seed_target`'s argument match in `main.rs`, which today takes
  exactly `--into <worktree>`; otherwise a no-op, since `--locked` is
  now always passed), and the hook always passes it. An older program refuses the unknown flag in
  `usage::check` before any command runs (`answer_before_running`,
  `main.rs`, ticket 3787), so it never calls `cargo metadata`: the
  record says `not seeded: …` and the checkout goes on. A test runs
  the seed command's usage check with `--keep-lock` and without it.
- Off Windows the hook does nothing, as today. (The seed works there;
  keeping the hook's Windows-only shape is the smallest change. Say so
  in its comment.)
- The `work-ticket` skill, §2: the hook seeds on Windows. The manual
  seed step stays, for every worktree off Windows (Linux included), for
  a worktree made without the hooks, and for one whose
  `target/.shuyi-seed` says `not seeded`, with the existing advice to
  wait for a build that holds the lock and run it again. Run
  `pwsh -File scripts/sync-agent-skills.ps1` after editing it.
- The guard: a test (in `crates/xtask`, beside the tests of the other
  git hooks, or in `crates/cli`'s `worktrees::seed` tests) that makes a
  worktree of a scratch repository with the hook set and a fake donor
  `xtask.exe`, and checks that the hook ran the seed with `--into` the
  new worktree and wrote `seeded`; that a missing donor program or a
  failing seed still leaves a checkout and exit code 0, and writes
  `not seeded: …`; that a donor with an empty `target/` writes `not
  seeded: nothing to seed: …`; and that a branch switch runs nothing.

**Out (do not do):**
- Seeding on Linux or macOS.
- Building the donor when it is missing.
- Changing what `seed-target` copies.

## Implementation steps

1. The hook's new lines, with a comment naming this ticket and the
   measured numbers.
2. The test of step 4 of *Scope*.
3. `work-ticket` §2 and the skill sync.
4. Try it once: `git worktree add` a scratch branch, check that its
   `target/debug/deps` holds hard links to the main checkout's files
   (`fsutil hardlink list` on one), and time the `git worktree add`.
   Write the time in the notes.

## Acceptance criteria

- [ ] `git worktree add` on Windows leaves a seeded `target/` when the
      main checkout has a built `xtask.exe`, and adds about 4 s or less
      (the time is in the notes).
- [ ] The hook exits 0 and the checkout completes when the donor
      program is missing or the seed fails, and `target/.shuyi-seed`
      says why (tested).
- [ ] A branch switch runs no seed (tested).
- [ ] A seed never changes the donor's `Cargo.lock` (tested).
- [ ] `work-ticket` §2 says the hook seeds on Windows, and keeps the
      manual step, with its wait-and-retry advice, off Windows, without
      hooks, and after `not seeded`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the hook over a scratch repository (step 4 of *Scope*).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
