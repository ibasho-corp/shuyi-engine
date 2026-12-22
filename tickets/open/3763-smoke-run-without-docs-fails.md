---
id: "3763"
title: "A release smoke run that never reaches llms.txt, the MCP server or docs is a break, the grade skips checks the host can't run, and the test runs at least twice"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3763 — A smoke run that never reaches the docs fails the release smoke test

## Context

The retro of PRs #720–#830 (2026-12-04) read #801 (3459). #801 wrote the
`release-smoke-test` skill (`.claude/skills/release-smoke-test/SKILL.md`)
and its first run, `evals/smoke/91fefa9b.md` with its grade
`evals/smoke/91fefa9b.json`. The test exists to show that a fresh agent
can make a game from the website's `llms.txt` and the `shuyi` MCP server
alone (`docs/releasing.md`, *Before a release*, step 3; Nick,
2026-11-28: "Yes, every release"). The first run shows it can pass
without testing that:

- **The agent never reached the docs.** `evals/smoke/91fefa9b.md:71-72`:
  it "never fetched `llms.txt`, never called an MCP tool, and never ran
  `cargo shuyi docs`" (0 web fetches, 0 MCP calls, 0 `docs` runs). It
  read the engine's source in cargo's checkout 23 times instead, and
  still passed 17 of 18 checks.
- **The skill can't count that as a break.** §6 (`SKILL.md`, *Each miss
  becomes a ticket*) makes a miss a break only when "the agent couldn't
  go on without guessing, it gave up, or the docs were wrong". So the
  headline miss (the log's miss 2) was graded friction, and its ticket,
  3745, is `After MVP`, tier 2. Nothing the test is meant to check could
  ever hold up a release.
- **A check fails on every Windows run.** The one failed check was
  `Export linux` (`91fefa9b.json`, around line 52: `SH1003`, "the linux
  package is built on Linux"). `evals/tasks/box-pushing.ron:16` asks for
  `Export("linux")`, and the skill's §5 tells the reader to discount it
  by hand ("that is the platform, not a miss"). A grade that fails on
  the machine where the test runs (Nick's Windows 11) trains its reader
  to ignore a red result.
- **One run.** An agent's run isn't deterministic, and the skill runs
  one session (§3). One run that happens to read the docs, or happens
  not to, decides the verdict.

Related: 3745 makes a new game's agent ask the docs first; 3489 mines
agent runs for missed words; 3487 records common mistakes; 3486 gives a
new game a docs subagent and `.mcp.json`.

## Nick input

None.

## Scope

**In:**
- **The skill's §4 counts docs use, not any fetch.** A run *reached the
  docs* when its transcript shows at least one answered call of these:
  a fetch of the engine website's `llms.txt`, `llms-full.txt` or a page
  `llms.txt` lists; an MCP call to `docs`, or an MCP read of a
  `shuyi://learn/` or `skill://` resource; a `shuyi docs` or
  `cargo shuyi docs` run. A fetch of any other site, another MCP tool
  (`start`, `step`…) or a call that answered an error doesn't count.
  §4 counts each of the three channels.
- **The skill's §6:** a run that didn't reach the docs, as §4 counts it,
  is a **break**, whatever else it made. Its ticket follows §6's rule for a break (`milestone: MVP`,
  in the release's `blocked_by`). §4's *Misses* table names it on its
  own row. The skill says why: the test checks the docs, and a run that
  went round them checked nothing.
- **The grade skips what the host can't run.** `cargo xtask eval-grade`
  (`crates/xtask/src/eval/grade.rs`, `task.rs`) reports an `Export`
  check whose answer is `SH1003` (the target is built on another
  platform) as **skipped**, with the problem code as its detail, not as
  failed. The JSON gets a `skipped` count beside `passed`. The exit code
  ignores a skipped check (0 when every other check passed). The text
  report prints the skipped checks. §5 drops its hand-made exception.
  Any other failure of `Export` still fails.
- **At least two runs.** §3 runs two fresh sessions at the same commit:
  one in Claude Code and one in Codex (both are written in §3 today), or
  two in one harness when the other isn't signed in. §4 writes one log
  for each run, and the verdict is the worse of the two. If only one run
  can be made, the log says why, and the release's sign-off names it.
- `docs/releasing.md`, *Before a release*, step 3: one sentence each for
  the break rule and the two runs.
- `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes (the Codex
  loader of `release-smoke-test`).
- **Either order with 3745:** if 3745 is done, nothing to change in it,
  and a later run that never reaches the docs is a new break whose
  ticket names 3745 as the fix that didn't hold; if not, nothing to do
  here (3745 records its run's verdict under this rule). Until 3745 is
  done, expect a run to file this break: its change is what makes an agent
  ask the docs first.

**Out (do not do):**
- Running the smoke test itself: the next release, or 3745's step 3,
  runs it.
- Changing 3745's milestone, or 2005's `blocked_by`: a run under the new
  rule files its breaks as §6 says.
- Hiding cargo's checkout from the agent: 3745's *Out* keeps the source
  readable.
- Changing the task's words or its other checks (`evals/tasks/box-pushing.ron`).

## Implementation steps

1. `eval/grade.rs`: a verdict can be skipped; `SH1003` from `Export`
   skips; `skipped` in the JSON and the text; the exit code. Tests with
   the fake runner the module's tests already use.
2. `SKILL.md`: §3 (two runs), §4 (one log a run, and its counts decide
   the docs break), §5 (no hand-made exception), §6 (the break rule).
3. `docs/releasing.md` step 3; the skill sync.

## Acceptance criteria

- [ ] `eval-grade` on a game whose `export linux` answers `SH1003`
      reports `Export linux` as skipped, exits 0 when every other check
      passed, and still exits 1 on any other `Export` failure (unit
      tests with the fake runner).
- [ ] The grade's JSON has a `skipped` count, and `91fefa9b.json`'s
      shape still reads (the old file isn't rewritten).
- [ ] The skill's §4 counts, for each run, the answered calls of each
      docs channel (the engine site's `llms.txt` or its pages, MCP
      `docs` or a Learn or skill resource, a `docs` run), and nothing
      else; §6 makes a run with none of them a break.
- [ ] The skill's §3 runs two sessions, or the log and the release's
      sign-off say why one.
- [ ] `docs/releasing.md` step 3 says both rules.
- [ ] `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `eval-grade`'s skipped `Export` and its exit code, and an
  `Export` that fails for another reason still failing.

## Completion notes
