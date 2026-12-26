---
id: "3459"
title: "Before every release, a fresh agent makes the box pusher from llms.txt and the MCP server alone, and each miss it hits becomes a ticket"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3459 — Before every release, a fresh agent makes the box pusher

## Context

Nick decided on 2026-11-28 (`docs/decisions.md`, *the first release's
guards*, question 1 of 3528) that before **every** release a fresh agent
tries to make a small game with Shuyi. It gets only the website's
`llms.txt` and the MCP server. Each name it guessed wrong, each failed
tool call, its minutes and its lines are written down. His words:
"Yes, every release".

Why: Nick's end goal (`docs/decisions.md`, 2026-10-19) is an agent
making a game in under an hour and in few lines. The eval's graded tasks
(2524, done) grade reference solutions in CI. The real agent runs on a
schedule (2525) and the A/B against Bevy (2562) both come after the
first release. Nothing runs a real agent on the release itself. The
blind-spot audit of 2026-11-23 found drift an agent would hit: the blank
template had about 200 lines of game code, against 2511's cap of 120.
2512 now caps it in CI at 220 (213 on 2026-11-28).

- **The game:** the tutorial's box pusher (2803), as the eval's task
  `evals/tasks/box-pushing.ron` states it. Snake, the end goal's own
  example, waits for real time (2026-10-20).
- **The grader:** `cargo xtask eval-grade evals/tasks/box-pushing.ron
  <game> --base <fresh shuyi new>` (2524) grades any game, an agent's
  among them (`evals/README.md`, *Grading*).
- **The money:** a normal session of Nick's usual use. No API key, and
  no money beyond that. The paid scheduled runs and their monthly money
  stay 2525's.
- **2005 waits for this ticket**, and 2005's sign-off shows Nick the
  result.

## Nick input

`None.` Nick runs nothing: the session that works this ticket runs the
test. It starts a fresh agent session itself (a new session of its
harness, not a subagent of its own context), and never starts one that
costs money beyond the usual plan.

## Scope

**In:**
- **The procedure, as a skill:** `.claude/skills/release-smoke-test/SKILL.md`
  (synced with `pwsh -File scripts/sync-agent-skills.ps1`), so every
  release runs it the same way:
  1. An empty folder **outside this repository** and outside any
     checkout of it (for example the system's temp folder), with no
     `AGENTS.md`, no `CLAUDE.md`, no skills and no memory of this
     repository.
  2. A fresh agent session there, with the `shuyi` MCP server only,
     started from the released (or, before the first release, the
     release commit's) `shuyi` CLI, as the website's Quick start says to
     install it. Its first message is exactly the `prompt` of
     `evals/tasks/box-pushing.ron`, followed by one line pointing at the
     website's `llms.txt` URL, and nothing else.
  3. The session runs to the end without help. A human or the working
     session never answers its questions; a question it asks is a miss.
  4. **The log**, written by the working session from the fresh
     session's transcript: each name it guessed wrong (a type, a
     function, a file, an action, a tool argument) and what it found
     instead; each failed tool call with its problem code; each time it
     read the engine's source because the docs didn't say; its wall-clock
     minutes; and the lines it wrote (`eval-grade`'s lines over the
     base).
  5. The game graded with `cargo xtask eval-grade
     evals/tasks/box-pushing.ron <its folder> --base <a fresh shuyi new>`.
  6. **Each miss becomes a ticket** (`write-ticket`). The working session
     judges each one either a break (the agent couldn't go on without
     guessing, or the docs were wrong) or friction (it found its way).
     A break's ticket is MVP and in 2005's `blocked_by`. A friction
     ticket is After MVP.
- **The log's home:** `evals/smoke/<engine version or release
  commit>.md`, one per run, with the date, the model and harness used,
  the grade's JSON beside it, and the list of the tickets it filed.
- **The first run**, at the commit 2005 is about to tag, or as close as
  `main` is. Its log and tickets are in this PR.
- **The release checklist:** a section *Before a release* in
  `docs/releasing.md`. It says the smoke test runs at the release
  commit before every release, links the skill, and says the release
  waits until the breaks it filed are done. 2005's sign-off line points
  at it. The section exists (3551, done) with its `cargo xtask
  game-green` step: add this one beside it.
- The docs map (`docs/README.md`): a row for `evals/smoke/`, and the
  skill in the skills table (the `document` skill).

**Either order with 3487:** if 3487 is done, each miss judged friction whose ticket won't
land before this release also gets an entry in `docs/agent-mistakes.ron`, with `seen` naming
this run's log and line; if not, nothing to do (3487 seeds its first entries from the logs
under `evals/smoke/`).

- **Either order with 3489** (The agent-evolve skill; written 2026-11-28): 3489 builds beside this ticket and its scope says what it takes from here. If 3489 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3489 does its part when it lands).

**Out (do not do):**
- Scheduled or paid runs, an API key, a budget: 2525.
- The A/B or the blind race against other engines: 2562, 3432, 3433.
- Fixing the misses it finds. Each has its own ticket.
- Changing the eval's task to make the agent pass. The task is the
  fixed words; a miss is fixed in the engine or its docs.
- Any game other than the box pusher, until real time lands (then a
  ticket may add snake).

## Implementation steps

1. Re-read `evals/README.md`, `evals/tasks/box-pushing.ron`, the
   website's Quick start, and `site/llms-header.md`. Check how a person
   outside this repository installs the `shuyi` CLI and its MCP server
   today, before and after a crates.io release. If no way works from
   outside the repository, that is the first break: file it and stop.
2. Write the skill (Scope's six steps), then sync and `-Check` the
   loaders.
3. Run it once. Write the log and the grade under `evals/smoke/`.
4. File each miss (`write-ticket`, ids from `cargo xtask next-id`),
   breaks into 2005's `blocked_by`.
5. Add *Before a release* to `docs/releasing.md`, and the docs map rows.
6. `cargo xtask ticket-lint`, then the `run-gates` skill.

## Acceptance criteria

- [x] `.claude/skills/release-smoke-test/SKILL.md` exists, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] `evals/smoke/` holds the first run's log, with every field the
      Scope's step 4 names, and its `eval-grade` result.
- [x] Every miss in the log names its ticket; each break's ticket is MVP
      and in 2005's `blocked_by`.
- [x] The fresh session ran outside this repository, with no
      instructions but the task's prompt and the `llms.txt` line; the log
      says where it ran and which model and harness.
- [x] `docs/releasing.md` has *Before a release*, naming this test as a
      step of every release.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None of code: a procedure and a run. `cargo xtask ticket-lint` passes
  over the tickets it files.

## Completion notes

What was done:

- **The skill**, `.claude/skills/release-smoke-test/SKILL.md` (and its
  Codex loader): the folder outside the repository, the CLI as Quick
  start installs it, the game and its base, the fresh session's exact
  command (Claude Code `claude -p` with `--strict-mcp-config`, the
  `shuyi` server alone, `--setting-sources project`; Codex's equivalent),
  the log's fields and counts, the grade, and break or friction.
- **The first run**, at `91fefa9b` (`main`'s tip), logged in
  `evals/smoke/91fefa9b.md` with its grade `91fefa9b.json`: Claude Code
  2.1.291, `claude-opus-5-5`, in a scratch folder outside every checkout.
  The agent made the box pusher in 14.8 minutes, asked nothing, and passed
  17 of 18 checks; the one failed is `Export("linux")` on Windows
  (`SH1003`, the platform). Lines: +2,738 −518 over the template (the
  book's reference is about 1,980 lines of Rust).
- **The headline:** the agent never fetched `llms.txt`, never called an
  MCP tool and never ran `docs`; it read the engine's source in cargo's
  checkout 23 times, though the docs had each answer and the book's
  project is this very game. That is 3745.
- **Eight misses, all friction, in seven tickets:** 3744 (Quick start's
  build from source on an older default Rust; `doctor` passes it), 3745
  (docs before the source), 3746 (the grid skill on a game without
  `crates/rules`), 3747 (`--help` on every command), 3748 (a JSON Pointer
  rewritten by Git Bash), 3749 (`lint`/`check-keys` on a game's own
  action set), 3750 (`trim-targets` outside git). None is a break, so
  2005's `blocked_by` gains nothing: the release waits on none of them.
- **The release checklist:** `docs/releasing.md`, *Before a release*,
  step 3, says the smoke test runs at the release commit before every
  release and that the release waits for its breaks; 2005's sign-off
  points at it. `docs/README.md` has a row for `evals/smoke/`.

Deviations:

- **No skills table.** Scope asked for the skill in the docs map's
  skills table; the map has none (its row for `.claude/skills/` covers
  every skill), so the new `evals/smoke/` row names the skill.
- **The CLI's sign-in.** The first launch stopped at "OAuth session
  expired": `claude` on the machine wasn't signed in, and Nick signed it
  in. The skill now checks `claude auth status` first.
- **The pinned Rust for the CLI.** Quick start's command failed on the
  machine's default Rust (1.98.1 < 1.100), so the CLI was built with
  `cargo +1.100.0` (3744 is the miss). The run's agent was not affected:
  the game pins its own toolchain.
- **The machine is not a stranger's.** Cargo's git cache already held
  other checkouts of the engine; a stranger's first build fetches the
  same commit's, so the agent could read the same source. Noted in the
  log.
- 3487 and 3489 are open, so no `docs/agent-mistakes.ron` entry and
  nothing of 3489's; their clauses now seed from this run's log.

Book: none, the change adds no public API and changes no page of the
book; 3744 changes Quick start.

Follow-ups: 3744, 3745, 3746, 3747, 3748, 3749, 3750

Coordinated: 3568 (edits only the `tools/resources.ron` row of
`docs/README.md`; no overlap with the new row); 2139 (each adds only its
own ids to 2005's `blocked_by`; the second to land merges `main` and
keeps both)
