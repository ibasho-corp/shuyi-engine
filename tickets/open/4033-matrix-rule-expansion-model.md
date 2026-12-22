---
id: "4033"
title: "check-pins' matrix rule matches a model of GitHub's matrix expansion: an include that brings back a dropped leg is refused, and one string masker goes"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4033 — check-pins' matrix rule matches a model of GitHub's matrix expansion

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

Two maskers of quoted strings do the same job:
`crates/xtask/src/workflows.rs:414` (`mask_strings`) and
`matrix.rs:148` (`unquoted`).

## Nick input

None.

## Scope

**In:**
- `proptest` as an `xtask` dev-dependency, if it isn't there yet.
- `expand(matrix)`: GitHub's expansion, written from its docs.
- A property tying `check` to the model, and the fix of the rule.
- A property that the two maskers agree, then one of them deleted.

**Out (do not do):**
- Changing CI's workflows, unless the fixed rule refuses one of them
  (then fix that workflow in the same PR).
- check-workflows' `needs` rule (4036).

## Implementation steps

1. Add `proptest` to `crates/xtask/Cargo.toml`'s `[dev-dependencies]`
   if it isn't there.
2. In `matrix.rs`, write `expand(matrix) -> Vec<Leg>` following GitHub's
   documented order: the product of the keys, minus each `exclude`, then
   each `include` added to every leg it doesn't overwrite an original
   value of, or as a new leg when it overwrites on every leg.
3. Generator: 1..3 keys with 1..3 values, 0..3 excludes, 0..3 includes
   with partial keys. Property: `check` refuses if and only if the
   legs of `expand` differ from the legs of an expansion that applies the
   includes before the excludes (an include brings back what was
   excluded).
4. Fix `check` to compute the answer from `expand` instead of the key
   comparison at line 69.
5. Keep as fixed cases: 3928's `ci.yml` matrix; the counterexample above.
6. A property that `mask_strings` and `unquoted` give the same output on
   generated expressions with quotes and escapes; then delete one and
   call the other from both places.

## Acceptance criteria

- [ ] The counterexample above is refused, naming the include.
- [ ] The expansion property holds over 1,024 cases, and fails on today's
      rule (checked before the fix).
- [ ] 3928's matrix keeps its result, and the repository's workflows
      pass.
- [ ] One string masker is left, and about 20 lines are gone.
- [ ] Guard (AGENTS.md rule 14): the expansion-model property.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the expansion model (step 3); the masker agreement (step 6).
- Unit: the fixed cases.

## Completion notes

*(Filled in by the session that completes the ticket.)*
