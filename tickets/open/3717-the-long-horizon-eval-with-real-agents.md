---
id: "3717"
title: "The long-horizon eval runs real agents on a schedule, a plain harness against the same harness with Shuyi's conductor, and its brief joins the blind benchmark's table"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3716", "3708", "2525", "3433", "3767"]
nick_input: none
completed:
---

# 3717 — The long-horizon eval, run

> **Moving to Shuyi Crew** (`ibasho-corp/shuyi-crew`) with 3758
> (`docs/decisions.md`, 2026-12-03). Don't start it in the engine.

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*),
as amended on 2026-12-02 (*the studio's layers serve the engine too,
and sessions talk while they work*), shape this ticket, and where its
text below says otherwise they win:

- **The studio is for games first, and its layers serve the engine
  too** (amended 2026-12-02). It is for every game made with Shuyi, and
  Nick tries it first on Visions of Shuyi's work; where a game's need and
  the engine's pull apart, the game's wins. The decision lists which
  layers serve the engine's own tickets.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

The north star's targets (`docs/ROADMAP.md`) read three tables: this
one, 3432's and 3433's. 2525 runs a real agent in CI within Nick's
budget; 3433 adds follow-up prompts to 3432's blind benchmark. This
ticket adds 3716's brief to both, with two arms per harness: the
plain harness, and the same harness with Shuyi's conductor and skills.
The difference between the arms is the only evidence that the studio
helps.

**The first comparison is not this ticket's** (`docs/decisions.md`,
2026-12-11, *Shuyi Crew is measured before its extras*). 3768 runs the
plain arm by hand and 3767 the conductor arm, three runs each, on
measures fixed before either ran, and Nick decides from them whether
Crew goes on past its core. This ticket comes after: it runs the same
two arms on a schedule, from 3768's `evals/long/arms/plain.md` and
3767's `conductor.md` unchanged, and puts them in the benchmark's
tables, so a later change that makes either arm worse shows.

The arms run on Nick's subscription, not on 2525's API key and its
budget (ADR-0187 §7). 2525 stays a blocker for its adapter and grader
code. Where the runs execute is this ticket's to settle against each
vendor's terms on the day.

## Nick input

None. Nick's answer of 2026-11-28 ("No token budget questions: the evals
run on Nick's subscription", `docs/decisions.md`, *the north star*)
settles the spend. How often a round runs is a technical choice.

## Scope

**In:**
- The long brief as a run of 2525's code, each arm, k runs, from the
  arm files of 3768 and 3767 unchanged.
- Its rows on 3432's results page, with 3433's `follow_ups` and
  `minutes_to_design`, plus 3716's scores.
- The setup step timed from a clean runner to the first playable build.

**Out (do not do):**
- Running it on Nick's machine.
- The first comparison and the stop point: 3768 and 3767.

**Estimated size:** about 800 lines (code 400, tests 250, docs 150).

## Implementation steps

1. Settle where the runs execute on Nick's subscription, against each
   vendor's terms, and how often a round runs.
2. The arms in 2525's adapter.
3. The page's rows.
4. One round; results in the PR.

## Acceptance criteria

- [ ] One round of both arms completes and is on the page.
- [ ] Each north star target in `docs/ROADMAP.md` names the column it is
      read from.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the arm config; the page rows from a fixed results file.

## Completion notes
