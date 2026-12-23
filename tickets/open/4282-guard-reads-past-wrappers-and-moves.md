---
id: "4282"
title: "The command guard follows `cd -`, `--work-tree` and a wrapper's options, and reads every tool that runs a shell command"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4282 — The command guard follows `cd -`, `--work-tree` and a wrapper's options

## Context

From the audit of 2026-12-22. The command guard, `shuyi-guard`
(`crates/guard`, ticket 3741, done), refuses a forced push, a hard reset
outside a scratch folder and the rest of its crate doc's list. Each command
below passes today. All were traced by reading `crates/guard/src/rules.rs`;
none was run, so step 1 is to see them pass.

**Uncommitted work can be lost.** Nothing else stops these:

| Command | Why it passes |
| ------- | ------------- |
| `cd "$TEMP/x" && ls && cd - && git reset --hard` | the `cd` arm (`:268`) drops words that start with `-`, so the place stays the scratch folder |
| the same with a bare `cd` | no target, so the place stays |
| `git --git-dir=<repo>/.git --work-tree=<repo> reset --hard`, from a scratch folder | `git_inner` (`:601-628`) reads both options and ignores them for the place |
| `GIT_WORK_TREE=<repo> git reset --hard`, from a scratch folder | the variable is kept in `env` and never asked |

**A wrapper hides the program.** The pre-push hook still refuses a forced
push, so these need a clone without the hooks, or one more slip:

| Command | Why it passes |
| ------- | ------------- |
| `env -u GIT_DIR git push --force` | the `env` loop (`:209`) skips `-u` and takes `GIT_DIR` for the program |
| `xargs -n 1 git push -f`, `xargs -I {} git push -f origin {}` | `skip_options` (`:1083`) drops only words with a `-`, so `1` or `{}` is the program |
| `xargs env A=1 git push -f` | `xargs` calls `simple`, which reads no wrapper |
| `stdbuf -o L git push -f`, `exec -a x git push -f` | `skip_wrapper_args` (`:1064`) doesn't know their options |
| `time -p git push -f` | `bash.rs:237` drops `time` as a keyword, so `-p` is the program |
| `cmd //c "git push -f"` | only `/c` and `/k` match (`:311`), and in Git Bash `//c` is the form that works |

`env -u KEY cargo …` is a form this repository uses
(`.github/workflows/adr-index.yml`).

**A whole tool isn't read.** `.claude/settings.json`'s matcher is
`Bash|PowerShell`, and `read_call` (`crates/guard/src/lib.rs:85-89`) lets
any other tool's call run. Claude Code's `Monitor` takes a `command` too and
runs it in the same shell as Bash. The desktop app's
`mcp__terminal__run_in_terminal` types its `command` into the user's
terminal. `run-gates`' `reference/hooks.md` lists what isn't covered, and
names neither.

**Either order with 3971:** if 3971 is done, the `cd` changes go in its
`Places` type and `located` gives the same answers; if not, they go in
`Walk`, and 3971 moves them with the tracker.

## Nick input

None.

## Scope

**In:**
- **Where a command runs.** `cd -`, `cd` with no folder, `pushd` with none,
  and their PowerShell twins make the place unknown.
- **What a discard touches.** `reset --hard` and `clean -f` pass only when
  the work tree and the git folder they name are both in a scratch folder.
  `--work-tree`, `--git-dir`, `GIT_WORK_TREE` and `GIT_DIR` set on the line
  are read for that. A literal path is resolved, so a scratch work tree
  still passes, and one only known when it runs is unknown.
- **One table of wrappers**, each with its options that take a value: `env`
  (`-u`, `--unset`, `-C`, `--chdir`, `-S`), `xargs` (`-n`, `-I`, `-L`, `-P`,
  `-s`, `-d`, `-a`, `-E`), `exec` (`-a`), `stdbuf` (`-i`, `-o`, `-e`),
  `sudo`, `nice` and `timeout` (today's list and the long forms). One
  function reads it in place of `skip_wrapper_args`, `skip_options` and
  `env`'s own loop. `env -C <dir>` moves the place for its command, and
  `env -S <text>` is a nested script.
- **`xargs`** reads what it runs through the wrappers too. The placeholder of
  `-I` is a value only known when it runs (`Part::Sub`). So `xargs -I {} git
  push origin {}` is newly refused, as a leading variable is today.
- `time -p`, and `//c` and `//k` for `cmd`.
- **The tools:** the matcher and `read_call` take `Monitor` (Bash's shell; a
  call with no `command`, which watches a socket, is no shell command) and
  `mcp__terminal__run_in_terminal` (`Shell::Either`). `hooks.md` names every
  command-running tool of the harness as covered or not.

**Out (do not do):**
- Ordinary commands the guard refuses and shouldn't: 3956.
- The hook's script and its speed: 3962.
- A shell the guard can't know (an alias of the user's, a script file's
  content).

## Implementation steps

1. Add every line of the two tables to `crates/guard/tests/forms.rs` as
   refused, each with a twin that must pass (`env -u X git status`, `xargs
   -n 1 git show`, `cd "$TEMP/x" && cd y && git reset --hard`, a scratch
   `--work-tree`). See which fail.
2. `rules.rs`: the wrappers' table and its reader; `command` and `xargs` on
   it.
3. `rules.rs`: the place after `cd -` and its like; `discard` asks the work
   tree and the git folder.
4. `bash.rs`: `time`'s `-p`.
5. Capture one `PreToolUse` input of each new tool (a hook that writes its
   stdin to a file), and take the exact names and fields from it. Then
   `read_call`, the matcher, and tests in `crates/guard/tests/rules.rs`.
6. The crate doc and `reference/hooks.md`.

## Acceptance criteria

- [ ] Each command of the two tables is refused, and each twin passes: they
      are this ticket's guard, in one table a new form is added to.
- [ ] `git --git-dir x stash pop` stays refused and `git --work-tree stash
      pop` stays allowed (today's tests).
- [ ] A `Monitor` call with `git stash pop` is refused, one with `tail -f
      log` passes, and one with no `command` passes; the same for the
      terminal's tool.
- [ ] Every existing test of the guard passes unchanged, but one whose
      expectation this Scope changes, listed in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`forms.rs`, `rules.rs`): the tables and twins, on Bash and,
  where the form exists, PowerShell; the two tools' inputs.
- Unit: the wrappers' reader on each wrapper with each kind of option.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
