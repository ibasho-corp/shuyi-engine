---
id: "4609"
title: "A panic the game's own code caused points at the game's line, not at the engine's"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/ctx.rs", "crates/platform/src/harness.rs", "crates/platform/src/harness/pointer.rs", "crates/ecs/src/world.rs", "crates/core/src/story.rs"]
---

# 4609 — A panic points at the game's line

## Context

Found by the audit of 2026-12-22, by reading the code.

Many of the engine's functions panic on a mistake of their caller and say
so under `# Panics`. The panic's place is the engine's own line, which the
author of a game can't edit:

- `ctx.text("menu.begin")`: `crates/ui/src/ctx.rs:1075`;
- `h.keys("Entre")` in a game's test: `crates/platform/src/harness.rs:492`;
- a component never registered: `crates/ecs/src/world.rs:221`;
- a bad story variable name: `crates/core/src/story.rs:326`.

Rust's `#[track_caller]` gives a panic the caller's line. A search of
`crates/` finds it in four files; the only function a game calls that has
it is `assert_session` (`harness/kept.rs:23`).

The messages name the bad key, chord or type, so today the line costs a
text search, or a second run with `RUST_BACKTRACE`. That is an estimate,
not a measurement. It is about to matter more: `replay::caught`
(`crates/cli/src/contract/replay.rs:263`) keeps `info.location()`, `replay`
and `verify` answer it, and the open tickets on panics (4070, 4078) put it
into the answers of the other operations.

No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:** `#[track_caller]` on each function below and on every private
function between it and the panic. The attribute doesn't pass through a
closure, so `unwrap_or_else(|e| panic!(…))` there becomes a `match` or a
`let … else`.

- **`Ctx`** (`ctx.rs`): `text`, `text_with`, `text_with_keys`,
  `text_styled`, `text_styled_with_keys`, `label`, `label_styled`. Their
  check is a `debug_assert!`, so the attribute is
  `#[cfg_attr(debug_assertions, track_caller)]`: a release build has no
  such panic and must not pay for it.
- **`Harness`**: `keys`, `pad`, `hold`, `hold_pad`, `wait`, `steps`
  (`harness.rs`), `hold_at`, `click_holding` and `click_text`
  (`harness/pointer.rs`), with `parse`, `parse_button`, `advance`,
  `play_planned` and `play_planned_each`.
- **`World`** (`world.rs`): `register`, `register_resource`, `spawn`,
  `insert`, `remove`, `contains`, `get`, `get_mut`, `insert_resource`,
  `remove_resource`, `resource`, `resource_mut`, `get_resource` and
  `query`, with `place`, `column`, `column_mut`, `slot_mut`,
  `resource_place`, `resource_entry`, `Resource::inserted`
  (`resource.rs:62`), the trait method `Bundle::insert_into`, and the
  borrows of `query.rs`.
- **`StoryDecls`**: `bool`, `int`, `text`, with `with`.

No signature and no message changes. A `Behaviour:` line says that these
panics' places move.

**Out (do not do):**
- A panic that comes later than the call: a deferred ECS command, a query
  a schedule makes, a cue checked at the frame's end (4082 does that one).
- A text key given to an engine widget (a menu row's label): the widget
  calls `Ctx::label`, so the place is still the engine's.
- A panic that is the engine's own fault.
- An xtask check that each `# Panics` has the attribute: some of those are
  the engine's own bugs, so it would need a list. The tests below hold the
  families.

## Implementation steps

1. Write the tests first, one for each family, and see them fail.
2. `StoryDecls`, then `Harness`, then `Ctx`.
3. `World`. Its calls are the hot ones: the attribute adds a hidden
   argument to a call that isn't inlined. The repository has no benchmark
   of the ECS, so measure with a loop in a scratch crate: 1,000,000 calls
   of `get` and of `get_mut` in release, median of 5 runs, before and
   after. If either is more than 5 % slower, put the panics behind
   `#[cold]` functions and measure again, or give `World` the
   `debug_assertions` form.
4. For `Ctx`, compare a game's frames before and after: `shuyi bench`
   counts instructions on Linux (`crates/cli/src/bench.rs`), in a profile
   with debug assertions on. Write the numbers in the notes.

## Acceptance criteria

- [ ] Guard: for each function listed, a test catches its panic and finds
      the test's own file and line in the panic's place. Each family is a
      table, so a function added without its row is seen in review.
- [ ] A release build of `Ctx::text` has no caller argument (the
      attribute is under `debug_assertions`).
- [ ] The completion notes have the ECS numbers before and after, and the
      frame's instruction counts, each with how it was measured.
- [ ] `shuyi-core` and `shuyi-ecs` still build with no `std`.
- [ ] The completion notes have the `Behaviour:` and `Guard:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the four tables of places, one in each crate. A panic hook is the
  process's, so read the place from a hook that keeps it by thread, as
  `replay::quiet` does.
- The existing `should_panic` tests pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
