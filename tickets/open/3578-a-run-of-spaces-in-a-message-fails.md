---
id: "3578"
title: A message string with a stray run of spaces, or one that tells the reader to run a command the guard forbids, fails a fast gate
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3578 — A message string with a stray run of spaces, or one that tells the reader to run a command the guard forbids, fails a fast gate

## Context

Two mistakes live in the same string literals, and one was fixed one
message at a time.

**Runs of spaces.** A string literal broken over lines without its
trailing `\` keeps the next line's indent: about ten spaces in the middle
of a message that agents and players read. 2542 fixed SH3005's help line
and `lint`'s tool description, and tested the codes table and the tool
descriptions. 3421 then found the same mistake in xtask's eval-reference
refusal, outside both (the survey in 3574). The guard covered two places
of a class that is every message. A search on 2026-12-22 found five
messages broken today:

- `crates/cli/src/contract/check.rs:98` ("or call", then
  `check::targets`);
- `crates/cli/src/lib.rs:680` (`check-leaks`: "the game has no", then
  "private files");
- `crates/cli/src/export/disclosure.rs:925`;
- `crates/xtask/src/guides.rs:295`;
- `crates/xtask/src/merges/mend.rs:148`. The split commit's message in the
  same function (lines 158–164) has the run after a real newline.

**Forbidden commands.** 3401 fixed `private-assets --pin` telling the
reader to push the private repository's `main`, with a test of that one
message. The class is any message that tells an agent to run what the
command guard refuses (`AGENTS.md`, *Environment*). One is live:
`mend.rs:148` says to run `` `git reset --hard {short}^1` ``, and a hook
shows it to agents.

This was 4038's scope, which put the rule in the lint games run as
`cargo shuyi lint`. There the engine's own list would fail a game's
strings, so both rules are one `xtask` check here.

Amended 2026-12-22 (audit): it takes 4038's rule, and the check is an
xtask command instead of part of the lint games run.

## Nick input

None.

## Scope

**In:**
- `cargo xtask check-strings`, over the string literals of the `.rs` files
  under `crates/`, tests left out. It reads them with
  `shuyi_cli::rust_lines::lex`, as `check-imports` reads code. A fast
  gate, and a step of CI's `checks` job beside `check-imports`.
- **Rule 1, spaces.** A line of a literal fails when it has five or more
  spaces after a letter or a punctuation mark and more text after them. It
  passes when the line starts with a space or
  a `-`: that is a row of a help table (`  --port N       its port`). A
  newline followed by five or more spaces fails too, except under such a
  row.
- **Rule 2, commands.** A literal fails when it holds `git` followed by
  `reset --hard`, `clean -f`, `--no-verify`, `push --force`, `push -f`, a
  push of `HEAD:main`, or a bare `stash pop`, `stash drop` or `stash
  clear`; or `git worktree remove` or `move` with a relative path.
  `crates/guard` is left out: its refusals name these commands. A bare
  argument (`"--no-verify"` in `refs.rs`) is no message and passes.
- A literal that is right is let off by a comment `// check-strings:
  <why>` on its item, read by `rust_lines::exempt_lines`. One with no
  reason fails.
- Every hit fixed. `mend.rs:148` names steps the guard allows, such as a
  new branch from `{short}^1`, the merge made again, then the resolution
  committed alone.
- **Either order with 3555:** if 3555 is done, `mend.rs`'s two strings
  have no runs left, so only the hint is rewritten; if not, fix both
  strings here.

**Out (do not do):**
- Strings in Markdown, RON or templates.
- Changing what the guard refuses, or `cargo shuyi lint`.

**Estimated size:** about 350 lines (code 150, tests 150, docs 50), an
estimate.

## Implementation steps

1. Write `crates/xtask/src/strings.rs` with both rules and their tests,
   behind the `engine` feature as `imports.rs` is.
2. Run it over the repository before fixing anything, and write the count
   of hits of each rule in the notes. If help tables still fail rule 1,
   narrow the rule rather than add comments.
3. Fix each hit.
4. Its row in `crates/xtask/src/usage.txt` (`== check-strings | you |
   engine`), its gate in `gates.rs` (`Fast::IfChanged(".rs")`), its step
   in `ci.yml`'s `checks` job, and the `run-gates` skill's table
   (`cargo xtask check-context --write`).

## Acceptance criteria

- [ ] The literal of 3421's bug and `check.rs:98`'s message, put back as
      fixtures, fail, naming the file and the line.
- [ ] The old split message of `mend.rs` (a newline, then nine spaces)
      fails.
- [ ] 3401's old message and `mend.rs`'s old hint fail; the new hint
      passes.
- [ ] The help tables of `contract/attach.rs`, `preview.rs` and
      `worktrees/command.rs` pass with no comment.
- [ ] `cargo xtask check-strings` passes on the repository, and
      `gates --fast` and CI's `checks` job run it (the guard).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, rule 1: a broken continuation fails; `\`-continued text, a help
  row, a test's string and a literal with a reasoned comment pass; a
  comment with no reason fails.
- Unit, rule 2: the fixtures above; `stash@{2}` after `stash drop` passes;
  a bare argument passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
