---
id: "3947"
title: The workflow skills give the goal and the reasons and leave the judgment to the worker, with one home for each rule
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3947 — Workflow skills leave judgment to the worker

## Context

The harness audit of 2026-12-13 (see 3945's Context) read the 15 skills
in `.claude/skills/`. They are well calibrated in tone: no capitalised
boosters, and nearly every rule cites the incident behind it. What it
found is fixed process where the worker can judge, delegation fixed in
advance, and rules written three or four times:

1. **The cold read on every ticket.** `write-ticket`'s *The cold read*
   sends a fresh subagent over every new ticket, small follow-ups and
   tickets the same session works next included, and `work-ticket` §0
   runs the same question pass again at pickup. In 3735's own trial,
   none of the 66 questions on three tickets reached Nick; 36 were
   facts the linked files answered. `retro` §5 has each filing agent
   follow `write-ticket` "exactly", so a batch of 20 tickets starts 20
   more subagents. The post's guidance: say when delegation pays, and
   never mandate it.
2. **`retro`'s fixed team.** "Reviewers: about 20", "split them about
   half and half", "Always include these seven" themes, and a claim
   about how many subagents Claude Code runs at once. A window of 15 PRs
   gets the same 20 reviewers as one of 100. The number came from one
   request of Nick's (2026-11-17).
3. **`retro`'s merge advice is out of date.** It says to rebuild a bad
   merge as a new PR; since 3532 the hooks split and check merges, and
   `work-ticket` §6 says never to replace a PR for this.
4. **The conflict switch that never fires.** `work-ticket` §1 spends
   about 30 lines on when a `conflicts` result is trusted, with measured
   rates that go stale, and concludes "None reaches 0.5, so today no
   `apart` switches tickets". The command already marks a result
   `trusted`.
5. **Implementation steps in order.** `work-ticket` §3: "Follow the
   Implementation steps in order. If a step turns out to be wrong,
   deviate minimally and explain it". The writer numbered the steps
   without the code; completion notes fill with reorderings instead of
   real deviations.
6. **Dependabot before any ticket.** `work-ticket` §1 diverts any
   "next ticket" request to the oldest Dependabot PR while the waiting
   issue is open. Nick works tracks in parallel; the daily
   `dependabot-waiting` issue already makes the backlog visible.
7. **One rule, four homes.** "A fix closes the class" with its survey
   story is in `AGENTS.md` rule 14, `work-ticket` §3 and `write-ticket`;
   the 3210 story is told twice (with two different numbers), the 2350
   story three times; `work-ticket` §3 restates hard rules 4, 5, 8 and
   12. A worker reads `AGENTS.md`, `work-ticket` and often
   `write-ticket`, so the same rule up to four times, and the copies
   drift.
8. **The question pass's lint outweighs its use** (the retro of PRs
   #838–#941, 2026-12-14). `crates/xtask/src/tickets/questions.rs` is
   795 lines (about 520 before its tests, #840) linting a ticket's
   `## Open questions`: each line's shape, unique ids, `needs` and their
   loops, the form of each `settled by` reference, and who may settle a
   `product` line. Three open tickets have the section (3786, 3789,
   3949) and no done one. No done one can: the lint fails the section in
   a ticket in `done/` (`check`, "a done ticket has no `## Open
   questions`"), and `tickets/README.md`'s *Open questions* says to fold
   each answer into the text and delete the section. So the record of
   which answers Nick gave, and where, is erased when the ticket is
   archived, though `ask-nick` writes `settled by nick: <heading>` for
   exactly that.

Kept, and checked: `work-ticket` §0.3 (check a ticket older than 7 days
against the code, backed by the retro), the Progress line (3573),
CodeRabbit's one-round rule, `retro`'s check of every high-severity
claim, `sonar-fix`'s recheck against HEAD, and every boundary.

## Nick input

None. `retro` keeps the user's number of agents as a hard cap when one is
given.

## Scope

**In:**
- `write-ticket`: the cold read runs when another session or harness
  will work the ticket later and it is effort `high` or above, a
  request from the game, or has `nick_input`; skipped for a follow-up
  the same session works next, small mechanical tickets, and tickets
  filed inside a `retro` (the worker's §0 pass covers them). Say why.
  It also receives the `crew#`/`game#` id spelling from 3945 if that
  hasn't landed (whichever lands second merges them).
- `retro`: the goal (enough independent reviewers that no single view
  anchors the result, the whole window covered), the user's number as a
  hard cap when given, otherwise the orchestrator sizes it (about one
  batch reviewer per 10 PRs, plus themes). The seven themes become
  "themes earlier retros found productive"; docs drift and recurrences
  stay required with their stories. Drop the harness-limit sentence and
  "follows it exactly". The merge paragraph: a merge not yet pushed is
  `work-ticket` §6's (the hooks split and check it); a bad merge already
  on the remote keeps its recovery, the work on a new branch, because
  `mend-merges` refuses it there (`crates/xtask/src/merges/mend.rs`,
  `refuse_pushed`). Only the manual pre-push steps the hooks now do go.
- `work-ticket` §1: the conflict check shortened to what it decides
  (run it; switch only on an `apart` it marks `trusted`; mention an
  untrusted `apart`). `already open as #N` keeps its text unchanged:
  never a second branch, another ticket for a pick, and for a ticket the
  user named, the user's choice to continue PR #N or leave it, with its
  checkout steps. The precision numbers move to
  `tools/conflict-precision.ron`'s header.
- `work-ticket` §1: an open `dependabot-waiting` issue is named in the
  sentence about the pick; the worker takes its oldest PR instead when
  it has waited over a week, blocks CI, or the user asked for upkeep.
- `work-ticket` §3: the steps are the writer's plan; order and merge
  them as the code needs. A deviation in the notes is a change in what
  ships or how, not in the order. Scope stays bound by In/Out.
- One home per rule: rule 14's class-and-guard rule lives in `AGENTS.md`
  (the rule) and `work-ticket` §3 (how), and `write-ticket` points
  there; each story is told once; `work-ticket` §3 cites hard rules 4,
  5, 8 and 12 by number and keeps only what `AGENTS.md` lacks.
- **The open-questions lint, cut to what guards something**
  (Context 8). `questions.rs` keeps: a line's shape and its kind and
  state words, unique ids, a `needs` id that exists, and the two rules
  that guard Nick's say (a `product` line is never `settled by agent`:
  `by nick`, naming a heading of `docs/decisions.md`, or `by doc`,
  citing a standing decision, as `work-ticket` §0 asks; an open or held
  `product` line needs `nick_input: decision`). It drops the loop search over
  `needs`, the shape checks of each `settled by doc` and `settled by
  agent` reference beyond "not empty", and the warning on a section
  whose lines are all settled. **Done tickets keep their answers:** the
  section stays in a done ticket, and the lint fails only an `open` or
  `held` line there. A loop in `needs` stops no answer from being
  wrong: no question of it can be asked, which the worker sees.
  `tickets/README.md`'s *Open questions* (its list of what the lint
  fails too), and the
  `write-ticket` and `work-ticket` §0 text that says to delete the
  section, say so. The module, tests apart, ends under half its size
  today; the completion notes give the before and after line counts.

**Out (do not do):**
- `run-gates` (3946), `AGENTS.md` (3945), the PR body check (3948).
- Changing any rule's meaning or any check of finished work, but the
  open-questions lint above.
- Removing the `## Open questions` section's format, or editing the three
  open tickets that use it (their lines stay valid).

## Implementation steps

1. Grep the three skills and `AGENTS.md` for each story and rule named
   in Context 7; list the copies in the completion notes.
2. Edit `write-ticket`, `retro` and `work-ticket` as the Scope says.
3. Cut `crates/xtask/src/tickets/questions.rs` and its tests as the
   Scope says (`loops`, `names_a_ref` and its helpers, the done-ticket
   error in `check`), and edit `tickets/README.md`'s *Open questions*.
4. `pwsh -File scripts/sync-agent-skills.ps1 -Check`,
   `cargo xtask check-links`, the ticket lint.

## Acceptance criteria

- [x] `write-ticket` says when the cold read runs and why, and `retro`'s
      filing doesn't start one per ticket.
- [x] `retro` sets no fixed reviewer count or split, and keeps the
      user's number as a cap.
- [x] `retro` no longer tells anyone to replace a PR for a merge.
- [x] Each story and rule named in Context 7 appears once, with
      pointers elsewhere.
- [x] A done ticket whose `## Open questions` lines are all settled
      passes the ticket lint, and one with an `open` line fails; a
      `product` line settled by agent still fails, and one settled by
      doc still passes; `questions.rs` before
      its tests is under half its size at the start (counts in the
      notes).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`questions.rs`): the kept checks keep their tests; a done
  ticket with every line settled passes and one with an `open` or
  `held` line fails.
- Otherwise the docs and skill-loader gates.

## Completion notes

Done:
- `write-ticket`: the cold read runs when another session or harness works
  the ticket later and it is effort `high` or above, a request from the
  game, or has `nick_input`; skipped for a follow-up this session works
  next, a small mechanical ticket and a retro's tickets, with why (3735's
  trial). A settled `## Open questions` line stays. The `crew#`/`game#`
  spelling joined *Check the dependency chain* (3945 hasn't landed; its
  clause now reads "From 3947 (done)").
- `retro`: no fixed count or split; the user's number is a hard cap on
  every agent; otherwise about one batch reviewer per 10 PRs plus themes.
  Docs drift and recurrences are required, the other five are themes
  earlier retros found productive. The harness-limit sentence and
  "follows it exactly" are gone; the filing agents skip the cold read.
  The merge paragraph: an unpushed merge is `work-ticket` §6's; a bad
  merge already pushed keeps its recovery on a new branch, the case
  `mend-merges` refuses (`refuse_pushed`). The manual `check-merges` step
  before a push went (the hooks do it).
- `work-ticket` §1: the conflict check is what it decides (switch only on
  a `trusted` `apart`, report an untrusted one); `already open as #N`
  unchanged. Dependabot: the open `dependabot-waiting` issue is named in
  the pick's sentence, and its oldest PR taken instead when it waited
  over a week, blocks CI, or the user asked for upkeep.
- `work-ticket` §3: the steps are the writer's plan, ordered and merged as
  the code needs; a deviation is a change in what ships or how. Hard
  rules 4, 5, 8 and 12 cited by number, keeping only what `AGENTS.md`
  lacks (`shuyi-assets` does no I/O, `shuyi-platform` is the boundary,
  what to do when a ticket asks for an upstream PR).
- `questions.rs`: before its tests 519 lines at the start, 254 now (795 →
  483 with tests). Dropped: the loop search over `needs` (Tarjan), the
  shape checks of a `settled by doc` reference (`names_a_ref` and its
  helpers), the all-settled warning, the `Kind` enum, and its own fence
  reader (it reads `marks::lines`, the one the roadmap marks use). Kept:
  the line's shape, kind and state words, unique ids, a `needs` that
  exists and isn't the line's own, a second section, `product` never
  `settled by agent`, `settled by nick` naming a decision, and an open or
  held `product` line needing `nick_input: decision`. A done ticket keeps
  its section; only an `open` or `held` line fails there. `check` now
  returns errors only.

Copies found (step 1), and where each now lives:
- "A fix closes the class": `AGENTS.md` rule 14 (the rule), `work-ticket`
  §3 (how, with the survey of 2026-11-28), and `write-ticket`'s *A bug:
  look for the last time it was fixed* (a second telling of the survey,
  2276/2026/3550): now a pointer to rule 14 and §3.
- 3210: `work-ticket` §3 ("three PRs for about 10 lines") and
  `write-ticket` *A ticket comes before its code* ("about 212 lines for
  about 10"): kept in `write-ticket`; §3 points there.
- 2350: `work-ticket` §0.3 (stale names), §5 (*"Nothing in the game must
  change" is earned*) and `write-ticket` (the validator bullet): kept in
  §5; §0.3 drops it (3042 and 2252 still make its point), `write-ticket`
  points to §5.
- Hard rules 4, 5, 8 and 12 restated in `work-ticket` §3: now one bullet
  citing them.

Deviations:
- The precision numbers didn't move to `tools/conflict-precision.ron`'s
  header: the file already holds each kind's precision and support as
  its data, and its header is written by `conflict-report
  --write-precision` ("do not edit"). The skill now points at the file.
- The acceptance box "`retro` no longer tells anyone to replace a PR for
  a merge" holds for every merge not yet pushed; a bad merge already on
  the remote keeps its new-branch recovery, as the Scope says.
- The 66-question trial is told in `write-ticket` twice (the brief's why
  and *When it runs*): both are the same section, one reason each.

Tests: `cargo test -p xtask --bin xtask tickets::` (330 passed), including
the new `a_done_ticket_keeps_a_settled_section_and_fails_one_left_open`
and `a_product_line_settled_by_agent_fails_and_one_settled_by_doc_passes`.

Book: none, no public API changes (xtask and skills only).
Skills: none, the skill pack (`skills/`) has no schema, template, format
or problem code this changes; the changed skills are `.claude/skills/`.
Guides: none, no new direction, module or move.
Follow-ups: none
