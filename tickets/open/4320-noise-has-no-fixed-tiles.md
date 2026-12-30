---
id: "4320"
title: "Noise with octaves has no tile that is the same for every seed"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/procgen", "skills/shuyi-procgen", "docs/adr/0185*.md"]
---

# 4320 — Noise has no fixed tiles

## Context

Found by the system audit of 2026-12-21, in `Noise::sample`
(`crates/procgen/src/noise.rs`).

Gradient noise is 0 at every lattice point, whatever the seed. Its doc
says so. With octaves, each finer copy uses half the period and no
offset, so its lattice has all the first one's points. Every `period`
tiles there is a tile that is exactly 0 on every map. A game that turns
low values into water shows the same dots each time.

The audit ran a copy of the sampler with other hashes, at periods 4, 8,
12 and 16 with 3 octaves. At `(period, period)`, 0 of 200 seeds gave
anything but 0. At `(period + 1, period + 2)`, all 200 did.

Extra octaves also flatten a short period. Once an octave's period falls
to 1, each of its tiles is a lattice point, so it adds 0 and still counts
in the weights. At period 4 the spread was 0.167 with 3 octaves and 0.146
with 8.

ADR-0185 promises that a seed's map never changes. Nothing outside the
crate uses `Noise` yet, so the values can move once, now.

## Nick input

None.

## Scope

**In:**
- Each octave of `Noise::sample`, the first one too, samples at an offset
  taken from its own seed. The functions `gradient` and `value` keep
  their values.
- A gradient octave whose period falls to 1 adds neither value nor
  weight. With no octave left (a period of 1), the sample is 0.
- The golden table is written again with a `Breaking:` line. ADR-0185, the
  type's docs (one octave is no longer the bare function) and the
  `shuyi-procgen` skill say what changed.
- **If 0.1.0 is out** when this starts, the old values are a promise.
  Add a new `NoiseKind` beside `Gradient` instead, as ADR-0185 §4 says,
  and leave the old one.
- **Either order with 2735 and 4311:** if one is done, its maps and
  golden tables move with this ticket and are written again here; if
  not, nothing to do (each builds on the noise this ticket leaves). It is
  less work before them. 2119's rooms read no noise.

**Out (do not do):**
- New kinds of noise for their own sake.
- Level generators (2119).
- A place in the first release's list: a break may come after it
  (`D-2026-12-01.1`).

**Estimated size:** about 200 lines plus the golden table (code 50, tests
120, docs 30).

## Acceptance criteria

- [ ] For each period from 1 to 16 and each count of octaves, no tile of
      a `period` by `period` square is 0 for all of 200 seeds, period 1
      aside.
- [ ] At period 4, the spread with 8 octaves is no smaller than with 3.
- [ ] `gradient` and `value` keep their golden values.
- [ ] The golden table passes natively and on wasm32 (CI's `determinism`
      job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The guard: the first criterion as a test over both kinds, so a new kind
  is held to it too.
- Unit: the spread, and a sample at the edges of `i32` with the offset
  added (it wraps, it never panics).

## Completion notes

*(Filled in by the session that completes the ticket.)*
