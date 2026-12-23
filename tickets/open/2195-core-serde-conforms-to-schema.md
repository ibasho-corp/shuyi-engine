---
id: "2195"
title: "Every shuyi-core serde type whose JSON shape is hand-written or set by attributes conforms to its own schema"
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

# 2195 — Every hand-shaped shuyi-core serde type conforms to its own schema

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

2175 made every `shuyi-core` type with serde describe its shape as a
JSON Schema, so a scene's data has a schema. Its guard checks that a
schema exists, not that it describes what serde writes. Where serde's
output is derived, the two agree by construction. Where it isn't, they
can drift: `Id<T>` serializes by hand as one `u64`
(`crates/core/src/arena.rs:155-159`), and `Id` and `Arena` write their
schemas by hand (`arena.rs:155-251`, tested in
`crates/core/src/arena/tests/schema.rs` by example). Other types shape
their JSON with serde attributes (`try_from`, `into`, `with`,
`transparent`, `tag`, `untagged`). The finder counted 9 such types.

A checker already exists: `conforms()`
(`crates/cli/tests/it/mcp.rs:770`) checks a value against the parts of
JSON Schema the contract uses. Its copy in
`crates/cli/src/contract/crash/tests.rs:208` is weaker (it ignores `enum`,
takes any number of fitting `oneOf` branches, and refuses a whole number
where the schema says `number`): don't copy that one. `shuyi-core` has
`proptest` as a dev-dependency.

No counterexample is known. This is preventive.

Amended 2026-12-22 (audit): the checker is taken from the stronger copy, or
from the one shared file if it exists.

## Nick input

None.

## Scope

**In:**
- `conforms` in a `shuyi-core` test helper: the shared file if there is
  one, else a copy.
- A proptest per hand-shaped type: its JSON conforms to its schema, and
  round-trips.
- A scan that ties every type with a manual impl or a shaping serde
  attribute to the list.

**Out (do not do):**
- Types whose serde and schema are both derived with no shaping
  attribute.
- Changing a schema unless the property fails (then the fix is in scope,
  as a bug, with a `Behaviour:` line).

## Implementation steps

1. If `crates/cli/src/schema_check.rs` exists (**Out**: writing it; 4564
   does), include it with `#[path]` under `#[cfg(test)]` and check that
   `cargo package -p shuyi-core` still builds. Else copy `conforms` from
   `crates/cli/tests/it/mcp.rs` into `crates/core/src/schema_tests.rs`
   (`#[cfg(test)]`). It covers `type`, `properties`, `required`,
   `additionalProperties`, `items`, `const`, `enum`, `oneOf`, and the
   number bounds the core's schemas use, added in that one place.
2. Find the types: every `impl Serialize`, `impl Deserialize` or
   `impl JsonSchema` written by hand in `crates/core/src`, and every type
   with `#[serde(try_from | into | with | transparent | tag | untagged)]`.
   List them in the test as `HAND_SHAPED`.
3. For each, a proptest over generated values (an `Arbitrary` or a
   strategy in the test): `conforms(&to_value(&v), &schema_for!(T))` is
   empty, and `from_value(to_value(v)) == v`.
4. A scan test: every type step 2 finds in the source is in
   `HAND_SHAPED`, naming the file and line of one that isn't.

## Acceptance criteria

- [ ] Each type in `HAND_SHAPED` has a passing conformance and
      round-trip property over 256 cases.
- [ ] Breaking `Id`'s hand-written schema (by hand) fails its property.
- [ ] Guard (AGENTS.md rule 14): the proptests plus the scan, which fails
      when a new hand-shaped type isn't listed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: conformance and round trip per hand-shaped type.
- Unit: the `HAND_SHAPED` scan.

## Completion notes

*(Filled in by the session that completes the ticket.)*
