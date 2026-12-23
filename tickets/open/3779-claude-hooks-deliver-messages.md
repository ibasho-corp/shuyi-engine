---
id: "3779"
title: "The engine's tracked Claude Code hooks deliver a run's messages through the pinned Shuyi Crew: an intent before a shared file's first edit, unread lines at the next prompt, no stop while a concern waits, and a claim on what a commit stages"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3772", "3914", "crew#3731"]
nick_input: none
completed:
---

# 3779 — Tracked hooks deliver the messages

## Context

crew#3731 builds the hooks that deliver a run's messages (crew#3730's
journal) without a skill step: `PreToolUse` on `Edit|Write|MultiEdit`
records an intent the first time a run touches a file's resource,
unread lines come at the next prompt or tool call, and a `Stop` is held
while a concern waits. It plans them in Shuyi Studio's plugin, never in
a project's tracked `.claude/settings.json`, "the engine's included
(ADR-0210)": 3758 cut the engine's half only because no tracked engine
hook could run Shuyi Crew then. Since 2026-12-12 developing the engine
requires Shuyi Crew (ADR-0214 §1), so the engine's tracked settings may
run the same hooks, at the pinned Shuyi Crew (3772), in every session
of this repository, whether or not the user enabled the plugin.

3914 comes first: it measures whether the messages between sessions pay
for themselves, and may cut some of them.

**From 3776, merged here on 2026-12-21:** a commit claims the files it
stages (`shuyi-crew claim --staged`, crew#3703), so another run sees what
is held. 3776 planned a git hook of the engine's own for it. Shuyi Crew
does it with a hook of its own now: `PreToolUse` on a `git commit`
(its `docs/studio-hooks.md`). So the engine runs that one, and writes none.

Amended 2026-12-22 (audit): the hooks also record landed branches, in
place of 3780's git hook, and no hook starts cargo.

## Nick input

None.

## Scope

**In:**
- `.claude/settings.json`'s `hooks`: the hooks crew#3731 defines, each
  running the pinned `shuyi-crew` through a script in `scripts/`, as the
  command guard runs through `scripts/guard-hook.sh`.
- **No cargo call in a hook.** `cargo xtask crew` builds the program and
  prints its path, so no hook runs it. The script finds the built program
  itself (`debug/shuyi-crew` in the build folder, as `program_in` in
  `crates/xtask/src/crew.rs` has it), and exits 0 when it isn't there, as
  in a worktree that never built it. The worker settles what happens when
  the one there isn't the pin, and says it in the completion notes and in
  `reference/hooks.md`.
- **The landed event (from 3780, merged here by the audit of
  2026-12-22):** the hook at a prompt and at a stop also runs the command
  that records landed branches, when the pinned Shuyi Crew has it
  (crew#3752) and its own hooks don't record it already. No git
  `reference-transaction` hook.
- **The claim at a commit** is one of them: Shuyi Crew's `PreToolUse` hook
  on `git commit`, as crew#0151 and crew#0145 leave it (what an exclusive
  claim holds back, and what a merge of `main` claims). It covers an
  agent's commit. A commit a person makes in a terminal claims nothing.
- No hook runs twice when Shuyi Studio's plugin is enabled too: the
  script defers to the plugin's, or the plugin's yields to a project's,
  as crew#3731's notes say.
- Codex's `.codex/config.toml` gains the same hooks where Codex has the
  events (checked against its docs on the day); Cursor's
  `.cursor/hooks.json` likewise.
- The `run-gates` skill's `reference/hooks.md`: what the hooks do.

**Out (do not do):**
- The skill's own steps: 3778.
- A git `pre-commit` or `pre-merge-commit` hook that runs Shuyi Crew, and
  a `resources` command for `shuyi-crew.ron`.
- A game's templates: never (ADR-0214 §2).

**Estimated size:** about 200 lines (settings 40, scripts 80, tests 50,
docs 30).

## Implementation steps

1. Read crew#3731's done notes for the hooks and their commands.
2. The script and the tracked settings, per harness.
3. Its test with a stand-in program; `AGENTS.md`.

## Acceptance criteria

- [ ] In a Claude Code session on the engine, a first edit of a shared
      file records an intent in the journal, and a waiting concern holds
      the stop (by hand, in the completion notes).
- [ ] An agent's `git commit` claims the staged files through Shuyi Crew's
      own hook (by hand, in the completion notes).
- [ ] With Shuyi Studio's plugin enabled too, each hook runs once.
- [ ] No hook starts cargo (a test with a stand-in `CARGO` that records
      its calls), and the notes give the median time a hook adds to one
      Edit, measured on Nick's machine.
- [ ] A fetch that brings a branch's merge, then one prompt, records the
      landed event once.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the script with a stand-in `shuyi-crew` (it passes the event
  through, and exits as the program does).
- By hand: one session, in the completion notes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
