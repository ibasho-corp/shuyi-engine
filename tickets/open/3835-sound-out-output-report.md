---
id: "3835"
title: "The sound-out probe counters are one OutputReport snapshot, not three layers of forwarding getters"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3835 — The sound-out probe counters as one `OutputReport`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

Each counter of the in-house sound output is forwarded through three
layers:

- `crates/sound-out/src/lib.rs` has the pub getters `stats` (:233),
  `dry_callbacks` (:250), `raised_priority` (:265), `calls` (:280),
  `rebuilt_because` (:294), `glitches` (:309), `ahead` (:324), `firsts`
  (:340) and `device` (:357), with "Nothing asks this but a probe" in
  three of their docs; `system.rs` has the getters under them.
- `crates/app/src/audio/in_house.rs:1062-1160` has 12 `output_*`
  forwarders.
- Only `examples/sound_probe.rs` reads them. xtask's `sound_parity`
  reads only the probe's JSON key names (`dry_callbacks` and others).
  `gh search code --repo ibasho-corp/visions-of-shuyi output_glitches`
  found nothing in the game.

`tools/sound-parity/footprint.ron` lists `in_house.rs`,
`sound_probe.rs` and `crates/sound-out` as files the give-up chain
removes whole, so this change keeps that chain working.

## Nick input

None.

## Scope

**In:**
- A `#[non_exhaustive]` `OutputReport` struct in `sound-out` with one
  field per counter (ADR-0039: it may grow, so not exhaustive; built
  only by `sound-out`).
- `system.rs`'s getters become `Stats::report()`, `Output`'s 9
  forwarders become `Output::report()`; `take_problem` stays.
- `InHouse`'s pure forwarders become `output_report() ->
  Option<OutputReport>`.
- `sound_probe.rs` reads the fields and writes the same JSON keys.
- **Breaking:** `sound-out`'s `Output` getters go (CI's `api` job lists
  them); a `Breaking:` line with no game user.

**Out (do not do):**
- The parked quad-snd removal (3079): unaffected.
- The probe's JSON key names: they stay, because `sound_parity` reads
  them.

### Before and after

Before (three layers, one counter):

```rust
// sound-out/src/system.rs
pub fn glitches(&self) -> u64 { self.glitches.load(Relaxed) }
// sound-out/src/lib.rs
pub fn glitches(&self) -> u64 { self.stats.glitches() }
// app/src/audio/in_house.rs
pub fn output_glitches(&self) -> Option<u64> { self.output.as_ref().map(Output::glitches) }
```

After:

```rust
pub fn report(&self) -> OutputReport { ... }               // sound-out
pub fn output_report(&self) -> Option<OutputReport> { ... } // in_house
```

About 337 lines become about 90: about 250 go.

## Implementation steps

1. Add `OutputReport` and `Stats::report()`; move `system.rs`'s tests
   to it.
2. `Output::report()`; delete the 9 getters; move `lib.rs`'s tests.
3. `InHouse::output_report()`; delete the forwarders.
4. `sound_probe.rs` reads the report; its JSON is unchanged.
5. Run every xtask test: the give-up footprint quotes lines of these
   files (`tools/sound-parity/footprint.ron`).

## Acceptance criteria

- [ ] `Output` has `report()` and `take_problem`, and none of the 9
      getters.
- [ ] Guard (AGENTS.md rule 14): a test that a null output's report is
      all zeros except `firsts`, and xtask's `sound_parity` tests pin the
      probe's JSON keys; a counter added to `OutputReport` reaches the
      probe through the one struct.
- [ ] `cargo test -p xtask` passes (the footprint tests).
- [ ] The completion notes have the `Breaking:` line and count the
      lines removed (about 250 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `report()` on a null output and after counted events.
- `sound_parity`'s JSON key tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
