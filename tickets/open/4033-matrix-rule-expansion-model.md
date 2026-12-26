---
id: "4033"
title: "check-pins refuses a matrix include that brings back an excluded value by only some of its keys, and one string masker goes"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4033 — check-pins refuses a partial include that brings back an excluded value

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3928 found a matrix `include` in CI that added back what its `exclude`
dropped, and added a rule to check-pins (`crates/xtask/src/pins/matrix.rs`,
`check` at line 18). The rule is syntactic: it refuses only when an
include repeats every key of an excluded entry (line 69).

A false negative, reasoned from GitHub's documented rule and not run:
`{target: [a, b], os: [x]}` with `exclude: [{target: b, os: x}]` and
`include: [{target: b}]`. After the exclude, one leg is left,
`{target: a, os: x}`. The include would overwrite `target`'s original
value on it, so GitHub adds it as a new leg, `{target: b}`. That brings
back a `b` leg, and `check` passes. The leg carries no `os`, so whether
it re-runs the dropped job depends on how the job reads the missing
key; the counterexample is real at the matrix level.

One workflow has an `exclude` today (`ci.yml`'s `export`, line 463), so a
short rule that refuses a little too much is enough. A model of GitHub's
whole expansion, which this ticket first planned, isn't worth its code.

Two maskers of quoted strings do the same job:
`crates/xtask/src/workflows.rs:468` (`mask_strings`) and
`matrix.rs:148` (`unquoted`).

## Nick input

None.

## Scope

**In:**
- `check` refuses an `include` entry that agrees with an excluded entry
  on every key the two share, at least one, even when it leaves some of
  the excluded entry's keys out. It refuses it too when a leg with that
  value is left: the message says to write the legs as whole lists, as
  `ci.yml`'s `test` job does.
- `unquoted` deleted, its caller reading `mask_strings`.

**Out (do not do):**
- Changing CI's workflows, unless the fixed rule refuses one of them
  (then fix that workflow in the same PR).
- A model of GitHub's matrix expansion, or a property test of one.
- check-workflows' `needs` rule, which has no known fault.

## Implementation steps

1. In `matrix.rs`, compare the entry with each dropped one on the keys
   both have, in place of `drop.iter().all(…)` at line 69. An
   entry that shares no key passes, as today.
2. Keep as example tests: 3928's `ci.yml` matrix, the counterexample
   above, and an entry that shares a key with another value (it passes).
3. Delete `unquoted`, call `mask_strings` from `dropped`, and move its
   test's cases (a `''` inside a string, a context's name inside one).

## Acceptance criteria

- [ ] The counterexample above is refused, naming the include.
- [ ] 3928's matrix keeps its result, and the repository's workflows
      pass.
- [ ] One string masker is left, and about 20 lines are gone.
- [ ] Guard (AGENTS.md rule 14): the example tests above, over the one
      rule every workflow's matrix goes through.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the example tests of step 2, and the masker's cases of step 3.

## Completion notes

*(Filled in by the session that completes the ticket.)*
