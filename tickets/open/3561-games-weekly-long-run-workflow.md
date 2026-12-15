---
id: "3561"
title: "A game's weekly long run: a reusable long-run workflow and a long scenario in the templates, so a game's heap and sounds are checked over hours as the engine's are"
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

# 3561 — A game's weekly long run

## Context

3509 (done) gives the engine a weekly long run (`.github/workflows/long-run.yml`,
`bench --long`, `*.long.ron`). Its Out left "a reusable workflow for
games, as `playtest.yml` is", and no ticket took it. A game made by
`shuyi new` has no long run, so a leak in its own code (a cache per map,
a sound never released) reaches players first. Vitric's swarm reports
economy runaway, and the field soaks; Shuyi's games get nothing past a
playtest.

## Nick input

None.

## Scope

**In:**
- The `long-run.yml` workflow becomes callable (`workflow_call`) with
  inputs `working-directory`, `system-packages` and `timeout-minutes`,
  as `playtest.yml` has. The engine's own schedule calls it.
- The base template writes `.github/workflows/long-run.yml` (weekly and
  on demand, calling the engine's at the pinned commit) and
  `crates/game/long/title.long.ron` (an hour of the title and options
  screens).
- `docs/contract.md` (beside *The playtest in CI*) and `skills/shuyi-perf`.

**Out (do not do):**
- Pull-request long runs (3509's rule).

## Implementation steps

1. Read 3509's workflow and `bench --long`.
2. Make it callable; write the template files; run the template's gates
   by hand.

## Acceptance criteria

- [ ] A new blank game's `long-run.yml` validates with `actionlint`, and
      `cargo shuyi bench --long crates/game/long/title.long.ron` passes
      locally on it.
- [ ] zizmor passes on both workflows.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the template's `templates` CI job builds the new game
  with the files.

## Completion notes
