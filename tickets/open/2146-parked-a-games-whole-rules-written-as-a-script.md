---
id: "2146"
title: "A game's whole rules can be a script: ScriptedTurnRules and ScriptedTickSim adapters in shuyi-script"
type: feature
milestone: "Engine: scripting"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2193"]
nick_input: none
completed:
---

# 2146 — A game's whole rules can be a script

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): scripting moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

`shuyi-script` (ticket 2101, done;
[ADR-0093](../../docs/adr/0093-scripted-rules-rhai-integer-only-with-no-clock-no-luck-no-files-and-limits-views-in-and-values-out-by-serde.md))
runs Rhai, integers only, with no clock, no luck, no files and limits on
every run. A game's Rust rules call a script with a serde view and read
the values it returns (`Runtime::call`, `Runtime::run` in
`crates/script/src/lib.rs`). That is a hook a Rust programmer cuts. The
script can't be the rules themselves:

- `crates/script/README.md`, *What it is not for*: "The game's own
  rules. Write those in Rust, in the game's rules crate."
- `docs/modules.md`, *Scripted rules*: "None by default: a game's rules
  are Rust."
- `docs/research/2916-code-pad.md` (about line 181) names the gap: "rules
  a game writes as a script: a `TurnRules` whose `check` and `apply` call
  the script's functions … Neither exists."
- No open ticket plans it: `grep -rn "TurnRules.*script\|ScriptedTurn\|ScriptedTick" tickets/open`
  finds nothing.

Godot (GDScript), Defold and LÖVE (Lua) and GameMaker (GML) let someone
who writes no systems language make gameplay. Here the only path is
Rust. Visual scripting (1135, parked) compiles graphs to scripts, and
today those scripts have no standard place to be a game's rules.

The engine's two rules traits are in `shuyi-core`:

- `TurnRules` (`crates/core/src/turn.rs`): `check`, `apply`,
  `legal_commands`, `outcome`, with types `Command`, `Event`, `Error`,
  `Outcome`. `History` (replay, rewind, saving a game in progress), the
  bots (`Bot`, `Sides`) and lockstep are written against it.
- `TickSim` (`crates/core/src/tick.rs`): `step(&mut self, &TickInput) ->
  Vec<Event>` and `hash`. The audit called it "TickRules"; the trait is
  `TickSim`, so the adapter is `ScriptedTickSim`.

This ticket adds an adapter for each, so a game's rules crate can be a
few lines of Rust (the types and the file) and a script. The state stays
a Rust value, so saves, `state_hash`, replays and lockstep work as for
any Rust rules. A script still changes nothing directly: it returns the
new state and the events as values (ADR-0093's views in, values out),
and the adapter applies them all or nothing.

Sending a whole state, not a small view, meets three things a hook never
did (read from `crates/script/src/` and the rhai 1.27.0 source, not run):

- **Sizes are totals.** Rhai adds up every map entry, list item and
  string byte nested in a value it builds (`eval/data_check.rs`,
  `eval/expr.rs`'s `Expr::Map`), and `apply` returns the state inside a
  map literal. With `Limits::default()` (256 entries, 1,024 items, 4,096
  bytes) 43 units of 6 fields (258 entries) or a 64 × 64 grid (4,096
  items) are refused. A game can raise the limits, since it makes the
  `Runtime`; today it would find out in the middle of play.
- **A `u64` above `i64::MAX` doesn't convert.** `SimRng` holds two `u64`s
  and its `state` takes the whole range, so a state with one in it fails
  on about half its values. 2193 makes that error name the field.
- **Each call converts the whole state.** One step of `bots::play`
  (`crates/core/src/bots.rs`, `play_loop`) calls `outcome`, `turn`,
  `side_to_move`, `legal_commands` and `apply`, and `apply` reads the
  state back: about six conversions.

Found by the blind-spot audit of 2026-11-23 (scripting, hot reload and
modding). Nick kept script-written rules after the first release, at
tier 2 (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0 is for*).

Amended 2026-12-22 (audit): `new` checks that the first state fits the
limits and survives the trip through Rhai, the cost is measured on a big
state too, where Rhai's bytecode VM is timed beside it, and the bots that
need `Determinize` are out.

## Nick input

None. Nick answered the product question on 2026-12-01.

## Scope

**In:**
- `shuyi_script::rules::ScriptedTurnRules<S, C, Ev, E, O>`: implements
  `shuyi_core::TurnRules` by calling the script's functions `check`,
  `apply`, `legal_commands` and `outcome` with `#{ state, command }` as
  the view. `S` is the game's state type (`Serialize +
  DeserializeOwned + Clone`), the others its command, event, error and
  outcome types (`Serialize + DeserializeOwned`).
- `ScriptedTurnRules` also implements `shuyi_core::bots::Sides` when the
  script defines `side_to_move` and `turn`, so `bots::play` runs over it
  with the bots that need no `Determinize` (a further type parameter for
  the side, `Copy + Eq + Debug + DeserializeOwned`).
- `shuyi_script::rules::ScriptedTickSim<S, Ev>`: implements
  `shuyi_core::TickSim` by calling `step` with `#{ state, input }`;
  `hash` is `state_hash` of `S`.
- The call shape, written in the new ADR and the README: `apply` returns
  `#{ state: <new state>, events: [...] }` or `#{ refused: <error> }`;
  `check` returns `()` or `#{ refused: <error> }`; `legal_commands` a
  list; `outcome` `()` or a value; `step` `#{ state, events }`.
- A script that fails (a compile error is caught at `new`; a run error, a
  limit, or a value that doesn't read) changes nothing:
  - `TurnRules::Error` is `Refusal<E>`: `Refused(E)` (the script
    refused) or `Script(ScriptError)` (the script failed).
  - `TickSim::Event` is `TickEvent<Ev>`: `Game(Ev)` or
    `Failed(ScriptError)`. The state stays as it was, so the step is
    still deterministic.
  - `legal_commands` and `outcome` have no error in their signatures:
    a failure gives an empty list and `None`, and `last_error()` holds
    the error. Such a game looks stuck or finished, so the README tells
    a host and its tests to read `last_error()`. The ADR records this.
- `new(runtime: Rc<Runtime>, script: Script, state: S)` gives the adapter
  or a `RulesError` (`#[non_exhaustive]`: `MissingFunction`,
  `Script(ScriptError)`, `NotTheSame`, `TooBig { limit, count, most }`). It:
  - checks that the script defines each function it needs
    (`Script::has_function`) and names the missing one in its error.
    `Runtime` isn't `Send`, and the bots need `Clone`, so the adapters
    share the runtime by `Rc`;
  - converts the state to a script value and back, and fails when it
    doesn't convert (`Script`) or the copy's `state_hash` differs
    (`NotTheSame`);
  - counts that value's list items, map entries and text bytes, nested
    ones included, and fails with `TooBig` when one is over the
    runtime's limit. `Runtime` keeps its `Limits` for this. A state that
    grows past a limit later fails its call with `ErrorKind::Limit`, as
    any script does.
- `Limits::text_bytes`'s doc says "A string's bytes": it is the total
  over every string in one value. Fix it, and say in `list_items` and
  `map_entries` that a whole-state view needs them raised.
- The new edge `shuyi-script` → `shuyi-core` in `tools/layers.ron`
  (today its `engine` list is empty).
- An example, `examples/scripted-game/`: a small turn game whose rules
  are one `.rhai` file and a 30-line Rust crate of types, with a replay
  test through `History`, a bot game through `bots::play`, and a
  `frame-png` picture.
- A new ADR (the `write-adr` skill) that amends ADR-0093 §6: the call
  shape, the error mapping and the cost. It decides from step 7's
  numbers whether the adapter keeps the converted state between calls.
  If it does, it builds the kept value again from `S` after each `apply`:
  a map field the script added and `S` doesn't have would otherwise live
  on in the copy and be missing from saves, hashes and replays.
- Docs: `crates/script/README.md` (*What it is not for* loses "the
  game's own rules"; a section shows both adapters), `docs/modules.md`
  (*Scripted rules*), and the book's scripting chapter if there is one.
- New public types are `#[non_exhaustive]` where they may grow
  (ADR-0039): `Refusal`, `TickEvent` and `RulesError` are; the two
  adapters are structs with private fields.

**Out (do not do):**
- Luck inside a script. ADR-0093 gives scripts no random numbers, and
  this ticket keeps that. A scripted game that needs luck keeps a seed in
  its state, small enough for an `i64`, and draws in the script with
  integer maths. It can't keep a `SimRng` there (Context), and its draws
  aren't a `SimRng`'s. The README shows such a generator.
- `Determinize`, so `Rollout` and `TurnPlan` don't run over the adapter:
  they need the luck and the hidden things redrawn, which only the
  script could do.
- Scripts attached to scene entities or ECS systems (2221, 2107). That
  is a later ticket, written once this one shows the shape.
- A script as an asset kind that hot reloads: that is 2145. The adapters
  take a compiled `Script`, so a reload builds a new adapter from the
  same state.
- Helper functions a game registers, and imports between scripts: that
  is 2144.
- Visual scripting (1135, parked): its graphs may compile to the
  functions this ticket calls, which its ADR decides.
- 2102's example (one scripted rule inside Rust rules) stays as it is.
- Any change to `TurnRules` or `TickSim` themselves.
- Making the operation limit hold through closures (4322 does it).
- Switching the runtime to Rhai's bytecode VM: step 7 only times it.

**For the game:** additive. Nothing in the game must change, and no pin
bump follows.

**Estimated size:** about 1,950 lines (code 560, tests 680, example 400,
docs and ADR 310).

**Split:** past 900 lines, split off `ScriptedTickSim`, its tests and its
README section (steps 4 and part of 7) into a new ticket.

## Implementation steps

1. Add `shuyi-core` to `shuyi-script`'s dependencies (no default
   features beyond what `TurnRules`, `TickSim` and `state_hash` need), and
   its row in `tools/layers.ron`. Run `cargo xtask check-layers`.
2. `crates/script/src/rules.rs`: the view types sent in (`TurnView<'a, S,
   C>`, `StepView<'a, S>`) and the value types read back (`Applied<S,
   Ev, E>`, `Checked<E>`, `Stepped<S, Ev>`), all serde, private.
3. `ScriptedTurnRules`: `new` (the four functions, the trip there and
   back, the sizes, in one private function step 4 shares), `state()`,
   `last_error()`, and the `TurnRules` impl. `apply` deserialises the
   whole reply before it replaces the state, so a bad value changes
   nothing. Implement `Clone`.
4. `ScriptedTickSim`: `new` (checks `step`), `state()`, the `TickSim`
   impl with `TickEvent`.
5. Re-export both under `shuyi::script` (the `script` feature).
6. `examples/scripted-game/`: the game, its `.rhai` file, its tests
   (replay, a bot game, a refused command, a failing script that changes
   nothing), and its `frame-png` picture.
7. Measure the cost of one `apply`, one `step` and one `bots::play` step
   (natively, release build) on the example's state and on a state of a
   64 × 64 grid with 50 units, and write them in the README beside the
   existing third of a microsecond, with the limits the big state needs.
   Rhai 1.27.0 also ships a bytecode compiler and VM behind its feature
   `grain` (`grain = []`, no new dependency), which ADR-0093's comparison
   doesn't mention. In a scratch build, time the same `apply` and `step`
   through `grain`'s `Vm` and write both numbers in the ADR. If the VM is
   at least 2 times faster on the big state, write a follow-up ticket; do
   not switch here. What to know first (read in rhai's source, not run):
   - `Runtime::call` makes a new global state and empty caches on every
     call (`src/api/call_fn.rs`, `call_fn_with_options`), so compare with
     that;
   - `Vm::call_fn` doesn't install the wrappers that closures given to
     `map` or `filter` need (`eval_with_callbacks` does);
   - the VM loses a callback's operation counts as the tree walker does
     (`src/grain/vm/mod.rs`, *Operation Counting*), so a count shared by
     every clone must hold there too.

   No gain is known.
8. The ADR, the README, `docs/modules.md` and the book (the `document`
   skill).

## Acceptance criteria

- [ ] A turn game whose rules are only a script plays through
      `History`: the replay of its commands gives the same
      `state_hash` at each command.
- [ ] `bots::play` runs a bot game over `ScriptedTurnRules` to an
      outcome.
- [ ] A command the script refuses returns `Refusal::Refused` and the
      state's hash doesn't change.
- [ ] A script that errors, hits `Limit::Operations`, or returns a value
      that doesn't read leaves the state's hash unchanged, in both
      adapters, and `TickEvent::Failed` carries the error.
- [ ] `new` on a script without `apply` (or `step`) fails and the error
      names the missing function.
- [ ] `new` on a state holding a `u64` above `i64::MAX` fails with
      `ErrorKind::View` naming the field.
- [ ] `new` on a state of one 64 × 64 grid with `Limits::default()` fails
      with `TooBig` naming `Limit::List`, the count and the limit; with
      the README's limits the 64 × 64 state with 50 units plays through
      `History`.
- [ ] A script whose `legal_commands` fails gives an empty list, and
      `last_error()` holds the error.
- [ ] A `ScriptedTickSim` run recorded in a `TickRecord` replays to the
      same hashes.
- [ ] `cargo xtask check-layers` passes with the new edge.
- [ ] The README states the measured cost of `apply`, `step` and a bot's
      step, on the example's state and on the 64 × 64 one.
- [ ] The ADR gives the times of `apply` and `step` with and without
      `grain`'s `Vm`, and a follow-up ticket exists if the VM was at least
      2 times faster on the big state.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each reply shape read back; each failure kind leaves the state
  unchanged; the missing-function, conversion and size errors at `new`.
- Property: for generated command lists, `ScriptedTurnRules` over a
  small script agrees with the same rules written in Rust (state hash and
  events after each command).
- Snapshot / integration: the example's replay test, bot game and
  `frame-png` picture; a row in the crate's golden table
  (`crates/script/tests/golden/scripts.ron`) for the example's final
  state hash, checked on wasm32 by CI's `determinism` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
