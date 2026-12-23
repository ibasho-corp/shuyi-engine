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

- `crates/sound-out/src/lib.rs` has 12 pub getters on `Output` for a
  probe: `stats` (:233), `dry_callbacks` (:250), `callback_pace` (:267),
  `least_margin` (:285), `margin_trail` (:308), `raised_priority` (:325),
  `calls` (:340), `rebuilt_because` (:354), `glitches` (:369), `ahead`
  (:384), `firsts` (:400) and `device` (:417). Each has its own `cfg` and
  `cfg_attr` lines for the systems with no stream, and `least_margin` and
  `margin_trail` answer bare tuples of three. `system.rs` has the getters
  under them.
- `crates/app/src/audio/in_house.rs:1061-1203` has 15 `output_*`
  functions. 11 forward those getters. The other 4 (`output_kept`,
  `output_problem`, `output_opened`, `output_holds`) don't read the
  `Output`.
- Only `examples/sound_probe.rs` reads them, `say_state` (:449) five of
  them at each step. xtask's `sound_parity` and
  `tools/sound-parity/capture.py` read only the probe's JSON key names
  (`dry_callbacks` and others).
  `gh search code --repo ibasho-corp/visions-of-shuyi output_glitches`
  found nothing in the game.
- `.cargo/mutants.toml:89` lists the getters by name in a pattern.

Amended 2026-12-22 (audit): 12 getters, not 9, with today's lines; the mutation list joins the scope; the steps on the removed give-up footprint are gone.

## Nick input

None.

## Scope

**In:**
- A `#[non_exhaustive]` `OutputReport` struct in `sound-out` with one
  field per counter (ADR-0039: it may grow, so not exhaustive; built
  only by `sound-out`). The margin is a small public struct with named
  fields made from `system.rs`'s `Closest`, `Step` and `Trail` (:210,
  :225, :234), in place of the tuples.
- `system.rs`'s getters become `Stats::report()`, `Output`'s 12 become
  `Output::report()`; `preferred_rate` and `take_problem` stay.
- `InHouse`'s 11 forwarders become `output_report() ->
  Option<OutputReport>`; the 4 that don't read the `Output` stay.
- `sound_probe.rs` reads the fields and writes the same JSON keys. It
  turns `ahead` into milliseconds itself, as `output_ahead_ms` did, and
  `say_state` takes one report a step.
- `.cargo/mutants.toml:89` names `preferred_rate`, `report` and
  `take_problem`.
- **Breaking:** `sound-out`'s `Output` getters go (CI's `api` job lists
  them); a `Breaking:` line with no game user.

**Out (do not do):**
- The probe's JSON key names: they stay, because `sound_parity` and
  `capture.py` read them.

### Before and after

Before (three layers, one counter):

```rust
// sound-out/src/system.rs
pub(crate) fn glitches(&self) -> (u32, u32, u32) { /* three loads */ }
// sound-out/src/lib.rs, under two cfg lines and a cfg_attr
pub fn glitches(&self) -> (u32, u32, u32) { /* the system's, or zeros */ }
// app/src/audio/in_house.rs
pub fn output_glitches(&self) -> (u32, u32, u32) { /* the output's, or zeros */ }
```

After:

```rust
pub fn report(&self) -> OutputReport { ... }               // sound-out
pub fn output_report(&self) -> Option<OutputReport> { ... } // in_house
```

About 440 lines become about 110, so about 330 go (estimated: the first
count of 337, and about 105 for the three getters added since).

## Implementation steps

1. Add `OutputReport` and `Stats::report()`; move `system.rs`'s tests
   to it.
2. `Output::report()`; delete the 12 getters; move `lib.rs`'s tests;
   change the pattern in `.cargo/mutants.toml`.
3. `InHouse::output_report()`; delete the 11 forwarders.
4. `sound_probe.rs` reads the report; its JSON is unchanged.

## Acceptance criteria

- [ ] `Output` has `report()` and `take_problem`, and none of the 12
      getters; `.cargo/mutants.toml` names none of them.
- [ ] Guard (AGENTS.md rule 14): a test that a null output's report is
      all zeros except `firsts`, and xtask's `sound_parity` tests pin the
      probe's JSON keys; a counter added to `OutputReport` reaches the
      probe through the one struct.
- [ ] The completion notes have the `Breaking:` line and count the
      lines removed (about 330 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `report()` on a null output and after counted events.
- `sound_parity`'s JSON key tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
