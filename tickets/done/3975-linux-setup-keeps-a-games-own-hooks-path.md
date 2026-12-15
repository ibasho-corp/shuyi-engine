---
id: "3975"
title: A game's Linux setup leaves a `core.hooksPath` the clone already sets, as `shuyi repos` does
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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

- [x] A clone with another `core.hooksPath` keeps it after the script,
      and the script says so; a test holds the five cases.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the script in a scratch repository, three settings.

## Completion notes

- The rule is one module, `crates/cli/src/git_hooks.rs` (`found`, and
  `Found::kept`, the words a writer that leaves the clone says).
  `shuyi repos` (`hooks_state`, a new `Hooks::Own`) and `shuyi doctor`
  (its `git-hooks` check, through a new `Probe::files`) call it; the
  engine's `scripts/setup-linux.sh` and the template's copy, byte for
  byte, keep it in bash and print `Found::kept`'s words.
- `repos` had the same gap as the script: unset, it set the path over
  hooks of the developer's in `.git/hooks`. It now reads git's own
  hooks folder too, as the class item asked.
- `doctor`'s help gives `git config core.hooksPath scripts/git-hooks`
  only where the rule sets it; with another folder or hooks of the
  developer's it says they are kept, and why the game's hooks don't run.
- Beyond the ticket's five cases, from review: a hidden file in git's
  hooks folder (`.gitkeep`) counts as the developer's; a folder that is
  there but can't be read keeps the clone (`Found::Unreadable`); and a
  `core.hooksPath` of `/` is the developer's, never read as unset.
- When it keeps the developer's hooks in a project with a `pre-push` of
  its own (the engine's refuses a forced update and the deletion of
  `main`), the script also warns that pushes from that clone lose it
  (Nick's call in review). A template's game has no `pre-push`, so it
  sees no warning.
- Size: about 1,010 counted lines, past 1,000 after review's cases. It
  would split cleanly into the shared rule with `repos` and `doctor`
  (`git_hooks.rs`, its unit tests, the `Probe::files` break) and then the
  script with the parity test over all three; it stays one PR, as the
  parity test is the ticket's guard and needs both halves.
- The dev container's setup is `setup-linux.sh` itself
  (`postCreateCommand`), so it follows the rule with the script.
- Docs: the run-gates skill's `reference/setup.md` and `reference/hooks.md`
  (3945's lines, as agreed with its session), the template's README, the book's quick start, `docs/contract.md`
  (`doctor`), `docs/templates.md` and the `shuyi-worktrees` skill.
- Guides: none, no direction, module or move added.
- Searched the game: `gh search code --repo ibasho-corp/visions-of-shuyi
  'core.hooksPath'` finds its own hooks and docs, none of which runs the
  template's script or reads `doctor`'s help.

Guard: `git_hooks::tests::every_writer_of_the_hooks_path_keeps_the_rule` runs the engine's `scripts/setup-linux.sh` (every game's copy is held equal to it by `every_setup_script_is_the_engines_and_installs_doctors_table`), `repos::hooks_state` and `doctor::checks` over scratch clones (unset, set, `.githooks`, `/`, a developer's `pre-commit`, that in a linked worktree, a hidden `.gitkeep`, and on Unix a folder that can't be read), and fails when any of them sets, or offers to set, the path where the rule keeps it; it failed on the script as it was.
Breaking: shuyi-cli: `contract::doctor::Probe::files`: a `Probe` of a game's own gains the required method `files`, the names of the files in a folder (hidden ones too; `Some(vec![])` when it isn't there, `None` when it is but can't be read). It has no default, so a probe can't miss the developer's git hooks.

```migration
since: 0.1.0
what: A doctor Probe lists a folder's files, so doctor can see the developer's own git hooks.
old: "impl Probe for MyProbe { /* output, exists, read */ }"
new: "fn files(&self, path: &Path) -> Option<Vec<String>>"
before: |
  impl Probe for MyProbe {
      fn read(&self, path: &Path) -> Option<String> {
          ThisMachine.read(path)
      }
  }
after: |
  impl Probe for MyProbe {
      fn read(&self, path: &Path) -> Option<String> {
          ThisMachine.read(path)
      }

      fn files(&self, path: &Path) -> Option<Vec<String>> {
          ThisMachine.files(path)
      }
  }
```

Behaviour: shuyi-cli: `shuyi doctor`'s `git-hooks` help no longer gives the `git config core.hooksPath` line where the clone has hooks of the developer's, and says they are kept; `shuyi repos` leaves `core.hooksPath` unset where git's own hooks folder holds a hook that isn't a `.sample`; a game's `scripts/setup-linux.sh` leaves another `core.hooksPath`, or such hooks, as they are, and says so (and, where `scripts/git-hooks/pre-push` exists, warns that pushes lose its guard).
Book: the quick start's *Repositories* passage says what is kept.
Skills: `shuyi-worktrees`'s *Git's hooks* says `setup-linux.sh` and `doctor` follow the rule.
Follow-ups: none
Coordinated: told the sessions of 3799, 3974, 3949, 3940, 2525, 3945 and 3980 before the push; agreed since: 3799 (#971), 4002 (#987) and 2339 (#991) on crates/cli/src/template/plans.golden (the second to land merges main, re-blesses with `SHUYI_BLESS=1`, never by hand, and runs `cargo xtask sound-parity give-up`); 3980 (#970) on that file and on `Probe` in doctor.rs (the second keeps every new method in every impl); 3974 (#973) on crates/cli/src/lib.rs (both kept); 3942 on tools/sound-parity/footprint.ron (both kept); 4007 and 4006 (#986) on doctor.rs, lib.rs and docs/contract.md (both kept; their checks join the doctor tests' optional list); 3945 (#954): this PR rewrote its two run-gates reference lines on the hooks
