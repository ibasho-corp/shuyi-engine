---
id: "3951"
title: The smoke test's and the eval's agent is told its time box and that no one answers, and what it reports as broken is kept
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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
  `credential`, `docs` and `other` (for example `network, tool`), then what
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

- [x] The smoke test's first message carries the run line, and its log
      template has *Reported by the agent*.
- [x] 2525's plan sends the line, keeps the reported kinds and
      `stopped_before_result` in `eval-run.json`, and takes every
      agent-written report out of the project before its upload.
- [x] 2525's upload takes only a record whose key search finished.
- [x] `eval-grade`'s line count leaves out `PROBLEMS.md`, and a
      report naming two kinds records both.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit, if the line is a `const`: it names the task's minutes.
- Unit: `eval-grade` counts the same lines with and without a
  `PROBLEMS.md`; a first line `network, tool` parses to both kinds.

## Completion notes

- `crates/xtask/src/eval/run_line.rs`: the run line (`LINE`, with
  `{minutes}` filled from the task by `line`), `first_message` (the
  prompt verbatim, a newline, the line), `PROBLEMS`, and `kinds`, which
  reads a report's first line into the fixed kinds, each once; a word
  the list lacks counts as `other`, so a report is never lost.
- `eval-grade`'s `left_out` drops a root `PROBLEMS.md`; a test counts the
  same lines with and without one, through real `git diff`.
- Two commands: `cargo xtask eval-prompt <task.ron>` prints the first
  message, which the smoke test sends, and `cargo xtask eval-problems
  <report>` prints a report's kinds, which its log records.
- `release-smoke-test`: §3 builds the first message with `eval-prompt`,
  says what the run line is and why, and moves `PROBLEMS.md` and
  `NOTES.md` out of the game before grading; §4 has *Reported by the agent*, kept apart from
  the docs misses, and commits only reviewed excerpts.
- 2525's plan: step 4 sends the line and its spend cap; step 6 moves
  `PROBLEMS.md` and `NOTES.md` out before grading; step 7 records
  `problems` and `stopped_before_result`; step 8 deletes the reports
  with the transcript, takes nothing else out of the game, and
  only after the key search builds the upload folder, outside the run's
  and refused if it exists; the upload reads only that folder. Its
  criteria and tests match.
- `evals/README.md`: *The run line*, what it says and why.

Deviations:
- The line says "for example" where the ticket said "e.g.": the engine
  lint reads lone letters in a Rust string as keys.
- The ticket asked for a `const`; a `const` can't hold the minutes, so it
  holds `{minutes}` and `line` fills it in. The test checks it names
  the task's minutes and leaves no `{minutes}`.
- `eval-problems` is new: `kinds` needed a caller outside the tests, and
  the smoke log needs the kinds the same way 2525 reads them.
- The run line names where its notes go: "note what you assumed in
  `NOTES.md` in this folder" (the ticket's line named no file, so the
  notes could land anywhere, a changed `README.md` included). `NOTES.md`
  is a report like `PROBLEMS.md`: left out of the lines, moved out
  before grading.
- "Any other report the agent wrote" (2525) is settled as the two paths
  the run line names, `PROBLEMS.md` and `NOTES.md` at the game's root,
  the same two `eval-grade` leaves out of the lines, taken out before
  the grade; nothing else. Any other file, of any kind or name and at
  any depth, is the game's, counted, graded and uploaded as the agent
  left it. (CodeRabbit on #959 asked in turn for every new `.md` and
  `.txt`, every new `.md`, and both names at any depth; each lost a
  game file or counted a report one way and uploaded it another. The
  two root paths are the one boundary the run line, the grade and the
  upload all share.) 2525's "no free text leaves the runner" is
  restated as what holds: the transcript and the reports never leave it;
  the game is uploaded as the agent left it, as before, and the key
  search guards it.
- 2525's `finalized` marker became an upload folder outside the run's,
  made only after the agent's process group is gone and the key search
  finished, with a create that fails if it exists: a marker in the run's
  folder was one the agent could write too. It is filled in a staging
  folder and renamed into place whole, so a copy that fails part way
  uploads nothing. The agent and the grade run as their own
  unprivileged user, `eval-agent`; before the key search every process
  of that user is killed, and the search reads the runner's copy in a
  folder only root writes, which is what is uploaded. A descendant that
  left the agent's process group can't change the bytes searched, and
  the agent can't write the upload folders. The kill comes first in
  step 8, before the last report sweep; the grade writes its result to
  the agent user's `HOME` and the runner moves it out; a withheld run
  uploads only a record the runner writes, so the record job keeps its
  reason, with the key's value replaced in the file's path; the grade
  writes to a fresh root-made folder after the agent's processes are
  killed, and a result that is a link is refused; a process left after
  the kill uploads nothing. (CodeRabbit on #959, fourteen comments.)
  That the game's own code runs in its grade, and could change its
  result, is older than this ticket and is 3977's.

- `eval-grade` refuses to grade when `git rev-parse HEAD` fails (it
  recorded an empty engine commit). CI's `eval` job, in a container whose
  user doesn't own the checkout, had been recording one all along; it now
  marks the checkout `safe.directory` first.

Book: none, `xtask` ships nothing to games and the book doesn't
document the eval.
Skills: none, no schema, template, format or problem code changed;
the release-smoke-test skill is the repository's (`.claude/skills/`),
not the shipped pack.
Guides: none, no direction, module or move of a game.
Coordinated: 3513 (both add commands to crates/xtask/src/main.rs and usage.txt, additive; whoever lands second keeps both)
Coordinated: 3948 (both add commands to crates/xtask/src/main.rs and usage.txt, additive; whoever lands second keeps both)
Coordinated: 3945 (asked how 3951 words "report what is broken"; it is the eval agent's run line, not AGENTS.md's rule, and the two need not match)
Coordinated: 3949 (it changes only the `model:` line of 2525, this PR other lines; apart hunks)
Coordinated: 3917 (both add to crates/xtask/src/main.rs, apart and additive; whoever lands second keeps both)
Follow-ups: 3977
