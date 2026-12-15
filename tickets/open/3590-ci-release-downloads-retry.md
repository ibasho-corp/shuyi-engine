---
id: "3590"
title: CI's downloads from GitHub releases retry, and the Windows sound job stops failing on one
type: bug
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3590 — CI's downloads from GitHub releases retry, and the Windows sound job stops failing on one

## Context

Ticket 2068's two calibrations of the sound gate (20 runs each, 2026-12-01) lost four
`sound-parity-windows` jobs out of 40 before anything was measured: CI run 46569272573
(revision `ffaa8ece`) jobs 2, 3 and 14, and CI run 46571460598 (`0134428d`) job 14.
Each failed in its first step, `tools/sound-parity/install-endpoint.ps1` line 15:
`Invoke-WebRequest` of Scream's release zip from
`github.com/duncanthrax/scream/releases` answered `618 jwt:expired` from GitHub's
release CDN, so the job made no recording and the gate judged no Windows cell
("no matrix" in the calibration's summary). A failed install is the whole job's, so
`tools/flaky.ron` has no cell for it and CI re-runs nothing.

The class is every download CI makes from a GitHub release with one try:

- `tools/sound-parity/install-endpoint.ps1` (Scream, ticket 3031);
- `.github/workflows/ci.yml`'s `yq` (about line 791) and `actionlint` (about line 841);
- `scripts/setup-zola.sh` (zola, used by `.github/actions/setup-zola`).

Each already pins its file by a SHA-256, which stays. No earlier ticket fixed this
(searched `tickets/done` for `jwt`, `Invoke-WebRequest`, `retry` and `download`;
2047 is the Windows recorder losing frames, not the install).

## Nick input

None.

## Scope

**In:**
- Each download above tries again, a few times with a pause between, on a failed
  request, and still checks its hash.
- A guard over the class: a `cargo xtask` check, or a test of an existing one, that
  fails a `curl`, `wget` or `Invoke-WebRequest` of a `releases/download/` URL in
  `.github/`, `scripts/` or `tools/` that goes round the retry.

**Out (do not do):**
- Caching or mirroring the files in this repository (Scream's license and size are
  their own question).
- `scripts/setup-linux.sh`'s rustup install, which isn't a release download.
- The sound gate's timing cells (2068, done).

## Implementation steps

1. Add the retry: `curl --retry 5 --retry-all-errors --retry-delay 5` in the shell
   ones (with `-f`, `--retry-all-errors` retries any status, 618 included). In
   `install-endpoint.ps1`, a loop of at most five tries around the whole
   `Invoke-WebRequest`, a pause of 5 seconds between, that retries on any exception:
   not `-MaximumRetryCount`, which retries only 304 and 400–599, so never the 618
   the CDN answered.
2. Write the guard (step **In**), with a test that a bare download fails it and each
   form of step 1 passes.
3. Run the Windows sound job a few times (`calibrate.yml`, `-f job=sound-parity -f
   count=10`) and name the run in the notes.

## Acceptance criteria

- [ ] Every release download in `.github/`, `scripts/` and `tools/` retries and
      checks its hash, and retries a status outside 400–599 (the 618 seen) too.
- [ ] The guard fails a download added without the retry.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard's test (step 2).
- Integration: the calibration run of step 3.

## Completion notes

*(Filled in by the session that completes the ticket.)*
