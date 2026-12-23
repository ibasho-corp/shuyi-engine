---
id: "3764"
title: "A PR can't loosen the engine's own gates without its ticket saying so, and a worker can't end its turn on an archived ticket the lint fails"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3764 — Gates a PR can't loosen, and a worker's stop

## Context

Carved out of 3741 (the floor's guards as checks), whose PR reached
about 3,800 counted lines with the command guard alone (`shuyi-guard`,
its hooks, the pre-push refusal of a forced update and
`SHUYI_WIP_PUSH`). These two parts of its scope were not yet written,
and move here as text (the `work-ticket` skill, §3, *A split keeps
finished work*).

`AGENTS.md` rule 6 says never weaken a gate to pass it; rule 14 says a
sentence is not a guard. Ticket 2925's report
(`docs/research/2925-skills-as-glue.md`, rows 59–61) found gstack's
contract stop hook and gate-config checks; Nick chose them on
2026-12-03 (`docs/decisions.md`, *which of others' agent habits the
studio's loop takes*).

What the harnesses offer, checked 2026-12-04 for 3741 (check again on
the day):
- Claude Code: a `Stop` hook gets `stop_hook_active` (true when a stop
  hook already continued this turn); exit 2 with the reason on stderr
  continues the turn.
- Codex (`learn.chatgpt.com/docs/hooks`): `[[hooks.Stop]]` in
  `.codex/config.toml`, the same `stop_hook_active`; `{"decision":
  "block", "reason": …}` or exit 2 continues.
- Cursor (`docs.grok.com/build/agents-window/hooks`): a `stop` hook in
  `.cursor/hooks.json` gets `loop_count` (0 the first time) and answers
  `{"followup_message": …}`.

Many of the engine's limits aren't in its gate configuration but in
budget files, and nothing compares those with the base:
`tools/line-budget.ron` says its number is "lowered, never raised", yet
`template_lines::check` reads only the count and the budget, so a PR that
raises 220 along with its code passes. One new line in
`.cargo/mutants.toml`'s `exclude_re` silences a surviving mutant. Two
budgets do compare: `tools/book-budget.ron` (`raises` in
`crates/xtask/src/book/budget.rs`: a raised cap needs a comment) and
`tools/sound-parity/budget.ron` (`sound-parity budget --base`).

Amended 2026-12-22 (audit): the check covers the budget files too, in two
kinds: never raised, and raised with a reason.

## Nick input

None.

## Scope

**In:**
- **A PR can't loosen the engine's own gates.** A check in `cargo xtask
  gates --fast` and in CI (the ticket lint is both: `cargo xtask
  ticket-lint`, which CI runs with `--base HEAD^1`) fails a PR that
  loosens the engine's gate configuration, unless the PR's ticket names
  the file in its `## Scope`:
  - `crates/xtask/src/gates.rs`: a gate removed, a step removed or
    changed, a threshold raised (a number in a step, or a `const`);
  - `clippy.toml`: a threshold raised, a `disallowed-*` entry removed,
    an `allow-*` turned on;
  - `deny.toml`: an `allow`, `ignore`, `skip` or `exceptions` entry
    added, a `deny` entry removed, a level lowered;
  - `.github/zizmor.yml` and `tools/sonar-triage/policy.jsonc`: an
    entry added (each entry argues a finding away);
  - the lint levels in the root `Cargo.toml` (`[workspace.lints]`): a
    level lowered or a lint dropped, an `allow` added, a `check-cfg`
    added;
  - the limits that only go down: `tools/line-budget.ron`'s `code`, the
    tool list's `…_BUDGET` constants in `crates/cli/src/mcp.rs`, and
    `retries` in `.config/nextest.toml`: any raise.
- **A limit that may be raised says why.** Some are raised in the PR that
  needs it, by design: `tools/compile-budget.ron` (its `dependencies`
  counts each new crate, ADR-0049), `tools/context-budget.ron` (ADR-0220),
  and an `exclude_globs` or `exclude_re` entry added to
  `.cargo/mutants.toml` for a mutant no test can catch. A raise there
  passes when the PR adds or changes a comment on that row or right above
  it, or when the ticket's Scope names the file; with neither, it fails.
  This holds for a PR with no ticket too.
- **One table.** Each file is a row: its path, the reader that reduces it
  to facts, which direction is looser, and its kind (Scope, or reason).
  A test lists every `tools/**/*budget*.ron` and fails one that has
  neither a row nor a base check of its own, named in the test (the two of
  the Context).
- **What passes.** A change that only tightens. A Sonar batch
  (`sonar(…)`) may add to `policy.jsonc`, which is its job (the
  `sonar-fix` skill); every other kind of PR with no ticket fails a
  loosening that needs its ticket's Scope.
- **A worker's stop.** A `Stop` hook (Claude Code, Codex; Cursor's
  `stop`) runs on a session whose branch is `t<NNNN>-…` and whose ticket
  is in `tickets/done/`. It runs the ticket lint's checks of a done
  ticket on that one ticket (completion notes, `Guard:`, `Follow-ups:`,
  no `## Progress`, unticked boxes' destinations). On failure it blocks
  the stop once, naming what is missing; the second stop goes through
  (`stop_hook_active`, or Cursor's `loop_count` above 0).

**Out (do not do):**
- The command guard, the pre-push refusal and the work-in-progress
  push: 3741 did them.
- A game template's own list of gates: 2033 keeps it.

**Estimated size:** about 800 lines (code 400, tests 350, docs 50).

**Split:** past 900 lines, split off step 3 (the `Stop` hook), which
shares no code with the check, into a new ticket.

## Implementation steps

1. The gate-configuration check. Read `raises` and `commented` in
   `crates/xtask/src/book/budget.rs` first, and share them and the way
   the base's file reaches them. Each file is read at the base (`git show
   <base>:<path>`) and in the working tree, reduced to facts (a level, a
   ceiling, a floor, an allow-list entry, a deny-list entry), and the
   facts compared; then the PR's ticket's Scope, or the comment.
2. Its tests over fixture pairs of each file.
3. The `Stop` hook: `cargo xtask` reads the hook's JSON on stdin, finds
   the branch's done ticket, and runs the done-ticket checks; the hook
   entries in `.claude/settings.json`, `.codex/config.toml` and
   `.cursor/hooks.json`.
4. `sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] A PR raising a threshold in `gates.rs` fails the check unless its
      ticket names the change; a PR lowering it passes.
- [ ] A PR adding an `ignore` to `deny.toml`, or lowering a lint in
      `Cargo.toml`, fails unless its ticket's Scope names the file.
- [ ] A PR raising `line-budget.ron`'s 220, with a comment or without,
      fails unless its ticket's Scope names the file.
- [ ] A PR raising `compile-budget.ron`'s `dependencies`, or adding an
      `exclude_re`, passes with a new comment beside it and fails with
      none.
- [ ] A new budget file under `tools/` with no row in the table fails a
      test.
- [ ] The `Stop` hook blocks once on a done ticket with no `Follow-ups:`
      line, and lets the second stop through.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each file's facts and their comparison, a tightening and a
  loosening of each.
- Integration: the gate check over a fixture diff in a temporary
  repository; the `Stop` hook fed sample JSON payloads, first and second
  stop.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
