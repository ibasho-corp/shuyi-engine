---
id: "3951"
title: The smoke test's and the eval's agent is told its time box and that no one answers, and what it reports as broken is kept
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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
  write `PROBLEMS.md` in this folder, its first line the kinds that
  apply, comma-separated, from `install`, `network`, `tool`,
  `credential`, `docs` and `other` (e.g. `network, tool`), then what
  and how for each, then go on if you can. Name what is broken, never a secret or a
  file's contents." 2525 adds its spend cap to the line.
- The report is not the game: `eval-grade`'s line count
  (`crates/xtask/src/eval/grade.rs`, the game folder against its base)
  leaves out `PROBLEMS.md`, and the smoke test and 2525 move it out of
  the folder before grading, keeping it for the steps below.
- `release-smoke-test` §3 sends it; §4's log gets *Reported by the
  agent*: the operator's reviewed summary of what the agent said was
  broken (its `PROBLEMS.md` and its last message), with transcript
  lines, kept apart from the docs misses. The raw `PROBLEMS.md` stays
  outside the repository with the transcript, as §4 already keeps it;
  only reviewed excerpts are committed.
- 2525's plan text: step 4 sends the line. The repository is public,
  so anyone signed in can download its artifacts (ADR-0111): no free
  text the agent wrote leaves the runner by default. Before the project
  is uploaded (`eval-project-<task>`), `PROBLEMS.md` and any other report
  the agent wrote in the project are moved out of it and deleted with
  the transcript. What survives is data, not text: `eval-run.json` gains
  `problems`, the kinds the agent reported, each one of a fixed list
  (`install`, `network`, `tool`, `credential`, `docs`, `other`) that the
  run line names and the agent writes, comma-separated, on the report's
  first line (a list, so one run can report several kinds), and
  `stopped_before_result` (no final `result` event). Keeping the text
  itself, anywhere, waits on Nick's word, as 2525's transcripts do.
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
- [ ] 2525's plan sends the line, keeps the reported kinds and
      `stopped_before_result` in `eval-run.json`, and takes every
      agent-written report out of the project before its upload.
- [ ] 2525's upload takes only a record whose key search finished.
- [ ] `eval-grade`'s line count leaves out `PROBLEMS.md`, and a
      report naming two kinds records both.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, if the line is a `const`: it names the task's minutes.
- Unit: `eval-grade` counts the same lines with and without a
  `PROBLEMS.md`; a first line `network, tool` parses to both kinds.

## Completion notes
