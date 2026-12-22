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

**What was done**

- quad-snd is gone from the engine: `shuyi-app`'s old device and
  `native_music.rs` (its worker, which the in-house sound uses, is
  `audio/pending.rs` now), macroquad's `audio` feature, the
  `[patch.crates-io]` of `quad-alsa-sys` in the root, the template and the
  book's ten games, and its rows in the pins, the platform facts, the
  workaround register and the notices. `Cargo.lock` lost `quad-snd` 0.2.8,
  `quad-alsa-sys`, `audrey`, `audir-sles` and `dasp_frame`, and nothing else
  moved.
- `in-house-sound` stays a default feature of `shuyi-app` and `shuyi`, doing
  nothing (`shuyi`'s still turns `app` on, as it did).
- The gate keeps the in-house sound alone, every cell mandatory:
  `budget.ron` is version 17 with a `raises` entry for each of the 140 numbers
  that went, `capture.py` takes one `--probe` or `--page`, and
  `sound-parity.yml` builds and records one backend. The `mute` scenario,
  which held on quad-snd alone, went.
- What was only for going back went: `give-up`, its footprint, its skill, CI's
  `sound-give-up` job and its two steps in `tickets`, and the fence's tests.
- Every published crate packages with its lockfile: CI's package step has no
  `--exclude-lockfile`, and `release.yml`'s dry run leaves out neither `shuyi-app`
  nor `shuyi` (4250 left both workarounds for whoever landed second). All 18 crates
  packaged locally with `--locked`.
- [ADR-0252](../../docs/adr/0252-quad-snd-is-removed.md) supersedes ADR-0068 and
  ADR-0203 and says the feature's kept name again. Three older ADRs' `Governs:`
  lines name the files that exist now (0054, 0068, 0137).

**The last comparison** (the pre-removal reference): calibration run 50965965504 of `sound-parity`
on `main` at `3c2522671`, three jobs on one commit. Each passed all 512 mandatory
cells of its 573, none skipped, inconclusive or stale; the other 61 are the
scenarios a backend doesn't claim and the browser's decode ratio, which is no
verdict. Run 3 measured quad-snd's own Linux timings a second time, as the gate does
with inconclusive ones; its first attempt is in the artifact. Budget version 16,
corpus `f4b824189535…`, scenarios `aed2ae90b0f4…`. No recording of either side had a
gap, and no in-house stream stalled.
In-house over quad-snd, runs 1 to 3 (the in-house latency beside its ratio):

| | CPU | latency | memory |
| --- | --- | --- | --- |
| Windows | 1.03, 1.12, 1.41 | 0.27, 0.34, 0.35 (21 to 30 ms) | 0.70, 0.70, 0.69 |
| Linux | 0.46, 0.52, 0.43 | 0.41, 0.34, 0.36 (15 to 16 ms) | 0.57, 0.57, 0.57 |
| macOS, Apple silicon | 1.43, 1.51, 1.17 | 0.10, 0.11, 0.11 (14 to 16 ms) | 0.46, 0.46, 0.47 |
| Chromium | 1.09, 1.09, 1.12 | 1.74, 1.75, 1.80 (51 to 53 ms) | 1.01, 1.01, 1.01 |

The raw PCM, the timings, the hashes and each `matrix.json` (SHA-256
`18768c2e4488…`, `8dcff6155e12…`, `bc60a761a650…`) are its artifacts
`sound-parity-run-1` to `-3`, which GitHub keeps until 2027-03-22.

**The removal is one commit**, "Remove quad-snd, macroquad's audio and all that was only for going back", and its revert was rehearsed: draft
#1113 (closed unmerged) had the removal, its `git revert`, which gave `main`'s tree
back to the byte with `quad-snd` 0.2.8 in the lock, and a scaffold commit so that CI
ran every job. Its CI passed, run 50980117255, with quad-snd's half of the sound gate:
all 512 mandatory cells of 573. The removal that lands is the same patch (`git patch-id`
`71c78965bb639714…`). A revert of the code alone fails `check-platform-facts` until
quad-snd's two rows name an open ticket; reverting the merge opens 3079 again, which
does it.

**Consumers audited.** `cargo tree` with every edge, for Windows GNU, Linux,
Apple silicon, wasm32 and every target at once, over the workspace and over
`shuyi-app` with no default feature and with all of them, holds macroquad and
none of quad-snd's crates. Hello, Grid's web build imports no `audio_*`
function (quad-snd's) and the `shuyi_sound_*` ones; in the browser the loader
says `macroquad_audio` is in the bundle "but is not used in the rust code",
`sound.js` is the one sound script asked for, and its `NOTICES.txt` names no
quad-snd. `mq_js_bundle.js` is macroquad's one file, so that plugin's dead code
stays in it until macroquad goes (3330). A new blank game's tree is 225 crates,
5 fewer, and patches nothing. The Playdate's SDK and baking checks are
untouched; no GBA backend exists.

**After the removal**, the evidence is this pull request's CI: the gate on the
in-house sound alone, on Windows, Linux, macOS and Chromium, and the export, web,
Playdate and API jobs. The floors of the Linux and macOS builds
(`sound-linux-floor`, `sound-macos`) run on `main` after the merge, as for every pull
request (ADR-0239).

The gate's first run on CI (run 51005255814) judged Linux and Chromium and found no
run of Windows or macOS: with one folder each to upload, their artifacts are rooted at
that folder, and the judge downloaded them a folder too high. That run's own
recordings, put where they belong, pass the whole gate, 310 of 310 mandatory cells.
`every_recording_comes_back_to_the_folder_it_was_made_in` holds the paths now.

**The browser's latency in two groups.** The gate's second run on CI (51015387846)
passed 308 of 310 mandatory cells and found the two of the in-house sound's latency in
Chromium inconclusive in all three attempts, their runs near 39 or near 53 ms. The
cause was in the measuring, not in the sound, and older than this ticket: Chromium keeps
a closed page's output stream for about 5 seconds (`kStreamCloseDelaySeconds`) and hands
it to the next page, which is then heard about 14 ms later than on a new stream. The
reference run between a pair's two sides took about as long, so on that runner the
side after it often had a new stream, and the other, right after a timing, never did. On six runners of a
rehearsal (run 51028765475, the sink's streams listed beside each run), all 120 runs on
a kept stream read 47.2 to 57.3 ms and all 204 on a new one 33.8 to 42.6, whatever the
pause that led to it; one of the six showed both groups in the gate's own order. The
browser of its own was not the cause: the other 33 gate jobs whose samples were
read, from 2026-12-20 on, this branch's two others among them (the first run, and the
re-run of the failed job on the same commit), read 47 to 57 ms in all their runs.
`capture.py` now waits before each of the browser's timings until no stream is left on
the sink, so each has a new one, as a player has. Over 16 captures on eight runners
(run 51036844701) every timing read 34.6 to 43.5 ms, medians 37.8 to 39.6, with a spread
of 0.075 at most against the limit of 0.10; CPU and memory moved as before
(one capture's CPU pairs were inconclusive, 0.096 against 0.09, as one of the 38 older
ones was at 0.095, and CI measures those again). So
`own.browser-in-house.latency_ms.max` came down from 66 to 50 by the budget's own rule,
and no limit went up. A browser started anew for each timing gave the same latency (run
51032443588) but noisier CPU and memory, so it wasn't kept. The table's 51 to 53 ms for
Chromium above is of the kept stream. `NewStream` in `capture_test.py` fails if a timing
opens while a stream is left.

**The game ran on the default:** game#1241, `ibasho-corp/visions-of-shuyi#1016`
(merged 2026-12-13), at its pin `702605f1`. Its open long-run issue
(`ibasho-corp/visions-of-shuyi#1102`) is no sound hurdle: the heap that grew is
tagged `draw` and `paint`.

**Sign-offs kept, none asked again:** Nick on Windows and in the browser
(3031, 2026-11-02), on the Steam Deck and an M1 Mac (3032, 2026-11-29), and with
headphones on Windows (3365, 2026-12-04). Limits: no Intel Mac, which the engine
no longer supports, and a null sink or a virtual device in CI proves what reaches
the system, not a speaker.

**Deviations**

- The API check still leaves `in-house-sound` out, where ADR-0068 §8 had it
  chosen once it does nothing: the semver check builds the base's crate outside
  the workspace, and a base from before this PR can't build that feature there.
  A test holds the name in both manifests instead.
- `NewBackend` still reads in `budget.ron`, as `Captured`, or the budget check
  couldn't read this PR's own base. The budget check no longer sees `old_new` or
  the decoder ratios, so their removal was judged by the unmodified gate, in a
  checkout of the reference with the new `budget.ron`: it passed.
- The platforms keep their `-in-house` names: a rename reads as every limit
  removed and set anew. 4222 reshapes the gate.
- 3964 is closed unbuilt here, as its own *Context* said it would be: the lint
  fails an open ticket whose only blocker is done.
- A stale line of the crash page and the book, on a sound library whose threads
  panic with no sound card, went with that library.

Guard: `nothing_brings_quad_snd_back` fails if quad-snd, `quad-alsa-sys` or `audrey` is in `Cargo.lock` again, macroquad gets a feature in the workspace, or the root patches a crate; `the_in_house_sound_feature_stays_and_does_nothing` holds the kept names.

Breaking: shuyi, shuyi-app: the `[patch.crates-io]` of `quad-alsa-sys` in a game's root `Cargo.toml`: a game deletes it, as the engine no longer has that package and Cargo stops at a patch it can't find

```migration
since: 0.1.0
what: A game's root Cargo.toml patches nothing for the engine's sound.
old: "[patch.crates-io] quad-alsa-sys = { git = \"https://github.com/ibasho-corp/shuyi-engine\", rev = \"<pin>\" }"
new: "no patch"
before: |
  [patch.crates-io]
  quad-alsa-sys = { git = "https://github.com/ibasho-corp/shuyi-engine", rev = "<pin>" }
after: |
  # nothing: delete the line, and the table if it holds no other
find: ["quad-alsa-sys = {"]
```

Behaviour: shuyi, shuyi-app: a game that turned the default features off to play on quad-snd plays through the in-house sound: its sounds pause where they were muted, its loop regions and rates play, a web build needs HTTPS or `localhost` for sound, a macOS build needs 14.2, and a stripped release game is about 450 KB bigger.
Behaviour: shuyi, shuyi-app: the feature `in-house-sound` turns nothing on, and a build without it is the same build.
Behaviour: shuyi-cli: `shuyi new` writes no `[patch.crates-io]`, and a package's `NOTICES.txt` no longer lists `quad-snd`, `audrey` and what only they used.

Game: `ibasho-corp/visions-of-shuyi#1087`, the game's next pin move, deletes the patch from its root `Cargo.toml` and `CRATES_IO_PATCHED` from its `crates/xtask/src/engine.rs`. Its code names no sound backend and needs no change (`gh search code --repo ibasho-corp/visions-of-shuyi` for `quad-snd`, `quad-alsa-sys` and `in-house-sound`).

Skills: none, no pack skill names a sound backend or the patch, and the format page's change says which decoder reads the same files.

Coordinated: 2847 (`a994e0609ca4bccb3`; it landed first, as #1112, each its own lines of `ci.yml`, `gates.rs`, `main.rs` and `usage.txt`), 4250 (`a464a8f417354cd69`; each its own lines of the root `Cargo.toml`, `ci.yml`, `main.rs` and `usage.txt`; it landed first, as #1114, and this drops its quad-snd workarounds)

Size: 7,464 counted lines, a removal: about five in six are deleted, 1,725 of them the give-up footprint, and the ticket makes it one commit so that its revert is one step.

Follow-ups: none
