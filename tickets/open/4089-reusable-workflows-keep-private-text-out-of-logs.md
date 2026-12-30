---
id: "4089"
title: "The engine's workflows that check out a game's private files keep their text out of its public logs"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3784"]
nick_input: none
completed:
---

# 4089 — The engine's workflows keep a game's private text out of its logs

## Context

3784 (ADR-0282) withholds the output of the gates the template's
`ci.yml` runs with the private files checked out. The engine's reusable
workflows a game calls check them out too, and print what their commands
print to the game's public log: `.github/workflows/playtest.yml` (the
bots' run, by default `cargo shuyi playtest --every-stage --brief`),
`mutants.yml` (the tests under each mutant) and `export.yml`
(`cargo shuyi export`, which the template holds a copy of).

## Nick input

None.

## Scope

**In:**
- Read what each of the three prints when it fails, and when it passes,
  with the private files checked out; withhold what quotes them, naming
  only what failed, as `scripts/gate.sh` does (ADR-0282). `playtest.yml`
  and `mutants.yml` run a command the game gives: what they write to the
  step summary and upload counts too.
- A guard over every workflow of the engine's and the template's that
  checks the files out, beside `no_gate_prints_the_private_files`.

**Out (do not do):**
- `ci.yml`'s gates: 3784's, done.
- Artifacts and caches: ADR-0130's, done.

## Implementation steps

1. Run each on a private-files game with a marker file, and list what
   holds the marker.
2. Withhold it, and widen the guard.

## Acceptance criteria

- [ ] A marker in a private file reaches no log or step summary of the three workflows, failing or passing.
- [ ] A new step in one of them that prints fails the guard.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated, or the completion notes have a `Skills:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: a marker run over each workflow's command.

## Completion notes
