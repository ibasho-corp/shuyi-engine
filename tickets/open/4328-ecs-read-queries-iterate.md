---
id: "4328"
title: "A read-only ECS query is a plain iterator: `for`, `find`, `any` and `single` work, a search stops at its match, and entities are read while it iterates"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2005"]
nick_input: none
completed:
---

# 4328 — A read-only ECS query is a plain iterator

> **For 0.2.0** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.8): work on the ECS starts once 0.1.0 is out.

## Context

Found twice, independently, by the audit of 2026-12-22, and checked in the
code. `shuyi_ecs::Query` (`crates/ecs/src/query.rs:392-450`) offers
`for_each`, `get`, `get_many_mut` and `count`, all on `&mut self`, for
`Query<&Pos>` as for `Query<&mut Pos>`. So a system that only reads:

- **can't stop early.** `for_each`'s closure returns nothing, so finding
  the player among 10,000 entities visits all of them;
- **can't read a second entity while it walks.** `for_each` holds the
  query mutably, so comparing pairs of one query needs a `Vec` first;
- **writes `find`, `any`, `min_by_key`, `sum` and `collect` by hand**, with
  a variable the closure captures, as the crate's own tests do
  (`crates/ecs/src/tests.rs:44-48`).

People and agents who know Bevy write `for pos in &query` or
`query.single()` first, and get a compile error.

The reason given is that "an iterator can't lend `&mut` across two columns
without `unsafe`" (`query.rs:404`, `crates/ecs/README.md:26-29`,
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§2, line 150). That holds for a `&mut T` fetch alone. A `&T` fetch's state
is `(&Column<T>, Ref<Vec<T>>)` (`query.rs:75`): a shared borrow of it lends
`&T`s for as long as it lives, in safe code. The same goes for `Option<&T>`,
`Has<T>`, `Entity` and tuples of them.

Bevy's `for (mut a, b) in &mut query` still won't compile: this is the read
half only.

## Nick input

None.

## Scope

**In:**
- `pub trait ReadFetch: Fetch`, with one hidden method
  `read<'a>(state: &'a Self::State<'_>, entity, ticks) -> Option<Self::Item<'a>>`,
  implemented for `&T`, `Option<&T>`, `Has<T>`, `Entity` and tuples through
  the existing macro, and never for `&mut T`.
- On `Query<'_, Q, F>`, each bounded on the method (`where Q: ReadFetch`),
  so the compiler's error names the bound:
  - `iter(&self) -> QueryIter<'_, Q, F>`, and `IntoIterator for &Query`;
  - `get(&self, entity)`, shared, so it works inside a loop over `iter`;
  - `single(&self) -> Result<Q::Item<'_>, SingleError>`: `None` or
    `Several`, `#[non_exhaustive]` (ADR-0039).
- `get_mut(&mut self, entity)` for any fetch: today's `get`, renamed as in
  Bevy. A read query's `get` keeps compiling, and a `&mut` fetch's call
  site changes its name: one `Breaking:` line with its migration block.
- `Option<&mut T>` as a fetch, beside `Option<&T>`: the one fetch missing
  from the set.
- The README, `Query`'s doc and an ADR amending ADR-0189 §2 (the
  `write-adr` skill): reads iterate, `&mut` fetches keep `for_each`, and
  why.
- **Either order with 4341:** if 4341 is done, `read` takes the driver's
  place as `Fetch::fetch` does, and `QueryIter` hands it on; if not,
  nothing to do (4341 adds the place to `read` too).

**Out (do not do):**
- An iterator for `&mut T`: `for_each` stays.
- Every pair of a query, `iter_combinations` (2153 does it).
- The book's chapter and the module's skill (2108 does it).
- Running a query on several threads (4256 does it).

## Implementation steps

1. Add `ReadFetch` in `crates/ecs/src/query.rs`. Where a type implements
   it, let `Fetch::fetch` call `read`, so each lookup is written once.
2. Add `QueryIter`: the filter's and the fetch's states by shared borrow,
   the ticks, and the walk, a private enum of the two cases `for_each`
   has: the driver's dense slice, or the world's live entities. Pick the
   driver with `shorter`, as `for_each` does (`query.rs:407`), so the
   iteration order rule covers both. Give it a `size_hint` whose upper
   bound is what is left of the driver.
3. Add `iter`, `IntoIterator`, `get`, `single` and `SingleError`; rename
   the old `get` to `get_mut`; add `Option<&mut T>`.
4. Mark `ReadFetch` with `#[diagnostic::on_unimplemented]`: "a query that
   changes `{Self}` is visited with `for_each`: `iter` reads only". Add a
   fixture for it to `crates/xtask/compile-messages/`, and `shuyi-ecs` to
   that command's package if it isn't there.
5. Rewrite the crate's own tests that collect by `for_each` on a read
   query with `iter`, keeping at least one of each walk on `for_each`.
6. The docs, the ADR, `tools/exhaustive.ron` if `cargo xtask api` asks.

## Acceptance criteria

- [ ] Over random worlds (spawns, despawns, inserts, removes) and each
      fetch and filter of the crate, `iter` gives the items `for_each`
      gives, in its order (property test).
- [ ] `query.iter().find(…)` whose first entity matches looks up one
      entity of 1,000, by a test-only count of `Column::place` calls.
- [ ] Two nested loops over one `Query<(Entity, &A)>`, and `query.get(id)`
      inside a loop over it, compile and give every ordered pair.
- [ ] `for x in &query` compiles in a system's body.
- [ ] `single` gives the one match, `SingleError::None` for none and
      `SingleError::Several` for two.
- [ ] `iter` on a query of `&mut A` doesn't compile, and the message says
      `for_each` (`cargo xtask compile-messages`).
- [ ] A world held by a read query's iterator still refuses a `&mut` query
      of that column at run time, as today.
- [ ] The pinned hash and every existing test pass unchanged, but for the
      renamed call.
- [ ] A `Breaking:` line and a `migration` block name `Query::get` on a
      `&mut` fetch.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-ecs`'s clippy and tests pass locally.

## Tests required

- Unit: early stop, nested reads, `single`'s three answers,
  `Option<&mut T>` present and absent.
- Property: `iter` against `for_each`.
- Compile message: the `&mut` fixture.

## Completion notes

*(Filled in by the session that completes the ticket.)*
