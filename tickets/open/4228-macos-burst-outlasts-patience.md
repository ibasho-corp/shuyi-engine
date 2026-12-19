---
id: "4228"
title: "The macOS recording job fails when a burst of the runner's machine stops outlasts 4045's five minutes"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4228 — The macOS recording job fails when a burst of the runner's machine stops outlasts 4045's five minutes

## Context

4045 (done) made a macOS play that keeps losing frames wait out a burst of
the runner's machine stops: after six quick tries it is recorded again
every 15 s while under 300 s from its first try (`MAC_WINDOW_S`), and a
step spends at most 900 s on such tries (`MAC_BUDGET_S`,
`tools/sound-parity/capture.py`, `Patience`). The window was three times
the longest burst its calibrations saw: 97 s or more (4045's completion
notes).

It didn't hold. In calibration run 50227763334 (3363's, commit
`de4d2650`, 20 runs of `sound-parity`), run 11's `sound-parity-macos` job
(154910343877) failed with "the recorder lost frames 1 times (the machine
stopped 19 ms at frame 15872), in each of 16 recordings over 297 s".
About 470 recordings in that job lost frames and were made again, against
3 to 32 a job in 4045's last calibration (50160650942). The failure was
in the step that measures noisy timings again: quad-snd's
`decoder-speed:ogg` read inconclusive twice, so `capture.py macos
--perf-only --only macos` recorded its timings a third time, in a new
step with a new `Patience`, and the burst outlasted it. The job uploaded
its recordings (artifact `sound-parity-macos-run-11`, 17200433470; it
expires about 2027-03-18).

Why 4045's fix didn't hold: it sized a fixed window from the bursts it
saw, and a runner can stay bad longer than any window. The class is a
macOS job on a runner that loses frames for minutes on end: every play,
step and tool of the job that records the loopback (`whole`,
`write_mac_device_loss`, `loopback_test.py`, the `--perf-only` re-runs).

Seen once in 20 runs on 3363's fix; 4045's two calibrations on its own
fix (40 runs) saw none.

The job has no bound of its own past its 90-minute timeout
(`.github/workflows/sound-parity.yml`, `sound-parity-macos`). Each
process that records keeps its own 900 s budget: `loopback_test.py`, the
main `capture.py macos` step, and up to four `--perf-only` re-runs in the
step that measures noisy timings again (two platforms, two attempts
each). A `Job(...)` entry in `tools/flaky.ron` matches any failure of the
job, whatever it says, and `flaky-rerun.yml` re-runs a run once.

3363 (done) adds a refusal of its own to macOS timings (`skipped`), and
run 11's four such refusals came amid the recorder's losses: they spent
the same patience.

## Nick input

None.

## Open questions

- Q1 [fact] How long did run 11's burst last, and did it stop? | default: it ran to the job's end | settled by doc: step 2 reads job 154910343877's log for it
- Q2 [fact] Does a `Job` entry re-run the job on any failure, once? | default: yes | settled by doc: `tools/flaky.ron`'s header, `.github/workflows/flaky-rerun.yml`
- Q3 [fact] Which paths record the loopback, each with its own budget? | default: four kinds | settled by doc: the Context, from `capture.py`, `loopback_test.py` and `sound-parity.yml`
- Q4 [fact] Is the job bounded short of its 90-minute timeout? | default: no | settled by doc: the Context
- Q5 [technical] (needs Q1) The class's fix: a job-wide budget, an early fail-fast, or both? | default: both | settled by agent: *Scope*, the first two bullets of *Fix the class*
- Q6 [technical] (needs Q5) Where do the processes share the budget? | default: a file in `--dir` | settled by agent: *Scope*
- Q7 [technical] (needs Q5) Does `MAC_WINDOW_S` change? | default: no, it stays a play's limit | settled by agent: *Scope*
- Q8 [technical] Does 3363's `skipped` refusal count toward it? | default: as any `LostFrames` does | settled by agent: *Scope*
- Q9 [technical] An ADR? | default: no, a refinement of 4045's fix in a CI tool | settled by agent: here
- Q10 [fact] Is 20 runs enough, at 1 in 20? | default: no proof alone; the guard replays run 11's shape | settled by agent: *Acceptance criteria*
- Q11 [fact] (needs Q1) Would the loopback test's first plays have caught run 11? | default: yes | settled by doc: job 154910343877's log, 05:22:54 to 05:22:59 (its one play lost nothing), and the 39 other jobs of 50227763334 and 50160650942 (none lost any there)
- Q12 [technical] (needs Q11) What, then, fails a runner at once? | default: the loopback test's plays | settled by agent: *Scope*, the second bullet of *Fix the class*, from the 40 jobs' logs
- Q13 [technical] (needs Q12) Does a job-wide time budget stay beside it? | default: yes, `MAC_BUDGET_S` | settled by agent: *Scope*, the first bullet of *Fix the class*
- Q14 [technical] Who re-runs a given-up runner once this ticket's `Job` entry goes? | default: the entry | settled by agent: *Scope*, the third bullet of *Fix the class*: a narrower `Log` entry under 4234, which makes it the ledger's no more

## Scope

**In:**
- **Meanwhile, a ledger entry:** `tools/flaky.ron` gets
  `Job("sound-parity / sound-parity-macos")` with ticket `"4228"`,
  `seen: "2026-12-18"`, `rate: (failed: 1, runs: 20)` and its run, in
  this ticket's first commit; its last removes it.
- **Find the burst's shape** from job 154910343877's log (each
  `::warning::` line has its time): when the losses began, whether they
  stopped at all, how often they came, and whether a fresh runner would
  have been better than waiting.
- **Fix the class, not the window:** a macOS job on a runner that keeps
  losing frames ends in bounded time and is recorded again elsewhere,
  never passed:
  - one ledger for the whole job: `mac_patience(dir)` keeps what the job
    has spent in a small file under `--dir` (`mac-patience.json`,
    outside the uploaded platform folders), so `loopback_test.py`, the
    main step and every `--perf-only` re-run share it, and a macOS
    recording made under a patience with no ledger is refused, as 4045
    refuses one made outside a retry. It counts the job's lossy
    recordings and its plays that lost every quick try. A time budget
    past the quick tries (`MAC_BUDGET_S`) goes: once a second such play
    fails the job it can't bind (one window, 300 s, against 900 s), and
    it never counted the quick tries, which were most of run 11's
    losses;
  - a runner that keeps losing frames fails at once, saying `this runner
    keeps losing frames`: the job's second play to lose all its quick
    tries (`MAC_BURSTS`, 1 allowed), its 75th lossy recording
    (`MAC_LOSSY`), or a play whose window runs out. From the 40 jobs'
    logs: run 11's loopback test lost nothing, so its first plays can't
    tell; the 39 healthy jobs had at most one play past its quick tries
    and at most 37 lossy recordings (32 in 4045's set), and run 11 had a
    second such play 31 minutes in and its 75th 38 minutes in, failing
    at 53;
  - a given-up runner is recorded again on a fresh one: the `Job` entry
    gives way to `Log(job: "sound-parity / sound-parity-macos", text:
    "this runner keeps losing frames")` under 4234, which teaches
    `flaky rerun` a runner the job gave up itself. A second macOS job in
    the run would break ADR-0239's one macOS runner a pull request;
  - `MAC_WINDOW_S` stays a play's limit. A wider window alone is the fix
    that didn't hold. 3363's `skipped` refusals count as any
    `LostFrames` does.
- **The guard:** a test of `capture.py` (`capture_test.py`) that fails
  if a burst longer than the window passes, or makes the job run past
  its bound, in any of the class's paths.
- **Confirm:** one `calibrate.yml` dispatch of `sound-parity` (20 runs).

**Out (do not do):**
- 3363's refusal (done) of a timing's nothing from a cycle's edge (`skipped`).
- The timing cells' flakes (`decoder-speed:ogg` inconclusive, the
  injected slowdown's reading): 4222 reshapes the gate's timings.
- The loopback driver and its install (3348's).

**Estimated size:** about 400 lines (code 120, tests 180, data and docs
100).

## Implementation steps

1. Add the `tools/flaky.ron` entry (*Scope*); run `cargo xtask flaky
   matrices` and `cargo xtask ticket-lint`.
2. Read job 154910343877's log and write the burst's shape, with times,
   in the completion notes.
3. Write the guard test first, failing on a burst longer than the window.
4. Fix the class (*Scope*), every path that records the loopback.
5. A `calibrate.yml` dispatch on a scratch branch; read its 20 jobs.
6. Replace the `tools/flaky.ron` entry with 4234's (*Scope*); update
   `tools/sound-parity/README.md`'s paragraph on the runner's stops.

## Acceptance criteria

- [ ] The completion notes give run 11's burst with its times.
- [ ] A test fails when a burst longer than the window passes or runs the
      job past its bound (checked once with the fix taken out), named on
      the `Guard:` line.
- [ ] 20 calibration runs on the fix show no `sound-parity-macos` failure
      from lost frames, or one the fix ends as it says. At 1 in 20 that
      proves little alone: the guard replays run 11's burst.
- [ ] `tools/flaky.ron` holds no entry for 4228 at the end.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (Python): `tools/sound-parity/capture_test.py`, a burst longer
  than the window in each path of the class.
- CI: one `calibrate.yml` dispatch of 20 runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*

## Progress

- Step 1: `Job` entry in `tools/flaky.ron`; `flaky matrices` and `ticket-lint` ok. Questions Q11 to Q14 settled from 40 jobs' logs (run 11's loopback test lost nothing; the healthy jobs' most: one play past its quick tries, 37 lossy recordings), the scope rewritten, 4234 written. Next: the guard test.
- Steps 3 and 4: the guard (`capture_test.py`'s `JobLedger`, and `Burst`, `EveryMacRecording` updated) written first, failing at import; the fix in `capture.py` (`Patience.charge`, `RunnerLosesFrames`, `mac_patience(job)`), `loopback_test.py` (`DIR`), `sound-parity.yml`, the README. 99 tests pass; with `charge` taken out 15 checks fail, with the ledger unread 14. Next: the calibration dispatch.
