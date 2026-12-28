---
id: "3547"
title: "The diff-mutation workflow is one a game calls: mutants.yml takes workflow_call inputs, as playtest.yml does"
type: infra
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3547 — The diff-mutation workflow is one a game calls

## Context

The redundancy sweep of 2026-11-28 found the mutation-testing pipeline
written twice:

- the engine's `.github/workflows/mutants.yml` (325 lines, plus
  `.github/mutants-diff.sh`);
- the game's `.github/workflows/mutants.yml` (500 lines, public
  repository).

The two share the job graph: `changes`, `plan`, `baseline`, `pr`,
`mutants-result`, `weekly-baseline` and `weekly`. 104 non-comment lines
match verbatim. The game adds `gate` and `save` jobs and an outcome
cache. The engine adds `adapters` and `weekly-adapters`.

Three open tickets each plan to change one of the copies:
- engine 2055: mutants looked at before the push, and a plain verdict
  after;
- game#0134: a shard logs its disk and memory;
- game#0155: the weekly full run finishes inside six hours.

Games already call engine workflows this way. The grid template's
`playtest.yml` calls
`ibasho-corp/shuyi-engine/.github/workflows/playtest.yml@{{engine_ref}}`. The
engine's `changes`, `compile-times`, `export`, `playtest` and
`sound-parity` workflows are `workflow_call`.

About 250 lines go across the two repositories. Engine 2055 and the
game's 0134 and 0155 then change one file.

Amended 2026-12-28 (game#1606, game#1609): a caller's baseline, order and warm
start.

## Nick input

None.

## Scope

**In:**
- **`mutants.yml` gains `workflow_call`**, keeping its own
  `pull_request` and `schedule` triggers. Its inputs:
  - the packages and features to mutate;
  - the system packages to install;
  - the proptest seed;
  - the outcome cache (on or off);
  - the gate job's command;
  - whether to save the results;
  - a command run before the mutants (a game's own step: which mutants are
    left, and the tests to try first, a mutant's own module's before the
    rest).

  The defaults are the engine's values.
- **Work not needed isn't done,** for a caller with the outcome cache on:
  - the baseline tests only the packages with mutants left to try, and the
    `gate` and `baseline` jobs are skipped when none are left;
  - the shards start from the build the baseline made (4267, done, makes
    one build a shard);
  - a mutant caught before is still known when lines above it moved: the
    cache's key holds the function's name and the mutation, and its text,
    never a line number.
- **The game's `gate`, `save` and outcome-cache jobs** become inputs, or
  jobs that run when their input is set.
- **The engine's `adapters` jobs** run only when `adapters: true` (the
  engine's own call).
- **The caller pins by commit**, as `playtest.yml` does. A game's call
  goes in the template only if the template has mutation testing
  today; otherwise its docs say how to add the call.
- **Either order with 2055:** if 2055 is done, keep its verdict step
  in the called workflow. If not, 2055 writes it there (its clause says
  so).
- **Either order with 3553:** if 3553 is done, the engine's
  `mutants.yml` has no weekly jobs and no `schedule` trigger, so a game's
  own weekly full run comes in behind an input; if not, keep the weekly
  jobs as they are, and 3553 deletes them.
- **The game's adoption is game#1425.**

**From 3593 (done):** `mutants.yml` already has `workflow_call` with a
`code` input, and the engine's pull-request run is `ci.yml`'s call (no
`pull_request` trigger of its own, no `changes` job): add the inputs
beside `code`, keep the engine's run as CI's call (not a `pull_request`
trigger, as the **In** above says), and a game's call gives `code` or
leaves it empty to run. The PR's check is `mutants / mutants (diff)`.

**Out (do not do):**
- Changing what is mutated, or the engine's thresholds.
- The game's own workflow file: game#1425 replaces it with a call.

**Estimated size:** about 750 lines (workflow and its script 400, tests
of the inputs and the cache's key 180, docs 170).

## Implementation steps

1. Read the game's `mutants.yml` (public repository) and list its jobs
   and steps that the engine's lacks.
2. Add the `workflow_call` inputs, and move the game's extra jobs in
   behind inputs.
3. Keep the engine's own run equal: run it on this PR, and compare the
   job list and the mutants' counts with the last run on `main`.
4. Document the call in the `shuyi-test` skill and the CI guide.

## Acceptance criteria

- [ ] The engine's `mutants` run on this PR has the same jobs and
      finds the same mutants as the last run on `main`.
- [ ] zizmor passes on the changed workflow.
- [ ] With the cache on, a run whose mutants were all caught before skips
      its baseline and gate, and passes; adding a blank line above a caught
      mutant doesn't bring it back, and changing its function does.
- [ ] A test caller in the workflow lint (or a fixture repository)
      calls it with the game's inputs and passes the action lint.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The workflow lint's checks on the inputs.
- Unit: the cache's key, on a moved and on a changed function.
- The engine's own run on the PR is the integration test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
