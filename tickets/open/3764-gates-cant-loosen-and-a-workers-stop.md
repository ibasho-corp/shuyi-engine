---
id: "3764"
title: "A PR can't loosen the engine's own gates without its ticket saying so, and a worker can't end its turn on an archived ticket the lint fails"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.2-sol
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
    added.

  A change that only tightens passes. A Sonar batch (`sonar(…)`) may add
  to `policy.jsonc`, which is its job (the `sonar-fix` skill); every
  other kind of PR with no ticket fails a loosening.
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

**Estimated size:** about 700 lines (code 350, tests 300, docs 50).

## Implementation steps

1. The gate-configuration check: each file read at the base (`git show
   <base>:<path>`) and in the working tree, reduced to facts (a level, a
   ceiling, a floor, an allow-list entry, a deny-list entry), and the
   facts compared; then the PR's ticket's Scope.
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
