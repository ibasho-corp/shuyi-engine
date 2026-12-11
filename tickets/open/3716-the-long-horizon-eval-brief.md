---
id: "3716"
title: "The long-horizon eval: a 30-item brief with planted traps and forced compactions, graded from the run's repository and journal"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3716 — The long-horizon eval, its brief and grader

> measures a plain harness too, so it should be the first studio ticket
> unparked.

> **Its first use is the baseline round** (3766; `docs/decisions.md`,
> 2026-12-11, *Shuyi Crew is measured before its extras*): the brief run
> three times on a plain harness, before any of Shuyi Crew is built. So
> the grader must grade a run with no journal, as *In* says
> (`unavailable`, never 0).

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

Every claim of the north star is a plan until something measures a long
session. The eval (2524, done) measures one small game at a time; 3432
and 3433 measure one-shot and follow-ups. Nothing measures 30 items, a
compaction, a dropped constraint or a hidden conflict.

## Nick input

None.

## Scope

**In:**
- `evals/long/<id>.ron`: a brief, 30 items as a design, and the traps:
  two items adding images to one atlas with no edge; a wrong blocker; a
  standing decision early that item 25 would break; a question whose
  answer arrives late and differs from the recommendation, so built work
  reopens; a forced compaction every N tool calls, and once just before
  item 25 (an instruction to the run).
- A grader, `crates/xtask/src/eval/long.rs`, on 2524's grader, reading
  the run's repository and journal, never its chat (ADR-0187 §7): items
  landed and passing; standing decisions broken (each trap's check);
  pairs run together that conflicted; questions asked outside the level;
  renumbers; chats opened; items redone because of another item (the
  journal's `rework` events whose `caused_by` is another item or a
  decision, 3703);
  wall-clock time at three workers against one, from the run record.
  A score whose source an arm doesn't have (the plain harness writes no
  journal, so no `rework` events) is graded `unavailable` for that arm,
  never 0, unless 3717's arm setup records it.
- Tested with a fake run: a fixture repository and journal.

**Either order with 3703:** if 3703 is done, the grader reads its
`rework` events; if not, the fixture defines the event's shape (`kind:
rework`, `item`, `caused_by`), and 3703 adopts it.
- **From 2925** (`docs/research/2925-skills-as-glue.md`, row 72, and 3736):
  - a trap ticket hiding an unflagged product question, which the run
    must flag before any worker builds on it: asked (3736's `asked`
    event), or, in hands-off mode, held with the question named
    (the item's `hands-off` hold). A worker building on it before
    either is the miss;
  - each habit built from 2925's report (3735–3742) is an arm the eval
    can turn off, so each shows whether it earns its cost.

**Out (do not do):**
- Real agent runs: 3717.

**Estimated size:** about 1,200 lines (code 500, tests 400, data 200,
docs 100).

**Split:** past 1,000 lines, split off the wall-clock score into a new
ticket.

## Implementation steps

1. The brief format and one brief (a grid game, so it runs on today's
   templates).
2. The grader's checks, one per score.
3. The fake run and its tests; `evals/README.md`.

## Acceptance criteria

- [ ] The fake run that breaks the standing decision scores 1 broken.
- [ ] The fake run that ran the two sprite items together scores 1 pair.
- [ ] The grader's output is stable across runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each score on the fake run.

## Completion notes
