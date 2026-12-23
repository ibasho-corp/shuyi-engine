---
id: "3971"
title: "Every `cargo xtask` call in workflows, hooks and scripts passes its usage check, and the PR hooks (`pr-title`, `pr-size`) read commands with the guard's reader"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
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
called first in `main.rs:227`), and made a command refuse an argument
it used to ignore. 3787 says "a command that today ignores an extra
argument and runs (e.g. `mend-merges --bad` repairs and exits 0) rejects
it instead: that change of exit code is intended". Its guard,
`a_bad_flag_to_each_command_names_it_briefly`, feeds bad arguments to
each command. Nothing feeds the calls that run unattended. On
2026-12-22 a search found about 107 of them outside comments, 59 of the
full build (`cargo xtask`) and 48 of the light one (`cargo xtask-process`,
ticket 3963):

- 89 in `.github/workflows/*.yml`, 55 full and 34 light. Several jobs set
  `defaults: run: shell: bash`, and none of the calls was seen to run in
  PowerShell. Two are wrapped, `env -u KEY cargo xtask-process adrs
  --write` and `… roadmap` (`adr-index.yml:157`–`158`);
- 5 in the git hooks: `scripts/git-hooks/pre-push:54`, `:60`, `:65`, `:73`,
  and `post-commit:19`;
- 3 in other scripts: `scripts/flaky-failures.sh:19`,
  `scripts/flaky-sightings.sh:38`, and `.devcontainer/book/pad.sh:26`,
  wrapped too (`setsid nohup cargo xtask book-pad`);
- 10 hook entries in `.claude/settings.json` (`pr-size --hook`,
  `pr-title --hook`), all light.

A call that `usage::check` refuses fails only when it runs: a CI step,
a hook, or a bot's job. So does a light call of a command marked `| engine`
in `usage.txt`, which `usage::needs_engine` refuses at run time.
`usage/tests.rs` reads `usage.txt`, never these files.

**Three readers of one shell line.** The guard's splitters
(`crates/guard/src/bash.rs`, `powershell.rs`, ticket 3741) read a
command into simple commands. They are public (`shuyi_guard::bash::split`,
`shuyi_guard::powershell::split`), and its rules track the directory
each command runs in (`Walk` and its private `Place`,
`crates/guard/src/rules.rs`). `crates/xtask/src/pr_title.rs` (876 lines,
ticket 3918) has a second tokenizer, `tokens` (`:173`–`:394`), and a
second directory tracker, `located_steps` and `moves` (`:459`–`:611`).
3918 chose that on purpose: "xtask doesn't depend on `shuyi-guard`
(`crates/xtask/Cargo.toml`), and this adds no edge"
(`tickets/done/3918-pr-title-checked-before-the-pr.md`, step 2). Two
readers of one language drift. The guard's reader fails closed and is
tested as a guard (3956 adds the real commands it misread);
`pr_title`'s is not.

**The third reader** is `crates/xtask/src/pr_size/command.rs` (259 lines,
ticket 3950): `tokens` and `skip_heredoc_bodies` (`:12`–`:154`) read
quotes, redirections and here-docs again, for `pr_step`. It misreads what
agents write, found by reading the code on 2026-12-22:

- In `git commit -m "$(cat <<'EOF' … EOF)"` a `"` of the message ends the
  word. With a quoted phrase of two words in the message (`the "big file"
  case`), the second is taken for a path, and the hook measures the working
  tree instead of the index. `pr_title.rs`'s reader does the same to a PR's
  body, and then lets a wrong title pass until CI.
- `cd ../w2 && git commit` is measured in the session's folder.
- A PowerShell command is read as bash, so a `\` of a path is dropped.
- A commit inside `"$(…)"` isn't seen.

The harm is small, as pr-size only advises and CI measures again. A fourth
reader, `xtask_commands` (`crates/xtask/src/workflows/reuse.rs:178`), finds
the xtask calls of a workflow's step by splitting on whitespace.

**The edge.** `tools/layers.ron` lists engine crates only, and
`check-layers` refuses an entry for `xtask`
(`crates/xtask/src/layers.rs`, test
`an_entry_or_an_engine_name_that_is_no_engine_crate_fails`). An
`xtask → shuyi-guard` edge therefore needs no line there, and
`shuyi-guard`'s own line (no engine crate, `serde_json` only) doesn't
change. `shuyi-guard` builds in seconds, and `xtask` is `publish =
false` as `shuyi-guard` is.

Amended 2026-12-22 (audit): the callers' check reads the light build's
calls too, `pr-size --hook` moves to the guard's reader as well, and the
split comes before the work.

## Nick input

None.

## Scope

**In:**
- **The callers' check:** a finder in `crates/xtask/src/usage/callers.rs`
  (a module of `usage`) of every `cargo xtask` and `cargo xtask-process`
  call the repository runs unattended, and a test that runs each one's
  arguments through `usage::check`. `check-workflows` uses the finder for a
  step's calls in place of `xtask_commands`, so it isn't `#[cfg(test)]`:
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
    On 2026-12-22 no `.ps1` under `scripts/` calls xtask, and no
    PowerShell step of a workflow was seen to, so the PowerShell path is
    held by the finder's fixtures alone: a `shell: pwsh` step, and a step with no
    `shell:` in a Windows job with no default;
  - **how:** each text is split with the guard's reader
    (`shuyi_guard::bash::split` or `powershell::split`), so a call in a
    comment, an `echo` string or a here-doc body is not a call, and one
    inside `$(…)` or `<(…)` is. Each `${{ … }}` of a workflow, across
    lines too, is first replaced by the word `GHA_EXPR` (a scan from
    each `${{` to the next `}}`, no regex), as GitHub substitutes it
    before the shell runs. A simple command whose words start `cargo
    xtask` or `cargo xtask-process` is a call, and the words after them its
    arguments. A command run through `env` is read past it first: `env`'s
    options (`-u NAME`, `-i`, `--`) and its `NAME=value` words are dropped,
    so `env -u KEY cargo xtask-process roadmap` is a call. `setsid` and
    `nohup` before it are dropped too. Any other simple command but `echo`
    that holds the words of a call after its first word (`time cargo xtask
    …`, `xargs cargo xtask …`) fails the test, naming the file and the
    command, so a new wrapper is taught to the finder rather than missed;
  - **a word only known when it runs** (`"$TARGET"`, `$wip`): right
    after a flag that takes a value, as `usage`'s own `flags(entry)`
    says (made `pub(crate)` for the test), it is checked as the
    placeholder `VALUE`; anywhere else it is left out, and the test
    prints such calls with `eprintln!` as partly checked, without
    failing;
  - **it fails on:** a call `usage::check` refuses, naming the file and
    the call's words with the refusal's first line; a `cargo
    xtask-process` call for which `usage::needs_engine` names a command; a
    file the guard's reader can't read (each is fixed in the file when the
    script is wrong, or, when the reader is wrong, listed in a `const
    UNREAD` with the ticket written for the reader, in this PR); and fewer
    than 80 calls found, both builds together, so a broken finder can't
    pass by finding none.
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
    never added where the hook is silent today, but for a title beside a
    here-doc body that today's reader misreads (*Context*). Each test of
    `crates/xtask/src/pr_title/tests.rs` whose expectation changes is
    changed to the guard's reading and listed in the notes.
- **The same reader for `pr-size --hook`:**
  - `pr_step` (`pr_size/command.rs`) takes `located`'s commands and gives
    the step with the directory it runs in, which `hook_answer` measures
    instead of the session's `cwd`. `hook_input` reads the `tool_name`, so
    a PowerShell command is read as PowerShell.
  - `Token`, `tokens` and `skip_heredoc_bodies` go. `PrStep` stays, and so
    does `commit_goes_beyond_the_index`, over the guard's `Word`s; a word
    known only at run time that no option took is a path.
  - `git push`, `git commit`, `git add` and `gh pr create` are still found
    anywhere among one command's words, so `time git push` and `env X=1
    git push` count as today.
  - A command `located` can't read, or a directory it doesn't know, keeps
    the hook silent: it only advises, and CI measures. It never blocks.

**Either order with 3956:** if 3956 is done, keep its rule that a PR of
another repository (`--repo`, `-R`) gets no answer from the hook, with its
tests; if not, 3956 adds the rule to the new reader.

**Either order with 4282:** if 4282 is done, move its places (`cd -`, a
bare `cd`, `--work-tree`, `--git-dir`, `GIT_WORK_TREE` and `GIT_DIR`)
into `Places` with the rest; if not, 4282 adds them to `Places`.

`pr_title` stays silent on a command holding a typographic quote
(`‘’‚‛“”„`), as `tokens` is today: the guard doesn't read them.

**From 3948 (done):** `pr_title.rs` reads `--body` (`-b`) and
`--body-file` (`-F`) beside `--title` (`step` gives a `Found` with an
optional `Body` and its head, and `answer_with` checks it with
`check_body`): that reading moves onto `located`'s words with the
title's, and its tests (`steps_read_the_body_and_its_file`,
`the_hook_refuses_a_body_the_check_fails`,
`the_hook_checks_a_body_file_in_its_repository`) keep passing.

**From 3963 (done):** xtask has a light build (no `engine` feature,
ADR-0236), and `usage::tests::the_light_build_depends_on_no_engine_crate`
fails any workspace crate in its `cargo tree` but xtask and those of
`layers::TOOLS`: the `shuyi-guard` edge stays outside the `engine`
feature (`pr-title` is a light command), and that test already allows
it.

**Out (do not do):**
- Moving pr-size's counting and its hook into `shuyi-process` (3449 does
  it). `pr_step` stays in xtask, as that crate may not depend on
  `shuyi-guard` (3448's limit), and passes the step and its directory in.
- `git -C <dir> commit`, which `pr_step` doesn't see today either.
- How many entries `.claude/settings.json` has for these hooks, and when
  they fire.
- `cargo xtask` commands written in Markdown (skills, docs, tickets):
  they hold placeholders such as `<NNNN>` that are no shell, and no
  machine runs them unattended.
- `main.rs`'s `//!` list of commands, a third copy of the synopses
  beside `usage.txt` and the parsers: not a caller.
- Changing what any command accepts, but a fix the check finds.
- Changing how the guard reads quotes: 3956.

**Estimated size:** about 1,450 lines (code 900, of which about 600 are
the two hooks' readers removed; tests 460; docs 90).

**Split:** past 900 lines, split off the callers' check (steps 1–2, and
the last step's doc) into a new ticket. The estimate is already past that:
file that ticket first, and keep the reader here (steps 3–6), with the
check out of the title.

## Implementation steps

1. `crates/xtask/src/usage/callers.rs`: the finder (the workflows'
   `run:` with their shells, the scripts, the hook files), the
   `GHA_EXPR` substitution, the guard's split, the `cargo xtask` match
   and the placeholder rule, and the test over the repository's root.
   Unit tests of the finder over small fixtures: a call in a comment,
   in an `echo` string, in a here-doc, in `$(…)`, in a `pwsh` step, in a
   Windows job's step with no `shell:`, after `env -u KEY`, after
   `setsid nohup`, after another wrapper (fails), with a variable after a
   value flag, and a light call of an engine command (fails). Then
   `workflows/reuse.rs` calls the finder, and `xtask_commands` goes.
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
6. `pr_size/command.rs` and `pr_size.rs`'s `hook_input` and `hook_answer`
   over `located`; `pr_size/tests.rs`'s command tables kept, but for the
   tokenizer's own test, with each changed expectation listed.
7. `usage.rs`'s module doc says the callers are checked, and where.

## Acceptance criteria

- [ ] The callers' test finds at least 80 calls (the count on the day
      is in the notes), and fails when one of
      them is changed to an unknown flag (checked once by hand, said in
      the notes).
- [ ] A fixture's `cargo xtask-process check-imports` fails the check while
      `usage.txt` marks `check-imports` `| engine`.
- [ ] A call in a comment, an `echo` string or a here-doc body is not
      checked; one inside `$(…)`, one in a `pwsh` step and one after
      `env -u KEY` are, and the two `env -u KEY cargo xtask` calls of
      `adr-index.yml` are among the repository's calls checked.
- [ ] Every call the test refused on the day is fixed, and each is
      named in the notes.
- [ ] `crates/xtask/src/pr_title.rs` has no tokenizer and no directory
      tracker of its own: `grep -n "fn tokens\|fn located_steps\|fn moves"
      crates/xtask/src/pr_title.rs` finds nothing, and neither does `grep
      -n "fn tokens\|fn skip_heredoc_bodies"
      crates/xtask/src/pr_size/command.rs`.
- [ ] `git commit -m "$(cat <<'EOF' … EOF)"` whose message holds a quoted
      phrase of two words records the index alone (`beyond_the_index` is
      false), and `cd ../w2 && git commit -m x` is measured in `w2`, as is
      PowerShell's `cd ..\w2 && git commit -m x`.
- [ ] `gh pr create` with a wrong title and such a phrase in its here-doc
      body is refused by `pr-title --hook`.
- [ ] `shuyi_guard::located` and the guard's rules share one place
      tracker, and the guard's tests pass unchanged.
- [ ] `pr_title`'s and `pr_size`'s tests pass, with each changed
      expectation listed in the notes, and no existing `pr_title` test
      turned from silence into a refusal.
- [ ] `cargo xtask check-layers` passes with the new edge and no new
      line in `tools/layers.ron`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the callers' finder over fixtures (step 1); `located` (step 3).
- Integration: the callers' test over the repository; `pr_title`'s and
  `pr_size`'s existing tests over `located`, with the new rows above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
