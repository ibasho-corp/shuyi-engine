---
id: "4314"
title: "replay names the parts of the state that differ at the first differing step: a hash per part of the state's tree, down to the map entry or list item"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/hash.rs", "crates/cli/src/contract/replay.rs", "docs/contract.md"]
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
- `replay` with two runs, at the first differing step, replays both to
  that step once more and answers `differing_parts`: the pointers whose
  hashes differ, deepest first, at most 50 (a count of the rest). A
  flag `--depth N` (1 to 4) sets how deep.
- The game's tools give the state at a step through what `replay`
  already uses; a game whose tools give only a hash answers
  `differing_parts: null` with a limit.
- Pure and integer: no floats, no I/O, in `shuyi-core` (`AGENTS.md`
  rule 5).

**Out (do not do):**
- Changing records' format or stamps.
- The peers' report (2529, parked).

**Estimated size:** about 800 lines (code 400, tests 300, docs 100).

## Implementation steps

1. Read `crates/core/src/hash.rs`: the serializer that hashes.
2. A second serializer that tracks the pointer path and keeps a hasher
   per node down to `depth`; share the tag bytes (`mod tag`) so a part's
   hash equals `state_hash` of that part.
3. In `replay.rs`, after `first_difference`, step both runs to that
   step and compare the parts.
4. The answer's field, the flag, the text form, MCP.
5. `docs/contract.md`'s `replay` section; the `shuyi-debug-replay`
   skill's steps use it.

## Acceptance criteria

- [ ] `state_hash_parts(v, 0)` is one part, `""`, equal to
  `state_hash(v)`.
- [ ] For a struct with a map of units, a change to one unit's field is
  reported as `/units/<key>/<field>` at depth 3 and `/units/<key>` at
  depth 2.
- [ ] Two records of an example game that differ by one command answer
  the differing parts at the first differing step.
- [ ] Every golden table's hashes are unchanged (CI's `determinism` job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit and property: a part's hash equals `state_hash` of that part,
  for generated values.
- Integration: `replay` of two differing records.

## Completion notes
