---
id: "2028"
title: "Each release after the first checked against the last version on crates.io: cargo-semver-checks before cargo publish refuses a version too small for its breaks"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2005", "2040"]
nick_input: none
completed: 2026-12-26
---

# 2028 — Each release checked against the last version on crates.io

## Context

2010 (done) made CI's `api` job: each PR's public API is checked
against its base's tip, and a break needs a `Breaking:` line
([ADR-0038](../../docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md)).
It runs `cargo semver-checks` with `--release-type minor`, because
every crate has the same version on both sides of a PR (§4). It left a
baseline on crates.io to 2005 (§9, and its last alternative).

**From 2040 (done):** `API_CRATES` in `api.rs` holds every engine
crate (18 on 2026-12-22), each with its
`Features`, and a run fails on an engine workspace member left out. One,
`shuyi-embed-macros`, is also in `UNCHECKED` (3506, done): it is a
proc-macro crate, and `cargo-semver-checks` reads library targets only.
This command leaves it out of the semver check too, or it would refuse
every release. This
release command consumes that catalog and those configurations
(`Features::semver_args`) rather than keeping another list or reverting to
default-only checks.

**From 2041 (done):** every entry is now `Features::Only`, with every
feature of the crate's manifest but `shuyi-app`'s `in-house-sound`, and
`ToolDefaults` is gone. A test holds each entry to its manifest. The
semver check's `--features` holds for the baseline too, so
`Features::semver_args` takes both sides' declared features and passes
only those both have (`cargo metadata`'s `features`). For a crates.io
baseline, this command reads the published version's features the same
way, from its manifest.

2005 publishes the first release, and 4248 writes the version policy as an
ADR: one version for `shuyi` and every `shuyi-*` crate, 0.x while the
API moves, and the `Breaking:` lines since the last tag decide the
next version. Its first release has nothing to compare with, so it
left this check to a follow-up (its Out): this ticket.

What a release check sees that the PR check doesn't:

- **The version is picked by hand.** A release whose `Breaking:` lines
  were misread goes out as a patch. Cargo treats a 0.x patch (0.2.0 to
  0.2.1) as compatible and a 0.x minor (0.2.0 to 0.3.0) as breaking
  (<https://doc.rust-lang.org/cargo/reference/semver.html>). So every
  game that asks for `"0.2"` takes that patch on `cargo update`, and
  breaks.
- **The PR check sees each PR alone.** A PR that merged on a stale
  base was checked against a main that no longer exists: main's
  ruleset doesn't require an up-to-date branch (2026's Context). The
  sum of the PRs since the last release is never checked.

`cargo-semver-checks` does this already: `check-release
--baseline-version <X.Y.Z>` downloads that version from crates.io and
lints the working tree against it. release-plz runs it before each
release (2010's Context).

Amended 2026-12-22 (audit): proc-macro crates are left out, the index and version readers that exist are reused, and the check runs before the draft is made.

## Nick input

None.

## Scope

**In:**

- **`cargo xtask release-api [--version <X.Y.Z>] [--summary <file>]`**
  (`crates/xtask/src/release_api.rs`, tests in
  `release_api/tests.rs`, as `api.rs` has them; its lines in
  `main.rs`'s `match` and its entry in `usage.txt`):
  - **The release's version:** `--version`, or by default `version` in
    the root `Cargo.toml`'s `[workspace.package]`, read with
    `changelog::workspace_version`. It must be a plain
    `X.Y.Z`. `--version` asks "would this tree pass as X.Y.Z?" before
    the version is raised and tagged.
  - **The crates:** the shared API catalog from `api.rs`, corrected by
    2040, with each
    crate's checked configuration. These are the crates
    `release.yml` publishes, which reads them from `cargo xtask
    check-publish --order`; a test holds that list to `API_CRATES`
    already (`publish/tests.rs`,
    `the_repository_passes_and_publishes_the_api_crates`).
  - **A crate of `UNCHECKED`** gets no semver check and never fails the
    command. The summary lists it with its reason (`api::unchecked`), as
    the `api` job's does. Each PR's `listing_line_removed` finding holds
    its breaks.
  - **The baseline** of each crate: the newest version in crates.io's
    index that is below the release's version, not yanked, not a
    pre-release, and not 0.0.0 (the name holders,
    [`docs/decisions.md`](../../docs/decisions.md), 2026-10-21 and
    2026-10-22).
    - The index's address is `publish::INDEX` and `publish::index_path`
      (3510, done).
    - One function in `publish.rs` fetches it and gives the body:
      `on_index` asks `curl` the same question today and throws the body
      away, so it calls the new function too. It runs `curl` through
      `api.rs`'s `Runner`, so a test needs no network. A 200 is the
      index: one JSON object per line, read with `serde_json` (`vers`,
      `yanked`). A 404 is a crate crates.io doesn't have. Any other
      code, or curl not starting, is an error.
  - **A crate with no baseline** is new since the last release. It is
    skipped, with a notice in the summary and a `::notice::` line on
    GitHub (beside `main.rs`'s `annotation` for warnings). It never
    fails the command.
  - **The release type** comes from the two versions, by Cargo's rules,
    and is passed as `--release-type`. The leftmost non-zero part of
    the baseline acts as the major:

    | Baseline | Release | Type |
    | --- | --- | --- |
    | 0.2.0 | 0.3.0 | `major` |
    | 0.2.0 | 0.2.1 | `patch` (a 0.y patch holds fixes alone, as a general rule; a minor ask only warns, below) |
    | 1.4.2 | 2.0.0 | `major` |
    | 1.4.2 | 1.5.0 | `minor` |
    | 1.4.2 | 1.4.3 | `patch` |
    | 0.0.3 | 0.0.4 | `major` |

    ADR-0038 §4 found that the pinned tool takes an explicit release
    type as it is. Passing it, rather than letting the tool derive one
    from the manifests, makes `--version` work without editing
    `Cargo.toml`, and keeps the rule in code that tests read.
  - **The semver check:** `cargo semver-checks check-release -p
    <crate> --baseline-version <baseline> --release-type <type> --color
    never`, from the repository root, with the same per-crate
    configuration as the `api` job (2040), including `global` for the
    allocator. Pass the shared feature arguments to the baseline check
    rather than assuming the tool's defaults cover every crate.
  - **Its output** is read by `api.rs`'s `parse_semver`, which learns
    the bump the tool asks for from its `Summary` line (`semver
    requires new major version`, or `minor`). The PR check keeps its
    behavior: with `--release-type minor` only a major can be asked.
  - **The verdict:**
    - no finding on any crate: pass;
    - a finding: fail. The message names each crate, lint and item,
      and the smallest version that passes, from the crate's baseline:
      a major ask on 0.2.0 needs 0.3.0, on 1.4.2 needs 2.0.0; a minor
      ask on 1.4.2 needs 1.5.0. All crates share one version, so the
      release needs the largest of them. The message says nothing was
      published, and to raise the workspace version (4248's version
      policy) and tag again.
    - the one exception, for a 0.y patch: a finding that asks for a minor
      and breaks nothing is a warning naming the crate, lint and item, and
      the command passes. Nick, 2026-12-26: a release's number follows
      "general rules", and 0.1.1 is right "as long as it doesn't break
      backward compatibility" (`docs/decisions.md`, recorded by 4726's
      pull request). A major ask still fails. Test both.
  - **No verdict is never a pass.** A semver run that fails without
    naming a break (a build error, a download error), or an index
    fetch that fails, fails the command, as ADR-0038 §2 says of the PR
    check.
  - **The summary:** a table (crate, its baseline or "new", the release
    type, the findings), the notices and the verdict. It is appended to
    `--summary` and printed, with `api.rs`'s `write_summary`.
  - **Tools:** only `cargo-semver-checks` at `SEMVER_CHECKS`; no
    nightly and no `cargo-public-api`. `api.rs`'s `missing_tools` is
    split so this command asks for that one tool, with the same install
    line.
- **A job `release-api` in `.github/workflows/release.yml`** (4250's
  workflow), on every run, a rehearsal's too:
  - `needs: plan`, `runs-on: ubuntu-latest`, `permissions: contents:
    read`, checkout with `persist-credentials: false`;
  - `bash scripts/install-rust.sh`, and `bash scripts/setup-linux.sh` as
    `ci.yml`'s `api` job does: the tool builds the
    rustdoc of `shuyi-app` and of its baseline, which need its
    libraries;
  - `cargo-semver-checks` at `SEMVER_CHECKS` through `bash
    scripts/install-tool.sh cargo-semver-checks@<SEMVER_CHECKS>`, as in
    `ci.yml`, never `taiki-e/install-action`, whose downloads give up
    after about 55 seconds (**either order with 4252:** if 4252 is done,
    no rule holds this and the script is still the one to use; if not,
    `cargo xtask check-workflows` rule 9 refuses the action);
  - no `Swatinem/rust-cache`: no job of the tag's run reads the Actions
    cache (2005). Building each crate twice without a cache takes
    minutes, which is fine once per release;
  - `cargo xtask release-api --summary "$GITHUB_STEP_SUMMARY"`, with
    `RUSTFLAGS: ""` in the step's `env`, as in the `api` job
    (ADR-0038 §8);
  - `draft` adds `release-api` to its `needs`, so a refused release
    attests and uploads nothing. `publish` needs `draft`, so it needs no
    line of its own;
  - no `if:` on the job: `draft` would be skipped with it on a
    rehearsal. A rehearsal's refusal is a `::warning::` instead, and the
    job passes, as `plan` does with `game-green`.
- **An ADR** (the next free number; the `write-adr` skill), "Each
  release checked against the last version on crates.io":
  - what is checked (`API_CRATES`) and the baseline rule;
  - the release type from the two versions, and why it is passed
    rather than derived;
  - a new crate is skipped;
  - a refused release publishes nothing, and what to do then;
  - a wrong finding is not argued away: the release takes the larger
    version (cheap on 0.x), with no issue upstream (ADR-0038 §7, as
    ADR-0105 amends it);
  - it cites 4248's version policy and ADR-0038 and doesn't restate
    them. ADR-0038 stays as it is.

  Its row goes in `docs/adr/README.md`.
- **The skills and docs:**
  - `run-gates`, *The public API (CI's `api` job)*: a paragraph saying
    `release.yml` runs `cargo xtask release-api` before it publishes.
    It is not a local gate. Run it, with the network, before raising
    the version and tagging, with `--version <X.Y.Z>` for the version
    you mean.
  - `bump-rust`, step 3: `release.yml`'s `cargo-semver-checks` line
    moves with `SEMVER_CHECKS` too (a test keeps them equal).
  - `docs/releasing.md`, *Before a release*: before tagging, run `cargo
    xtask release-api --version <X.Y.Z>`; if the tag's run refuses the
    release, nothing was published.
  - `crates/xtask/Cargo.toml`'s `description` names the release check.
- **For the game:** nothing changes. This is `xtask`, a workflow, an
  ADR and skills; no engine crate's API moves. No `Breaking:` line.

**Out (do not do):**

- The first release, the version policy, `release.yml` and its tag
  check (2005).
- Any change to the PR check: `cargo xtask api`, the `api` job and
  `--release-type minor` stay as ADR-0038 says.
- Choosing the next version from the `Breaking:` lines and the new
  features: the version policy does that.
  **Either order with 4726:** if 4726 is done, its ADR has the rule this
  ticket's table follows, and its check at the tag stays beside this one;
  if not, the table stands on `D-2026-12-25.3` (4726 amends ADR-0254). This check only refuses a version too small for
  what the tool finds.
- Breaks the tool can't see (file formats, golden values, problem
  codes): their `Breaking:` lines carry them, by the version policy.
- A listing diff against crates.io: it needs a nightly and the
  published source, and each PR's summary showed its listing already.
- A check on the PR that raises the version. The tag's run refuses a
  wrong version before anything is published, and `--version` lets a
  session ask first.
- Yanking or fixing a version already published: 3512's runbook and ADR
  (the `security-release` skill, ADR-0244).
- Lowering a lint's level, or skipping a crate, to pass (`AGENTS.md`
  rule 6).
- A crates.io token: the job reads the public index and downloads
  public crates.

## Implementation steps

1. Check with the pinned `cargo-semver-checks` (`SEMVER_CHECKS` in
   `crates/xtask/src/api.rs`):
   - that `check-release -p <crate> --baseline-version <v>` in this
     workspace downloads `<v>` from crates.io;
   - that an explicit `--release-type` is taken as given, `patch` too;
   - the exact `Summary` line for a major ask and for a minor ask.

   Write what you find in the ADR.
2. Capture fixtures in `crates/xtask/tests/fixtures/api/release/`,
   from `shuyi-core` against its last release, with the local paths
   shortened: a pass (the next patch, no change) and a major ask (the
   next patch, a public function removed). A minor ask can't be
   captured while every crate is 0.x: test it on the major ask's
   output with its `Summary` line changed.
3. Write `release_api.rs`:
   - `Version` (a plain `X.Y.Z`, ordered) and its parser;
   - the index's reader and `baseline`, over a fetch in `publish.rs`
     that `on_index` calls too;
   - `release_type` and `needed`;
   - the run over `API_CRATES` less `UNCHECKED`, the verdict and the
     summary.

   In `api.rs`, extend `parse_semver` with the bump and split
   `missing_tools`.
4. Add the command to `main.rs`, the `release-api` job to
   `release.yml`, and `release-api` to `draft`'s `needs`.
5. Write the ADR, its row, and the skills' and docs' lines.
6. Prove it locally against the real crates.io, on a scratch tree
   that is never committed, with `--version` one patch above the last
   release:
   - no change: it passes;
   - a public function removed from `shuyi-core`: it fails, naming the
     crate, the lint, the function and the next minor;
   - the same tree, with `--version` at that next minor: it passes.

   Write the three verdicts in the completion notes. Then run the job in
   a rehearsal (`gh workflow run release.yml --ref <branch>`, which
   stops before `cargo publish`) and link the run.
7. Run the gates.

## Acceptance criteria

- [x] `cargo xtask release-api` checks each of `API_CRATES` but those of
      `UNCHECKED` against its
      newest version on crates.io below the release's (not yanked, not
      a pre-release, not 0.0.0) and prints a summary table.
- [x] A run over the real catalog passes with `shuyi-embed-macros`
      listed as not checked, and why.
- [x] The checked catalog and configurations are the PR gate's after
      2040, including `shuyi-playdate` and the allocator's `global`
      module; their release-baseline fixture checks cannot be omitted.
- [x] A crate with no such version is skipped with a notice, and
      doesn't fail the command.
- [x] The release type passed to the tool follows the Scope's table
      (unit tests).
- [x] A release whose version is too small fails, naming each crate,
      lint and item and the smallest version that passes; a release at
      that version passes.
- [x] A failed index fetch or semver run fails the command; it never
      passes.
- [x] Without `cargo-semver-checks` at `SEMVER_CHECKS`, the command
      prints its install line and fails; it doesn't ask for the nightly
      or `cargo-public-api`.
- [x] `release.yml` runs the `release-api` job without a cache, and its
      `draft` job needs it. On a rehearsal a refusal is a warning and the
      draft is still made.
- [x] The three local runs of step 6 are in the completion notes.
- [x] `cargo xtask api` behaves as before: its tests pass on the old
      fixtures.
- [x] The ADR exists (its row in `docs/adr/README.md` is the adr-index bot's,
      after the merge: ADR-0182), and the
      `run-gates` and `bump-rust` skills and the release steps say what
      the Scope says.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `release_api/tests.rs`, with fake runners:
  - `baseline`: the newest below the release; a yanked newest skipped;
    0.0.0 skipped; a pre-release skipped; a version equal to the
    release's or above it skipped; none left (new); a line that isn't
    JSON (an error);
  - the fetch: 200, 404 (new), 500 (an error), curl not starting (an
    error);
  - `release_type`: each row of the Scope's table;
  - `needed`: the Scope's three cases, and the largest over two crates;
  - the run: every crate passes; an `UNCHECKED` crate listed and never
    given to the tool; one crate new; a major ask on one
    crate (the message names it and the version); a semver build error
    (an error); the version read from a made-up `Cargo.toml`; a
    `--version` that isn't `X.Y.Z` (an error);
  - the summary for a fixed input, against an expected string;
  - a missing tool: only `cargo-semver-checks`'s install line.
- Unit, `api/tests.rs`: `parse_semver` reads the bump from the new
  fixtures, and gives what it gave before on the old ones.
- Unit: `release.yml`, read with `serde_norway`, installs
  `cargo-semver-checks@{SEMVER_CHECKS}`, runs `cargo xtask
  release-api`, has no `rust-cache`, and
  its `draft` job needs `release-api` (as
  `ci_installs_the_pinned_tools_and_nightly` reads `ci.yml`).
- Local: the three runs of step 6, against crates.io.

## Completion notes

`cargo xtask release-api` (`crates/xtask/src/release_api.rs`), the
`release-api` job in `release.yml` before `draft`, and
[ADR-0265](../../docs/adr/0265-release-api-checked-against-crates-io.md).

Step 1, `cargo-semver-checks` 0.51.0: `--baseline-version` downloads from
crates.io; an explicit `--release-type`, `patch` too, is taken as given;
the `Summary` line says `semver requires new major version` or `minor
version`.

Deviations:

- A minor ask could be captured on a 0.x crate after all (a function newly
  `#[deprecated]`), so `tests/fixtures/api/release/minor.*` is real output.
- The ADR's row in `docs/adr/README.md` is left to the bot (the `write-adr`
  skill).
- The published features are read from the index's line (`features`,
  `features2`, optional dependencies), not from a downloaded manifest.

Step 6, on a scratch worktree of this branch against crates.io, baseline
0.1.0, never committed:

- no change, `--version 0.1.1`: passed, 17 crates checked, none with a
  finding, `shuyi-embed-macros` listed as not checked;
- `ms_from_steps` dropped from `shuyi-core`'s re-exports, `--version
  0.1.1`: refused, `shuyi-core, against 0.1.0, needs 0.2.0:
  function_missing: function shuyi_core::ms_from_steps`;
- the same tree, `--version 0.2.0`: passed.

The workspace is still at 0.1.0, which has no version below it on
crates.io, so a rehearsal of this commit checks no crate: each is
reported as new. The local runs above are the check of the check.

Follow-ups: none

Book: none, no engine crate's API changes

No break.
