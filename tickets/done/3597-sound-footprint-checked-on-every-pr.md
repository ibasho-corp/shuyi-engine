---
id: "3597"
title: "Every PR checks that the sound replacement's footprint covers each file naming it, and main is green again"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3597 — The sound footprint is checked on every PR

## Context

#803 (3351) wrote a part of `docs/targets/desktop.md` that names the
sound replacement twice: CI's `sound-parity` job, and ADR-0142's file
name (`0142-in-house-sound-on-…`). `tools/sound-parity/footprint.ron`
didn't cover it, so giving the replacement up (ADR-0068) would leave
both behind. `main` turned red after the merge: `sound-give-up` fails
(`docs/targets/desktop.md names the sound replacement and
tools/sound-parity/footprint.ron doesn't cover it`), and so does xtask's
`sound_parity::tests::giving_up_covers_all_the_chain_added`, in `test`,
`coverage` and the mutants' baseline.

The PR's own CI ran neither: `sound-give-up` runs on a PR only when the
`changes` job's `sound` filter (paths of the sound code) is true, and
`test` only when `code` is, and a docs-only PR sets neither. The local
`gates --fast` didn't run them either. The check that would have caught
it, `cargo xtask sound-parity give-up` without `--apply`, reads the
files and takes about a second.

The class: every PR that names the chain in a file the sound filter
doesn't list (a doc, a ticket outside the history, a guide, a skill).
The same happened once before with code: 3520 (2026-11-29) reformatted
lines `footprint.ron` quotes, and the test failed only on CI's later
jobs.

## Nick input

None.

## Scope

**In:**
- `footprint.ron`: two `Replace` edits for `docs/targets/desktop.md`,
  saying what the text is with quad-snd alone.
- The guard: `cargo xtask sound-parity give-up` (the check, not
  `--apply`) as a step of CI's `tickets` job, which runs on every PR and
  push, and as a `--fast` gate (`sound footprint`), so the pre-push hook
  runs it too.

**Out (do not do):**
- Widening `sound-give-up`'s own filter: it builds the workspace twice
  over, and its check half is what this needs.

## Acceptance criteria

- [x] `cargo xtask sound-parity give-up` passes, and fails without the
      new edits.
- [x] `cargo test -p xtask` passes (`giving_up_covers_all_the_chain_added`).
- [x] A docs-only PR runs the footprint's check in CI and in `gates --fast`.

## Completion notes

- `tools/sound-parity/footprint.ron`: two `Replace` edits for
  `docs/targets/desktop.md` (ticket 3351's part), the CI job's name and
  ADR-0142's link replaced by "The sound backend, quad-snd, links ALSA".
- `crates/xtask/src/gates.rs`: a `sound footprint` gate, `--fast`, in
  the `tickets` job; `.github/workflows/ci.yml`: that job's step.

Guard: `cargo xtask sound-parity give-up` runs on every PR in CI's `tickets` job and in `gates --fast`, whatever paths the PR changes.
Follow-ups: none
Book: none, CI and the give-up chain's list only.
