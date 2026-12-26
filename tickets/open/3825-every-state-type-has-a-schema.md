---
id: "3825"
title: "Every public serde type a game's state can hold has a schema, `shuyi-ecs` included"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3825 — Every public serde type a game's state can hold has a schema

## Context

Found by the retro of PRs #838–#941 (2026-12-14). Checked on `main` at
18d91cffd.

A game hands its state to the tools' `scene` answer through
`Scene::with_data<T: Serialize + JsonSchema>`
(`crates/cli/src/contract/session.rs:94`, [ADR-0084](../../docs/adr/0084-one-description-of-a-games-types.md)
§8). One type in that state without a `JsonSchema` keeps the whole state
out: the game can't call it.

**This was fixed before, for one crate.** 2175 (#842) found the problem in
`shuyi-core` and fixed it there: every public serde type of the core
derives `JsonSchema` under its `schema` feature, and its guard,
`every_public_serde_type_of_the_core_has_a_schema`
(`crates/core/tests/schemas.rs`), reads `crates/core/src` only
(`schemas.rs:179`, `CARGO_MANIFEST_DIR` joined with `src`). The fix
covered one instance of the class, so the next crate went round it:

- `shuyi_ecs::Entity` (#907, ADR-0189), the id a game's components and
  resources hold, has a hand-written `Serialize` and `Deserialize`
  (`crates/ecs/src/entity.rs:26-29,70-80`, a `u64`), no `JsonSchema`,
  and `shuyi-ecs` has no `schemars` and no `schema` feature
  (`crates/ecs/Cargo.toml`). So a game whose state holds an `Entity`
  can't hand its state to `scene`.
- The other simulation crates have the same gap (a grep of their `src`,
  to be confirmed by the check this ticket writes): `shuyi-net`'s
  lockstep types (`Seat`, `Hello`, `Played<C>`, `Roll`, `Secret`,
  `Commitment`, `Message<C>` in `crates/net/src/lockstep.rs` and
  `lockstep/`), `shuyi-procgen`'s `Noise` and `NoiseKind`
  (`crates/procgen/src/noise.rs:165,191`), `shuyi-script`'s `Value`
  (`crates/script/src/value.rs:26`), and `shuyi-server`'s `ProxyHeader`
  (`crates/server/src/config.rs:237`, `Deserialize` only).
- The umbrella crate's `schema` feature turns on `shuyi-core`'s,
  `shuyi-ui`'s and `shuyi-platform`'s only (`crates/shuyi/Cargo.toml:38`).

The class is every crate whose types a game's simulation state holds.
[`tools/layers.ron`](../../tools/layers.ron) already names them: an entry
with `floats: false` is "a simulation" (ADR-0002 §2, the file's own
comment), read by `cargo xtask check-layers` through
`crates/xtask/src/layers.rs` (`CrateRule::floats`). On this commit they
are `shuyi-core`, `shuyi-alloc-count`, `shuyi-script`, `shuyi-net`,
`shuyi-server`, `shuyi-ecs`, `shuyi-procgen` and `shuyi-sound`. So the
guard reads its crates from there, and a new simulation crate is checked
the day its line is added.

Prior art for a type read through `#[serde(try_from = …)]` (`Roll`,
`Noise`): the core's `Grid<T>` derives `JsonSchema` beside
`#[serde(try_from = "RawGrid<T>")]` (`crates/core/src/grid.rs:238-241`),
with `schemars` 1.2.3 (`Cargo.lock`).

The game doesn't use `shuyi-ecs`, `shuyi-net`, `shuyi-procgen` or
`shuyi-script` today (`gh search code --repo ibasho-corp/visions-of-shuyi
shuyi_ecs`, nothing; pinned at engine `670e4f93`), and nothing here is a
break: a feature and derives are added.

## Nick input

None.

## Scope

**In:**
- **The guard, over the class:** `cargo xtask check-schemas`. It reads
  `tools/layers.ron` with `layers.rs`' loader (`parse_layers(text)`,
  `crates/xtask/src/layers.rs:147`, which also lets its test hand it a
  text; each crate's folder from `cargo metadata`'s `manifest_path`, as
  `check-layers` reads it) and checks every crate whose entry has
  `floats: false`, with the scanner of
  `crates/core/tests/schemas.rs` moved to `crates/xtask/src/schemas.rs`
  (its own test, `the_check_sees_a_derive_a_hand_impl_and_their_absence`,
  moves with it). Its allow-list names `crate::Type` and why, and starts
  with the core's `SaveHeader` line; a line whose type now has a schema,
  or is gone, fails, as now. The scanner moves unchanged (`pub struct`
  and `pub enum` only, `tests.rs` and `tests/` skipped); a case another
  crate needs that it misses is added with a case in its test. A failure
  names each type, its file, and the three ways out the core's test
  names now, with the crate's name for `shuyi-core`. It is a fast gate in
  `crates/xtask/src/gates.rs` (`Fast::Yes`, job `checks`, beside
  `imports` and `lint copy`). `crates/core/tests/schemas.rs` is deleted.
- **Each type it finds** in `shuyi-ecs`, `shuyi-net`, `shuyi-procgen`,
  `shuyi-script` and `shuyi-server` gets a schema under a `schema`
  feature of its crate (`schema = ["dep:schemars"]`, `schemars` optional
  from the workspace, as `crates/core/Cargo.toml:34,41` has it), or an
  allow-list line saying why a game's state never holds it:
  - `Entity`: a hand `impl JsonSchema` under `#[cfg(feature = "schema")]`
    giving `u64`'s schema, as its serde writes a `u64`;
  - a derived type: `#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]`;
    a type read through `try_from` as `Grid<T>` does;
  - a type a game's state can't hold (a config read from a server's
    file, such as `ProxyHeader`, which has no `Serialize`): an allow-list
    line. `shuyi-server` gets allow-list lines only, and no `schema`
    feature: the umbrella has no edge to it, and its types are its
    config's.
  A crate whose types hold a core type (`Played<C>` holds a `StateHash`)
  has its `schema` feature turn on `shuyi-core/schema` too.
- Each crate given a `schema` feature: `"schemars"` in its
  `tools/layers.ron` `outside` list where it is `Only([…])`; `schema` in
  its `[package.metadata.docs.rs] features` and its `API_CRATES` entry
  (`crates/xtask/src/api.rs`), which ticket 2872's test holds equal; and
  `<crate>?/schema` in the umbrella's `schema` feature, as its `std`
  feature names `shuyi-procgen?/std` (`crates/shuyi/Cargo.toml:3,38`).
  **Either order with 4721:** if 4721 is done, the docs.rs list is the only
  one to edit; if not, edit the `API_CRATES` entry too.

**Out (do not do):**
- Crates with `floats: true` (`shuyi-assets`, `shuyi-ui`, the backends,
  the tools): their types are files, views and tools, not a simulation's
  state. `shuyi-assets`' kinds get their schemas from 2515.
- Changing how any type serializes.
- A schema for the world's dump as a whole (`World::dump`): it is RON
  text of registered components (ADR-0189), not a serde type.

**Estimated size:** about 900 lines (code 550, of which about 250 the
scanner moved; tests 250; docs 100).

## Implementation steps

1. Read `crates/core/tests/schemas.rs`, `crates/xtask/src/layers.rs`
   (how `tools/layers.ron` is loaded) and a fast gate in
   `crates/xtask/src/gates.rs` (`imports`).
2. Move the scanner to `crates/xtask/src/schemas.rs`, run it over every
   `floats: false` crate's `src`, and wire `check-schemas` in
   `crates/xtask/src/main.rs` and the gate list (and the gate-list tests
   in `gates.rs` that name the fast gates). Run it: its list is the work
   of step 3.
3. For each type listed: the schema, or the allow-list line, as the
   Scope says.
4. The `Cargo.toml` features, `tools/layers.ron`, docs.rs metadata,
   `API_CRATES` and the umbrella's `schema` feature.
5. Docs: `docs/contract.md`'s `scene` (what a game's state needs for
   `with_data`: every type in it with a schema, under the umbrella's
   `schema` feature), and a comment on each new `schema` feature in its
   `Cargo.toml`, as the umbrella's says its own
   (`crates/shuyi/Cargo.toml:35-37`).

## Acceptance criteria

- [ ] `cargo xtask check-schemas` checks every crate `tools/layers.ron`
      marks `floats: false`, and passes on this branch.
- [ ] A test of the check: a crate source with a public serde type and no
      schema fails it; the same with an allow-list line passes; a
      `floats: false` crate added to a layers text is read.
- [ ] `schemars::schema_for!(shuyi_ecs::Entity)` is an integer schema,
      under `shuyi-ecs`' `schema` feature (a test in `crates/ecs`).
- [ ] A state holding an `Entity`, a `Seat` and a `Noise` serializes into
      a scene's data through `Scene::with_data` (a test in `crates/cli`,
      with `shuyi-ecs`, `shuyi-net` and `shuyi-procgen` as its
      dev-dependencies).
- [ ] `crates/core/tests/schemas.rs` is gone, and the check runs in
      `cargo xtask gates --fast`.
- [ ] `cargo xtask check-layers` passes with the new `schemars` lines.
- [ ] The completion notes' `Guard:` line names `cargo xtask
      check-schemas`, and say that 2175's guard read one crate.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the scanner's test, moved; the check over a layers text and
  sources in a temporary folder (the cases above); `Entity`'s schema.
- Integration: the `with_data` test above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
