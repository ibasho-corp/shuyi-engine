---
id: "3918"
title: A PR's title is checked when `gh pr create` or `gh pr edit` sets it, not first in CI
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3918 — A PR's title is checked when `gh pr create` or `gh pr edit` sets it, not first in CI

## Context

CI's `tickets` job reads the PR's kind from its title and branch
(`tickets::pr::pr_kind`, `crates/xtask/src/tickets/pr.rs`, ticket 2051,
ADR-0092). Nothing checks the title before that: the pre-push hook runs
the ticket lint with no title, and with no title a branch that names no
ticket reads as `PrKind::None` and passes. So a wrong title is found one
CI run after the PR opens.

It happened on #860 (2026-12-11): an advisory PR titled `[advisory]
serde_json …` on branch `advisory/serde-json-1.0.157`. The lint wants
`[advisory #N] …`; CI's `tickets` job failed with "neither the title …
nor the branch … names a ticket", and the PR needed a retitle and a
re-run (`pr-title.yml` re-runs it).

The repository already hooks `gh pr create` for the PR's size:
`.claude/settings.json` runs `cargo xtask pr-size --hook` on
`Bash(gh pr create*)`, reading Claude Code's `PreToolUse` input
(`pr_size::hook_input`, `hook_answer`, `crates/xtask/src/pr_size.rs`).
This ticket adds the same kind of hook for the title, refusing instead of
warning, because a wrong title always fails CI.

## Nick input

None.

## Scope

**In:**
- `cargo xtask pr-title --hook`: reads the `PreToolUse` input on stdin;
  when the command is `gh pr create` or `gh pr edit` with a `--title`
  (or `-t`) it can read, it runs `pr_kind(Some(title), branch)` with the
  PR's head branch (CI reads the head): `gh pr create`'s `--head` or
  `-H` when given (its part after an `owner:` prefix); for `gh pr
  create` without it, the current branch (`git branch --show-current`
  in the hook's `cwd`); for `gh pr edit`, the head of the PR `gh` would
  select (`gh pr view --json headRefName` in the hook's `cwd`, which
  follows a branch's `merge` ref to its PR), silent when that fails; and,
  on an error, answers with a `deny` decision carrying `pr_kind`'s
  message. It is silent (no answer, as `pr-size --hook`) on any other
  command, on a title it can't read (one holding `$` or a backtick,
  `--fill`, no `--title`), on `gh pr edit` with a positional argument (a
  number, URL or branch: another PR than the current branch's), and on
  an empty branch (a detached HEAD).
- `cargo xtask pr-title "<title>" [--branch <b>]` without `--hook`: the
  same check for a person or another harness, exit 1 on an error.
  `--branch` defaults to the current branch.
- `cargo xtask pr-title --note [--branch <b>]`, no title: when
  `pr_kind(None, branch)` is `PrKind::None`, prints the title forms a PR
  of the branch may take (the text of `pr_kind`'s no-match error, shared
  as one function), exit 0 always.
- Hook entries in `.claude/settings.json` for `Bash(gh pr create*)`,
  `Bash(gh pr edit*)`, `PowerShell(gh pr create*)` and
  `PowerShell(gh pr edit*)`, as `pr-size`'s entries are written. Codex
  and Cursor get none: their hooks have no per-command rule
  (`.codex/config.toml` matches `^Bash$`; `.cursor/hooks.json`'s
  `beforeShellExecution` has no matcher), and `pr-size` has none there
  either. The `work-ticket` skill tells them to run `cargo xtask
  pr-title "<title>"` before `gh pr create`.
- The pre-push hook (`scripts/git-hooks/pre-push`) runs `cargo xtask
  pr-title --note` after the gates pass, as a note, never a refusal.

**Out (do not do):**
- Moving `pr_kind` (3911 and 3448 move or share it): this ticket only
  calls it, wherever it lives.
- Changing which titles are allowed.
- An advisory found without an `advisory` issue: 3919.

## Implementation steps

1. `tickets::pr` is a private module (`crates/xtask/src/tickets.rs`:
   `mod pr;`, re-exporting only `Pr` and `PrKind`): re-export `pr_kind`
   beside them (`pub use pr::{Pr, PrKind, pr_kind};`). Then add
   `crates/xtask/src/pr_title.rs` with `pub fn check(title: &str,
   branch: &str) -> Result<(), String>` over `tickets::pr_kind`, and
   `pub fn hook_answer(stdin: &str) -> String`, reusing
   `pr_size::hook_input` for the JSON and the same `hookSpecificOutput`
   shape with `permissionDecision: "deny"` and the reason.
2. Read the title from the command's words: `--title X`, `--title=X`,
   `-t X`, quoted with `'` or `"`, with a small reader of those forms in
   `pr_title.rs` and silence on anything else. xtask doesn't depend on
   `shuyi-guard` (`crates/xtask/Cargo.toml`), and this adds no edge.
3. Wire `pr-title` into `crates/xtask/src/main.rs`'s commands.
4. Add the four Claude Code hook entries and the pre-push note.
   Update `main.rs`'s header list of commands.
5. Say it in the `work-ticket` skill's §6 (*Title*) and in
   `AGENTS.md`'s hooks paragraph, as `pr-size`'s hook is said.

## Acceptance criteria

- [x] `gh pr create --title "[advisory] x"` on branch `advisory/x` is refused by the hook, with `pr_kind`'s message; `--title "[advisory #1] x"` passes.
- [x] `gh pr create --title "[3918] x"` on branch `t3917-y` is refused (the branch names another ticket); the same command with `--head t3918-y` passes.
- [x] A command whose title the hook can't read, and `gh pr view`, get no answer.
- [x] `cargo xtask pr-title "<title>" --branch <b>` exits 1 with the message on a bad pair, 0 on a good one.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `hook_answer` over `PreToolUse` JSON for each title form, a refused pair, an allowed pair, an unreadable title and another command.
- Integration: `crates/xtask/tests/cli.rs` runs `cargo xtask pr-title` on a good and a bad pair.

## Completion notes

- `crates/xtask/src/pr_title.rs`: `check` over `tickets::pr_kind`
  (now re-exported beside `Pr` and `PrKind`), `note`, a small shell-word
  reader of `gh pr create`/`gh pr edit` (`--title X`, `--title=X`, `-t
  X`, quoted with `'` or `"`; `--head`/`-H` after an `owner:`), and
  `hook_answer`, which reuses `pr_size::hook_input` and answers a `deny`
  with `pr_kind`'s message. Silent on another command, a title holding
  `$` or a backtick or an open quote, `--fill`/`-f`, no `--title`, `gh
  pr edit` with a positional argument, an empty branch, and a `gh pr
  view` that fails.
- The reader removes a continued line (a backslash and a new line),
  leaves a heredoc's body out (silent when its end can't be found), and
  reads the branch where an earlier `cd` of the command moved, within its
  subshell; after a `cd` it can't follow (`popd`, a `$`, one in a
  pipeline, behind `||` or `&`, or after a block opened, as `if`'s or
  a brace's, whose commands may not run), or a `git switch`, `git checkout`,
  `git branch -m` or `gh pr checkout`, only a `--head` is checked. A
  heredoc's delimiter keeps the quotes bash keeps. A PowerShell command
  (the hook's `tool_name`) is read by PowerShell's rules: a backslash is
  a path's, `''` and `""` inside quotes are one quote, parentheses keep
  no directory, and a here-string or a typographic quote makes the hook
  silent. Only a command's own word (after any keyword or brace) is read
  as `git`, `cd` or a block's keyword, never an argument (CodeRabbit's
  reviews).
- `cargo xtask pr-title "<title>" [--branch <b>]`, `--note [--branch
  <b>]` and `--hook` in `main.rs`, its header list and its usage.
- Four Claude Code hook entries in `.claude/settings.json`; the
  pre-push hook runs `cargo xtask pr-title --note || true` after the
  gates and `check-merges`.
- Said in the `work-ticket` skill's §6 (*Title*), `AGENTS.md` and
  `tickets/README.md`'s *Pull requests*.
- Deviation: `pr_kind`'s no-match error now ends with a shared
  `title_forms()`, which also names an advisory's `[advisory #N] …`, the
  form #860 missed. Which titles pass is unchanged; only the message
  lists one more.
- Deviation: `AGENTS.md`'s hooks paragraph didn't say `pr-size`'s hook,
  so a new bullet says both Claude Code hooks and what Codex and Cursor
  run by hand.
- Deviation: the unit tests drive `answer`, `hook_answer` with the two
  branch readers (`git branch --show-current`, `gh pr view`) passed in,
  so they run without git or `gh`.

Book: none, the change is to `xtask`, a tool of this repository that no game uses.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 3767 (#862 edits the work-ticket skill's §2, this ticket its §6: no shared lines; whoever lands second merges main)
Coordinated: 3571 (#855 adds a conflict-report command to main.rs, apart from these hunks, and calls `pr_kind(Some(title), "")`, whose signature this ticket keeps; #855 lands first)
Follow-ups: none
