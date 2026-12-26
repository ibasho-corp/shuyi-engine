---
id: "3908"
title: "The sound matrix runs only when sound can change"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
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

**The `changes.yml` header.** 4243 made `scripts/install-rust.sh`,
`scripts/install-tool.sh` and `scripts/sha256.sh` `macos` paths, and left
the header alone: `changes.yml` is a `sound` path, so changing it would
have taken the macOS leg that PR needed. The rules below end that trap, so
4244, which was to fix the header, was folded in here.

**From 4202 (done):** keep `ports: false` on pull requests (`ci.yml`'s `sound-parity` call). `cargo xtask check-workflows`' rule 6 (ADR-0239) holds a pull request to one macOS runner whatever the filter.

**Either order with 4206:** if 4206 is done, the sound jobs' chain counts in its critical-path ceiling as it is; if not, nothing to do.

**4222 waits for this ticket:** Nick keeps the noisy speed checks on every pull request that runs the gate, because only a change to sound will run it (`D-2026-12-22.2`). 4222 starts from this ticket's filter, and gives the Linux leg no `needs`.

**From 3079 (done):** quad-snd is gone, with the chain that could give the in-house sound up, its `footprint.ron` and CI's `sound-give-up` job. The sound's outside crates are now `cpal` (`crates/sound-out`) and `claxon` (`crates/sound`).

Amended 2026-12-22 (audit): the parts about the give-up chain are gone, and the lock check no longer starts from `quad-snd`, which `Cargo.lock` doesn't have.

## Nick input

None.

## Scope

**In** (widened while it was worked, as `D-2026-12-22.2` wants every change
that can affect sound to run the gate): also `sound-parity.yml`, the gate's own
workflow, which was no `sound` path, `.cargo/config.toml`,
`crates/app/build.rs` and `crates/assets/src/{sfx,voice}*`, each whole;
`scripts/ci-changes.sh` and the manifests of `crates/{assets,platform,ui}` by
the shared files' rule.
- **One rule for the shared files.** `ci.yml`, `changes.yml`, `lib.rs`,
  `backend.rs`, `crates/app/Cargo.toml`, the root `Cargo.toml` and
  `scripts/setup-linux.sh` set `sound` only when a changed line that is
  not a comment names sound (`audio`, `sound`, `voice`), a sound library
  (`cpal`, `claxon`, `alsa`, `pulse` and the like) or a build profile.
  One function holds it, for all of them. For `lib.rs` it reads the hunk's
  three context lines too: an attribute added above
  `pub use crate::audio::in_house::InHouse as SoundProbeBackend` (line
  259) or `mod audio;` (line 188) names no sound word itself.
- **`Cargo.lock`** counts only when a package in the closure of the sound
  crates changed its version or source. A script,
  `tools/sound-parity/lock_closure.py`, walks both locks from
  `shuyi-sound`, `shuyi-sound-out`, `macroquad` and `miniquad`, and prints
  `true` or `false`.
- `rust-toolchain.toml` still counts. `crates/cli/web/*.md` no longer
  does.
- `changes.yml`'s header says the new rules, and its `macos` paragraph
  names the three scripts of 4243 and why.

**Out (do not do):**
- The Linux and browser recordings beside the others: 4261. The gate's
  length or shape: 4222.
- The gate's limits: 4222.
- Which jobs a change to xtask alone skips: 4201.
- Fewer cells or a looser limit (`AGENTS.md`, rule 6). A push to `main`
  is filtered as a pull request is, as now.

**Estimated size:** about 300 lines (scripts 110, tests 140, docs 50).

## Implementation steps

1. `scripts/ci-changes.sh`: the shared files' function and the
   `Cargo.lock` call. `crates/xtask/src/gates.rs`'s `classify`
   reads this script's `case "$path"` arms, so keep the paths in arms and
   the reading of lines outside them. `scripts/ci-reuse.sh` reads
   `ci_classify` too.
2. `lock_closure.py` and its test: a bump inside the closure, one outside,
   a package added, one removed, a root missing from the lock (it fails
   loudly), and the repository's own `Cargo.lock`, which has every root.
3. `changes.yml`'s header.
4. The replay: run the old and the new classifier over each merged PR's
   diff of #1037 to #1109, and keep the file lists that matter as the
   test's fixture.
5. The docs: `tools/sound-parity/README.md` and the `run-gates` pages that
   say what starts the sound jobs.

## Acceptance criteria

- [x] A replay over #1037 to #1109 keeps every PR that changed sound code
      or its gates, and sets `sound` for at most 17 in all (16 before
      `sound-parity.yml` counted, which adds #1049 and #1052; without the
      retired `footprint.ron`).
- [x] #1067's and #1107's changes start `test (macos-latest)` (tests of
      the classifier).
- [x] A bump of `cpal`, `claxon` or `miniquad` in `Cargo.lock` sets
      `sound`. An attribute alone above `SoundProbeBackend` sets it.
- [x] The notes say, for the PRs of 3945, 2430, 3511, 3980, 3513, 4231
      and 4236, whether the matrix would still start, and why.
- [x] `check-workflows`' rule 6 still holds a PR to one macOS runner.
- [x] The header's `macos` paragraph names each script of the `macos`
      rule in `scripts/ci-changes.sh`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the classifier over scratch commits (a comment, a sound line, a
  profile, an attribute with context), and `lock_closure.py`'s cases.
- Replay: the fixture of step 4.
- CI: the PR's own run, which starts the matrix, as it changes the gate.

## Completion notes

A pull request or a push starts the sound gate only by a change that can
affect sound. `scripts/ci-changes.sh` counts the sound's own files by path and
reads the shared ones: `ci_lines_change_sound` their changed lines,
`tools/sound-parity/lock_closure.py` the lock. `changes.yml`'s header has the
rules, and its `macos` paragraph the three scripts of 4243.

**The replay** (#1037 to #1109, 71 merged pull requests): the old rules set
`sound` for 32, the new ones for 17. Three more, #1044, #1060 and #1070, would
start it only by `tools/sound-parity/footprint.ron`, which 3079 deleted: with
that file the count is 20. All 17 are kept as `crates/xtask/src/ci_changes/replay.txt`
with those that no longer start it. Of the 17, two (#1043, #1083) changed no
sound but lines of `ci.yml` that name it, and #1046 bumped the browser the
gate records.

**The pull requests named:**

- 3945 (#954): no. It changed only the web shell's `README.md`.
- 2430 (#1087): no. In `backend.rs` it added cursor fields, one beside
  `sound: Sound`, and no line that names sound.
- 3511 (#1028): yes. `rust-toolchain.toml` changed, which compiles the sound.
- 3980: yes. `.cargo/config.toml` changed how the Windows build links; it was
  no `sound` path before, and the pull request started the gate by `ci.yml`.
- 3513: not today. Of the gate's files it touched only `footprint.ron`, since
  deleted, and its lines of `ci.yml` name no sound.
- 4231 (#1052): yes. It changed how `sound-parity.yml` installs Rust.
- 4236 (#1072): no. Its lines of `ci.yml` name sound only in the last job's
  `needs:`, where a job joined and none of sound's did.

**Deviations:**

- The replay's limit is 17, not 16: the ticket's count left out
  `sound-parity.yml`, which was no `sound` path at all, so a change to the gate
  itself didn't run it.
- More files count than the ticket listed (the scope's first paragraph).
- `ci.yml` counts too when its `sound-parity` job differs in a line that names
  no sound (`ports:`), and a one-line `needs:` only when a name of sound joins
  or leaves it. Every new job edits the last job's `needs:`.
- The three context lines count for any changed line of `lib.rs`, as planned,
  and in `backend.rs` for an attribute alone.
- The lock doesn't tell a crate's dev-dependencies from its others, so the
  walk reaches `shuyi-assets` and what it uses. That errs towards running.
- The conductor's brief described another item's unfinished run (#1127, 3390's).
  This branch had no earlier work.

`cargo xtask gates` reads the script's paths alone, so there a shared file
leaves `sound` false. Nothing local depends on it: CI alone runs the gate.

Book: none, CI's filter is no part of a game's engine.
Skills: none, no schema, template, format or problem code changed.
No break.

Coordinated: told 3857, 4247, 4514 and 4808 before the first edit. 4247 changes
other parts of `crates/xtask/src/gates.rs`; whoever lands second merges.

Follow-ups: none
