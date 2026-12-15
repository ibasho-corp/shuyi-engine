---
id: "3975"
title: A game's Linux setup leaves a `core.hooksPath` the clone already sets, as `shuyi repos` does
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3975 — Linux setup keeps a game's own hooks path

## Context

Found in review of 3792 (PR #949). The template's
`templates/shuyi-default/base/scripts/setup-linux.sh` sets git's hooks
for a game's clone: when `scripts/git-hooks` exists, `CI` is unset and
`core.hooksPath` isn't already `scripts/git-hooks`, it runs `git config
core.hooksPath scripts/git-hooks`. A clone whose developer set another
folder (`.githooks`, a hook manager's) loses those hooks silently on the
first run of the script.

`cargo shuyi repos` does the same job and leaves another folder alone
(`crates/cli/src/repos.rs`: "`core.hooksPath` names another folder:
left as it is"). The two places that set the hooks disagree, and the
`shuyi-worktrees` skill (3792) now tells the agent to read the setting
first and leave another folder as it is.

## Nick input

None.

## Scope

**In:**
- `setup-linux.sh` reads `core.hooksPath` first, as the
  `shuyi-worktrees` skill's *Git's hooks* says: `scripts/git-hooks` is
  already set (its `post-checkout` is the game's, never a developer's
  hook, and nothing is said); another folder is left and reported; unset,
  the script looks in the folder `git rev-parse --git-path hooks` names
  (in a linked worktree `.git` is a file and the hooks are the main
  checkout's, so never `.git/hooks` itself) and sets the path only when
  no file there is a hook of the developer's (one not ending in
  `.sample`). When it leaves the clone, its summary says the game's
  hooks don't run there. Every game's copy is the engine's
  `scripts/setup-linux.sh` byte for byte
  (`every_setup_script_is_the_engines_and_installs_doctors_table`,
  `crates/cli/src/contract/new/tests.rs`), so the change is made in the
  engine's script and the template's copy together, and that test keeps
  holding them equal and checking the package lists.
- The class: every writer of `core.hooksPath` that `shuyi new` ships or
  runs (`setup-linux.sh`, `repos`, the dev container's setup), and every
  line that tells a person to set it (`shuyi doctor`'s fix for hooks
  that aren't set), follows one rule, and a test over them holds it:
  `doctor` offers its line only when the rule would set the path, and
  otherwise says the developer's hooks are kept.

**Out (do not do):**
- Loosening the test that holds the two scripts equal.

## Implementation steps

1. Change the hooks block of the engine's `scripts/setup-linux.sh` and
   of the template's copy, the same.
2. A test that runs it in a scratch git repository with
   `core.hooksPath` unset, set to `scripts/git-hooks`, set to
   `.githooks`, unset with a `.git/hooks/pre-commit` of the developer's,
   and that last case again run in a linked worktree of the repository
   (`git worktree add`), and reads the setting after each.

## Acceptance criteria

- [ ] A clone with another `core.hooksPath` keeps it after the script,
      and the script says so; a test holds the five cases.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the script in a scratch repository, three settings.

## Completion notes
