---
id: "3972"
title: "A worker's required reading fits: a short ADR list, and a work-ticket skill of at most 32,000 bytes"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3972 — A worker's required reading fits

## Context

Before its first edit, a worker reads `AGENTS.md`, `docs/standing-rules.md`,
the whole `work-ticket` skill, and every ADR that `cargo xtask adrs-for`
lists for the files its ticket names (`work-ticket` §0.2, "it is required").

That list is too long to follow. `tickets footprint` and then `adrs-for`,
run on 11 ready tickets on 2026-12-21, gave 61 to 226 distinct ADRs per
ticket, up to 1,047 lines, with a median of about 76 KB of titles alone. An
ADR that governs three of the paths is printed three times.

So workers skip it. In the 117 sessions that each delivered one ticket from
#949 to #1109, 68 opened no ADR. The median is 0, and p90 is 3. 54 sessions
ran `adrs-for`, and 23 of those opened none. The cost isn't tokens. It is a
rule nobody saw.

Shuyi Crew puts the same output in each worker's starting pack
(`decisions:` in `shuyi-crew.ron`), under a byte budget. Outlines are cut
first and decisions last (Crew's `pack.rs`, v0.2.0), so the ADR list pushes
out the outlines 4047 added.

A worker the conductor started reads the same things twice. Its prompt
already holds the pack: the ticket as `tickets show` prints it, the charter
and the ADR list. Then `.claude/skills/work-ticket/reference/conducted.md`
tells it to work §0 "as any session does". The pack is not the whole of §0:
`tickets show` leaves out the front matter, `## Nick input` and
`## Completion notes`, the charter carries only the topics
`tools/charter.ron` names, and Crew cuts a pack over its budget.

The skill itself is 42,313 bytes, under a cap of 42,900. Two of its parts
are for few tickets: *A Crew pin PR*, and most of *Tell the other sessions*.

3945, 3946 and 3947 (done) made the first cuts, and 3513 (done) holds the
sizes: `tools/context-budget.ron` and `cargo xtask check-context` (ADR-0220,
in bytes). So this ticket adds no second budget, no command and no line in
the completion notes. It makes the texts smaller and lowers the cap.

Amended 2026-12-22 (audit): a conducted worker reads only what its pack
lacks, and `cargo xtask outline` stays whatever the packs' room.

## Nick input

None.

## Scope

**In:**
- **`adrs-for` prints each ADR once**, over all the paths it was given, in
  two groups:
  1. **Read these:** each ADR whose `Governs:` line covers a path, with the
     ADRs that amend, narrow or supersede it. Under each, the lines that
     bind: the first sentence of each numbered item of its `## Decision`.
  2. **Related:** the ADRs linked only by `Extends`, as ids on one line.
  An ADR that governs by a narrow path comes before one that governs a whole
  crate.
- **`--brief`** stops at about 5,000 bytes, and its last line says how many
  it left out and the command that prints them.
- **`shuyi-crew.ron`** and `work-ticket` §0.2 use `--brief`. §0.2 requires
  running it, and opening an ADR only when the change touches its decision.
- **`conducted.md`:** in §0, a worker with a pack reads only what the pack
  lacks: the ticket's parts named above, the standing rules of the ticket's
  topics that the charter doesn't carry, and any section Crew cut. It runs
  `adrs-for` again only for a path the pack's list wasn't given.
- **Large files in part:** §0.2 gains one line: for a file over about 500
  lines, run `cargo xtask outline <path>` and read the ranges you need. No
  step of the skill names the command today.
- **The skill, at most 32,000 bytes:** *A Crew pin PR* and the detail of
  *Tell the other sessions* move to files of its `reference/` folder, each
  with one line that says when to read it. §5's marker forms (`~~…~~ (not
  done: …)`, `Guard:`, `Breaking:`, `Book:` and the rest) become one table.
  No rule changes. The cap in `tools/context-budget.ron` drops to the new
  size, by its own 5 % rule.
- **A measurement:** the packs of ten ready tickets, before and after: the
  bytes of the decisions, and whether an outline fits. If most packs still
  have no room for one, drop `outlines` from `shuyi-crew.ron`'s `context`
  here. The command stays, for the line in §0.2.

**Out (do not do):**
- Folding chains of ADRs into one.
- A hook that forces anyone to read, or a new check.
- `docs/standing-rules.md`, which the bot writes on `main`.

**Estimated size:** about 550 lines (code 150, tests 150, Markdown moved
250).

## Implementation steps

1. `crates/xtask/src/adrs.rs`: the two groups, the binding lines and
   `--brief`. An ADR whose Decision has no numbered item gives its first
   sentence.
2. `usage.txt`, `shuyi-crew.ron`, `work-ticket` §0.2 (`--brief` and the
   outline line) and `reference/conducted.md`.
3. Move the two parts of the skill, make the table, lower the cap, and run
   `pwsh -File scripts/sync-agent-skills.ps1`.
4. Measure, and write the numbers in the notes.

## Acceptance criteria

- [ ] With two paths that one ADR governs, the ADR is printed once (a test).
- [ ] An `Extends` link is an id only, and an amending ADR comes with the
      one it amends (a test).
- [ ] `--brief` over every path of the repository is at most 5,500 bytes,
      and says how many it left out (a test).
- [ ] `work-ticket`'s `SKILL.md` is at most 32,000 bytes, and
      `check-context` holds the lower cap.
- [ ] Each rule that left `SKILL.md` is in a file it names, and the notes
      list what moved where.
- [ ] `conducted.md` names what a pack lacks, and no longer sends its worker
      through the whole of §0.
- [ ] The notes give the ten packs' sizes before and after, and say whether
      `outlines` stayed in `shuyi-crew.ron`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the grouping, the binding lines over a fixture ADR with and without
  numbered items, and `--brief`'s limit.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
