---
id: "3492"
title: "Several agents on one game: the shuyi-team skill splits the work by files, one worktree each, and a pre-commit hook refuses a commit outside its worktree's territory"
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

# 3492 — Several agents on one game

## Context

- **Vitric** has `vitric team` (role tickets as skills, a coordination blackboard) and
  `vitric turf`, which enforces territory so agents don't edit each other's files
  (`docs/research/2924-agentic-engines.md` (Part 3, the field) §1).
- **VibeGame** runs eight roles as subagents (architect, designer, programmer, artist,
  auditor, reviewer, player…), keeping implementation apart from review.

Harnesses now run several agents at once, and more agents can mean fewer minutes in the blind
race.

Shuyi's `skills/shuyi-worktrees/SKILL.md` gives each agent its own worktree and seeds its
build (`seed-target`). It says nothing about who edits what, and nothing stops two agents
editing the same file. The template's `scripts/git-hooks/` holds only `post-checkout`.

Amended 2026-12-22 (audit): the reviewer runs `cargo shuyi verify`, as
3488 builds no `check --design`.

## Nick input

None.

## Scope

**In:**
- **`skills/shuyi-team/SKILL.md`**, with its worked example. It covers:
  - when several agents pay off (independent screens, stages, data tables, art, tests), and
    when they don't (one small game);
  - how to split a game's work by files, by its layout: `crates/rules`, a stage's module,
    `files/<kind>`;
  - one worktree per agent (`shuyi-worktrees`);
  - the order to merge in: the rules first, then the screens, then the data;
  - a reviewer agent that only runs `cargo shuyi verify` and the gates, and
    writes findings, never code.
- **The territory:**
  - A worktree's untracked `.shuyi-turf` file lists the globs it may change.
  - `cargo shuyi turf <glob>…` writes it, and adds it to `.git/info/exclude`.
  - The template gets `scripts/git-hooks/pre-commit`, which refuses a commit that stages a
    path outside `.shuyi-turf`, naming the path and the worktree that owns it if another
    one's file names it. With no `.shuyi-turf` it does nothing.
  - `doctor`'s optional hook check includes it.
- **Merging:**
  - **Either order with 3491:** if 3491 is done, the skill names its driver for merging
    data files; if not, nothing to do (3491 adds its section to `shuyi-worktrees`, and the
    next change to this skill links it).
- **The reviewer:**
  - **Either order with 3488:** if 3488 is done, the reviewer also reads
    the request, the assumptions and the looks from `cargo shuyi verify
    --guide`; if not, nothing to do (3488 adds that to this skill's
    reviewer step).

**Out (do not do):**
- A blackboard service, a server or a lock file shared across machines.
- Starting agents: the harness does that. The skill says what each one is told.

**Estimated size:** about 600 lines (code 200, tests 200, docs 200).

## Implementation steps

1. Write `cargo shuyi turf` (`COMMANDS`; `crates/cli/src/worktrees.rs`'s module), and the
   template's `scripts/git-hooks/pre-commit` in POSIX `sh`, as `post-checkout` is.
2. Add the hook to `doctor`'s optional checks.
3. Write the skill and its worked example (a `Git` step that commits outside the territory and
   is refused), then `check-skills` and `skill-examples`.
4. Update `plans.golden`, the docs, then `run-gates`.

## Acceptance criteria

- [ ] In a worktree with `.shuyi-turf` holding `crates/rules/**`, a commit staging
      `crates/game/src/lib.rs` is refused with its path; one staging only `crates/rules/src/lib.rs`
      passes.
- [ ] With no `.shuyi-turf`, the hook passes every commit.
- [ ] The skill's worked example passes in `cargo xtask skill-examples`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the glob match of `turf`.
- Integration: the hook in a temp repository, refused and passed.

## Completion notes

*(Filled in by the session that completes the ticket.)*
