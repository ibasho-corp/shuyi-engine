---
id: "2189"
title: "Bound every recursion a script can drive: refuse deep returned values and cap call_depth and expression_depth"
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

# 2189 — Bound every recursion a script can drive

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`crates/script/src/error.rs:1` promises that a `ScriptError` is "always a
value, never a panic". A stack overflow is worse than a panic: it aborts
the process, and nothing can catch it. A script reaches one three ways:

- `Script::read` (`crates/script/src/lib.rs:215-217`) hands the returned
  `Dynamic` straight to `rhai::serde::from_dynamic`, which recurses once
  per nesting level. Nothing bounds the depth first. The default
  `list_items` is `1_024` (`crates/script/src/limits.rs:43`), which lets a
  script build a list nested about 1,000 deep.
- `Limits::apply` (`limits.rs:55-59`) passes `call_depth` and
  `expression_depth` to Rhai with only `.max(1)`. Both fields are public,
  so a game can set `usize::MAX`, and no ceiling holds on a small stack.
- Rhai's own functions recurse over nested values while a script runs.
  `==` and `!=` on a list or a map call themselves for each item
  (`array_basic.rs:2251-2320`, `map_basic.rs:214-265` of rhai 1.27.0), and
  `contains` and `index_of` call `==`. `to_string`, `to_debug` and a
  value inside a backtick string print each item the same way
  (`string_basic.rs:239-291`). Each level is a call through
  `call_native_fn_raw`. None of `Limits` stops them: `call_depth` counts
  script functions only, `expression_depth` is checked when a script
  compiles, and `list_items` lets a list nest about 1,000 deep. This is
  read from the code; the depth that overflows isn't measured.

**The counterexample:** under the default `Limits`, a script that
returns a list nested 1,000 deep, read on a thread with a 2 MB stack,
killed the finder's scratch process with `STATUS_STACK_OVERFLOW`. The
1 MB case and the release-profile thresholds were not measured, so the
ceiling below is measured as part of this work. wasm32 and the Windows
main thread both have 1 MB.

2145 (hot-reloaded scripts), 2102 (rules from scripts) and 2156 (ECS
script systems) all build on this sandbox, and none of them covers stack
depth. Any player mod reaches this once they ship. `docs/formats.md`
(*Untrusted files*) promises that a script never overflows the stack.

Amended 2026-12-22 (audit): comparing and printing nested values are bounded by functions of ours, since no limit of Rhai's covers them.

## Nick input

None.

## Scope

**In:**
- A new `Limits::value_depth` (default 64) checked on every value that
  crosses the boundary, in `Script::read` and `Script::view`. `Limits` is
  `#[non_exhaustive]`, so the field is additive (ADR-0039).
- A new `Limit::ValueDepth`, also additive (`Limit` is
  `#[non_exhaustive]`).
- Our own `==`, `!=`, `to_string` and `to_debug` for lists and maps,
  registered on the engine in place of Rhai's. They walk a value with an
  explicit stack, and within `value_depth` they answer as Rhai's do. Past
  it, a comparison fails with `Limit::ValueDepth`, and printing writes
  `...` for what lies deeper. Printing can't fail there: in a backtick
  string Rhai takes any error of `to_string` for a missing function and
  prints the value itself, recursing (`string_basic.rs:98-105`).
- `call_depth` and `expression_depth` clamped to a measured ceiling.
- The crashing scripts kept as fuzz regressions.
- **Either order with 2193:** if 2193 is done, its view range check is a
  pre-pass over the view: walk depth in the same pass; if not, write the
  depth walk alone (2193 joins its check to it).

**Out (do not do):**
- Running scripts on a bigger stack or a separate thread (it hides the
  bound, and wasm32 has no threads).
- A change upstream in Rhai (`AGENTS.md` rule 12).

## Implementation steps

1. In `crates/script/src/lib.rs`, add a private `fn depth(value:
   &Dynamic, max: usize) -> Result<(), ScriptError>` that walks arrays
   and maps with an explicit stack (no recursion) and fails past `max`
   with `ErrorKind::Limit(Limit::ValueDepth)`. Call it in `Script::read`
   before `from_dynamic`, and in `Script::view` on the `Dynamic` that
   `to_dynamic` built.
2. In `crates/script/src/limits.rs`, add `pub value_depth: usize`
   (default 64) and document it.
3. Measure the deepest `call_depth` and `expression_depth` that run in
   the debug profile on a thread spawned with a 1 MB stack (a test with
   `std::thread::Builder::stack_size`). Set `CALL_DEPTH_CEILING` and
   `EXPRESSION_DEPTH_CEILING` at about half of each, clamp in
   `Limits::apply` (`.clamp(1, CEILING)`), and write the ceilings in the
   fields' docs.
4. Reproduce the overflow of `==` and of `to_string` on a list nested
   1,000 deep, on a 1 MB thread in debug, and note the depth it takes.
   Then list every function of the six registered packages
   (`packages()`, `lib.rs`, from 4322) that reaches `call_native_fn_raw`,
   and register ours for those that recurse, with
   `Engine::register_fn`: a function on the engine is found before a
   package's. Check that `contains`, `index_of` and backtick strings reach
   ours. Keep Rhai's answers: in a list, two items of different types are
   unequal, and two of one type with no `==` are an error.
   `ScriptError::from_eval` (`error.rs:72`) turns the refusal into
   `Limit::ValueDepth`.
5. Building, cloning and dropping a list nested 1,000 deep recurse too,
   with smaller frames. Test them on the 1 MB thread at the default
   `list_items`; if they overflow, lower what `list_items` lets nest, and
   say how in the notes.
6. Add the nested-list script, a deep-recursion script and one script each
   for `==` and `to_string` under
   `crates/script/tests/fuzz-regressions/`, replayed by `cargo test`.

## Acceptance criteria

- [ ] A script returning a list nested `value_depth + 1` deep gives
      `Err` with `Limit::ValueDepth`, on a 1 MB thread in debug.
- [ ] `let a = []; let b = []; for i in 0..1000 { a = [a]; b = [b]; } a ==
      b` gives `Err` with `Limit::ValueDepth` on a 1 MB thread in debug,
      never an abort. So do `!=`, `contains` and `index_of` on such lists,
      and on lists and maps nested in turn. `to_string`, `to_debug` and a
      backtick string of them give a text that ends its nesting in `...`.
- [ ] On values within `value_depth`, our `==` and `to_string` answer as
      Rhai's do (property test against an engine without ours).
- [ ] Each depth limit run at its cap and one past it on a 1 MB thread
      in debug gives `Ok` and `Err(Limit)`, never an abort (the guard,
      `AGENTS.md` rule 14).
- [ ] `Limits { call_depth: usize::MAX, .. }` is clamped to the ceiling,
      tested.
- [ ] The crashing scripts are kept fuzz regressions and pass.
- [ ] The completion notes have a `Behaviour:` line for the clamp and the
      new refusal, and a `Guard:` line naming the 1 MB tests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-script`'s clippy and tests pass locally.

## Tests required

- Unit: each limit at its cap and one past, on a 1 MB thread; the
  `usize::MAX` clamp.
- Property: arbitrary nested lists and maps up to depth 200 either read
  and compare, or fail with `Limit::ValueDepth`, and always print; ours
  against Rhai's within the depth.
- Fuzz: the kept regressions in `crates/script/tests/fuzz-regressions/`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
