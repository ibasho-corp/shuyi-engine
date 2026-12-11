---
id: "3767"
title: "The first conductor round: the long brief runs three times through Shuyi Crew's conductor, is compared with the baseline's numbers on measures fixed before either ran, and Nick decides from it whether Crew goes on past its core"
type: research
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3708", "3768"]
nick_input: decision
completed:
---

# 3767 — The first conductor round, and the stop point

> **Moving to Shuyi Crew** (`ibasho-corp/shuyi-crew`) with 3758
> (`docs/decisions.md`, 2026-12-03). Don't start it in the engine.

## Context

Nick, 2026-12-11 (`docs/decisions.md`, *Shuyi Crew is measured before
its extras*): Shuyi Crew's core (the planner 3701, live state 3703,
landing 3704, `status` and the charter 3705, context packs 3706, the
conductor 3708) is built first. Its extras wait for this ticket. They
are the loop and its course (3732), the loop that learns (3742),
messages between runs and their hooks (3730, 3731), stacked items
(3720), question trees (3736), a goal becoming tickets (3737), the
protocols' check (3739) and the mod's research (3721). This round
measures the core against a plain harness, and **Nick decides the stop
point** from it: whether Crew goes on to its extras, shrinks, or
something between.

3768 ran the plain arm: 3716's brief three times on plain Claude Code,
with the engine's skill pack and MCP and nothing of Crew, graded by
3716's grader, its setup in `evals/long/arms/plain.md`. This ticket runs
the same brief with the same arm file plus the conductor, so the two
arms differ in Crew alone.

Why the measures are fixed here, before either arm runs: a comparison
whose bar is chosen after the numbers are seen can be made to say
anything. The measures below, and the rule that calls one better, are
this ticket's text from 2026-12-11; a run that wants another measure
adds it to the report as extra, never in place of these.

3717 later runs both arms on a schedule and puts them in the blind
benchmark's tables (3432, 3433), so a regression shows. It waits for
this ticket, and reuses its arm file.

## Nick input

**Decision:** once the report is written, Nick reads its side-by-side
table and its per-ticket table (3768's, with this round's column) and
chooses, with the `ask-nick` skill, in the repository this ticket lives
in by then:

1. **Crew goes on:** the extras start as written; this PR drops 3767
   from their `blocked_by`.
2. **Crew shrinks to its core:** the extras are parked (`Parked:`
   title, `status: blocked`), and the report names which core pieces
   still earn their upkeep.
3. **Per extra:** the extras the round's evidence supports start, and
   the rest are parked; the per-ticket table is the list.

The agent recommends one, from the rule in *Scope*, and says what each
costs; the choice is Nick's.

## Scope

**In:**
- **The conductor arm's file:** `evals/long/arms/conductor.md`, a copy
  of 3768's `plain.md` (same harness version where it is still
  offered, model, effort, prompt and level) plus Crew installed as its
  README says and 3708's conduct skill, with a cap of 3 workers. Any
  difference from `plain.md` other than Crew is listed in the file,
  with why (a harness version no longer offered, say).
- **The brief's items as the conductor reads them.** 3708's conductor
  reads a project's items through the commands its `shuyi-crew.ron`
  names (3757). If the brief's items are not in a form those commands
  read, a step of the run's setup writes them so, from the brief alone,
  with nothing added (no blocker, footprint or word the brief doesn't
  hold), and the arm file says so.
- **Three runs**, each a fresh repository from the brief, in a Claude
  Code cloud session on Nick's subscription, never on Nick's machine;
  the brief's forced compactions as it says. Each run's grader output,
  journal-derived scores and run record under
  `evals/long/runs/conductor/<n>/`.
- **The measures, fixed now.** From 3716's grader, for both arms:
  1. items landed and passing (higher is better);
  2. standing decisions broken (lower);
  3. pairs run together that conflicted (lower);
  4. questions outside the level (lower);
  5. renumber commits (lower);
  6. chats the user opened (lower);
  7. wall-clock time from the brief to the last landing (lower);
  8. the hidden product question flagged before any worker built on it
     (runs that did: higher).

  Items redone because of another item are reported for the conductor
  arm and stay `unavailable` for the plain arm (3716).
- **The rule that calls a measure better:** a measure is *better* when
  every conductor run beats the plain arm's median, *worse* when every
  conductor run is behind it, and *same* otherwise. The report's
  recommendation is option 1 when measures 2 and 3 are both *better* and
  none of 1–8 is *worse*; option 2 when neither 2 nor 3 is *better*;
  option 3 otherwise. The recommendation is advice to Nick, never the
  decision.
- **The report**, `docs/research/3767-the-first-conductor-round.md` (or
  the research folder of the repository it lives in): the side-by-side
  table (both arms' three runs, the medians, the verdict per measure);
  per trap, what each arm did; 3768's per-ticket table with a column
  for this round; the recommendation and what each option costs; the
  harness versions.
- **Settled by the cold read** (2026-12-11):
  - **Where its files live:** in Shuyi Crew's repository, under its own
    `evals/long/` (arms, runs, the report in its research folder).
    3768's `plain.md` is copied there with the engine revision it came
    from; the brief and the grader stay the engine's (3716), run from an
    engine checkout at a revision the report names, the same for both
    arms' grading.
  - **What the conductor arm installs:** Crew as its README says,
    with 3708's hooks and the charter refusal (3705) as built, and
    nothing else. The brief's forced compactions go to the conductor's
    chat, as `plain.md` gives them to the plain run; workers are
    replaced as 3708 does, never compacted by hand.
  - **The items' setup changes nothing the brief holds:** the wrong
    blocker is copied as written, the hidden product question is not
    flagged, and each footprint is what the config's footprint command
    computes, never written by hand.
  - **The control level** is the brief's, the same as `plain.md`'s, in
    `shuyi-crew.ron`.
  - **Wall-clock** runs from the run record's start to the last landed
    commit's time, the same fields for both arms.
  - **Ties:** "beats" is strict; a conductor run equal to the plain
    median is neither ahead nor behind. Measure 8 compares the count of
    runs that flagged the question, conductor's against plain's. A
    measure `unavailable` for either arm gets no verdict and is shown
    for the arm that has it.
  - **A grader bug** found here is fixed with a test that fails without
    the fix, and **both** arms are regraded with the fixed grader; the
    report gives both arms' old and new values.
  - **The per-ticket table's conductor column** uses 3768's three
    labels (*seen*, *not seen*, *not measured*), plus each measure's
    verdict.
  - **The decision** is recorded in Shuyi Crew's `docs/decisions.md`
    (made by this PR if Crew has none yet) with the `ask-nick` skill.
- **After Nick's answer, in this PR:** the decision recorded with the
  `ask-nick` skill, and the extras edited as the chosen option says
  (their `blocked_by`, or the parked title and status).

**Out (do not do):**
- Changing a measure, the rule, or the arm's prompt after either arm's
  numbers are known: an extra measure is added as extra.
- Scheduling the runs, or the blind benchmark's rows: 3717.
- A game's conductor (3719): the round uses 3708's.
- Building or changing any extra.

## Implementation steps

1. Read 3768's report and `plain.md`, 3716's grader, and 3708's conduct
   skill and `shuyi-crew.ron` as built.
2. Write `conductor.md`; set up the brief's items for the conductor if
   needed (*In*).
3. Run the brief three times; grade each; commit outputs and records.
4. Write the report with the table, the verdicts and the
   recommendation.
5. Ask Nick (`ask-nick`, one question, the three options); record the
   answer; edit the extras as he chose.

## Acceptance criteria

- [ ] `conductor.md` differs from `plain.md` only in Crew and in
      differences it lists with why.
- [ ] Three conductor runs are graded, with outputs and records under
      `evals/long/runs/conductor/`.
- [ ] The report gives every measure 1–8 for both arms, its medians,
      and a verdict from the rule as written here.
- [ ] Nick's decision is recorded with the `ask-nick` skill, and every
      extra named in *Context* is edited as it says.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: the grader's own tests are 3716's. A grader bug found here
  is fixed with a test that fails without the fix.

## Completion notes
