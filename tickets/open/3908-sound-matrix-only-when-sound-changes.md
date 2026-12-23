---
id: "3908"
title: "The sound matrix runs only when sound can change, and sound-give-up fails only on what giving up breaks"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3908 — The sound matrix runs only when sound can change

## Context

From the retro of PRs #720–#830 (2026-12-04), measured again in the audit
of 2026-12-21. The sound parity gates (2573,
`.github/workflows/sound-parity.yml`) are CI's longest job. They run when
the classifier's `sound` output is true. Its paths are in
`scripts/ci-changes.sh`'s `ci_classify` (3991 moved them there from
`changes.yml`, which now only declares and prints the outputs). Beside the
sound code, they take in files most PRs share: `.github/workflows/ci.yml`,
`.github/workflows/changes.yml`, the root `Cargo.toml`, `Cargo.lock`,
`crates/app/Cargo.toml`, `crates/app/src/lib.rs`,
`crates/app/src/backend.rs`, `scripts/setup-linux.sh` and every file of
`tools/sound-parity/`.

**How often, for nothing.** `ci_classify` replayed over the merged PRs
#1037 to #1109: 31 set `sound`. With the rules below, 15 would. #1107
(screen shake, one `Cargo.lock` change) had its sound jobs end at minute
80, with everything else done by minute 33.

**It takes the macOS runner from the tests.** A PR starts one macOS runner
at most (ADR-0239), so `ci.yml`'s `test` job (its `matrix`, line 195)
leaves out its macOS leg when `sound` is true. 24 of the 30 PRs of that
range that set `macos` also set `sound`, so their macOS tests never ran.
#1067 was one, and it broke macOS on `main`. With the rules below, 10 of
the 30 would skip them.

**It wakes agents.** From 2026-12-13 to 12-21, sound-parity failures woke
21 sessions 34 times. 31 wakes changed nothing, and most of the PRs were
not about sound. The wasted cost is agent sessions as well as runner
minutes.

**`sound-give-up` fails on what giving up doesn't touch.** Its step "What
is left passes its checks" (`ci.yml`, about line 1096) runs `cargo test -p
shuyi-app -p xtask`, the lint of the real `tickets/` and roadmap
included, which `xtask-tests` runs on the same commit. Runs 47284844676
(`main`) and 47313479479 failed there on
`tickets::tests::real_repo_tickets_pass`, nothing of the sound chain.
Giving up never edits `tickets/`, `docs/ROADMAP.md` or
`docs/decisions.md`.

**The `changes.yml` header.** 4243 made `scripts/install-rust.sh`,
`scripts/install-tool.sh` and `scripts/sha256.sh` `macos` paths, and left
the header alone: `changes.yml` is a `sound` path, so changing it would
have taken the macOS leg that PR needed. The rules below end that trap, so
4244, which was to fix the header, was folded in here.

**Either order with 4201:** if 4201 is done, the narrowed `sound` output still gates the sound jobs and they need no `builds:` row; if not, nothing to do (4201 leaves `sound` alone).

**From 4202 (done):** keep `ports: false` on pull requests (`ci.yml`'s `sound-parity` call). `cargo xtask check-workflows`' rule 6 (ADR-0239) holds a pull request to one macOS runner whatever the filter.

**Either order with 4206:** if 4206 is done, the sound jobs' chain counts in its critical-path ceiling as it is; if not, nothing to do.

**4222 waits for this ticket:** Nick keeps the noisy speed checks on every pull request that runs the gate, because only a change to sound will run it (`D-2026-12-22.2`). 4222 starts from this ticket's filter, and gives the Linux leg no `needs`.

**From 3079 (done):** the give-up chain is gone with its footprint and CI's `sound-give-up` job: leave out `sound_chain`, the `sound-give-up` step and the `footprint.ron` edits, and do the rest.

## Nick input

None.

## Scope

**In:**
- **One rule for the shared files.** `ci.yml`, `changes.yml`, `lib.rs`,
  `backend.rs`, `crates/app/Cargo.toml`, the root `Cargo.toml` and
  `scripts/setup-linux.sh` set `sound` only when a changed line that is
  not a comment names sound (`audio`, `sound`, `voice`), a sound library
  (`quad-snd`, `cpal`, `alsa`, `pulse` and the like) or a build profile.
  One function holds it, for all of them. For `lib.rs` it reads the hunk's
  three context lines too: an attribute added above
  `pub use crate::audio::Chosen as SoundProbeBackend` (line 259) or `mod
  audio;` (line 188) names no sound word itself.
- **`Cargo.lock`** counts only when a package in the closure of the sound
  crates changed its version or source. A script,
  `tools/sound-parity/lock_closure.py`, walks both locks from
  `shuyi-sound`, `shuyi-sound-out`, `quad-snd`, `macroquad` and
  `miniquad`, and prints `true` or `false`.
- `rust-toolchain.toml` still counts. `crates/cli/web/*.md` no longer
  does.
- **`footprint.ron` and `crates/xtask/src/sound_parity/give_up.rs`** no
  longer set `sound`. A new output, `sound_chain`, is true for them and
  whenever `sound` is, and `sound-give-up` runs on it.
- **`sound-give-up`** passes `--skip real_repo_tickets_pass` to xtask's
  tests, with a comment saying why.
- `changes.yml`'s header says the new rules, and its `macos` paragraph
  names the three scripts of 4243 and why.
- `footprint.ron` covers the new lines.

**Out (do not do):**
- The Linux leg recording beside the others, and the gate's length or
  shape: 4222.
- The gate's limits: 4222.
- Which jobs other crates' changes start: 4201.
- Fewer cells or a looser limit (`AGENTS.md`, rule 6). A push to `main`
  is filtered as a pull request is, as now.

**Estimated size:** about 400 lines (scripts 150, tests 180, docs 70).

## Implementation steps

1. `scripts/ci-changes.sh`: the shared files' function, `sound_chain`,
   and the `Cargo.lock` call. `crates/xtask/src/gates.rs`'s `classify`
   reads this script's `case "$path"` arms, so keep the paths in arms and
   the reading of lines outside them. `scripts/ci-reuse.sh` reads
   `ci_classify` too.
2. `lock_closure.py` and its test: a bump inside the closure, one outside,
   a package added, one removed, a root missing from the lock (it fails
   loudly).
3. `ci.yml`'s `sound-give-up`, `changes.yml`'s output and header, and
   `footprint.ron`. Run `cargo xtask sound-parity give-up`.
4. The replay: run the old and the new classifier over each merged PR's
   diff of #1037 to #1109, and keep the file lists that matter as the
   test's fixture.
5. The docs: `tools/sound-parity/README.md` and the `run-gates` pages that
   say what starts the sound jobs.

## Acceptance criteria

- [ ] A replay over #1037 to #1109 keeps every PR that changed sound code
      or its gates, and sets `sound` for at most 16 in all.
- [ ] #1067's and #1107's changes start `test (macos-latest)` (tests of
      the classifier).
- [ ] A bump of `cpal`, `claxon` or `miniquad` in `Cargo.lock` sets
      `sound`. An attribute alone above `SoundProbeBackend` sets it.
- [ ] A change to `footprint.ron` alone runs `sound-give-up` and not the
      matrix.
- [ ] `sound-give-up` doesn't fail on a ticket or roadmap lint.
- [ ] The notes say, for the PRs of 3945, 2430, 3511, 3980, 3513, 4231
      and 4236, whether the matrix would still start, and why.
- [ ] `check-workflows`' rule 6 still holds a PR to one macOS runner.
- [ ] The header's `macos` paragraph names each script of the `macos`
      rule in `scripts/ci-changes.sh`.
- [ ] `cargo xtask sound-parity give-up` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the classifier over scratch commits (a comment, a sound line, a
  profile, an attribute with context), and `lock_closure.py`'s cases.
- Replay: the fixture of step 4.
- CI: the PR's own run, which starts the matrix, as it changes the gate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
