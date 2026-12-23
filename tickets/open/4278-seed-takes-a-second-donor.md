---
id: "4278"
title: "A new worktree's first clippy and first tests compile no third-party crate another worktree has built"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4262", "4214"]
nick_input: none
completed:
---

# 4278 — A new worktree's first clippy and first tests compile no third-party crate another worktree has built

## Context

From the audit of 2026-12-22. `seed-target` (2078, 3982,
[ADR-0121](../../docs/adr/0121-a-worktrees-build-output-kept-compressed-and-trimmed.md)
§5) links third-party units into a new worktree from one donor, the main
checkout. ADR-0121's numbers came from a donor that had just run
`cargo test --workspace --no-run`. The real main checkout only builds
`shuyi` and `xtask`: on 2026-12-22 its `target/debug` held 611 third-party
units, none of them a `check` unit, which clippy uses, and no `proptest`,
`insta`, `macroquad`, `miniquad` or `cpal`.

4262 makes the hashes of the main checkout and of a nested worktree
equal. Even then the main checkout covers only part. In two worktrees
looked at, with the linker flags left out of the comparison, it had 226 of
349 and 325 of 1,075 debug units. The units it lacks exist elsewhere: the
worktrees made before each one held 92 to 95 % of what it built
(measured by hash over 45 and over 109 worktrees).

What it is worth is not known, and may be little on an idle machine:
ADR-0121 measured a fully seeded first `cargo test --workspace --no-run`
at 2 min 24 s against 2 min 41 s cold, as the workspace's own crates set
the length. What the seed saves is processor time and memory (3982: up to
24 rustc at once for about 70 s are gone), which counts when several
worktrees build at once, about 14 new ones a day. So the first step
measures, and can end the ticket.

**Blocked by 4262**, without which the comparison means nothing, and by
4214, which makes the seed run in every new worktree and seeds
`target/process`.

## Nick input

None.

## Scope

**In:**
- **A second donor.** After the main checkout, the seed takes the units
  still missing from other worktrees of the repository: those on the same
  volume, not locked, the most recently built first, at most three, for
  `target/debug` and `target/process/debug`.
- **Only units the new worktree can use:** a third-party package whose
  name and version are in its `Cargo.lock`. The hash covers the features,
  the profile, the flags and the compiler. Path packages are left out as
  now.
- **Copied, not linked, with one time for all of them.** Cargo rebuilds a
  unit when a dependency's output is newer than it (2078 saw 40 crates
  rebuild for that). Units of two donors have mixed times, and a hard link
  shares its time with the donor's file. So these units are copied, and
  every file of every copied unit gets the same time, the seed's own,
  which is later than the main checkout's linked ones. A copied unit is
  taken only when each unit it depends on is in the target already or is
  copied too.
- The root rewrite in a build script's `stdout` and `root-output` from the
  donor it came from, as `rewrite_root` does now.
- The report's line names each donor and its counts.
- An amendment of ADR-0121 §5.

**Out (do not do):**
- A store of units beside the worktrees. Reading other worktrees needs no
  harvest and no eviction. If the measurements say a store would do much
  better, write that ticket with the numbers.
- Seeding the workspace's own crates: a unit wrongly taken as fresh tests
  another worktree's code (ADR-0121, *Alternatives*).
- Building clippy's and the tests' units in the main checkout ahead of
  time.
- A game's `cargo shuyi worktrees seed`: it keeps one donor.

**Estimated size:** about 700 lines (code 300, tests 320, docs 80).

## Implementation steps

1. **Prove it first.** On a quiet machine, in two new worktrees at one
   commit: the first seeded as today, the second with the missing units
   copied by a scratch script from the newest worktree that ran clippy
   and the tests. For `cargo clippy --workspace --all-targets` and
   `cargo test -p shuyi-ui --no-run`: the third-party `Compiling` and
   `Checking` lines, the wall time, and the processor time. If the second
   doesn't save at least a quarter of the wall time or half of the
   processor time of the two together, close the ticket with the table.
2. `cargo` records each unit's dependencies in its fingerprint JSON
   (`deps`). Check that they can be read in the pinned layout, and write
   the reader in `layout.rs`.
3. The donors' list (`git worktree list --porcelain`, `trim.rs`'s
   `parse_porcelain`), their order and their locks (`seed::lock`).
4. The copy, the time, the closure rule. The seed's own time limit: it
   runs in a hook, so it stops adding donors after 20 s and says so.
5. Step 1's table again with the real code. The ADR.

## Acceptance criteria

- [ ] In a new worktree, after another one ran clippy and the tests at the
      same `Cargo.lock`, the first `cargo clippy --workspace
      --all-targets` and `cargo test -p shuyi-ui --no-run` print no
      `Compiling` or `Checking` line for a third-party crate.
- [ ] The notes have the table of step 1, before and after, and the seed's
      own seconds and copied bytes.
- [ ] **Guard:** a test on real cargo builds (a small workspace with two
      vendored dependencies, one with a build script): two donors that
      each built a part, a third folder seeded from both, whose next build
      compiles only its path packages.
- [ ] A unit whose dependency no donor has is not taken (a test).
- [ ] No donor's file changes: its modification times and contents are the
      same after a seed (a test).
- [ ] A locked donor is passed over, and said.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the donors' order and limits; the closure rule; the times.
- Integration: the two-donor cargo build above, on Windows and Linux.

## Completion notes

*(Filled in by the session that completes the ticket.)*
