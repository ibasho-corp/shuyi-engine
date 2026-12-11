---
id: "3939"
title: "`cargo xtask api` removes only its own checkout's base tree, never another worktree's"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3939 — `cargo xtask api` removes only its own checkout's base tree, never another worktree's

## Context

On 2026-12-05, in the worktree `.claude/worktrees/ui-growable-types-moved-546e1c`
(ticket 3901, PR #858), a local `cargo xtask api` failed twice before
comparing anything:

```text
error: `cargo` did not run (The directory name is invalid. (os error 267))
```

A third run, a few minutes later, went through (3901's notes). Several
other worktrees' sessions were running gates and `cargo xtask api` at the
same time. CI never saw it: it has one checkout.

Error 267 is Windows' `ERROR_DIRECTORY`: `cargo metadata` or `cargo
public-api` was started with `current_dir` set to `target/api-base`, and
the folder was gone.

**The cause.** `api.rs`'s `add_worktree` starts by calling
`remove_worktree`, to clear a tree a crashed run left. That ran
`git worktree remove --force target/api-base`. Git finds the worktree
an argument names by the end of its path first (`find_worktree_by_suffix`
in git's `worktree.c`), among every worktree of the repository, and only
then as a path from the current folder. Every worktree under
`.claude/worktrees/` shares the main checkout's list. So when worktree B
started a run with no base tree of its own, and worktree A was in the
middle of its run, A's `…/target/api-base` was the only path in the list
ending in `target/api-base`: B's cleanup removed A's base tree, and A's
next `cargo` failed with error 267.

Reproduced on 2026-12-11 with git 2.55.0.windows.3, in a scratch
repository with two worktrees: `git worktree add --detach target/api-base`
in `wtA`, then `git worktree remove --force target/api-base` in `wtB`
exited 0 and `wtA/target/api-base` was gone. The same command with the
absolute path of `wtB`'s tree (forward slashes, backslashes, or
`./target/api-base`) answered "is not a working tree" and left `wtA`'s
alone.

**It came before.** Ticket 2041's notes saw "a half-removed
`target/api-base`" after a failed run, found no cause, and said a ticket
was worth it if it came back; 2061 didn't see it in four runs. Neither
ran two worktrees' checks at once, which is what it takes.

**The other suspects, ruled out:**

- *Another worktree's `git worktree prune`*: prune deletes only git's own
  records (`.git/worktrees/<name>`) of trees whose folder is gone, never
  a folder; and `git worktree add` locks its record ("initializing")
  until it is done.
- *The post-checkout hook* (`scripts/git-hooks/post-checkout`): on
  `git worktree add` it runs `mkdir -p target` and `compact /c` in the new
  tree. Neither removes anything.
- *`trim-targets`* (`crates/cli/src/worktrees/trim.rs`): it deletes only
  the `incremental/` folders and stale hashes of profile folders, and
  `delete_tree` leaves whole any folder holding `.git`, as a base tree
  does.

## Nick input

None.

## Scope

**In:**
- `crates/xtask/src/api.rs`: `remove_worktree` names the base tree by its
  absolute path (`root.join(BASE_DIR)`), so git matches only this
  checkout's.
- The same file's `System` runner: a command whose folder is gone is not
  started, and the error names the folder and says another program removed
  it, instead of Windows' "The directory name is invalid". Every xtask
  check that runs through `System` gets it.
- The class: every `git worktree remove` or `move` a person or an agent
  runs here. The command guard (`crates/guard`, ticket 3741) refuses
  one that names the worktree by a relative path or a bare name, and says
  to give the absolute path. `AGENTS.md` and the guard's docs list it.

**Out (do not do):**
- Other `git worktree` subcommands that look a worktree up the same way
  (`lock`, `unlock`, `repair`): none removes a tree.
- A base tree of its own name per worktree: the absolute path is enough.

## Implementation steps

1. `remove_worktree`: pass `root.join(BASE_DIR)` to `git worktree remove`.
2. `System::run_with_env`: return an error naming the folder when
   `dir` is not a folder.
3. `crates/guard/src/rules.rs`: a `worktree` rule for `remove` and `move`.
4. Tests, the guard's docs and `AGENTS.md`.

## Acceptance criteria

- [x] With two worktrees of one repository, `remove_worktree` run in one
      that has no base tree leaves the other's base tree in place, and
      still removes its own (a test on real git).
- [x] `System` refuses to start a command in a folder that is gone, and
      names the folder.
- [x] The guard refuses `git worktree remove target/api-base` and lets
      `git worktree remove D:/…/target/api-base` through.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`xtask`, `api::tests`): `the_cleanup_leaves_another_worktrees_base_alone`
  on real git in a scratch folder; `the_system_runner_names_a_folder_that_is_gone`.
- Integration (`shuyi-guard`, `tests/rules.rs`): refused and allowed forms
  of `git worktree remove` and `move`.

## Completion notes

What was done:

- `remove_worktree` names `root.join(BASE_DIR)`, an absolute path. Git's
  match by the end of a path can then only find this checkout's tree.
  `add_worktree` keeps the relative `target/api-base`: `add` makes a new
  tree at a path from the current folder and looks nothing up.
- `System::run_with_env` checks its folder first: "`cargo` did not run:
  its folder … is gone, removed by another program while this one ran".
- The guard refuses `git worktree remove` or `move` whose path starts
  with text that isn't absolute for the host it runs on, which is the
  host git runs on: `/…` everywhere, and on Windows also `\…`, `C:/…` and
  `C:\…` (elsewhere those are relative names). A path that starts with a
  variable or a command's output (`"$S"`, `"$(pwd -W)/…"`) passes: it is
  only known when it runs, and is almost always absolute. A `~…` path is
  refused: the splitter removes quotes, and a quoted `'~x'` reaches git
  as a relative name. After `--` every word is a path, so `-- -backup` is
  checked too. A variable may hold an option (`"$FLAG"` as `--force`), so
  every written-out word of a `remove` is checked, and of a `move` every
  one but its last, the new place. (The last four from CodeRabbit's
  reviews of #882.)
- Docs: `run-gates`' *The public API* says each worktree removes only
  its own base tree, and why.
- Ruled out by reading the code and git's: `git worktree prune`, the
  post-checkout hook and `trim-targets` (Context).
- The same investigation found why the `pr-size` hook printed 3,127 and
  5,338 counted lines after 3901's merges of `origin/main`: filed as 3940.

Guard: `api::tests::the_cleanup_leaves_another_worktrees_base_alone`
fails if the cleanup names the tree by a path another worktree can
match; the command guard's `a_worktree_is_removed_or_moved_by_its_absolute_path`
covers the same command typed by an agent.

Breaking: none (xtask and the guard only).

Book: none, `cargo xtask api` and the guard are the repository's tools,
not the engine's.

Skills: none, no shipped skill runs `git worktree remove`.

Follow-ups: 3940.
