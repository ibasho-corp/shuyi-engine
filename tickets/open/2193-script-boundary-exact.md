---
id: "2193"
title: "Make the script boundary exact: refuse view integers Rhai truncates, and make Value's Display re-parse as Rhai"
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

# 2193 — Make the script boundary exact

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

- **View integers.** `Script::view` (`crates/script/src/lib.rs:210-212`)
  is `rhai::serde::to_dynamic(view)` with no range guard. Rhai 1.27's
  `serialize_i128` checks only the upper bound before `v as INT`.
  **The counterexample:** a view with an `i128` field of `i128::MIN`
  reaches the script as a different `i64` (the finder read the code), a
  silently wrong number. In the build this crate uses (`no_float`, no
  `decimal`), Rhai 1.27 already refuses floats, and a `u64`, `u128` or
  `i128` above `i64::MAX` (its `src/serde/ser.rs:157-277`). Only an `i128`
  below `i64::MIN` is cut.
- **Display.** `Value`'s `Display` (`crates/script/src/value.rs:121-128`)
  claims "the script's own form" but writes `Text` as `{text:?}`, Rust's
  `Debug` escaping. **The counterexample:** `Value::Text("\0".into())`
  prints `"\0"`, and Rust's `\u{…}` escapes don't parse in Rhai.

The impact is narrow today: views with `i128` fields are rare, and
nothing outside `crates/script` reads `Value`'s `Display` yet. 2144 plans
to build trace lines on it.

Amended 2026-12-22 (audit): only an `i128` below `i64::MIN` needs a new
check; the other refusals are Rhai's and are kept by tests.

## Nick input

None.

## Scope

**In:**
- `Script::view` refuses an `i128` below `i64::MIN` with
  `ErrorKind::View`. The cases Rhai refuses already are kept as tests, so
  a Rhai bump or a feature that brings floats back fails them.
- `Value::Text` and map keys printed with Rhai's escapes.
- **Either order with 2189:** if 2189 is done, put the range check in
  the same pass that walks the view; if not, write it as its own
  pre-pass (2189 then joins them).
- **Either order with 2144:** if 2144 is done, its trace lines already
  print through `Value`'s `Display`: check one trace with a control
  character; if not, nothing to do (2144 prints through the fixed
  `Display`).

**Out (do not do):**
- Anything upstream in Rhai (`AGENTS.md` rule 12).
- Changing which views are allowed beyond the integer range and floats.

## Implementation steps

1. In `crates/script/src/lib.rs`, before `to_dynamic`, serialize the
   view through a small checking `Serializer` (or a pre-pass) that
   refuses a `serialize_i128` below `i64::MIN` with `ErrorKind::View`.
2. In `crates/script/src/value.rs`, write `Text` and map keys with
   Rhai's escapes: `\t`, `\n`, `\r`, `\\`, `\"`, and `\uXXXX` or
   `\UXXXXXXXX` for other control characters.
3. Add the proptests below in the crate's tests.

## Acceptance criteria

- [ ] A view with `i128::MIN`, `i128::MAX`, `u128::MAX` or `u64::MAX`
      gives `Err` with `ErrorKind::View`; `i64::MIN` and `i64::MAX`
      reach the script unchanged; a view with a float gives
      `ErrorKind::View` (fixed tests).
- [ ] A proptest over `i128` and `u128` edge values gives `Ok` with the
      same number or `Err(View)`, never another number (the guard,
      `AGENTS.md` rule 14).
- [ ] A proptest over all `char`s: compiling `value.to_string()` as Rhai
      and running it gives back the same `Value`.
- [ ] The completion notes have a `Behaviour:` line for the new refusal
      and a `Guard:` line naming both proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-script`'s clippy and tests pass locally.

## Tests required

- Unit: the edge integers above; `Value::Text("\0")` round-trips.
- Property: integer edges (generator: `any::<i128>()` and `any::<u128>()`
  mixed with the edges); `Display` round trip (generator: `Value` trees
  with arbitrary `String`s; fixed inputs: `"\0"`, `"\u{7f}"`, `"\""`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
