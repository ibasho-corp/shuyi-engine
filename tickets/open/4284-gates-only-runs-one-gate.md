---
id: "4284"
title: "`cargo xtask gates --only <gate>` runs one gate, and the skill's no-std and modules blocks go"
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

# 4284 — `cargo xtask gates --only <gate>` runs one gate

## Context

From the audit of 2026-12-22. CI runs the full gates, and the `run-gates`
skill says to run one gate alone to reproduce a CI failure. No option does
that: `gates` takes `--base`, `--fast`, `--list` and `--wip`
(`crates/xtask/src/gates.rs:763-792`). So an agent copies the gate's
commands out of `reference/code.md`.

Those commands are kept by hand in three places: `GATES` (`gates.rs:371`),
the job in `.github/workflows/ci.yml`, and `reference/code.md`. The no-std
gate is 12 commands and the modules gate 11, each written three times, and
they have drifted. `code.md:187` builds `shuyi-assets` with `sfx` and `:189`
builds `shuyi-ui` with `raster`. CI and `GATES` use `sfx,corners,parts` and
`raster,parts` (`ci.yml:1694` and `:1698`, `gates.rs:590` and `:592`). An
agent reproducing a failure of those parts from the skill sees it pass.

CI's jobs keep their own lines. Running a gate there through `gates --only`
would build the full xtask, engine and all, in jobs that 4270 frees from it
(50 to 108 s a job by its measures). 3560's test ties each job's lines to
`GATES`, so what is left by hand is the skill's copy, which goes here.

## Nick input

None.

## Scope

**In:**
- **`--only <gate>`**, by the gate's name in the summary, may be given more
  than once. It runs each named gate's steps, whatever the diff. An unknown
  name fails and lists the names. A gate CI alone runs fails with its
  reason. With `--fast`, `--list`, `--wip` or `--base` it is refused.
- It needs no `origin/main` and reads no diff, doesn't compress or trim
  `target/`, and prints the failure's hint and reference as a full run
  does. A gate whose steps hold `{pr-branch}` gets it from the branch, as
  today.
- **`code.md`:** the two blocks go, and the prose says `cargo xtask gates
  --only no-std` and `--only modules`. The other references name `--only`
  where they list a gate's commands alone.

**Out (do not do):**
- `ci.yml`: which jobs build xtask, and where `check-no-std` and
  `check-modules` run (4270 does it).
- The test that ties each gate's steps to its job, and the other gates'
  drift (wasm, site, templates, the `tickets` job): 3560.
- Moving the runner into Shuyi Crew (`D-2026-12-30.1`) and running gates at the same time (4209).
- Reading a gate's steps from `ci.yml`: a job's container, its matrix and
  its env don't fit a local run.

**Estimated size:** about 280 lines (code 100, tests 120, docs 60).

## Implementation steps

1. `Options`: `only: Vec<String>`, and the refusals. `usage.txt` and the
   module doc.
2. Split `run`: the named gates go through `run_gate` with their outcome
   printed, and no `Header`.
3. The skill's files, then `pwsh -File scripts/sync-agent-skills.ps1
   -Check`.

## Acceptance criteria

- [ ] `cargo xtask gates --only no-std` runs every step of the gate on a
      tree with no diff, and `--only nope` lists the names.
- [ ] A gate CI alone runs, and `--only` beside `--fast`, are refused, each
      with why (tests).
- [ ] The skill holds no copy of the no-std and modules commands: `grep -c
      thumbv7em` finds only the `target add` line in `code.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`gates.rs`): the options; a run of two named fake gates, the first
  failing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
