---
id: "3465"
title: "`BasicTools` for a game with a stage: its scene, events, seed, tick replay and one-bit look given as functions, so a short-path game writes no `GameTools`"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3465 — `BasicTools` for a game with a stage

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
A game on the short path hands itself to the engine's tools with
`BasicTools` (`crates/cli/src/basic.rs`), which gives `frame-png`,
`lang-status`, `check`, the controls, `bake` and a session. As soon as the
game has a stage, it writes all of `GameTools` instead:
`examples/snake/src/tools.rs` is 171 code lines, of which only
`StageData` (28, what the scene's data holds) is the game's. The rest:

- `OPTIONS` and `seed_of` (17): a `--seed` for the first run;
- `Tools` and `impl Tools` (31): a Harness with the seed set in the game's
  own part, and the one-bit skin read from `palette.ron` and
  `palette@onebit.ron`;
- `scene` (7), `events` (4), `session_of` (7): a `Headless` session with
  the stage's scene and events (`with_scene`, `with_events`,
  `crates/cli/src/contract/session.rs`);
- `impl GameTools` (57): five methods that only call `BasicTools`'s
  (`lang`, `check`, `font_atlas`, `controls`, `bake`), and `replay`, a
  `TickRecord` read and played with `replay::ticks` from a first state
  built from the game's part and the record's seed;
- `lines` (4), the errors as `check` prints them.

ADR-0036 says a game grows by adding a part, not by writing all of
`GameTools` for one method. 2558 (open) gives `BasicTools` a game's own
formats for `import`, in the same spirit.

## Nick input

None.

## Scope

**In:**
- Builder methods on `BasicTools<A, T>`, each optional, each a function of
  the game's types:
  - the scene of a stage screen `S` (`h.screen::<S>()`), its map's text
    and its data (`Scene::new(..).with_data(..)`), with the error "no run
    is open" when `S` isn't on the stack;
  - the events of the stage `S`, each as its `Debug` text unless given;
  - a `--seed N` option that sets the game's part's seed (a function
    `fn(&mut T, u64)`), for `frame-png`, `run` and `scene`;
  - `replay` of a `TickRecord`: a function from the game's part and the
    record's seed to the first state, and the outcome's text, played with
    `replay::ticks`;
  - the one-bit look: the pattern map's file beside `palette.ron`
    (`palette@onebit.ron` by default), the same on every one-bit target.
- `examples/snake/src/tools.rs` becomes the builder and `StageData`
  (about 45 code lines, from 171); `examples/tools.rs` is the `blank`
  template's again.
- The `blank` template's generated `stages::tools()` and its docs say how
  a stage adds these.

**Either order with 2558:** if 2558 is done, keep its game formats on the
builder beside these; if not, nothing to do (2558 adds its formats to
`BasicTools` beside whatever builder methods it has then).

**Out (do not do):**
- `playtest` and bots for a tick game (2787's **Out**).
- The grid template's part's own `GameTools` (a turn game with a bot):
  its tools stay, until a ticket moves turn games' replay and playtest
  here too.

**Estimated size:** about 1,000 lines (code 450, tests 350, docs 200).

**Split:** past 1,000 lines, split off the tick replay and the one-bit
look into a new ticket.

## Implementation steps

1. The builder methods, each with a test through the contract
   (`crates/cli` tests that drive `GameTools`).
2. Snake moved onto them; its `tests/it/tools.rs`, `contract.rs` and
   `playthrough.rs` pass unchanged, and `cargo shuyi replay
   tests/records/seed-1.ron` still replays.
3. The template's docs and the `shuyi-tools` skill (if one writes
   `GameTools` by hand for a stage) follow.

## Acceptance criteria

- [x] `examples/snake` has no `impl GameTools`.
- [x] `cargo shuyi scene --json`, `replay`, `frame-png --seed 2` and
      `check --target playdate` on snake answer as before (its tests).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit or contract tests of each builder method, its absence included
  (`replay` without one is unsupported, as today).
- Snake's own tests, unchanged.

## Completion notes

What was done:

- `BasicTools<A, T>` (`crates/cli/src/basic.rs`) has a builder, each
  method optional and a function of the game's types:
  - `with_scene::<S, D>(kind, fn(&S) -> (String, D))`: the scene of the
    stage screen `S` (its name, `kind`, the map's text and the data, with
    its shape), the error "no run is open (the top screen is `…`)" while
    no `S` is on the stack;
  - `with_events::<S, E: Debug>(fn(&S) -> &[E])`, each event as its
    `Debug` text, or `with_events_in_words(fn(&S) -> Vec<String>)`;
  - `with_seed(fn(&mut T, u64))`: `--seed N` for `frame-png`, `run` and
    `scene`, set in the game's part before its first screen opens, and
    `harness_seeded(seed)` for tests;
  - `with_replay(first: fn(&T, u64) -> Result<S, String>, outcome: fn(&S)
    -> Option<O: Debug>)`: a `TickRecord` read from RON and played with
    `replay::ticks`;
  - `with_one_bit()` (`palette@onebit.ron`, `basic::PATTERN_MAP`) and
    `with_one_bit_from(file)`: the same skin on every one-bit target.
  - `scene_of(h)` and `events_of(h)` answer what a session would, for a
    game's tests.
  Without them the tools answer as before: no option, no scene, no
  events, `replay` unsupported (`SH3001`), no one-bit look. Five contract
  tests in `crates/cli/src/basic/tests.rs` drive each through
  `GameTools` and the contract's `scene`, with and without.
- `examples/snake/src/tools.rs` is `tools()`, `tools_of(game)` (the
  builder) and `StageData`: 52 code lines, from 171, and no `impl
  GameTools`. `cargo shuyi replay tests/records/seed-1.ron`, `scene
  --json`, `frame-png --seed 2` and `check --target playdate` answer as
  before; `tests/golden.rs` replays the record to its golden hashes.
- The template's generated `stages::tools()` says what a stage adds with
  the builder; its `AGENTS.md`, `docs/contract.md`, the book's *Tools for
  agents*, and the skills `shuyi-new-game` and `shuyi-stage-field` say
  the same. `tools/imports.ron` no longer lets snake's tools name the
  palette, one-bit and input modules it no longer names.

Deviations:

- The builder's methods are `with_…` (as `Headless::with_scene`), not
  the ticket's bare names: an inherent `replay` or `one_bit` on
  `BasicTools` shadows the `GameTools` method of the same name, and
  `tools().replay(&record)` stopped compiling in snake's golden test.
- Its functions are `fn` pointers (closures that capture nothing), kept
  in `Arc`s with `Send + Sync + UnwindSafe + RefUnwindSafe`, so
  `BasicTools` stays as sendable and unwind-safe as before (the `api`
  job's auto-trait checks). `BasicTools`' `Debug` is written by hand.
- Snake's `tests/it/tools.rs`, `main.rs` and `golden.rs` changed where
  they named what moved to the engine (`snake::tools::Tools`, `seed_of`,
  `events`, `lines`): the six tests of `tools.rs` keep their names and
  assertions through `tools()`, `tools_of`, `harness_seeded`,
  `events_of` and `lang`. `contract.rs` and `playthrough.rs` are
  unchanged.
- "`examples/tools.rs` is the `blank` template's again": snake has no
  `stages` module, so its tool program is the template's shape (one
  call, `snake::tools::tools()`), not its text.
- `--seed`'s help is the engine's: "seed the game's luck with N (the
  game's own seed if not given)", where snake's said "(1 by default)".

Behaviour: shuyi-cli: `BasicTools`' `Debug` text lists which of the builder's parts it has beside its game.
Book: `site/content/learn/book/tools-for-agents.md` says what a stage adds with the builder.
Skills: `shuyi-new-game` and `shuyi-stage-field` name the builder for a stage's tools and replay.
No break: the builder, `harness_seeded`, `scene_of`, `events_of` and `basic::PATTERN_MAP` are additions; `gh search code --repo Zafnok/visions-of-shuyi 'BasicTools'` finds only the game's copies of the skill pack.
Guides: none, the builder adds no direction, module or move.
Templates: none, the template's format and the composer's rules are unchanged: only the doc comment of the generated `stages::tools()` grew (`plans.golden` blessed for it and the base's `AGENTS.md`).

Follow-ups: none
