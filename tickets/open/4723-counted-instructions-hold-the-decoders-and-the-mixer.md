---
id: "4723"
title: "A decoder or a mixer twice as slow fails the sound gate, by counted instructions"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4723 — Counted instructions hold the decoders and the mixer

## Context

The sound gate's `decoder-share` and `mixer-share` cells are times on a shared runner, so
their limits (`tools/sound-parity/budget.ron`) are about ten times the worst measured. A
decoder or a mixer twice as slow passes. 4222 (done,
[ADR-0260](../../docs/adr/0260-the-sound-gate-records-only-what-needs-a-device.md)) measured
the other way on CI, in calibration run 51511452140: under callgrind, the probe's
`decoders 0` counted 2,625,355,995 and 2,625,359,144 instructions in two processes, a
millionth apart. `mixer 0` counted 5,205,574,673 and 5,229,489,726, half a percent apart,
as its slowed pass spins on the clock. The four took 62 seconds, beside the build of a
native probe, so 4222 didn't take it: it saves no time.

## Nick input

None.

## Scope

**In:**
- The probe counts apart: a decode of each kind alone, and the mix without its slowed pass.
- `sound-parity-core` runs each once under `valgrind --tool=callgrind`, and `cells` holds
  the counts to limits of `budget.ron`, a tenth past what 20 runs measured.
- The limits are per Rust version: `bump-rust` measures them again.

**Out (do not do):**
- The wall-clock shares: they stay, as they hold each system and the browser.
- Any other timing of the gate.

## Implementation steps

1. The probe's orders (`crates/app/examples/sound_probe.rs`).
2. The step in `.github/workflows/sound-parity.yml`, beside the core job's other builds.
   valgrind is GPL: a CI tool, never shipped or linked (ADR-0002 §8 doesn't reach it).
3. The cells and their limits, with a direction in `sound_parity/budget.rs`.
4. 20 runs with `calibrate.yml`, named beside the limits.

## Acceptance criteria

- [ ] A decode, and a mix, that does its work twice fails the gate (a scratch run, linked).
- [ ] Two runs of one commit count within the limit's margin.
- [ ] The gate's longest chain of jobs stays under ten minutes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a count under, at and past its limit, and a missing one, which fails.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
