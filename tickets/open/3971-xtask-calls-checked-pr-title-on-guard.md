---
id: "3971"
title: "Every `cargo xtask` call in workflows, hooks and scripts passes its usage check, and `pr-title --hook` reads commands with the guard's reader"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3971 — xtask's callers checked, and one reader of shell commands

## Context

Two findings of the retro of PRs #838–#941 (2026-12-14, its 4.8).

**The calls nobody checks.** Ticket 3787 (#928) put every `cargo xtask`
argument through one check, `usage::check` (`crates/xtask/src/usage.rs`,
called first in `main.rs:175`), and made a command refuse an argument
it used to ignore. 3787 says "a command that today ignores an extra
argument and runs (e.g. `mend-merges --bad` repairs and exits 0) rejects
it instead: that change of exit code is intended". Its guard,
`a_bad_flag_to_each_command_names_it_briefly`, feeds bad arguments to
each command. Nothing feeds the calls that run unattended. On
2026-12-14, `grep -rn "cargo xtask"` found about 95 calls outside
comments:

- 77 lines in `.github/workflows/*.yml`. Several jobs set `defaults:
  run: shell: bash` (`binaries.yml:125`, `ci.yml:946`, `ci.yml:1372`,
  `sound-parity.yml:242`, …), and none of the calls runs in PowerShell:
  in `sound-parity.yml` the `shell: pwsh` step (`:260`–`:262`) runs
  `install-endpoint.ps1`, and the next step's `cargo xtask sound-parity
  corpus` (`:263`–`:264`) runs in the job's default, bash. Two calls are
  wrapped, `env -u KEY cargo xtask adrs --write` and `… roadmap`
  (`adr-index.yml:140`–`141`);
- the git hooks: `scripts/git-hooks/pre-push:57`, `:62`, `:70`, and
  `post-commit:19`;
- `scripts/flaky-failures.sh:19` and `.devcontainer/book/pad.sh:26`;
- 11 hook entries in `.claude/settings.json` (`pr-size --hook`,
  `pr-title --hook`).

A call that `usage::check` refuses fails only when it runs: a CI step,
a hook, or a bot's job. `usage/tests.rs` reads `usage.txt`, never these
files.

**Three readers of one shell line.** The guard's splitters
(`crates/guard/src/bash.rs`, `powershell.rs`, ticket 3741) read a
command into simple commands. They are public (`shuyi_guard::bash::split`,
`shuyi_guard::powershell::split`), and its rules track the directory
each command runs in (`Walk` and its private `Place`,
`crates/guard/src/rules.rs`). `crates/xtask/src/pr_title.rs` (723 lines,
ticket 3918) has a second tokenizer, `tokens` (`:141`–`:395`), and a
second directory tracker, `located_steps` and `moves` (`:418`–`:560`).
3918 chose that on purpose: "xtask doesn't depend on `shuyi-guard`
(`crates/xtask/Cargo.toml`), and this adds no edge"
(`tickets/done/3918-pr-title-checked-before-the-pr.md`, step 2). Two
readers of one language drift. The guard's reader fails closed and is
tested as a guard (and 3956 holds it to the shells themselves);
`pr_title`'s is not. `pr_size::runs_a_pr_step` (`pr_size.rs:611`) is a
third reader: it splits on whitespace and punctuation. It stays out
(below).

**The edge.** `tools/layers.ron` lists engine crates only, and
`check-layers` refuses an entry for `xtask`
(`crates/xtask/src/layers.rs`, test
`an_entry_or_an_engine_name_that_is_no_engine_crate_fails`). An
`xtask → shuyi-guard` edge therefore needs no line there, and
`shuyi-guard`'s own line (no engine crate, `serde_json` only) doesn't
change. `shuyi-guard` builds in seconds, and `xtask` is `publish =
false` as `shuyi-guard` is.

## Nick input

None.

## Scope

**In:**
- **The callers' check:** a test in `crates/xtask/src/usage/callers.rs`
  (`#[cfg(test)]`, a module of `usage`) that finds every `cargo xtask`
  call the repository runs unattended and runs its arguments through
  `usage::check`:
  - **where:** each `run:` of every `.github/workflows/*.yml` (read with
    `serde_norway`, as `crates/xtask/src/workflows.rs` reads them),
    in the shell GitHub runs it with: the step's `shell:`, else the
    job's `defaults.run.shell`, else the workflow's; with none,
    GitHub's default, PowerShell (`pwsh`) on a Windows runner and bash
    elsewhere. A job whose `runs-on` is a literal label is read by it
    (`windows-*` is Windows); one whose `runs-on` is an expression
    (`${{ matrix.os }}`) is read both ways, and each reading must pass.
    `pwsh` and `powershell` are PowerShell, `bash` and `sh` bash; any
    other `shell:` fails the test, naming it. Every file under `scripts/`
    whose name ends `.sh` or whose first line is a `sh` or `bash`
    shebang (bash), or ends `.ps1` (PowerShell); every `*.sh` under
    `.devcontainer/`; and the hook commands of `.claude/settings.json`
    (`hooks.<event>[].hooks[].command`), `.codex/config.toml`
    (`[[hooks.<event>]]` then `[[hooks.<event>.hooks]]`, its `command`)
    and `.cursor/hooks.json` (`hooks.<event>[].command`), read as bash.
    On 2026-12-14 no `.ps1` under `scripts/` and no PowerShell step of
    a workflow calls xtask, so the PowerShell path is held by the
    finder's fixtures alone: a `shell: pwsh` step, and a step with no
    `shell:` in a Windows job with no default;
  - **how:** each text is split with the guard's reader
    (`shuyi_guard::bash::split` or `powershell::split`), so a call in a
    comment, an `echo` string or a here-doc body is not a call, and one
    inside `$(…)` or `<(…)` is. Each `${{ … }}` of a workflow, across
    lines too, is first replaced by the word `GHA_EXPR` (a scan from
    each `${{` to the next `}}`, no regex), as GitHub substitutes it
    before the shell runs. A simple command whose words start `cargo
    xtask` is a call, and the words after them its arguments. A command
    run through `env` is read past it first: `env`'s options (`-u NAME`,
    `-i`, `--`) and its `NAME=value` words are dropped, so `env -u KEY
    cargo xtask roadmap` is a call. Any other simple command but `echo`
    that holds the words `cargo xtask` after its first word (`time cargo
    xtask …`, `xargs cargo xtask …`) fails the test, naming the file and
    the command, so a new wrapper is taught to the finder rather than
    missed;
  - **a word only known when it runs** (`"$TARGET"`, `$wip`): right
    after a flag that takes a value, as `usage`'s own `flags(entry)`
    says (made `pub(crate)` for the test), it is checked as the
    placeholder `VALUE`; anywhere else it is left out, and the test
    prints such calls with `eprintln!` as partly checked, without
    failing;
  - **it fails on:** a call `usage::check` refuses, naming the file and
    the call's words with the refusal's first line; a file the guard's
    reader can't read (each is fixed in the file when the script is
    wrong, or, when the reader is wrong, listed in a `const UNREAD` with
    the ticket written for the reader, in this PR); and fewer than 60
    calls found, so a broken finder can't pass by finding none (the
    `grep` count of about 95 includes some that aren't calls).
  - Each call it refuses today is fixed in this PR, in the caller or in
    `usage.txt`, whichever is wrong, each named in the notes.
- **One reader for `pr-title --hook`:**
  - `crates/xtask/Cargo.toml` gains `shuyi-guard = { path = "../guard" }`.
  - `shuyi-guard` gains a public reader of where each command runs:
    `pub fn located(shell: Shell, command: &str, cwd: &Path) ->
    Result<Vec<Located>, String>`, with `pub struct Located { pub cmd:
    Cmd, pub dir: Option<PathBuf> }` (`#[non_exhaustive]`; the crate is
    a tool, never in the API catalog: `layers::TOOLS`). `dir` is where
    the shell is when the command starts, `None` when the guard's
    `Place` is unknown; a command's own `git -C` is not applied (the
    hook reads `gh`). Its directory tracking is the rules' own: move
    `Place`, `moved`, the group stack, the `cd`/`pushd`/`Set-Location`/
    `popd` handling, `resolve` and the `&&`/`||` rule out of `Walk`
    (`crates/guard/src/rules.rs`) into a `Places` type with `fn
    item(&mut self, item: &Item)`, which `Walk` holds and `located`
    drives alone, so the guard and the hook can't disagree on where a
    command runs.
  - `pr_title.rs` reads its steps from `located`: the `gh pr create`/
    `gh pr edit` commands, their `--title`/`-t`/`--title=` and
    `--head`/`-H` words (`Word::literal`; a word that isn't literal
    keeps the hook silent, as a `$` does today), and the branch moves
    (`git switch`, `git checkout`, `git branch -m`, `gh pr checkout`)
    from the commands before them. `tokens`, `single_quoted`,
    `double_quoted`, `heredoc_delimiter`, `skip_heredoc_body`,
    `located_steps`, `moves`, `opens_a_block`, `before_the_command`,
    `CDS` and `BLOCK_WORDS` go. A command `located` can't read keeps
    the hook silent, as today.
  - **Behaviour that changes:** where the guard says the directory is
    unknown, the hook checks only `--head`. The guard reads the place
    after `cd x;` (or `Set-Location x;`) as unknown, as the `cd` may
    have failed; `pr_title` follows it today. So `cd ../w2; gh pr
    create -t '[3918] x'` goes from a refusal to silence. A refusal is
    never added where the hook is silent today. Each test of
    `crates/xtask/src/pr_title/tests.rs` whose expectation changes is
    changed to the guard's reading and listed in the notes.

**Either order with 3956:** if 3956 is done, the guard reads
typographic quotes (`‘’‚‛“”„`) as PowerShell does, and `pr_title` needs
no check of its own for them; if not, `pr_title` stays silent on a
command holding one, as `tokens` is today, with a comment naming 3956,
which removes it.

**From 3948 (done):** `pr_title.rs` reads `--body` (`-b`) and
`--body-file` (`-F`) beside `--title` (`step` gives a `Found` with an
optional `Body` and its head, and `answer_with` checks it with
`check_body`): that reading moves onto `located`'s words with the
title's, and its tests (`steps_read_the_body_and_its_file`,
`the_hook_refuses_a_body_the_check_fails`,
`the_hook_checks_a_body_file_in_its_repository`) keep passing.

**Either order with 3963:** if 3963 is done, xtask has a light build
(no `engine` feature) whose check is that `cargo tree -p xtask
--no-default-features -e normal` lists no `shuyi-*` crate: the
`shuyi-guard` edge stays outside the `engine` feature (`pr-title` is a
light command), and that check allows the crates of `layers::TOOLS`,
which build with `serde_json` alone; if not, nothing to do (3963 allows
them).

**Out (do not do):**
- `pr_size::runs_a_pr_step`: it only filters calls the harness has
  already matched (`.claude/settings.json`'s `if: "Bash(git commit*)"`
  and the rest), and 3449 moves it into `shuyi-process`, whose
  dependencies 3448 limits to `serde`, `serde_norway` and `serde_json`.
- `cargo xtask` commands written in Markdown (skills, docs, tickets):
  they hold placeholders such as `<NNNN>` that are no shell, and no
  machine runs them unattended.
- `main.rs`'s `//!` list of commands, a third copy of the synopses
  beside `usage.txt` and the parsers: not a caller.
- Changing what any command accepts, but a fix the check finds.
- Changing how the guard reads quotes: 3956.

**Estimated size:** about 1,200 lines (code 700, of which about 450 are
`pr_title.rs`'s reader removed; tests 400; docs 100).

**Split:** past 900 lines, split off the callers' check (steps 1–2) into
a new ticket; this one keeps the reader (steps 3–6) and drops the
check from its title.

## Implementation steps

1. `crates/xtask/src/usage/callers.rs`: the finder (the workflows'
   `run:` with their shells, the scripts, the hook files), the
   `GHA_EXPR` substitution, the guard's split, the `cargo xtask` match
   and the placeholder rule, and the test over the repository's root.
   Unit tests of the finder over small fixtures: a call in a comment,
   in an `echo` string, in a here-doc, in `$(…)`, in a `pwsh` step, in a
   Windows job's step with no `shell:`, after `env -u KEY`, after
   another wrapper (fails), and with a variable after a value flag.
2. Run it; fix each refused call; list them in the notes.
3. `crates/guard`: the place tracker out of `Walk`; `located`,
   `Located`; their tests in `crates/guard/tests/rules.rs` (`cd x &&`,
   `cd x;`, a subshell, `git -C`, PowerShell's `Set-Location`), and the
   guard's existing tests unchanged.
4. `crates/xtask/Cargo.toml`: the edge. `pr_title.rs` over `located`;
   the reader's functions removed; the module doc says it reads with
   the guard.
5. `pr_title/tests.rs`: every test kept; the expectations the
   *Behaviour* paragraph changes, changed and listed.
6. `usage.rs`'s module doc says the callers are checked, and where.

## Acceptance criteria

- [ ] The callers' test finds at least 60 calls (the count on the day
      is in the notes), and fails when one of
      them is changed to an unknown flag (checked once by hand, said in
      the notes).
- [ ] A call in a comment, an `echo` string or a here-doc body is not
      checked; one inside `$(…)`, one in a `pwsh` step and one after
      `env -u KEY` are, and the two `env -u KEY cargo xtask` calls of
      `adr-index.yml` are among the repository's calls checked.
- [ ] Every call the test refused on the day is fixed, and each is
      named in the notes.
- [ ] `crates/xtask/src/pr_title.rs` has no tokenizer and no directory
      tracker of its own: `grep -n "fn tokens\|fn located_steps\|fn moves"
      crates/xtask/src/pr_title.rs` finds nothing.
- [ ] `shuyi_guard::located` and the guard's rules share one place
      tracker, and the guard's tests pass unchanged.
- [ ] `pr_title`'s tests pass, with each changed expectation listed in
      the notes, and none turned from silence into a refusal.
- [ ] `cargo xtask check-layers` passes with the new edge and no new
      line in `tools/layers.ron`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the callers' finder over fixtures (step 1); `located` (step 3).
- Integration: the callers' test over the repository; `pr_title`'s
  existing tests over `located`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
