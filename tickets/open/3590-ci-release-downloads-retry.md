---
id: "3590"
title: "The Linux launcher check waits for the game instead of ten seconds, and one bad request for the Windows sound driver no longer fails its job"
type: bug
milestone: "Engine: in-house platform"
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3590 — The Linux launcher check waits for the game, and the Windows sound driver's download tries again

## Context

Two CI steps still fail for reasons outside the change.

**The launcher check** (`tools/export-check/launcher.sh`, CI's `bench`
job). It starts the packed game under `strace`, sleeps 10 seconds, kills
it, then greps the trace. On a slow runner the game hasn't got to its
music folder by then. Job logs 154941716959 (2026-12-18) and 156438230058
(2026-12-21) both end about 12 seconds after the line before with
`launcher: the program didn't find its music folder beside it`.
`tools/flaky.ron` has no entry for the step.

**The Windows sound driver.** Ticket 2068's two calibrations of the sound
gate (20 runs each, 2026-12-01) lost four `sound-parity-windows` jobs out
of 40 before anything was measured: CI run 46569272573 jobs 2, 3 and 14,
and CI run 46571460598 job 14. Each failed in its first step:
`Invoke-WebRequest` of Scream's release zip answered `618 jwt:expired`
from GitHub's release CDN. That is `tools/sound-parity/install-endpoint.ps1`,
line 20 now, still one bare request. The file is pinned by a SHA-256,
which stays.

This ticket first asked for retries on CI's `yq`, `actionlint` and zola
downloads too, with a check over every `curl`. 4232 and 4233 did both.

**Either order with 3362:** if 3362 is done, move its wait on this check's trace onto the new wait too; if not, 3362 uses the new wait.

**Either order with 4252:** if 4252 is done, its re-run covers the driver's download: check that its list of network errors holds the 618 line, and leave the loop below out; if not, add the loop.

## Nick input

None.

## Scope

**In:**
- `launcher.sh` reads the trace every half second, for at most 60
  seconds, until it holds the program's start, its pack and its music
  folder, then checks the game is still running. A timeout names what
  was missing.
- That wait is a function of its own (a script `launcher.sh` calls with
  the trace's path and the three patterns), so a test can run it on a
  trace written late.
- The pinned Debian image is pulled first, under `scripts/retry.sh`, not
  by the first `docker run`.
- `install-endpoint.ps1`: a loop round the `Invoke-WebRequest` that tries
  again on any exception, with waits like `scripts/retry.sh`'s. Not
  `-MaximumRetryCount`, which retries only 304 and 400–599, so never the
  618. The hash check stays after it.

**Out (do not do):**
- A check that reads PowerShell. `install-endpoint.ps1` holds the only
  download a workflow runs in a `.ps1`.
- Caching or mirroring the driver (Scream's license and size are their
  own question).
- The sound gate's timing cells (4222).

**Estimated size:** about 90 lines (scripts 50, test 40).

## Implementation steps

1. Move the wait into its own script and call it from `launcher.sh`.
2. Test it, beside xtask's other tests of `tools/` scripts: a trace that
   gains its lines after a second passes, and one that never gains the
   music folder fails naming it. The test passes a short limit.
3. The image's pull, then the driver's loop (see the 4252 clause).

## Acceptance criteria

- [ ] The launcher check passes when the game takes 20 seconds to reach
      its music folder (the test, scaled down), and fails naming the
      music folder when it never does.
- [ ] The driver's download survives one failed request, by the loop or
      by 4252's re-run. If by the loop, a run of the Windows sound job is
      named in the notes.
- [ ] Guard (AGENTS.md rule 14): the test of the late trace, over the one
      wait the launcher check has.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the wait on a late trace, a complete one and one with a line
  missing.
- Integration: the `bench` job's launcher step on the PR.

## Completion notes

*(Filled in by the session that completes the ticket.)*
