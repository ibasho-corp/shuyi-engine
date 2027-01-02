---
id: "4515"
title: "A game's new worktree starts from the main checkout's build: the template's post-checkout hook seeds it"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4515 — A game's new worktree is seeded

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [38:45–40:40]: five agents start at once. Moved into 0.3.0, with nothing else changed but its bar.

**Done when**, besides the criteria below: the first `cargo shuyi` in a new worktree is at least 20 % faster than in one that isn't seeded, and `git worktree add` at most 10 s slower.

## Context

Found by the audit of 2026-12-22.

`cargo shuyi seed-target` hard-links the main checkout's compiled
third-party crates into a new worktree, so its first build compiles the
game alone (2078). In the engine's own repository git's `post-checkout`
hook does it as the worktree is made (3982, done). A game's hook, from the
template (`templates/shuyi-default/base/scripts/git-hooks/post-checkout`),
only compresses `target/`: 3982 left it out. The `shuyi-worktrees` skill
asks the agent to seed by hand.

They mostly don't. In the transcripts of a real game (Wurmvor Idle,
2026-12-19 to 23) the audit counted 131 logged `git worktree add` calls and
29 calls that name `seed-target`; a second, narrower count gave 114 and
23. One of the seeds was refused with `SH3016`, as a build had already
started there. The first `cargo shuyi` command in five unseeded worktrees
took 76, 123, 133, 201 and 227 s, read from the transcripts' times.

**The gain is an estimate.** 3982 measured the engine's own first build at
203 s cold and 93 s seeded, a ratio of 0.46. At that ratio the median of
133 s becomes about 61 s, about 72 s for each worktree. A game's engine is
a pinned git dependency, which the seed counts as third-party, so its
ratio may be better. Step 1 measures it.

The game's tool program can do the seed with no cargo:
`other_command` (`crates/cli/src/lib.rs:603`) runs `seed-target` in it as
in `shuyi`. The template's alias builds it at
`target/debug/examples/tools.exe`.

## Nick input

None.

## Scope

**In:**
- **The template's hook**, on Windows, on `git worktree add` alone, after
  `compact`: from the main checkout's folder (the first line of `git
  worktree list --porcelain`), run its already built
  `target/debug/examples/tools.exe seed-target --into <the new
  worktree>`, with `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and
  `GIT_PREFIX` unset, as the engine's hook does. In a clone, which is its
  own main checkout, nothing.
- **Never cargo:** without that program, no seed.
- **It never fails or speaks:** exit code 0 always, nothing printed, and
  the outcome in `target/.shuyi-seed`: `seeded`, or `not seeded: <why>`
  with the first line the program wrote to stderr.
- **The `shuyi-worktrees` skill:** step 1 says the hook seeds on Windows,
  how to read the record, and when to seed by hand: off Windows, with no
  hooks set, after `not seeded`, and in a worktree an app made without
  running git's hooks. Its *Git's hooks* section says it too.
- The book's chapter on fast compiles and `docs/contract.md`'s
  `seed-target`, where they name the manual step.
- A `Behaviour:` line. Games made earlier copy the file: the notes give
  the line for them.

**Out (do not do):**
- Seeding from the hook on Linux and macOS.
- Building the main checkout's program when it is missing.
- What the seed copies, and its rules (`crates/cli/src/worktrees/seed.rs`).
- The engine's own hook, and worktrees that apps make (4214).
- Private files in a new worktree: a job of its own.

## Implementation steps

1. **Measure first.** On a game made by `shuyi new --template grid` whose
   engine is a git dependency, built in its main checkout: the time of the
   first `cargo shuyi check` in a new worktree, not seeded and seeded by
   hand, three runs each, with nothing else building. If a seed saves
   less than 20 %, write the numbers, close the ticket and leave the hook.
2. The hook's lines, taken from the engine's
   (`scripts/git-hooks/post-checkout`), with a comment that gives the
   numbers of step 1.
3. **The test.** Port `crates/xtask/tests/post_checkout.rs`'s cases to the
   template's hook, with a program that stands in for `tools.exe` and
   writes down its arguments.
4. Bless `plans.golden` (a template edit changes it).
5. The skill, the book, the contract's page.
6. Try it on a real game: `git worktree add`, the hook's own time, the
   record, the first command's time.

## Acceptance criteria

- [ ] The notes have the times of steps 1 and 6 with the machine, and the
      ratio, in place of the estimate above.
- [ ] **Guard** (Windows): `git worktree add` in a scratch repository with
      the template's hook runs the stand-in once, from the main checkout,
      with `seed-target --into` and the new folder, and writes `seeded`.
- [ ] With no program, and with one that fails, the checkout completes
      with exit code 0 and the record says why.
- [ ] A branch switch and a clone run nothing. Off Windows nothing runs.
- [ ] `git worktree add` takes at most 10 s longer (step 6's number).
- [ ] The skill's step 1 names the record and the cases for a seed by
      hand, and `check-skills` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the hook over a scratch repository, as above.
- Golden: `plans.golden`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
