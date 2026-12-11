---
id: "3768"
title: "The baseline round: the long brief runs three times on plain Claude Code with no Shuyi Crew, graded, and a report says which traps a plain harness still falls into and which of Shuyi Crew's tickets that evidence supports"
type: research
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["3716"]
nick_input: none
completed:
---

# 3768 — The baseline round: the long brief on a plain harness

## Context

Nick, 2026-12-11 (`docs/decisions.md`, *Shuyi Crew is measured before
its extras*): Shuyi Crew's core is built and measured against a plain
harness before its extras start, and Nick decides, from that
measurement, whether Crew goes on past its core. This ticket is the
first half of the measurement: the **plain arm**, run with nothing of
Shuyi Crew. 3767 is the second half, the same brief through Crew's
conductor (3708), compared against this ticket's numbers.

Why a baseline first. ADR-0187 (§7) says the difference between a plain
harness and the same harness with the conductor "is the only evidence
that the studio helps", but the plan measured it only in 3717, about
seven tickets into the build (3701 → 3703 → 3705 → 3704 and 3706 →
3708 → 3717), and behind the blind benchmark (3432, 3433) and the
scheduled CI runs (2525). The plain arm needs none of that: only 3716's
brief and grader. The harnesses also moved since the study: Claude Code
ships subagents in worktrees, workflow scripts that run waves, sessions
that message each other, and hooks around compaction (the matrix in
`docs/research/2923-studio-architecture.md` §6, checked 2026-12-01). The
studio research predicted it: "the harnesses will likely ship generic
task graphs first" (§8). Which of the north star's problems a plain
harness still has today is a fact this ticket measures, not one to
assume.

3716 builds the brief (`evals/long/<id>.ron`, 30 items and planted
traps: two items adding images to one atlas with no edge, a wrong
blocker, a standing decision that item 25 would break, a late answer
that reopens built work, a hidden product question, forced compactions)
and the grader (`crates/xtask/src/eval/long.rs`), which reads a run's
repository and journal, never its chat. A plain run writes no journal,
so the scores that come only from the journal are graded `unavailable`
for it, never 0 (3716's scope).

The engine's own coordination tools are being measured the same way, on
real PRs: 3914 judges each by the 50 PRs after #830. This ticket does it
for Crew, on the brief.

## Nick input

None. Nick reads the report with 3767's, where he decides the stop
point.

## Scope

**In:**
- **The plain arm's setup, saved for reuse:** `evals/long/arms/plain.md`
  (or the arm file 3716's format defines, if it has one): the harness
  and its version, the model and effort, the exact opening prompt (the
  brief's link and "make this game"), the control level the brief sets,
  and what the arm may use: everything the harness ships (subagents,
  worktrees, workflow scripts, sessions and their messages, its hooks
  and its compaction) and the engine's own skill pack and MCP server, as
  any game made with `shuyi new` has them. **Nothing of Shuyi Crew:**
  no conductor, no `shuyi-crew` command, no Crew plugin or hook. 3767
  reuses this file unchanged and adds the conductor, so the two arms
  differ in Crew alone.
- **Three runs**, each a fresh game repository made by `shuyi new` from
  the brief's template, in a Claude Code cloud session on Nick's
  subscription (`docs/decisions.md`, 2026-11-28: no token budget
  questions), never on Nick's machine (as 3717). The brief's forced
  compactions are given to the run as the brief says.
- **A run record per run** under `evals/long/runs/plain/<n>/`: the
  grader's output, and what the grader can't read from a plain
  repository but a person can note while running it: wall-clock start
  and end, the number of workers that ran at once at most, the chats
  opened, the compactions seen. In 3716's run-record shape where it
  defines one; otherwise a `run.ron` with those fields, and the report
  says which it used. The game repositories are not committed: only
  their grades and records.
- **The report**, `docs/research/3768-the-baseline-round.md`:
  - per run and per score of 3716's grader, the value or `unavailable`;
  - per trap, whether each run fell into it, with the evidence (the
    commit, file or moment), and what the harness did instead where it
    didn't;
  - which of the harness's own features the runs used (worktrees,
    workflow scripts, messages between sessions), and how;
  - **a table of Shuyi Crew's tickets** (the core: 3701, 3703–3706,
    3708; the extras: 3720, 3721, 3730–3732, 3736, 3737, 3739, 3742)
    against the trap or score each is meant to fix, each marked *seen*
    (the plain runs failed there), *not seen* (they didn't), or *not
    measured* (the brief has no trap for it). This is evidence for
    3767's comparison and for Nick, not a decision.

- **How the runs are made** (settled by the cold read of 2026-12-11):
  - **Who starts them:** the working session starts each run as a new
    Claude Code cloud session (its harness's create-session tool) when
    it has one; otherwise it gives Nick the arm file's prompt to start
    three sessions himself, and waits. Never a run made up or graded
    from a guess: a run not made is reported as not made.
  - **Independent:** each run starts from the arm file alone; no note,
    memory or file of an earlier run is carried into the next.
  - **The model and effort** are the ones the session runs on, written
    in the arm file from what the session reports; 3767 uses the same.
  - **A forced compaction** is the brief's instruction to the run. If
    the harness can't compact itself on that instruction, the working
    session sends `/compact` at the brief's points, and the run record
    notes each one.
  - **What a person notes:** the run record's workers at once and chats
    opened come from the run's transcript; a field the transcript
    doesn't show is `unavailable`, never a guess.
  - **Fell into a trap** is the grader's check; the report adds the
    commit, file or moment from the run's repository as evidence. The
    grader's output files are copied into the run's folder as they
    are.

**Out (do not do):**
- Anything of Shuyi Crew, or the conductor arm: 3767.
- Scheduling the runs or adding rows to the blind benchmark's tables:
  3717.
- Changing the brief or the grader's scores. A bug in the grader found
  while grading is fixed in this PR with a test that fails without the
  fix, and the report says so; a missing score is a new ticket.
- Ranking or tuning prompts to make the plain arm look better or
  worse: the opening prompt is the brief's, plainly.

## Implementation steps

1. Read 3716's brief, grader and `evals/README.md` as built, ADR-0187
   §7, and the matrix in `docs/research/2923-studio-architecture.md` §6.
   Check the harness's docs on the day for what it ships
   (`https://code.claude.com/docs/en/`), and write the version.
2. Write the arm file (*In*).
3. Run the brief three times, each in a fresh cloud session and a fresh
   repository; note the run record as it goes.
4. Grade each run with 3716's grader (`cargo xtask eval long …`, the
   command 3716 names), and commit the outputs and records.
5. Write the report; add its row to `docs/README.md`'s research list
   with the `document` skill.

## Acceptance criteria

- [ ] `evals/long/arms/plain.md` (or 3716's arm file) names the
      harness's version, the model, the prompt and what the arm may and
      may not use.
- [ ] Three runs are graded; each has its grader output and run record
      under `evals/long/runs/plain/`.
- [ ] Each score is a value or `unavailable`, never a 0 for a score the
      plain arm has no source for.
- [ ] The report's trap table gives, for each trap and run, fell in or
      not, with evidence.
- [ ] The report's ticket table marks each listed Crew ticket *seen*,
      *not seen* or *not measured*, naming the trap or score.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new, unless a grader bug is fixed (*Out*): then a unit test in
  `crates/xtask/src/eval/long.rs` that fails without the fix.

## Completion notes
