---
id: "3449"
title: "pr-size, its commit hook and the gates runner in shuyi-process, set up per repository"
type: infra
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3448"]
nick_input: none
completed:
---

# 3449 — pr-size, its commit hook and the gates runner in `shuyi-process`

> **Not to be worked: it is dropped once Shuyi Crew's tickets exist**
> (`D-2026-12-30.1`, `D-2026-12-30.2`). Nick chose Shuyi Crew for the ticket
> checker, the PR size check and the pre-push checks, with each project's
> limits and lists in its `shuyi-crew.ron`. Shuyi Crew's main chat writes
> those tickets. No `shuyi-process` crate is made; the text below is the
> plan it replaces.

## Context

This is the second half of 3448, found by the redundancy sweep of
2026-11-28. 3448 creates the light `shuyi-process` crate and asks Nick
whether games get its tools.

**What the game has.** Its `crates/xtask/src/pr_size.rs` (968 lines, 446
before its tests) is a fork of the engine's `crates/xtask/src/pr_size.rs`
(639). They share `numstat`, `untracked_lines`, `thousands`,
`changed_files`, `repo_of`, `hook_input`, `hook_json`, `hook_answer` and,
in the game's copy, `runs_a_pr_step` (the engine's is now `pr_step` in
`crates/xtask/src/pr_size/command.rs`, ticket 3950).

**The gates runner is ported already.** game#0145 is done: it ported the
engine's runner (`crates/xtask/src/gates.rs`, engine 2054) into the game.
So the game has its own copy of both, and only pr-size still differs
enough to need a decision.

**3448's answer decided this ticket too.** Nick picked Shuyi Crew: this
ticket and 3448 are deleted together, after game#1423 (which has
engine#3448 in its `blocked_by`) waits on the Shuyi Crew ticket instead.

**What stays per repository.** The game's pr-size has rules the engine
lacks: the moved-marker warnings (`changed_lines`, `touches`,
`moved_warnings` and `moved_markers`, about 110 lines). Each repository
keeps its own list of gates, read from its own `ci.yml` and
`changes.yml`.

Amended 2026-12-28 (game#1604): the runner may remember a gate that passed.

## Nick input

None. Nick answered in 3448: Shuyi Crew has these tools (`D-2026-12-30.1`).

## Scope

**In:**
- **pr-size's counting, its kinds and its commit hook** move into
  `shuyi-process`. The generated and left-out rules, the thresholds and
  the exempt branches become fields of the `Config` from 3448.
- **The gates runner's core** moves too: running a list of steps,
  `--fast`, `--list` with reasons, and the summary. The list itself
  stays in each repository (the engine's `GATES` in
  `crates/xtask/src/gates.rs`).
- **The game's moved-marker rules** become a hook, or a config field if
  they turn out to be generic.
- **A gate that passed needn't run again on the same files,** when a
  repository's list turns it on (off by default, and off for the engine).
  The runner keeps a record of passed gates outside the tree, by a key of
  everything the gate reads: the ids of the tracked files' contents, those
  not committed included, the private files' commit, `rustc -vV`,
  `RUSTFLAGS`, and the gate's name and steps.
  - The key is taken before and after the run, and nothing is recorded if
    they differ (a file was saved meanwhile).
  - Nothing is read or recorded when the private files have changes of
    their own or a dependency is patched to a local folder, since the key
    can't see those.
  - `--fresh` runs every gate. A gate left out says so, with the time it
    passed. A failure is never recorded.
- **If Nick said yes in 3448:** `cargo shuyi pr-size` and `cargo shuyi
  gates` for a game, and the template's hook settings.
- **Estimated size:** about 1,500 lines (code 530, tests 650, docs 320).
  Mostly moved code.
- **Split:** past 1,200 lines, split the gates runner, with its record of
  passed gates, off into a new ticket. Keep pr-size here.

**Out (do not do):**
- Changing which gates the engine runs, or any threshold. `cargo xtask
  pr-size` and `cargo xtask gates` give the same output before and
  after.
- The game's adoption: game#1423.
- `pr_step`, which reads the hook's shell command: it stays in xtask,
  which passes the step and its directory to `shuyi-process`. That crate
  has no shell reader and may not depend on `shuyi-guard` (3448's limit).

## Implementation steps

1. Move pr-size's code out of `crates/xtask/src/pr_size.rs` with its
   tests. The xtask keeps the command and passes its config.
2. Read the game's `pr_size.rs` (public repository), and port its
   moved-marker cases as a hook with tests.
3. Split `gates.rs` into the runner (into the crate) and the engine's
   list (stays).
4. If Nick said yes, add the `cargo shuyi` commands, the template's
   hook lines and the skill pack's docs.

## Acceptance criteria

- [ ] `cargo xtask pr-size` gives the same counts on the last 20 merged
      PRs as before the move.
- [ ] `cargo xtask gates --fast --list` prints the same steps and
      reasons.
- [ ] With the record on, a second run of an unchanged tree runs no gate
      and says so; a changed file, another `RUSTFLAGS`, a changed step and
      `--fresh` each run it again; a file saved during the run and a dirty
      private checkout record nothing.
- [ ] A test with the game's config gives the moved-marker warning.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the moved tests, and the hook and config cases.
- Integration: the runner over a two-step fixture list, `--fast` and
  `--list`, and with its record.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
