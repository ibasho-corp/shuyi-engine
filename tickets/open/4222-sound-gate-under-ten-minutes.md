---
id: "4222"
title: "After quad-snd, the sound gate becomes one that checks the in-house sound alone and finishes in under 10 minutes"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3079", "4261"]
nick_input: decision
completed:
---

# 4222 — The sound gate after quad-snd, in under 10 minutes

## Context

The sound parity gates (2573, [ADR-0066](../../docs/adr/0066-sound-uses-library-codecs-and-output-with-an-owned-mixer-and-parity-gates.md))
were built to prove the in-house sound at least as good as quad-snd's
before quad-snd went. Until 3079 they recorded both backends on every platform
and compared them.

**From 3079 (done):** quad-snd's half of the gate is gone
([ADR-0252](../../docs/adr/0252-quad-snd-is-removed.md)). What is left records the
in-house backend alone against the expected signals, on four platforms whose
names still end in `-in-house` (a rename reads as every limit removed): `own`
(with `perf:underruns`), `performance`, `decoder-share`, `mixer-share`,
`device_loss_ms`, `device_move_ms` and `pulse_latency_ms`, every cell mandatory.
`capture.py` takes one `--probe` or one `--page`. The `loop` scenario still has
the smear and the `Boundary`s that forgave quad-snd's joins, beside
`loop_gapless`, which holds every frame. 3079 didn't reshape what is left or say
how long it may take.

**What it costs now.** CI's `sound-parity` job calls
`.github/workflows/sound-parity.yml`. `tools/ci-jobs.ron` gives it 2,503
seconds. In CI run 51211440969 (2026-12-22, after 3079; step times read by
the audit), in minutes:

| Job | Minutes | Its long steps |
| --- | --- | --- |
| `sound-parity-windows` | 21.1 | the corpus 4.3, output and backend tests 4.8, the probe 3.2, recording 7.4 |
| `sound-parity-macos` | 14.9 | the corpus 2.8, the probe 2.1, recording 9.2 |
| `sound-parity` (Linux, web and the judge) | 32.4 | the gate's own tests 2.4, the corpus 1.9, both probes 2.9, native recording 7.4, web recording 11.2, the gate 1.6 |

`sound-parity` then needed both other recorders before it began its own
recordings: it started at minute 21.6 and ended at 53.9, and everything else
was done by minute 28. 4261 (the blocker) removes that wait. Nick's word,
2026-12-17: the matrix "still often takes nearly 1h". When quad-snd goes, he
wants the gate made into a sound gate that costs far less, aiming at
**under 10 minutes**.

**One step costs more than it looks.** "The corpus" is the first `cargo
xtask` of the Windows and macOS jobs, so its minutes are nearly all the
build of xtask with the engine (inferred from the steps' order):
`write_corpus` makes 12 short signals and copies a few Ogg files. The
gate's own tests are a repeat of CI's `xtask-tests` job (see *Out*).

The cold read of 2026-12-17 raised 22 questions (13 fact, 8 technical, 1
look, none product). Most of the facts are what 3079 left, which step 2
reads. Q1 to Q4 below changed the text.

**Its limits keep needing tickets.** From `git log --numstat` (2026-12-21),
the gate has added 20,180 lines and the sound it checks about 17,100.
`budget.ron` has 23 commits and `capture.py` 26. Most of the later ones
move a timing limit that failed a change which did nothing: 3385 raised a
Linux latency limit set from 20 runs from 0.64 to 0.81, and 4045's macOS
retry was reworked by 4228 within days. Nothing says how often a limit
fails such a change. 2926 was to work that out with a noise model for each
cell, half of them quad-snd's, which 3079 deletes. It is folded in here,
for every cell read from a device that stays on a pull request.

**Timings aren't the only false reds.** Of the 600 newest CI runs on
2026-12-22, 23 failed at the step *The gate* (the audit's reading of their
logs; some were sound PRs, so not every one is false):

| Runs | What failed |
| --- | --- |
| 7 | Linux's latency against quad-snd, a comparison 3079 removed |
| 8 | other timings, CPU or memory, over 6 cells |
| 5 (one also above) | a device recording judged wrong: `future_pause` on macOS (`main`, run 51135316422, passed on a re-run), `loop` on Linux and Windows, `loop_gapless` and `ogg_44k` on Windows |
| 4 | inconclusive cells, a missing capture, or no cell in the lines kept |

`tools/flaky.ron` can't absorb this: it lists cells, and but for the latency
one no cell failed in more than 2 runs. The gate fails often because it has
many cells. With 40 device cells that each fail 1 run in 1,000, it fails
1 − 0.999^40 = 4% of runs.

**Either order with 3908:** if 3908 is done, start from its narrowed `sound` filter; if not, leave the filter to 3908.

**Either order with 4702:** if 4702 is done, the `perf:<metric>` cells of one build against itself, the `slowdown:` cells of file reads and decodes, the scenario `loop`, `Boundary` and `smear` are gone, and this ticket's map starts from the cells 4702 left (its ADR says what holds each fault now); if not, the map gives those cells no new check and says why: `a` and `b` are the same probe, so a uniform slowdown leaves their ratio at 1.

**Either order with 4722:** if 4722 is done, every recording path this ticket keeps or adds also refuses a recording shorter than the window it is judged over; if not, nothing to do (4722 adds it to the gate it finds).

**Either order with 4258:** if 4258 is done, every path that records a scenario from a real device keeps its refusal of a step the runner played late (`refuse_late_steps`); if not, nothing to do (4258 adds it to the gate it finds).

**From 4202 (done):** the `ports` jobs (`sound-linux-floor`, `sound-macos`) don't run on a pull request, and the target below leaves them out.

Amended 2026-12-22 (audit): 4261 gives the Linux and web recordings jobs of their own first, the corpus is no longer cached (its minutes are xtask's build), device recordings count as a source of false reds beside the timings, and a table of device-free twins starts the map of cells.

## Nick input

**Decision**, before the gate is reshaped (step 4's ADR has the numbers;
steps 1 to 3 need no answer).
Nick set the target (under 10 minutes, 2026-12-17). How the gate meets it
is technical but for one thing, which is Nick's, as `AGENTS.md` rule 6
says a gate is never weakened:

> Today every change to sound is checked for being right and for being
> fast. Nearly all the right-or-wrong checks can be made to give the same
> answer every time; one short recording on each system stays. The
> speed checks vary with the machine, and often fail a change that did
> nothing. May the speed checks (delay, processor and memory use) run once
> a week on `main` instead of on each change?

- **A (recommended):** yes. Each change is still checked for wrong or
  missing sound. A change that makes sound slower or later could sit on
  `main` for up to a week before an issue says so.
- **B:** no, every check stays on each change. The gate then takes longer
  than ten minutes, or keeps failing changes that did nothing, and the
  ADR says by how much.

## Open questions

- Q1 [technical] Do the workflow and job get a new name without "parity"? | default: no, as 3942 kept them | settled by agent: Scope, *Then build it*
- Q2 [fact] How is the critical path, queue left out, measured? | default: from the jobs API, the longest `needs` chain of `completed_at` less `started_at` | settled by agent: Scope, *The target, measured*
- Q3 [fact] May a GPL tool such as valgrind run in the gate? | default: yes, a CI tool isn't shipped; the ADR names its license | settled by agent: Scope, *A tool the gate runs on CI*
- Q4 [technical] What does the worker do if no shape keeps every PR-breakable cell on the PR and meets 10 minutes? | default: the ADR says by how much, and Nick is asked before building | settled by agent: Scope, *If the target can't be met*
- Q5 [product] May the timing cells run weekly on `main` instead of on each pull request? | default: yes, with an issue on a failure | open

## Scope

**In:**
- **From 4261:** the Linux and browser recorders have no `needs`, measure
  their own noisy timings again, and only the judge, `sound-parity`, waits.
  A leg whose recordings still exceed the target splits its scenarios
  (`scenarios.ron`) across runners.
- **Then decide the gate's shape, in an ADR** (the `write-adr` skill; it
  amends ADR-0066's gate section). The question is: what proves, on every
  PR that can change sound, that the in-house sound still plays right and
  fast enough? And what is the cheapest way to prove it in under 10
  minutes? Measure each candidate below on CI before choosing, and put the
  numbers in the ADR:
  - **Deterministic before devices.** The mixer and decoders are owned
    code, so their output can be checked bit-exactly against the
    expected signals with the null output (the step "The in-house backend
    on Linux, with the null output" does a part of this today). Correctness
    cells that a device recording only repeats move to the null output. A
    real device is recorded only for what needs one: device loss and
    move, latency, underruns, and the browser's real loader. Start from the
    table below.
  - **Counted work for speed.** On Linux, decoder and mixer speed can be
    read as counted instructions (a callgrind-style count) rather than
    wall time on a shared runner. A count doesn't vary, so it needs no
    re-measuring, like Windows' 5.5-minute step, and no median of noisy
    pairs. The device's own timings (`own`) stay wall time.
  - **Build once.** One build job makes the probes for every leg (native
    per OS, and the web), or each leg's build is cached so a PR that
    changed no sound crate doesn't rebuild.
  - **No engine built for a recorder's own judge.** Caching the corpus
    would save almost nothing, as `sound-parity perf` runs xtask later in
    the same job. Measure two ways:
    - one job makes the corpus and uploads it, and the timings are judged
      where xtask is built already;
    - `corpus`, `perf` and `port-ready` run in the light build (`cargo
      xtask-process`, ADR-0236). `perf` calls `decoders::speed_cells` and
      `mixer::speed_cells`, in files that import `shuyi_sound`, so those
      two are split out first. The light build shares nothing with what
      the job has built, so it may win little.
  - **Fewer, shorter recordings.** Each device scenario is cut to the
    shortest that still exercises what it checks, and the ADR names
    which mandatory cell each scenario serves. A scenario that serves
    none goes.
  - **What runs where, the shape to start from.** A pull request runs
    the checks that give the same answer every time (the mixer and the
    decoders, bit-exact on the null output), and one short recording per
    system and in the browser: is it heard, with no gap? A recording from
    a device can fail by chance, so a failed one is recorded again in the
    same leg before it fails. Both are kept, and the summary warns when a
    second was needed, so a real fault that comes and goes still shows.
    `loop`, `loop_gapless`, `future_pause` and `ogg_44k` are judged with
    no device. If Nick says yes
    (Q5), the CPU, memory, latency and spread cells run weekly on `main`,
    and a failure opens one issue, as `security.yml` does for `advisory`.
    The ADR says what a pull request could then break unseen for up to a
    week. If the answer is no, a cell a PR's change can break stays on the PR.
  - **A cell read from a device that stays on a pull request**, a timing
    or not, states its false-fail rate, worked out from its stored runs,
    and how many runs its limit needs (from 2926). The ADR gives the
    whole gate's rate from them: 1 − (1 − p)^n over n cells of rate p.
- **The device-free checks closest to the recorded scenarios.** The audit
  found one for 14 of the 18. They are not exact twins, and they don't all
  run on every system: the `in_house` tests
  (`crates/app/src/audio/in_house/tests.rs`, `cargo test -p shuyi-app
  in_house`) run on Linux and Windows, and on macOS only in `sound-macos`,
  which needs `ports` and doesn't run on a pull request; the `mixer:` and
  `decoder:` cells run once, on the Linux judge.

  | Scenario | `in_house` test (Linux, Windows) | Cells (Linux alone) |
  | --- | --- | --- |
  | `loop`, `loop_gapless` | none | `mixer:loop` (no difference allowed) |
  | `stream_gapless` | `a_looped_track_comes_round_on_the_exact_frame` | `mixer:region-from-a-worker` |
  | `future_region` | `a_tracks_region_is_heard_through_the_mix_and_a_play_once_plays_through` | `mixer:region-from-the-file` |
  | `future_pause` | `a_pause_holds_where_it_is_and_a_resume_goes_on_from_there` | `mixer:pause` |
  | `future_rate` | `a_rate_goes_with_the_sounds_next_play` | `mixer:rate-double` |
  | `voices_full` | `with_every_voice_busy_a_sound_is_skipped_and_said_and_what_plays_goes_on` | `mixer:capacity` |
  | `gain`, `copies` | `copies_stop_alone_and_volumes_reach_one` | `mixer:gains` |
  | `ogg_44k` | none | `decoder:fmt_44k_s.ogg` |
  | `wav_22k`, `ogg_22k`, `wav_48k`, `ogg_48k` | none | `decoder:<file>`, `mixer:resample-mono-up`, `mixer:resample-down` |

  `silence`, `onset` (the pulse-latency cell plays it too), `wav_44k` (the
  one proof that the path to the device changes no sample) and `crossfade`
  (the only one that reads the player's music clock) have none and stay
  recorded. Limits on the table:
  - No case resamples 22 kHz to 44.1 kHz: `resample-mono-up` goes to 48 kHz.
  - The `in_house` tests don't run on wasm: the browser keeps its
    recordings, or gets those tests on wasm first.
  - Before recordings go on Windows and macOS, run `cargo xtask
    sound-parity mixer` and the decoder cells there, or argue in the ADR
    that integer code needs one system. macOS needs the `in_house` tests on
    the pull request.
  - Add an `in_house` test of an Ogg effect and of a 22 kHz mono one, and a
    short test of pause, volume and rate through `Player` on the null
    output: `Player`, between a request and the backend, is in none of
    these checks but through `crossfade`.
  - The injected faults `rate`, `loop` and `clipping` break recordings of
    scenarios that would go: move them to `wav_44k` and `onset`.
  - A scenario goes only after its twin is shown to fail: break the mixer or
    the backend that way on a scratch branch and see the check go red.

  An estimate from the scenarios' lengths plus 0.6 s each: the 14, recorded
  twice, take about 89 s on a native system.
- **Then build it.** `sound-parity.yml`, `crates/xtask/src/sound_parity*`,
  `tools/sound-parity/` (`capture.py`, `scenarios.ron`, `budget.ron`) and
  CI's `sound-parity` job are reshaped as the ADR decides. The workflow,
  the job and `tools/sound-parity/` keep their names, as 3942 kept them:
  about 160 files name them, and the README says what the gate is.
- **The target, measured.** On a PR that runs the gate, its critical path
  of runner time is under 10 minutes: from the first sound job's start to
  the judge's end, leaving out time spent queued for a runner. This
  includes the build, the corpus, every recording and the judge. It is
  read from the jobs API (`gh api .../actions/runs/<id>/jobs`): the
  longest chain of `needs`, each job's `completed_at` less its
  `started_at`. Three ordinary runs, of pull requests that run the gate,
  are each under 10 minutes, and the notes name them.
  `tools/ci-jobs.ron`'s `sound-parity` entry
  (or its renamed entry) is lowered to what those runs measured, so
  CI holds the new time from here on.
- **No mandatory cell lost.** Every mandatory cell 3079 leaves is checked
  after this ticket, but those 4702 names, which no change to the engine
  can fail, on the PR or where the ADR moved it. The ADR's table
  maps each old cell to its new check. No limit in `budget.ron` is
  loosened (a moved cell keeps its number, or a count replaces a time
  with its own measured limit and a `raises` entry where the check needs
  one). `AGENTS.md` rule 6: the gate is reshaped, never weakened.
- **A tool the gate runs on CI** (a callgrind-style counter, say) is a
  CI tool, never shipped or linked into a game, so the license rule for
  shipped code ([ADR-0002](../../docs/adr/0002-inherited-rules-layers-determinism-skins-actions-tests-licenses.md) §8) doesn't apply. The ADR names its license
  anyway, and a new Rust crate it adds passes `cargo deny` as usual.
- **If the target can't be met** without dropping a cell a PR's change
  can break, the ADR says by how much and why. That is a question for
  Nick (`ask-nick`) before the gate is built, never a cell quietly
  dropped.

**Out (do not do):**
- Removing quad-snd, its half of the gate, or the give-up chain: 3079.
- Running the gate's own tests once (4271 does it).
- The `sound` filter of `changes.yml`: 3908 narrows it.
- The Intel runner of `sound-macos`: 3359 (done) removed it (decision of
  2026-11-29, `D-2026-11-29.7`).
- The macOS recorder losing frames when the runner's machine stops.
  This ticket may delete or shorten the recordings it fails in; it
  doesn't fix it. **From 4228 (done):** every process of the macOS job
  that records shares one ledger in `--dir` (`mac-patience.json`), and a
  runner that keeps losing frames is given up at once (`this runner
  keeps losing frames`: the job's second play past its quick tries, its
  104th lossy recording, or a play past its window), to be re-run on a
  fresh runner by `flaky rerun`, which reads the `runner given up`
  annotation it prints (4234, done). A recording path this
  ticket adds goes through `whole` with `mac_patience(dir)`, as
  `waits_bursts_out` refuses any other. **From 3363
  (done):** the macOS in-house gap nobody owned was Core Audio running
  the playing process's I/O late, and a macOS timing with its shape is
  recorded again as one that lost frames (`skipped`, `output_owns`,
  `tools/sound-parity/capture.py`), so a runner in a burst takes longer
  here too. **From 4045 (done):** a macOS play still losing
  frames after six tries is recorded again for up to 300 s
  (`MAC_WINDOW_S`, `tools/sound-parity/capture.py`), on one play of a
  job at most since 4228: on a runner in a burst the macOS job takes
  that much longer, which the ten minutes are measured against.
- New sound features, new codecs, or any change to the in-house backend's
  behaviour.
- The Playdate bake's checks, which aren't part of this gate.

**Estimated size:** about 1,400 lines (code 700, tests 300, ADR and docs 400).

**Split:** past 900 lines, split off the moves the ADR picks after the
first two (in the order of minutes saved) into a new ticket blocked on
this one, with the ADR and the target staying here.

## Implementation steps

1. Read 4261's completion notes: the jobs it left and their times.
2. Read 3079's completion notes: what of the gate it left, and its final
   matrix's run. Time each step of the legs from a run after 4261, and
   split build from work in *The corpus* by the log's timestamps.
3. Prototype the candidates on a scratch branch: run the null-output
   correctness cells, a counted-instruction measure of the decoders and
   mixer, the corpus's two ways and a shared build. Note each one's
   minutes and what it checks.
4. Write the ADR: the map of cells, what runs on each PR, what runs on
   `main` or on a schedule and why, the measured minutes, and the
   rejected options with their numbers.
5. Reshape `sound-parity.yml` and the xtask judge (`sound_parity.rs`,
   `sound_parity/`) as the ADR says. Move the cells, and delete the
   scenarios that serve none.
6. Delete the retry, noise and spread code that only the moved cells
   used. Update `budget.ron`: each new count's limit comes from measured
   runs, each moved cell keeps its number, and `version` and `raises` are
   updated where `cargo xtask sound-parity budget --base` needs them.
7. Put three ordinary runs and their per-job minutes in the notes.
   Lower `tools/ci-jobs.ron`'s entry. Run the gate 20 times on one commit
   with `calibrate.yml`.
8. Docs: `tools/sound-parity/README.md`, the `run-gates` skill's pages
   that name the sound jobs, and `docs/platform-backends.md` where it
   names the gate (the `document` skill).

## Acceptance criteria

- [ ] An ADR records the gate's shape, the map from every mandatory cell 3079 left to its new check, and the minutes measured for each option.
- [ ] Three ordinary runs, each with a critical path under 10 minutes, queue time left out (the runs and the minutes in the notes).
- [ ] Nick's answer to Q5 is in `docs/decisions.md`, and the gate follows it.
- [ ] No recorder has a `needs`, and a failed cell of any platform still re-runs the job that recorded it (4261's tests, kept).
- [ ] Each cell read from a device and left on a pull request has its false-fail rate and its number of runs beside its limit, and the ADR has the whole gate's rate.
- [ ] 20 runs of the reshaped gate on one commit (`calibrate.yml`, linked in the notes) are all green.
- [ ] The retry, noise and spread code that only the moved cells used is gone, and the notes give the gate's lines before and after.
- [ ] Every mandatory cell is checked on the PR or where the ADR moved it, and a job that runs off the PR opens an issue when it fails.
- [ ] No limit in `budget.ron` is loosened; a new count's limit comes from measured runs.
- [ ] `tools/ci-jobs.ron` holds the new time for the sound gate.
- [ ] An injected slowdown and an injected wrong sample still fail the gate (the gate's own tests, as for the old one).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the judge on recorded numbers for each moved cell: a pass, a
  wrong sample, a slowdown, and missing evidence failing.
- Integration: the reshaped workflow on CI, in the three runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
