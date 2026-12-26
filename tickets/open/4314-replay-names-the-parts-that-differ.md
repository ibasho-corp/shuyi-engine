---
id: "4314"
title: "replay names the parts of the state that differ at the first differing step: a hash per part of the state's tree, down to the map entry or list item"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/hash.rs", "crates/cli/src/contract/replay.rs", "crates/cli/src/game.rs", "crates/cli/src/basic.rs", "docs/contract.md"]
---

# 4314 — replay names the parts of the state that differ

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 13) found that Talos Engine's `replay.verify` hashes each system,
and `play.desync` names the tick, the system and the entity where two
runs part (`https://docs.talosengine.ai/latest/api/tools/index.html`).

Shuyi's `replay` answers a state hash per step and the first step where
two runs differ (`docs/contract.md` §replay;
`fn first_difference` in `crates/cli/src/contract/replay.rs`). The hash
is one number for the whole state (`shuyi_core::state_hash`,
`crates/core/src/hash.rs`, an FNV-1a over the state's serde form). So
an agent learns *when* two runs part, not *what* parted, and has to
dump and diff the state by hand. 2529 (parked) adds a desync report
between peers; it can use this.

**No hook gives a state today.** `GameTools::replay`
(`crates/cli/src/game.rs`) answers a `ReplayRun`, whose steps hold a hash
as text. The helper for tick games, `replay::ticks`, asks only for a
`TickSim`, whose one view of its state is `hash() -> u64`. So a new hook
is needed, and the examples and the grid template must have it, or every
game answers nothing.

**The parts come from the two states that parted.** The commonest use
runs one record twice, to find luck or state the run doesn't own. Such a
difference need not come back at the same step, or at all, in a third and
fourth run. So the two states are stepped side by side in one pass, and
the parts are read where that pass itself parts.

Amended 2026-12-22 (audit): the state comes from a new game hook that steps both runs side by side, not from what `replay` already uses.

## Nick input

None.

## Scope

**In:**
- `shuyi_core::state_hash_parts(value, depth) -> Vec<(String, StateHash)>`:
  walks the state's serde form and hashes each node down to `depth`
  (2 by default) by its JSON Pointer (`/units/3`, `/map/tiles`), each
  part hashed as `state_hash` hashes a value. A struct's field, a map's
  entry (by its key's text) and a list's item are parts.
- `state_hash` itself is unchanged: every record's hashes stay valid.
- **The hook**, `GameTools::replay_apart(&self, a: &Record, b: &Record,
  depth) -> Result<Option<Apart>, String>`, unsupported by default, so a
  game's own `GameTools` still compiles. `Apart` holds the step and the
  differing parts, and is `#[non_exhaustive]`.
- **Two helpers beside `turns` and `ticks`** in `replay.rs`. Each steps
  both states in lockstep and, at its own first differing hash, takes
  `state_hash_parts` of the two states in hand. A part only one state has
  differs. The turn helper steps through `caught`, as `turns` does, since
  the rules can panic. The tick helper needs `S: TickSim + Serialize`.
- **`BasicTools`** gets a new builder method that sets both hooks for a
  `S: Serialize`; adding that bound to `with_replay` would break games.
- `replay` with two runs calls the hook only when they differ, and
  answers `differing_parts`: the pointers whose hashes differ, deepest
  first, at most 50 (a count of the rest). It is a field of
  `ReplayOutput`, not of `Difference`, which is exhaustive. A flag
  `--depth N` (1 to 4) sets how deep.
- **`differing_parts` is `null`, with a limit that says why,** when the
  game's tools have no hook, and when only one run has the differing step
  (a shorter record), as there is no second state.
- **Two more limits.** When the lockstep pass parts at another step, or
  not at all: the difference did not come back as it was, so the run
  depends on luck or state it doesn't own. When the hashes differ and no
  part does: the sim's `hash` isn't `state_hash` of its state.
- **Who has the hook:** Hello, Grid, Snake, Trails and the grid
  template's tools
  (`templates/shuyi-default/stages/top-down-grid/.../tools.rs`).
- **Either order with 3762:** if 3762 is done, `with_turn_replay` sets
  this hook too, and the grid template gets it with no code of its own;
  if not, the template's `Tools` implements it, and 3762 moves it to the
  builder.
- **Either order with 2188:** if 2188 is done, the second serializer
  writes its mark for a skipped field and feeds words as `state_hash`
  does, so a skipped field is a part too; if not, nothing to do (2188
  changes both serializers).
- **Either order with 4319:** if 4319 is done, the tick helper passes a
  failed hash on with its message; if not, nothing to do (4319 changes
  the helper with the other callers of `TickSim::hash`).
- Pure and integer: no floats, no I/O, in `shuyi-core` (`AGENTS.md`
  rule 5).

**Out (do not do):**
- Changing records' format or stamps.
- The peers' report (2529, parked).

**Estimated size:** about 950 lines (code 500, tests 340, docs 110).

## Implementation steps

1. Read `crates/core/src/hash.rs`: the serializer that hashes.
2. A second serializer that tracks the pointer path and keeps a hasher
   per node down to `depth`; share the tag bytes (`mod tag`) so a part's
   hash equals `state_hash` of that part.
3. In `replay.rs`, the two lockstep helpers; in `game.rs`, the hook; in
   `basic.rs`, the builder method.
4. `replay` calls the hook after `first_difference`: the answer's field,
   its limits, the flag, the text form, MCP.
5. The hook in the three examples and the grid template.
6. `docs/contract.md`'s `replay` section; the `shuyi-debug-replay`
   skill's steps use it.

## Acceptance criteria

- [ ] `state_hash_parts(v, 0)` is one part, `""`, equal to
  `state_hash(v)`.
- [ ] For a struct with a map of units, a change to one unit's field is
  reported as `/units/<key>/<field>` at depth 3 and `/units/<key>` at
  depth 2.
- [ ] Two records of Hello, Grid (a turn game) that differ by one command
  answer the differing parts at the first differing step, and so do two
  of Snake (a tick game).
- [ ] Two such records of a fresh game from the grid template answer
  `differing_parts` that isn't `null`.
- [ ] One record run twice over a state that holds a counter from outside
  the run names the counter, or says the difference did not come back.
- [ ] A record that ends before the other, and a game with no hook, each
  answer `null` with their own limit.
- [ ] A sim whose `hash` isn't its state's says so, with no parts.
- [ ] Every golden table's hashes are unchanged (CI's `determinism` job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit and property: a part's hash equals `state_hash` of that part,
  for generated values.
- Unit: each limit; a panic in the rules on the way to the difference.
- Integration: `replay` of two differing records, a turn game's and a
  tick game's.

## Completion notes
