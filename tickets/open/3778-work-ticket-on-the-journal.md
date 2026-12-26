---
id: "3778"
title: "The work-ticket skill's messages between sessions go through Shuyi Crew's journal: say, reply and inbox in place of the harness's messaging"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3772", "3914", "crew#0073", "crew#3730"]
nick_input: none
completed:
---

# 3778 — The work-ticket skill on the journal

## Context

The `work-ticket` skill's §2 *Tell the other sessions* and §3 *Keep the
other sessions told* carry `[shuyi-intent]` and `[shuyi-reply]` lines
through the harness's own messaging (3729, 3754): `SendMessage` in
Claude Code, `codex queue` to a known session in Codex, whose 0.173 has
no session list without a terminal. A refused send is recorded by hand.

crew#3730 builds `say`, `reply` and `inbox` on Shuyi Crew's journal
(crew#3703): a run announces the resources it starts on, each run on the
same resources hears it, and an unanswered concern holds the commit. Its
plan moved the skill's §2–§3 onto them, and 3758 cut that half on the
move only because no engine skill step could run Shuyi Crew then
(ADR-0210 §2, which kept §2–§3 as the protocol without Shuyi Crew).
Since 2026-12-12 developing the engine requires Shuyi Crew (ADR-0214
§1), so the skill moves onto the journal here, at the pinned Shuyi Crew
(3772).

3914 comes first: it measures whether the messages between sessions pay
for themselves, and may cut some of them.

**Either order with 3760:** if 3760 is done, its `waits` reply moves
onto the journal with §3's other answers, and the loop in
`reference/waits.md` goes if the pinned Shuyi Crew has crew#3752's wake;
if not, nothing to do (3760 sends `waits` through whatever §3 uses when
it lands).

## Nick input

None.

## Scope

**In:**
- **The pin.** This needs the pinned Shuyi Crew at 0.3.0 or later: `say`,
  `reply` and `inbox` aren't in 0.2.0, today's pin (checked 2026-12-21).
  crew#0073 is the release that brings them.
- The `work-ticket` skill's §2 and §3: the intent, the reply and the
  two more moments go through the pinned Shuyi Crew's `say`, `reply`
  and `inbox` (the commands crew#3730 names), the same in every
  harness, so Codex needs no session's UUID. The addressing
  `cargo xtask tickets peers` does (3754) is what the journal's
  addressing reads, or is replaced by it, as crew#3730's notes say.
- What the PR body and the completion notes record (`Coordinated:`
  lines) is read from the journal.
- The harness's messaging stays only where the journal can't reach (a
  session of another clone): the skill says which.
- `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.

**Out (do not do):**
- The hooks that deliver the lines without a step: 3779.
- The `waits` reply: 3760. The landed event: 3779.
- The skill pack (`skills/`): ADR-0214 §2.

**Estimated size:** about 250 lines (docs 200, xtask 50 if `tickets
peers` changes).

## Implementation steps

1. Read crew#3730's done notes for the commands and their output.
2. The skill's §2–§3; `tickets peers` if the journal replaces it.
3. The `retro` skill's reading of `Coordinated:` lines, if their form
   changes.

## Acceptance criteria

- [ ] The skill's §2–§3 send and read through Shuyi Crew's journal, in
      Claude Code and Codex alike.
- [ ] A session's intent reaches another session of the same clone that
      shares a resource, and its concern holds the first one's commit
      (by hand, two sessions, in the completion notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- By hand: two sessions on overlapping tickets, in the completion notes.
- Unit: `tickets peers`' tests, if it changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
