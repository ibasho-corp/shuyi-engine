---
id: "2175"
title: "An Arena<T> goes in a scene's data: every shuyi-core type with serde describes its shape, and Arena::dump says what the tools' dump is"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 2175 — An `Arena<T>` goes in a scene's data, and every shuyi-core type with serde describes its shape

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reading #823 (2170,
`shuyi_core::Arena<T>` and `Id<T>`, `crates/core/src/arena.rs`).

- **An arena can't go in a scene.** The contract's `scene` answer takes a
  game's data through `Scene::with_data<T: Serialize + JsonSchema>`
  (`crates/cli/src/contract/session.rs:94`). The template's tools give it
  the rules' state, with `shuyi-core/schema` turned on
  (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:76`,
  and `crates/rules/Cargo.toml.tmpl:20`). The `shuyi-stage-field` skill,
  step 4, now tells a game to keep its things in an `Arena<T>`, "a field
  of the state" (`skills/shuyi-stage-field/SKILL.md:84`). But
  `arena.rs` implements no `JsonSchema`, under `schema` or otherwise. So
  a state that holds an arena can't derive `JsonSchema`, and the game
  can't hand it to `with_data`. ADR-0189 §5 says the tools read "a
  stage's dump", and "an arena stage's dump is its serde form": that is
  the path this closes.
- **The class is wider than the arena.** A walk over `crates/core/src`
  for files that derive or implement serde and never name `JsonSchema`
  (`rg -l Serialize crates/core/src`, each file then searched for
  `JsonSchema`) finds, besides `arena.rs`: `timer.rs` (`Countdown`
  line 110, `Every` line 175), `history.rs` (`History`, line 26),
  `rng/bag.rs` (`Bag`, line 20), `ease.rs` (`Family`, `Ease`, `Repeat`,
  `Tween`: lines 157, 184, 434, 476), `tick.rs` (`SeatInput` line 72,
  `Run` line 323, and the record around them), `character.rs`
  (`CharacterId`, line 10), `story.rs` (`VarName`, `Value`,
  `StoryDecls`, `StoryState`: lines 49, 110, 276, 351),
  `story/expr.rs` (`Cmp`, `Expr`, `Test`: lines 23, 79, 401) and
  `toy.rs` (the engine's test toy, line 47). `SimRng` (`rng.rs:221`),
  `Fx`, `Angle` and the grid's types already derive it under `schema`.
  So a game whose state holds a `Countdown`, a `Tween`, a `Bag` or a
  `StoryState` can't use `with_data` either. No check notices: each type
  was added without it.
- **The last time:** no done ticket covers a missing `JsonSchema` in
  shuyi-core (`rg -l JsonSchema tickets/done`: 2111, 2133, 2126, 2129,
  2230, 2358, 2521, 2553, 2566 and 2582 each add schemas to their own
  types). This is the first fix of the class, so it leaves a guard.
- **Two names for "the dump".** `Arena::dump()` writes the live values,
  one line each (`arena.rs:307-319`), as ADR-0003 §4's "a text dump for
  tests and agents". ADR-0189 §5 uses "a stage's dump" for what the tools
  read, and for an arena that is its serde form, free slots and
  generations included ("an arena's free slot is a `generation` line like
  any other"). The module's doc, the book (*Rules as commands*,
  `site/content/learn/book/rules-as-commands.md:289`) and the skill call
  `dump()` "the dump" and never say the tools read something else. A
  reader of ADR-0189 who calls `dump()` gets no free slots.
- **An id in JSON.** `Id<T>` saves as one `u64`, the generation in the
  high 32 bits (ADR-0189 §3, shared with `shuyi-ecs`'s `Entity` and
  2705's `UnitId`). A reader that keeps JSON numbers as doubles
  (JavaScript's `JSON.parse`) gets the id wrong once its generation
  reaches 2^21. The free list reuses the last slot freed first, so a game
  that adds and removes one shot each step brings one slot there in about
  2,097,152 steps (under 10 hours at 60 steps a second, and sooner with
  more shots). The encoding stays, because saves and ADR-0189 §3 fix it.
  What changes is that the schema tells a reader to read it as a 64-bit
  integer.
- **The game:** pinned at `81ff016f`. `gh search code --repo
  ibasho-corp/visions-of-shuyi 'Arena'` finds only its copy of the skill
  pack and `Cargo.lock`. Every change here is additive, so the game moves
  nothing.

## Nick input

None.

## Scope

**In:**
- **`Arena<T>` and `Id<T>` implement `schemars::JsonSchema`** under
  shuyi-core's `schema` feature, written by hand as their serde is:
  - `Id<T>`: an integer, `format: "uint64"`, minimum 0, with a
    description: the generation in the high 32 bits and the index in the
    low 32, and that a reader keeps it as a 64-bit integer (a `BigInt` in
    JavaScript), not a double;
  - `Arena<T>` (`T: JsonSchema`): its saved form, an object with `slots`
    (each a `generation` and a `value` that is `T` or null) and `free`
    (slot indices).
  - A unit test checks each schema against the value's JSON, and that a
    state holding an `Arena` goes through `Scene::with_data` (in
    `shuyi-cli`'s tests, where `Scene` lives).
- **Every other public type of shuyi-core that derives or implements
  serde** derives or implements `JsonSchema` under `schema`, as `SimRng`
  does: the files the Context lists. A type that can't have a schema
  (a serializer, a type that only borrows) goes in the guard's allow list
  with why.
- **The guard:** a test in `crates/core/tests/` (feature `schema`) reads
  `crates/core/src/**/*.rs`. It fails on any `pub struct` or `pub enum`
  that has a serde derive or impl and neither a `JsonSchema` derive (in
  a `cfg_attr` too) nor an `impl … JsonSchema for` it, outside a short
  allow list in the test where each entry says why. It is checked to
  fail with `arena.rs`'s new impl taken out.
- **The words.** `Arena::dump`'s rustdoc, the module's doc
  (`arena.rs:21-22`), the book (`rules-as-commands.md:289`) and
  `skills/shuyi-stage-field/SKILL.md` step 4 say that `dump()` lists the
  live values for a test or a person, and that the stage's dump the tools
  read (ADR-0189 §5, the `scene` answer's data) is the arena's serde
  form, which keeps the free slots. The name `dump` stays: ADR-0003 §4
  and 2170 chose it, and renaming it would break code for nothing.
- New public items: none (trait impls). ADR-0039 has nothing to add.

**Out (do not do):**
- Changing `Id<T>`'s encoding, or writing 64-bit integers in the
  contract's JSON as strings. Saves and ADR-0189 §3 fix the encoding,
  `SimRng`'s `u64` state has the same limit in JSON, and both would be a
  new ADR.
- Schemas for crates other than shuyi-core.
- `Arena::insert_at` and scenes for the arena (2169, parked).

**Estimated size:** about 450 lines (code 180, tests 200, docs 70).

## Implementation steps

1. `crates/core/src/arena.rs`: the two `JsonSchema` impls under
   `#[cfg(feature = "schema")]`, with unit tests.
2. Each type the Context lists: `#[cfg_attr(feature = "schema",
   derive(schemars::JsonSchema))]`, or an impl by hand where its serde is
   by hand.
3. The guard test with its allow list.
4. A `shuyi-cli` test: a state of a struct holding an `Arena` and a
   `Countdown` goes through `Scene::with_data`, and its `shape` names both.
5. The words: the rustdoc, the book and the skill.

## Acceptance criteria

- [x] A state holding an `Arena<T>` goes through `Scene::with_data`
      (a test in `shuyi-cli`).
- [x] `Id<T>`'s schema is an integer of format `uint64` whose
      description names the encoding (a unit test).
- [x] **Guard:** the test over `crates/core/src` fails when a public
      serde type of shuyi-core has no `JsonSchema` and no allow-list
      entry. It is checked to fail with the arena's impl removed.
- [x] `Arena::dump`'s rustdoc, the module doc, the book and the
      `shuyi-stage-field` skill say what the tools' dump is.
- [x] `cargo xtask check-no-std` and the `thumbv7em-none-eabihf` build of
      shuyi-core pass, with `schema` off.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two schemas, each checked against a value's JSON.
- Integration: the guard over `crates/core/src`; `Scene::with_data` of a
  state holding an arena and a countdown.

## Completion notes

- `Id<T>` and `Arena<T>` implement `schemars::JsonSchema` by hand under
  `schema` (`crates/core/src/arena.rs`). `Id`'s is one definition for
  every `T` (`integer`, `format: uint64`, `minimum: 0`, a description of
  the encoding and of reading it as a 64-bit integer, a `BigInt` in
  JavaScript). `Arena<T>`'s is named `Arena_of_<T>`, an object of `slots`
  (`generation`, `value`: `T` or null) and `free`. Three unit tests
  (`arena/tests/schema.rs`) check them against values' JSON with a small
  checker of the keywords they use, including an id past 2^53 and a slot
  freed.
- Every other public serde type of shuyi-core derives `JsonSchema` under
  `schema`: the Context's list, plus what the guard found beside it
  (`story::Change`, `ActionId`, `TickInput`, `Move`, `TickRecord`, the
  toy's `Dot` and `DotEvent`). `Tween` and `History` take a
  `schemars(bound)`: `Tween`'s schema writes `ease`'s default, and
  `History`'s fields are `R` and `R::Command`. The private `SavedBag`
  derives it too, since `Bag` loads through it (`try_from`).
- The guard: `crates/core/tests/schemas.rs` reads `crates/core/src/**`
  and fails on a `pub struct` or `pub enum` with a serde derive or impl
  and no `JsonSchema` derive or impl. Its allow list holds one entry,
  `SaveHeader` (deserialize only, so no state given to `with_data` holds
  one), and the test fails on an entry that no longer needs it. Checked
  to fail, naming `arena.rs: Arena`, with the arena's impl taken out.
- `shuyi-cli`: `a_state_holding_an_arena_and_a_countdown_goes_in_a_scene_with_its_shape`
  puts a state of an arena, an id and a countdown through
  `Scene::with_data`; its data keeps the free slot and its shape names
  `Arena_of_At`, `Countdown` and `Id`.
- The words: `Arena::dump`'s rustdoc, the module's doc, the book
  (*Rules as commands*, *Many things at once*) and `shuyi-stage-field`
  step 4 say `dump()` lists the live values for a test or a person, and
  the tools' dump (the `scene` answer's data) is the serde form.
- shuyi-core's dev-dependency on itself turns `schema` on, so the schema
  tests run in every test build of the crate, the mutants' run too (it
  turns on no feature, and missed every mutant of the impls without it).
- Deviation: the guard isn't gated on the `schema` feature, as the
  ticket said: it reads text and needs nothing of it, so it runs in every
  test run of the crate.
- `cargo xtask check-no-std` and both `thumbv7em-none-eabihf` builds of
  shuyi-core (`--no-default-features`, and with `bots`) pass with `schema`
  off.
- The game: `gh search code --repo ibasho-corp/visions-of-shuyi 'Arena'`
  (the ticket's Context) finds no use; every change is a trait impl under
  a feature.

No break.

Guard: `every_public_serde_type_of_the_core_has_a_schema` (`crates/core/tests/schemas.rs`) fails on any public serde type of shuyi-core without a `JsonSchema`

Skills: `shuyi-stage-field` step 4 updated.

Follow-ups: none
