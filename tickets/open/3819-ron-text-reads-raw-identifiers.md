---
id: "3819"
title: "The RON text reader reads a raw identifier (`r#steps`) as a field's name, not as a raw string"
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3819 — The RON text reader reads a raw identifier (`r#steps`) as a field's name, not as a raw string

## Context

`shuyi_assets::ron_text::parse` (`crates/assets/src/ron_text.rs`) reads an
`r` followed by `#` as the start of a raw string (`raw_string`, around line
583), and fails when no `"` follows. RON also has raw identifiers:
`(r#steps: [...])` is the field `steps`, and `ron` 0.12 hands serde
`steps`. So a file that `ron` reads, `ron_text` refuses:

- `sequence::parse` (2178) then keeps no step lines, and `check` reports
  that file's problems with no line, where the same file written `steps`
  gets them.
- `ron_text`'s edits (`set_field`, `append_to_list`, `apply`, `shuyi
  patch`) refuse the file.

CodeRabbit raised it on #922 (2178).

## Nick input

None.

## Scope

**In:**
- `ron_text`'s scanner reads `r#name` (an identifier after `r#`) as an
  identifier: a field's name (its text without `r#`, so `Node::field("steps")`
  finds `r#steps`), a struct's or a variant's name, a map key, or a bare
  value; and `r#"…"#` / `r"…"` as raw strings, as now.
- Tests: a struct field, a nested field and a named container written raw
  give the same tree as written plain; `sequence::parse` keeps the same
  lines for `(r#steps: [...])` as for `(steps: [...])`.

**Out (do not do):**
- writing raw identifiers in edits: an edit writes a field name as given.

**Estimated size:** about 120 lines (code 40, tests 80).

## Implementation steps

1. Read `ron_text.rs`'s scanner (`raw_string`, the identifier and field
   reading) and RON's grammar for raw identifiers.
2. Tell `r#` + identifier from `r#` + `"` and `r"`.
3. The tests (Scope).

## Acceptance criteria

- [ ] `ron_text::parse` reads `(r#steps: [Wait(0)])` and `.field("steps")`
      finds the list.
- [ ] Raw strings read as before.
- [ ] `sequence::parse` keeps a step's line under `r#steps`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cases of the acceptance criteria.
- Fuzz-style: `ron_text`'s existing property tests still pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
