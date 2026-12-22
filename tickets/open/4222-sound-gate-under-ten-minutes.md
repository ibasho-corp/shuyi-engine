---
id: "4222"
title: "After quad-snd, the sound gate becomes one that checks the in-house sound alone and finishes in under 10 minutes"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3079"]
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
seconds. In `main`'s CI run 50107297881 (2026-12-17), the sound jobs ran:

| Job | Minutes | Its long steps |
| --- | --- | --- |
| `sound-parity-windows` | 29.4 | the corpus 3.0, building both probes 3.4, recording both backends 13.1, measuring noisy timings again 5.5 |
| `sound-parity-macos` | 24.9 | the corpus 3.4, building both probes 4.0, recording both backends 16.5 |
| `sound-macos (macos-15-intel)` | 14.5 | |
| `sound-macos (macos-15)` | 5.1 | |
| `sound-linux-floor` | 3.1 | |
| `sound-parity` (Linux and the judge) | about 44 (run 50038269324) | building the probe natively and for the web 4.4, recording both native backends 12.9, recording the web backend on its real loader 15.7, the gate 1.8 |

`sound-parity` `needs: [sound-parity-windows, sound-parity-macos]`, so it
records only after both are done. From the run's start at 16:56 it was
still running at 18:11. Nick's word, 2026-12-17: the matrix "still often
takes nearly 1h". When quad-snd goes, he wants the gate made into a sound
gate that costs far less, aiming at **under 10 minutes**.

Half the recordings go with quad-snd's side. That is not enough by itself:
the in-house side alone would still record for about 6–8 minutes on each
platform, after a build and a corpus of 3–4 minutes each, and Linux would
still wait for the others.

The cold read of 2026-12-17 raised 22 questions (13 fact, 8 technical, 1
look, none product). Most of the facts are what 3079 left, which step 1
reads. Q1 to Q4 below changed the text.

**Its limits keep needing tickets.** From `git log --numstat` (2026-12-21),
the gate has added 20,180 lines and the sound it checks about 17,100.
`budget.ron` has 23 commits and `capture.py` 26. Most of the later ones
move a timing limit that failed a change which did nothing: 3385 raised a
Linux latency limit set from 20 runs from 0.64 to 0.81, and 4045's macOS
retry was reworked by 4228 within days. Nothing says how often a limit
fails such a change. 2926 was to work that out with a noise model for each
cell, half of them quad-snd's, which 3079 deletes. It is folded in here,
for the timing cells that stay on a pull request.

**Either order with 3908:** if 3908 is done, start from its narrowed `sound` filter; if not, leave the filter to 3908. Either way this ticket gives the Linux leg no `needs`.

**Either order with 4258:** if 4258 is done, every path that records a scenario from a real device keeps its refusal of a step the runner played late (`refuse_late_steps`); if not, nothing to do (4258 adds it to the gate it finds).

**From 4202 (done):** the `ports` jobs (`sound-linux-floor`, `sound-macos`) don't run on a pull request, and the target below leaves them out.

## Nick input

**Decision**, before the gate is built (step 3's ADR has the numbers).
Nick set the target (under 10 minutes, 2026-12-17). How the gate meets it
is technical but for one thing, which is Nick's, as `AGENTS.md` rule 6
says a gate is never weakened:

> Today every change to sound is checked for being right and for being
> fast. The right-or-wrong checks give the same answer every time. The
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
- **Decide the gate's shape first, in an ADR** (the `write-adr` skill; it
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
    move, latency, underruns, and the browser's real loader.
  - **Counted work for speed.** On Linux, decoder and mixer speed can be
    read as counted instructions (a callgrind-style count) rather than
    wall time on a shared runner. A count doesn't vary, so it needs no
    re-measuring, like Windows' 5.5-minute step, and no median of noisy
    pairs. The device's own timings (`own`) stay wall time.
  - **Build once, cache the corpus.** One build job makes the probes for
    every leg (native per OS, and the web), or each leg's build is cached
    so a PR that changed no sound crate doesn't rebuild. The corpus
    (3–3.4 minutes on each leg) is cached on a hash of `corpus.ron` and
    what makes it.
  - **Parallel and sharded legs** (the Linux part came from 3908). No leg
    waits for another. The Linux recording becomes a job of its own with
    no `needs`, which records its own inconclusive timings again, as the
    others do. The judge keeps the name `sound-parity`, and only it waits,
    for the artifacts. `tools/flaky.ron`'s `matrices` entry names the
    Linux recorder for the Linux and browser cells, so a failed one
    re-runs the job that recorded it. A leg whose recordings still exceed
    the target splits its scenarios (`scenarios.ron`) across runners.
  - **Fewer, shorter recordings.** Each device scenario is cut to the
    shortest that still exercises what it checks, and the ADR names
    which mandatory cell each scenario serves. A scenario that serves
    none goes.
  - **What runs where, the shape to start from.** A pull request runs
    the checks that give the same answer every time (the mixer and the
    decoders, bit-exact on the null output), and one short recording per
    system and in the browser: is it heard, with no gap? If Nick says yes
    (Q5), the CPU, memory, latency and spread cells run weekly on `main`,
    and a failure opens one issue, as `security.yml` does for `advisory`.
    The ADR says what a pull request could then break unseen for up to a
    week. If the answer is no, a cell a PR's change can break stays on the PR.
  - **A timing cell that stays on a pull request** states its false-fail
    rate, worked out from its stored runs, and how many runs its limit
    needs (from 2926).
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
  after this ticket, on the PR or where the ADR moved it. The ADR's table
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

1. Read 3079's completion notes: what of the gate it left, and its final
   matrix's run. Time each step of the in-house-only legs from that run,
   as in the table above.
2. Prototype the candidates on a scratch branch: run the null-output
   correctness cells, a counted-instruction measure of the decoders and
   mixer, a cached corpus and a shared build. Note each one's minutes
   and what it checks.
3. Write the ADR: the map of cells, what runs on each PR, what runs on
   `main` or on a schedule and why, the measured minutes, and the
   rejected options with their numbers.
4. Reshape `sound-parity.yml` and the xtask judge (`sound_parity.rs`,
   `sound_parity/`) as the ADR says. Move the cells, delete the
   scenarios that serve none, and make the legs parallel.
5. Delete the retry, noise and spread code that only the moved cells
   used. Update `budget.ron`: each new count's limit comes from measured
   runs, each moved cell keeps its number, and `version` and `raises` are
   updated where `cargo xtask sound-parity budget --base` needs them.
6. Put three ordinary runs and their per-job minutes in the notes.
   Lower `tools/ci-jobs.ron`'s entry.
7. Docs: `tools/sound-parity/README.md`, the `run-gates` skill's pages
   that name the sound jobs, and `docs/platform-backends.md` where it
   names the gate (the `document` skill).

## Acceptance criteria

- [ ] An ADR records the gate's shape, the map from every mandatory cell 3079 left to its new check, and the minutes measured for each option.
- [ ] Three ordinary runs, each with a critical path under 10 minutes, queue time left out (the runs and the minutes in the notes).
- [ ] Nick's answer to Q5 is in `docs/decisions.md`, and the gate follows it.
- [ ] Each timing cell left on a pull request has its false-fail rate and its number of runs beside its limit.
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
