---
id: "4009"
title: "The Windows sound job's endpoint move hangs now and then, and its runner dies 45 minutes later with no log"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4009 — The Windows sound job's endpoint move hangs now and then

## Context

Found by ticket 3996. Twice the job `sound-parity / sound-parity-windows`
(`.github/workflows/sound-parity.yml`) ended `failure` with no log at all
(the jobs API's logs answer 404, the run page says BlobNotFound), each in
the step "Move the default endpoint while music streams" (`capture.py
windows --move-device`, `write_device_move` and `move_and_listen` in
`tools/sound-parity/capture.py`, ticket 3365):

| Run | Job | Job started | Step started | Job ended |
| --- | --- | ----------- | ------------ | --------- |
| 49453790831 (PR #974, no sound code changed; reported by its session) | 152234732467 | 03:20:23 | 03:48:17 | 04:33:26 |
| 49663325364 (3996's calibration, run 3) | 152967662210 | 22:28:00 | 22:55:55 | 23:41:04 |

The step takes 16 seconds in every one of that calibration's 19 other
Windows jobs. In both failures it was still running 45 minutes after it
started (45 min 9 s each time), and the job ended 73 minutes after it
started, under no `timeout-minutes` of the workflow's (the Windows job sets
none; the macOS job's is 90). The steps after it never ran, so no artifact
was uploaded and the judge was skipped. Whether `capture.py` hung (in
`wasapi.set_default`, the `Loopback`, the probe's process) or the runner
itself went away is unknown: there is no log to say.

`tools/flaky.ron` lists the job, naming this ticket, so CI re-runs a run
whose only failure it is.

## Nick input

None.

## Open questions

- Q1 [fact] Did `capture.py` hang, or did the runner go away? | default: unknown
  until a log says | settled by doc: tools/sound-parity/install-endpoint.ps1:28
  (both jobs' check-run annotation: "The hosted runner lost communication with the
  server"; the VM died, so no line it printed survived)
- Q2 [fact] (needs Q1) What on the runner can stop it in the move alone? | default:
  the second Scream endpoint | settled by doc: tools/sound-parity/install-endpoint.ps1:28
  (Scream 4.0's `savedata.cpp`: one static work item shared by every stream)
- Q3 [technical] (needs Q2) Where is the fix: `capture.py`, `wasapi.py`, the probe,
  or the endpoint's install? | default: the install, where the cause starts |
  settled by agent: Scope, In
- Q4 [technical] The watchdog's bound and the step's limit | default: 120 s and 5
  minutes | settled by agent: tools/sound-parity/capture.py, `MOVE_BOUND_S`

## Scope

**In:**

- Make a hang in the step say where it is, before anything else: a time
  limit on the step (`timeout-minutes`), and in `capture.py` a watchdog
  that, past a bound well over the step's 16 seconds, prints each thread's
  stack (`faulthandler.dump_traceback`) and fails the step with what it
  was waiting for. A log that outlives the runner too, where one can: the
  step's output flushed line by line.
- From the next sighting's log, find the hang and fix it in `capture.py`,
  `wasapi.py`, the probe or the endpoint's install (`install-endpoint.ps1`),
  where it starts. The jobs' annotations already say the runner died (Q1),
  and Scream's driver says why (Q2): its fix is in the install.
- `tools/flaky.ron`'s entry naming this ticket goes with the fix.

**Out (do not do):**

- Dropping the endpoint-move cell or its step.
- The in-house backend's own move logic (`shuyi-sound-out`'s watch), unless
  the log shows the hang is there.

**Estimated size:** about 300 lines (code 120, tests 120, docs 60).

## Implementation steps

1. Add `timeout-minutes` to the step (a few minutes) and the watchdog to
   `write_device_move`, with a test in `capture_test.py` that a stuck wait
   is reported with its stacks and fails.
2. Dispatch a 20-run calibration (`calibrate.yml`, `job=sound-parity`) to
   catch a sighting with a log; read where it hung.
3. Fix the hang where it starts, with a test that puts the cause back.
4. A 20-run calibration with no Windows job lost in the move step.

## Acceptance criteria

- [x] A hang of the move step fails within its time limit, its log naming
      the wait and each thread's stack.
- [x] The hang's cause is named from a log, and fixed.
- [x] A 20-run calibration with no `sound-parity-windows` job failing in
      the move step.
- [x] `tools/flaky.ron` names no done ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `capture_test.py`, the watchdog on a wait that never ends.
- Integration: the 20-run calibrations.

## Completion notes

It wasn't a hang. Both lost jobs carry GitHub's check-run annotation "The
hosted runner lost communication with the server": the runner's VM died in
the move step, which is why no log survived, not even the earlier steps',
and no post step ran. What dies there and nowhere else is Scream's driver
with two endpoints: in Scream 4.0's `savedata.cpp`, every stream of every
Scream endpoint shares one static work item (`CSaveData::m_pWorkItem`).
Each stream that opens allocates it anew, each that closes frees it, and
`WriteData` queues it. With two endpoints, a stream closing while the other
plays frees the work item under the other, whose next write queues a freed
(or null) item, and the kernel stops. One endpoint never has two render
streams, so the steps before the move never meet it.

The fix: `install-endpoint.ps1` sets Scream's `UseIVSHMEM` option before
the driver installs (it reads it once, as it loads), and fails if the
install took it away. In IVSHMEM mode with no shared-memory device, as on
a runner, each stream's `WriteData` returns before the work item, and
nothing goes to the network either. The loopback records the system's mix
above the driver, and the stream's clock (its timer and DMA position,
`minstream.cpp`) is the same in both modes, so the recordings and timings
don't change: no Windows cell failed in the calibration below.

For a stuck step that isn't the runner's death: the step's
`timeout-minutes: 5`, `PYTHONUNBUFFERED`, and `capture.py`'s `Watchdog`,
which past `MOVE_BOUND_S` (120 s, against the step's 16) prints what it
waited for and every thread's stack (`faulthandler`) and ends the process
with 1. Its `::notice::` lines at each move, the probe's end and the report
are what should outlive a runner that dies, as the runner sends a step's
annotations while it runs and its log only at the end. That is read from
the runner's behaviour, not yet seen in a death.

Calibration run 49724715213 (20 runs of 11e7e3615, with the fix): all 20
`sound-parity-windows` jobs passed, the move step included, and no Windows
cell failed. Its failures were macOS's: `macos slowdown:decode_ogg_ms` in
runs 2 and 7 (its second and third sightings with 3996's run 2: ticket
4044), and the macOS recording job in runs 11 and 16, each on a play whose
six recordings all lost frames (ticket 4045). Each has a `tools/flaky.ron`
entry naming its ticket.

Deviations:

- Steps 2 and 3: no calibration was run to catch a sighting with a log. The
  jobs' annotations, read with `gh api .../check-runs/<job>/annotations`,
  already said the runner died, which no log of the step could, and
  Scream's source said why (Open questions Q1, Q2). The fix went into the
  endpoint's install, which the scope named only as `capture.py`,
  `wasapi.py` or the probe; the scope now names the install too (Q3).
- The first criterion is held by `capture_test.py`'s `Watchdog` tests and
  the step's limit, not by a hang in CI: none came.

Guard: `capture_test.py`'s `ScreamMode` test fails if `install-endpoint.ps1`
installs Scream without the option set first, or drops its check after the
install; the script itself fails the job when the install leaves the option
off. The option is the driver's, so it covers every Scream endpoint the job
makes.
Follow-ups: 4044, 4045
Book: none, CI's tooling changed, no public item.
Skills: none, no schema, template, format or problem code changed.
Behaviour: none, nothing a game runs changed.
No break.
Coordinated: 3994 (#997 lands first; 4009 merges main after it, its hunks apart)
Coordinated: 3998 (both drop a neighbouring `tools/flaky.ron` entry; whoever merges second keeps both removals)
Coordinated: 3999 (apart in `tools/flaky.ron`, the README and `footprint.ron`; asked whether IVSHMEM mode moves Windows timings: by Scream's source no, and no Windows cell failed in 49724715213)
Coordinated: 3963 (apart in `footprint.ron`; whoever merges second merges)
