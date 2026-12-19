---
id: "3908"
title: "The sound matrix runs only when sound can change, its Linux leg records alongside Windows and macOS, and sound-give-up fails only on what giving up breaks"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3908 — The sound matrix runs only when sound can change

## Context

From the retro of PRs #720–#830 (2026-12-04). The sound parity gates
(ticket 2573, `.github/workflows/sound-parity.yml`, called by CI's
`sound-parity` job) are CI's longest job: `tools/ci-jobs.ron` line 43
gives `sound-parity` 2,503 seconds, against 990 for `test`. They run when
the `changes` job's `sound` filter is true
(`.github/workflows/changes.yml`, line 141), which matches, besides the
sound code, `.github/workflows/ci.yml`, `Cargo.toml`, `Cargo.lock`,
`crates/app/src/lib.rs`, `crates/app/Cargo.toml`, every file of
`crates/cli/web/` (its `README.md` too) and every file of
`tools/sound-parity/` (`footprint.ron` too).

**How often, for what.** Of the 102 PRs merged in the window, 34 set
`sound` (each PR's files run through the filter's patterns). About 7
changed sound code or the gates (#732, #742, #757, #765, #785, #802,
#817). The rest matched on `ci.yml` (#726, #735, #752, #764, #781, #804),
`Cargo.lock` (#744, #767, #788), `lib.rs` (#820), the web README or
`net.js` (#824, #826), or `footprint.ron` (#755, #775, #796, #808, #809,
#815).

**What one run costs.** In #802's last CI run (47104905997) the sound
jobs held runners for about 106 minutes: `sound-give-up` 4,
`sound-linux-floor` 4, `sound-parity-windows` 20, `sound-parity-macos` 18,
`sound-macos` 6 and 9, and `sound-parity` 45. `sound-parity` (Linux)
`needs: [sound-parity-windows, sound-parity-macos]`
(`sound-parity.yml`, line 34), so it starts its own 40-minute build and
recording only after them. Its gate step is all that needs their
artifacts. The run's other long jobs ended by 12:53 (`bench`), and
`sound-parity` at 13:28: about 35 minutes of the PR's wall time. In
#809's run (47177278642), `sound-parity` ended last again, at 19:49.

**`sound-give-up` fails on what giving up doesn't touch.** Its
"What is left passes its checks" step (`ci.yml`, lines 786–792) runs
`cargo test -p shuyi-app -p xtask`. That is every xtask test, the
ones that lint the real `tickets/` and `docs/ROADMAP.md` included,
which `test` already runs on the same commit. Runs 47284844676 (`main`)
and 47313479479 (a Dependabot PR) failed `sound-give-up` on
`tickets::tests::real_repo_tickets_pass` ("docs/ROADMAP.md:268: 3282 is
done and its row isn't marked"): nothing of the sound chain. Giving up
never edits `tickets/`, `docs/ROADMAP.md` or `docs/decisions.md` (the
job's own `git grep` leaves them out, `ci.yml` lines 799–800).

**The give-up chain** (ADR-0068, the `give-up-sound-replacement` skill)
deletes `sound-parity.yml` whole (`tools/sound-parity/footprint.ron`,
line 20). It edits `changes.yml`'s `sound` lines and cuts CI's two sound
jobs (`footprint.ron`, about lines 308–370). Each step below says what it
means for `footprint.ron`.

Ticket 3508 (open) puts a timeout on every job and a weekly budget, and
3553 (open) keeps the weekly and slow jobs in budget. Neither touches
this filter or this job's shape.

**Seen again on 2026-12-11** (PR #860, a `serde_json` bump that
changed only `Cargo.lock` files, CI run 48717782882): the whole matrix
ran. Its three macOS jobs waited 1.3, 10.5 and 32.0 minutes for one of
the account's five macOS runners, `sound-parity-windows` took 28.9
minutes, and the Linux leg `sound-parity`, which records only after the
other recorders, started at 05:35:29, 32 minutes into the run, when
`sound-parity-macos` ended.

**Either order with 4201:** if 4201 is done, the narrowed `sound` output still gates the sound jobs and they need no `builds:` row; if not, nothing to do (4201 leaves `sound` alone).

**From 4202 (done):** keep `ports: false` on pull requests when narrowing the filter (`ci.yml`'s `sound-parity` call). The `test` job's macOS leg yields to `sound-parity-macos` when `sound` is true, and `cargo xtask check-workflows`' rule 6 (ADR-0239) holds a pull request to one macOS runner whatever the filter.

**Either order with 4206:** if 4206 is done, the sound jobs' chain counts in its critical-path ceiling as narrowed here; if not, nothing to do.

**Either order with 4222:** if 4222 is done, narrow the filter of the sound jobs 4222 left, and its Linux leg already records alongside the others; if not, nothing to do (4222 starts from this ticket's filter and Linux leg).

## Nick input

None.

## Scope

**In:**
- **The filter matches only what can change a recording or the gates:**
  - drop `.github/workflows/ci.yml` as a whole: it matches only when its
    diff touches the `sound-parity` or `sound-give-up` job (the
    lines from `  sound-parity:` up to the next job, and likewise for
    `sound-give-up`), read from `git diff -U0` against the base;
  - drop `crates/app/src/lib.rs` as a whole: it matches only when a
    hunk of its diff, read with three lines of context
    (`git diff -U3`), names `audio`, `sound` or `voice` in any case, in a
    changed line or a context line. The context catches an attribute
    added or changed above an item that names it: a new `#[cfg(…)]` or
    `#[doc(hidden)]` above `pub use crate::audio::Chosen as
    SoundProbeBackend` (`lib.rs`, lines 255–257) or above `mod audio;`
    (line 187) names no sound word itself. The hunks it matches: the
    `mod audio;` line, `SoundProbeBackend` and its attributes, the sounds
    of `AppConfig`, and `run_app`'s sounds and voices (its voice
    manifest and voice folder, lines 627–640 and 702–703). A case of the
    PR body (step 8) shows an attribute-only change above
    `SoundProbeBackend` setting `sound`;
  - drop `crates/cli/web/*.md`; every `.js` and `index.html` stays, since
    the probe's page loads all of them (`sound-parity.yml`, lines
    104 and 111);
  - `tools/sound-parity/footprint.ron` alone no longer sets `sound`; a new
    output `sound_chain` is true for it and for everything `sound` is
    true for, and `sound-give-up` runs on `sound_chain` (and on a push,
    as now). The text check of `footprint.ron` already runs on every PR
    in the `tickets` job (3597);
  - `Cargo.lock` matches only when a package in the closure of the sound
    crates changed its version or source: a script,
    `tools/sound-parity/lock_closure.py`, reads the base's and the
    head's `Cargo.lock` and walks each `[[package]]`'s `dependencies`
    from the roots `shuyi-sound`, `shuyi-sound-out`, `quad-snd`,
    `macroquad` and `miniquad`. It prints `true` or `false`. `Cargo.toml`
    and `rust-toolchain.toml` still match as now.
- **The Linux leg records alongside the others:** the Linux recording
  job (renamed `sound-parity-linux`) has no `needs`. It builds,
  records, re-measures its own inconclusive timings (as
  `sound-parity-windows` and `sound-parity-macos` do in their own
  jobs), and uploads `sound-parity-linux`. A new judging job keeps the
  name `sound-parity`, so CI's `needs`, `ci-result` and
  `tools/ci-jobs.ron`'s row hold. It `needs` the three recorders,
  downloads their artifacts, runs `cargo xtask sound-parity gate` and
  `port-ready`, writes the summary and its re-run advice (now naming
  `sound-parity-linux` for a Linux or browser cell), and uploads
  `sound-parity`. Re-running the judge alone judges the same recordings,
  as it does now for Windows and macOS.
- **`tools/flaky.ron`'s matrix entry** adds
  `(platforms: "linux|browser", job: "sound-parity / sound-parity-linux")`
  to `recorded` if `cargo xtask flaky` reads a platform pattern that
  way; otherwise it gets whatever `crates/xtask/src/flaky.rs` needs to
  name the Linux recorder, with its test.
- **`sound-give-up` checks only what giving up can break:** after
  `--apply` it runs `cargo test -p shuyi-app` and
  `cargo test -p xtask -- --skip real_repo_tickets_pass`, with a comment
  saying the skipped test reads only `tickets/` and the roadmap, which
  giving up never edits, and which `test` runs. Any other xtask test
  that reads only those paths is skipped the same way and named there.
  (Its `sound_parity` tests are gone after `--apply`, so the job can't
  run only those.)
- **The give-up footprint:**
  - the new judging job and `sound-parity-linux` live in
    `sound-parity.yml`, which giving up deletes whole: no edit;
  - `lock_closure.py` and its test live in `tools/sound-parity/`, deleted
    whole: no edit;
  - `changes.yml`'s new lines (the `sound_chain` output and its
    `echo`s, the `ci.yml` and `lib.rs` hunk checks, the call to
    `lock_closure.py`) each get a `Replace` or `Cut` in `footprint.ron`.
    After giving up, `changes.yml` keeps no `sound` output, and CI's
    `sound-give-up` job and its `sound_chain` condition go with the
    existing `Cut` of `ci.yml`. Then `cargo xtask sound-parity give-up`
    and `giving_up_covers_all_the_chain_added` pass.

**Out (do not do):**
- Timeouts, caches and the weekly budget: 3508.
- The weekly and slow jobs: 3553.
- The Intel leg of `sound-macos`: 3359 (done) took it out.
- The macOS `underruns` flake: 3363 (done) fixed it.
- Fewer cells or a looser limit in the gates (`AGENTS.md`, rule 6).
- Running the matrix less often on `main` pushes: a push still runs it
  when its diff matches, as now.

**From 3942 (done):** `sound-parity-linux` re-measures the Linux and browser
rows' inconclusive `own` cells with their other timings:
`perf_failures` lists them, and `retry.py` names their platforms.

**Estimated size:** about 1,000 lines (CI and scripts 450, tests 250,
`footprint.ron` 100, docs 200).

**Split:** past 1,100 lines, split off the `Cargo.lock` closure
(`lock_closure.py`, its test and its `changes.yml` call) into a new
ticket, keeping `Cargo.lock` in the filter as now.

## Implementation steps

1. `changes.yml`: the `sound_chain` output, the hunk checks for `ci.yml`
   and `lib.rs` (`git diff -U0 "$base" HEAD -- .github/workflows/ci.yml`,
   then `awk` for its job ranges;
   `git diff -U3 "$base" HEAD -- crates/app/src/lib.rs`, then `grep -iE`
   over its hunks' lines), `*.md` out of the
   web pattern, `footprint.ron` moved to `sound_chain` alone, and the
   `Cargo.lock` case calling `python3 tools/sound-parity/lock_closure.py
   "$base"`. The header comment says what each part matches and why.
2. `tools/sound-parity/lock_closure.py` and `lock_closure_test.py`
   (fixtures: a bump inside the closure, one outside it, a new package,
   a removed one, a root missing from the lock, which fails loudly). The
   `detect` job runs the test before it classifies, as
   `sound-parity.yml` runs `capture_test.py`.
3. `sound-parity.yml`: split the Linux job into `sound-parity-linux`
   (no `needs`; its retry loop measures its own platforms again, as the
   macOS job's "Measure noisy timings again" step does) and the judge
   `sound-parity`. Keep `inputs.suffix` and `inputs.ports` working for
   `calibrate.yml`.
4. `tools/flaky.ron` and, if needed, `crates/xtask/src/flaky.rs`: the
   Linux recorder named.
5. `ci.yml`: `sound-give-up`'s condition on `sound_chain`, and its test
   step as in *Scope*.
6. `footprint.ron`: the edits for `changes.yml`'s new lines; run
   `cargo xtask sound-parity give-up` and
   `cargo test -p xtask sound_parity`.
7. `tools/sound-parity/README.md` and the `run-gates` skill's
   description of the sound jobs: what triggers them, and which job to
   re-run for a failed cell of each platform.
8. A pull request that changes only `crates/cli/web/README.md`, one that
   changes only `footprint.ron` and one that changes `ci.yml` outside
   the sound jobs: the PR body says what `detect` printed for each
   (checked on scratch commits or by running the classify step by hand).

## Acceptance criteria

- [ ] A change to `crates/cli/web/README.md`, to `ci.yml` outside the
      two sound jobs, to `lib.rs` in hunks whose changed and context
      lines (`-U3`) name no `audio`, `sound` or `voice`, or to a
      `Cargo.lock` package outside the sound crates' closure leaves
      `sound` false; an attribute-only change above `SoundProbeBackend`
      sets it (both shown in the PR body).
- [ ] A change to `footprint.ron` alone runs `sound-give-up` and not the
      matrix.
- [ ] A bump of `cpal`, `claxon` or `miniquad` in `Cargo.lock` sets
      `sound` (a fixture of `lock_closure_test.py`).
- [ ] `sound-parity-linux` starts with the Windows and macOS recorders.
      The PR's own CI run shows `sound-parity` (the judge) ending within
      10 minutes of the last recorder.
- [ ] A failed Linux or browser cell's error names `sound-parity-linux`
      as the job to re-run.
- [ ] `sound-give-up` doesn't fail on a ticket or roadmap lint.
- [ ] `cargo xtask sound-parity give-up` passes, and so does
      `giving_up_covers_all_the_chain_added`.
- [ ] `calibrate.yml`'s `sound-parity` dispatch still runs (one
      dispatch on a scratch branch, its run id in the PR).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (Python): `lock_closure_test.py`, as in step 2.
- Unit (Rust): `crates/xtask/src/flaky.rs`'s tests, if it changes.
- CI: the PR's own run, and one `calibrate.yml` dispatch.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
