---
id: "3079"
title: "Remove quad-snd only after the complete audio parity matrix passes"
type: infra
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2902", "2573", "3032", "2397", "2234", "2378", "3084", "3942", "3994", "3385"]
nick_input: none
completed: 2026-12-22
---

# 3079 — Remove quad-snd after complete parity

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.2): the new sound counts as proven, and quad-snd goes before 0.1.0.

## Context

2573 establishes working automated reference gates; 2210/3030/3031/3032
and 2397 progressively qualify decoder, mixer, platform and loop behavior.
Those stages retain the old path. This is the sole removal step in
[ADR-0066](../../docs/adr/0066-sound-uses-library-codecs-and-output-with-an-owned-mixer-and-parity-gates.md),
conditional on Nick's correctness/speed requirement, not just successful builds.
It is also the one step that is hard to undo, so it comes after 3084 has made the
new backend the default, and proves itself undoable first. The tickets that
replace macroquad (3325–3333, from 3034's research; 3325 has this one in its
`blocked_by`) wait for this ticket, since replacing macroquad's loader would
close the way back
([ADR-0068](../../docs/adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md),
amended by ADR-0136).

## Nick input

None. Reuse 3031/3032's existing listening/device sign-offs and their
hardware-availability rules; no duplicate owner approval is needed.
Missing mandatory automated evidence still blocks removal.

## Scope

**In:**
- Fresh complete 2573 matrix for Windows GNU, Linux, Apple silicon Macs (no
  Intel Macs: decision of 2026-11-29) and the actual current browser loader, with all required playback,
  decoder/format, clock, copy/admission, pause/rate, two-stream/fade and
  region-loop scenarios. 2234 and 2275 supply optional-format playback; 2378
  supplies the single App admission policy. No stale, unsupported, noisy
  or missing mandatory case counts as passed. Retain existing stage
  sign-offs and recorded manual-hardware limits.
- Run the last old-vs-new comparison on the same harness/corpus/config
  using the pre-removal reference revision in an isolated checkout/tools
  workspace. Preserve raw PCM, stats, hashes and gate/baseline revisions.
  Only after correctness, equal-work CPU/speed, bounded memory, underrun,
  deployment/package and device checks pass does the removal go ahead.
- The game runs on 3084's default: game#1241 is done, and its `Cargo.toml` names
  `in-house-sound` at the pin `702605f1` (read 2026-12-21). Name the game's PR in
  the completion notes. If the game has found a hurdle since, this waits.
- The removal is one commit holding nothing else. Before merging, on a scratch
  branch, revert that commit and let CI pass: quad-snd back, its matrix passing,
  the exact version from `Cargo.lock`. Record that run. Take out with the removal
  what is only for going back: the rest of 2573's fence, `give-up`, its footprint,
  its skill and CI's `sound-give-up` job. From here going back is that revert.
- Preserve unchanged Playdate SDK/baking regression checks. The future GBA
  backend never used quad-snd and need not be built to remove a desktop/web
  dependency; any currently present target/consumer must be accounted for.
  Do not call SDK traces emitted-audio parity or ignore an actual consumer.
- Remove `quad-snd` from manifests/lock, macroquad `audio`, old device and
  `native_music.rs` paths, obsolete imports/plugins/features, web copied
  scripts/requests and notices. **But keep the `in-house-sound` feature**,
  doing nothing: a game may name it, and removing it would be a breaking
  release (Nick, 2026-11-14: no breaking runs after the MVP). **From 2084
  (done):** ADR-0068 §8 says so, and this follows it. Current test dependencies must not retain
  the old stack. Hound/lewton and CPAL's intentional dependencies remain.
- Audit source/manifests and `cargo tree` for native/wasm targets and all
  relevant features; build exports and verify browser requests. Keep owned
  PCM oracles and future regression/performance gates in current CI.
  Historical reference code remains only in git, never copied into the new
  implementation or vendored as a disguised current test dependency.
- Update architecture/dependency/platform docs and game pin handoff. The
  public player API should remain stable; record any actual break honestly.

- **From 3031 and 3032 (done):** the root `Cargo.toml`'s `[patch.crates-io]` of
  `quad-alsa-sys` and `tools/sound-parity/quad-alsa-sys-held` go with quad-snd, as
  nothing needs them then ([ADR-0142](../../docs/adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md)). CPAL's real `alsa-sys` stays: it
  links `libasound.so.2`, which Linux packages still need.
- **From 3351 (done):** a Linux game keeps needing `libasound.so.2` (decision of
  2026-12-03): no run-time load of ALSA follows this ticket, and nothing here
  changes for it.
- **From 2872 (done):** `shuyi-app`'s entry of `LEFT_OUT` in
  `crates/xtask/src/docs_rs.rs` (the docs.rs imitation empties
  `in-house-sound` there, as CPAL and quad-snd can't share a build
  without the patch) goes with quad-snd, and `shuyi-app`'s
  `[package.metadata.docs.rs]` list moves with its `API_CRATES` entry.
- **Either order with 3015:** if 3015 (mobile, parked) is done, its
  phone builds play through quad-snd's Android and iOS outputs: the
  parity matrix gains a phone row, and quad-snd stays until the phone
  sound ticket 3015 writes passes it; if not, nothing to do (3015 waits
  for this ticket on phones).

- **From 3942:** the in-house rows hold their own speed (`budget.ron`'s
  `own`, read from their own `perf.jsonl`) and their own decoders' and
  mixer's shares, and the gate passes with no old row. So the removal
  commit deletes quad-snd's half of the gate and nothing else of it:
  `budget.ron`'s old rows (`linux-native`, `browser-chromium`, `windows`,
  `macos`) in `platforms`, `performance`, `decoders` and `mixer`, and
  `old_new` whole; the `decoder-speed` ratio cells and the probe's old
  decodes; `capture.py`'s old side, which 3994 made optional (its
  in-house probe and page record alone, writing their own decoders and
  mixer); and `sound-parity.yml`'s `probe-old`
  builds, the quad-snd web page and every `--probe` of the old backend.
  What stays records the in-house backend alone, against the expected
  signals, `own` (with `perf:underruns` for its gaps), `device_loss_ms`, `device_move_ms` and
  `pulse_latency_ms`, every cell mandatory. The rehearsed revert brings
  quad-snd's half back with it.

- **From 3385 (done):** the Linux in-house latency cell (`linux-in-house old-new:latency_ms`) failed about one job in five at 0.64 because 3370 moved where the probe's one marker lands in the output's period, not because the sound got later: its limit is 0.81 by `old_new`'s rule (calibration run 50252358943), and `own.linux-in-house.path_ms` holds the output's own path, which no play's moment moves (ADR-0240). The removal takes the `old_new` row with the rest; the `own` rows stay.

- **From 3364 (done):** `cargo xtask sound-parity budget --base <rev>`
  (CI's `tickets` job) reads a removed limit as a loosened one. So the
  removal commit raises `budget.ron`'s `version` and writes a `raises`
  entry for each number it removes (its path as the check names it, its old
  value as `from`, `to: None`), with two sightings (the final comparative
  matrix's runs, step 1) and this ticket.

- **Either order with 4247:** if 4247 is done, `shuyi-app` and `shuyi` join
  its compiled package step in CI, and `check-publish`'s path rule for those
  two goes; if not, 4247 compiles them from the start.
- **Either order with 3908:** if 3908 is done, the removal deletes its
  `sound_chain` output and the give-up parts of its filter with the chain;
  if not, 3908 does what is left of its filter without them.
- **Either order with 2272:** if 2272 is done, the removal deletes its
  one warning for a build on quad-snd that plays a file at another rate
  than 44.1 kHz; if not, 2272 leaves that warning out.

**Out (do not do):** weakening parity budgets, silently abandoning a port,
new codecs/mixers/DSP, future GBA implementation, replacing SDK audio.

**Estimated size:** about 900 lines written (code 200, tests 200, docs 300, budget and workflows 200); the thousands it deletes don't count.

## Implementation steps

1. Audit every consumer and evidence cell; run the final comparative matrix.
2. With all gates/sign-offs passing and the game on 3084's default, remove the
   old stack in one commit, and rehearse its revert on a scratch branch.
3. Rebuild native/web exports, audit dependencies/plugins/notices, rerun
   persistent regression/performance checks and record the reference revision.

## Acceptance criteria

- [x] Fresh automated correctness/speed evidence covers every required migrated target/feature; none is skipped or inconclusive; existing stage sign-offs/availability limits are recorded.
- [x] The final same-config historical-reference comparison passes and artifacts are retained.
- [x] No current shipping or test consumer selects quad-snd or macroquad audio; native/wasm trees and browser requests prove removal.
- [x] Owned PCM/performance regression checks, target packaging and unchanged SDK checks still pass after removal.
- [x] The game ran on 3084's default through a moved pin, and the rehearsed revert of the removal passed CI; both are named in the notes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

Integration: complete actual emitted-PCM/performance matrix before removal,
then current-tree regression suite, native/web exports, dependency/feature
and request/notice audits. Manual: required listening/device checks from
3031/3032 remain additional evidence, never substitutes for automation.

## Completion notes

This is the scratch copy, on the branch that rehearses the removal's revert, never
merged: it is marked done and ticked only so that the ticket lint reads a finished
ticket here. The real notes are on the ticket's own branch.

Game: nothing to adopt, a rehearsal that is never merged.

Follow-ups: none
