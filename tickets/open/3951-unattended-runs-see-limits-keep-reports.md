---
id: "3951"
title: The smoke test's and the eval's agent is told its time box and that no one answers, and what it reports as broken is kept
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3951 — Unattended runs see their limits and keep their reports

## Context

The harness audit of 2026-12-13 (see 3945's Context). The post's
guidance for an unattended run: show the agent the real time and
spend limits it should plan around, and give it a way to report a
broken task or environment, with the reports kept as evidence. Two
unattended runs here do neither:

- **The release smoke test** (`.claude/skills/release-smoke-test`, §3):
  the fresh session gets the task's prompt and the `llms.txt` line. It
  "may take its full hour (the task's `time_box_minutes`). Stop it at
  twice that", and "A question it asks, or a point where it stops to
  wait for an answer, is a miss; the run ends there". The agent is told
  neither. §4's log has no place for what the agent itself said was
  broken, so the grader infers from the transcript whether a stop was a
  docs miss or the environment.
- **The scheduled eval** (2525, open): step 4 runs the agent "with the
  task's `prompt` and nothing else"; step 5 sends SIGINT at
  `time_box_minutes`, `--max-budget-usd` caps spend; step 8 deletes
  `agent.jsonl` and `eval-run.json` keeps the grade, seconds, tokens and
  cost. A run that failed because the MCP server didn't connect or a
  docs URL 404'd looks like one where the agent failed, and the trend
  blames the engine.

The task's own words stay untouched in both (they are what is measured).
The run line is harness text added after them, identical across runs.

## Nick input

None. 2525's budget stays Nick's (2525's own *Nick input*).

## Scope

**In:**
- A fixed run line, built from the task file, after the task's prompt:
  "You have about <time_box_minutes> minutes. No one will answer
  questions during this run: decide, and note what you assumed. If the
  environment blocks you (an install, the network, a tool failing),
  write `PROBLEMS.md` in this folder saying what and how, then go on if
  you can." 2525 adds its spend cap to the line.
- `release-smoke-test` §3 sends it; §4's log gets *Reported by the
  agent* (its `PROBLEMS.md`, and its last message's claims of what was
  broken, with transcript lines), kept apart from the docs misses.
- 2525's plan text: step 4 sends the line; step 7 also writes, beside
  `eval-run.json` and not in it, a reports file holding `agent_report` (the last `result` text, or, when the agent was
  stopped before one, its last assistant message that reports a
  problem; a few KB) and `problems` (the `PROBLEMS.md`). They are free
  text, not metrics: they never go into `eval-run.json` or the public
  `eval-results` branch, whose public output 2525 limits to the
  metrics Nick chose (or nothing), and 2525 publishes no transcript
  without his word. They go in a separate file uploaded as a private
  workflow artifact with a short retention, after step 8's key search,
  and are published only if Nick says so.
- 2525's upload takes only a finalized record: step 8 writes a marker
  (or moves the files into the upload folder) once its key search has
  finished, and the always-run upload skips a run folder without it, so
  a run stopped between writing the record and the search can't publish
  it.
- `evals/README.md` says the run line exists and why.

**Out (do not do):**
- Building 2525 (this edits its plan only); changing any task's prompt;
  helping the agent during a run.

## Implementation steps

1. Write the run line once (a `const` in `crates/xtask/src/eval/` if
   2524's runner exists by then, else in `evals/README.md`) and use it
   from the skill.
2. Edit `release-smoke-test` §3 and §4.
3. Edit 2525's steps 4, 7 and 8 and its acceptance criteria to match.
4. `pwsh -File scripts/sync-agent-skills.ps1 -Check`, the ticket lint.

## Acceptance criteria

- [ ] The smoke test's first message carries the run line, and its log
      template has *Reported by the agent*.
- [ ] 2525's plan sends the line and keeps `agent_report` and
      `problems`, scrubbed, private, and out of the public record.
- [ ] 2525's upload takes only a record whose key search finished.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, if the line is a `const`: it names the task's minutes.

## Completion notes
