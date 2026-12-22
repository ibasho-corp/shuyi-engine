---
id: "3489"
title: "The agent-evolve skill: agent runs mined for what the engine or its docs should own, and a table of the words agents used checked against the docs search in CI"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4071"]
nick_input: none
completed:
---

# 3489 — The agent-evolve skill and discovery cases

## Context

ForgeAX has a `forgeax-engine-evolve` skill (`docs/research/2924-agentic-engines.md` (Part 3, the field) §2). It mines real
game-development traces (agent conversations, repeated failures, costly workarounds) to decide
what the engine owns, fixes it, and "walks the consumer discovery path". That means replaying
the request on the current engine and recording where each concept first became visible.
VibeGame's `self-evolve` skill distils accepted projects.

Shuyi files tickets from single runs: 3459's step 6 at each release, and 3432's step 7 per
round. Nothing reads across runs, so a miss seen once in each of four runs is four separate
judgments. Nothing tests that the docs search finds what agents actually ask for:
- 4071 (a blocker) starts the table `evals/discovery.ron` with about 60 plain phrases and its
  test, none of them taken from a run;
- `site/data/how-do-i.toml` is hand-written.

## Nick input

None. It reads only runs that exist in the repository or in CI artifacts of this repository.
Telemetry from users' agents is not planned: 3497's report is local.

## Scope

**In:**
- **`.claude/skills/agent-evolve/SKILL.md`**, an engine-development skill synced with
  `pwsh -File scripts/sync-agent-skills.ps1`. Its procedure:
  1. **Gather** the runs since the last report:
     - `evals/smoke/*.md` (3459);
     - the eval's results (2525): `results.json` on the `eval-results` branch, and the
       projects of the `eval-project-*` artifacts, fetched by artifact id (the transcripts
       never leave the runner, 2525);
     - the benchmark's `evals/bench/results/` (3432, 3433);
     - the rows of the game's `docs/engine/friction.md`.
  2. **Extract** each miss: a wrong guess, a failed command with its code, a read of the
     engine's source because the docs didn't say, a repeated command after a failure. Use
     3432's stream rules if they exist.
  3. **Cluster** the misses by the concept missed, and count the runs each was seen in.
  4. **Walk the discovery path** for each cluster: run `cargo shuyi docs` with the agent's own
     words, and record the rank of the page that answers it (or "not found"). A cluster whose
     runs recorded no words of the agent's (a summary log, as 3459's first) gets its query and
     rank marked "unavailable" in the report (step 6 lists them), keeps its fallback cases until
     a run supplies words, and is never given words inferred or made up.
  5. **Decide** the owner of each cluster:
     - an engine change (a ticket);
     - a docs change (an alias, a `how-do-i.toml` row, a skill line: a ticket or a direct
       docs PR under the docs map's rules);
     - a common-mistake entry;
     - nothing, with why.
  6. **Report** in `evals/evolve/<date>.md`: the clusters, their counts, the ranks, and the
     tickets filed.
- **`evals/discovery.ron`, extended.** 4071 made it, with its test in `shuyi-cli`: use that test,
  and add no second check. Each case is `(words, expect, seen)`.
  - `words` are an agent's words, copied from a run.
  - `expect` is the page or chunk that answers it (its file and heading).
  - `seen` is the run it came from.
  - The skill adds a case for each cluster's words. 4071's test fails a case whose expected
    chunk isn't in the top 3, so a docs change that hides a concept again fails.
  - At least 10 cases from runs are added. 3459's first log, `evals/smoke/91fefa9b.md`, says what the
    agent looked for in the engine's source (its *Read the engine's source* table, 23 calls),
    but not in the agent's own words, and the transcript isn't in the repository: cases from
    it are fallback data, marked `seen: "smoke-91fefa9b-summary"`, as
    `site/data/how-do-i.toml`'s rows (marked `seen: "how-do-i"`) are for the rest. A report
    replaces a cluster's fallback cases with words from runs once that cluster has them (a
    smoke log that quotes the agent's queries counts as one); a cluster still without words
    keeps its fallback cases (step 4).
- **Common mistakes:**
  - **Either order with 3487:** if 3487 is done, step 5's entries go into
    `docs/agent-mistakes.ron`; if not, the report lists them, and 3487 seeds from it.
- The release checklist: `docs/releasing.md` gets one line saying that the skill runs before a
  release, after the smoke test: beside *Before a release*'s step 3, the smoke test (3459,
  done).
- The docs map gets a row for `evals/evolve/`, and the skill is added
  to the skills table.

**Out (do not do):**
- Running paid agents: 2525.
- Changing the docs search's ranking (ADR-0154, amended by 4071): a case that fails is fixed by the docs or by
  an alias, and a ranking change is its own ticket.
- Publishing transcripts.

**Estimated size:** about 350 lines (tests 50, docs and data 300).

## Implementation steps

1. Write the skill and sync it; `-Check` the loaders.
2. Read 4071's test over `evals/discovery.ron`, and add the cases from runs.
3. Run the skill once on what exists, and commit `evals/evolve/<date>.md` and
   its tickets.
4. Update the docs map and `docs/releasing.md`, then `run-gates`.

## Acceptance criteria

- [ ] `.claude/skills/agent-evolve/SKILL.md` exists, and `sync-agent-skills.ps1 -Check`
      passes.
- [ ] At least 10 cases with a run as `seen` are in `evals/discovery.ron`, and 4071's test
      passes over them.
- [ ] The first report is committed, with each cluster's owner and the tickets it filed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- 4071's test over the new cases.
- The skill's first run.

## Completion notes

*(Filled in by the session that completes the ticket.)*
