---
id: "4250"
title: "The release workflow is written and rehearsed before the first tag: checks, a draft with every file, then the publish"
type: infra
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4250 — The release workflow, rehearsed before a tag

## Context

Split out of 2005 on 2026-12-21, so that this work can start before the
release does (`D-2026-12-14.3`).

`.github/workflows/release.yml` doesn't exist. The half of the release
that does, `.github/workflows/binaries.yml` (3562), has never made one:

- `gh release list` prints nothing, and `gh run list --workflow
  binaries.yml` shows 158 runs, every one a `pull_request`
  (2026-12-21). Its `release` job is off on a pull request (`if:
  github.event_name != 'pull_request'`, about line 211). 3562 left "a
  draft prerelease made by hand" for after its merge, and no ticket took
  it.
- It runs on its own on a pushed `v*` tag, and uploads with `gh release
  upload … --clobber`, so a second run replaces files people may have
  downloaded. It attests nothing, while the `release.yml` a new game gets
  does (`templates/shuyi-default/base/.github/workflows/release.yml`,
  *Attest the files*).

A version on crates.io can never be replaced. So everything that can fail
has to run before `cargo publish`, and be tried before the first tag.

## Nick input

None. The `release` environment, the trusted publisher and the tag rule
are Nick's own clicks, and 2005 lists them.

## Open questions

- Q1 [technical] What are "the gates" of step 1, when `ci.yml` can't be
  called and `cargo xtask gates` takes hours in one job? | default: `main`'s
  CI on the commit, which `game-green` requires, and the two checks whose
  answer changes with no change here (advisories, names held) | settled by
  agent: ADR-0251 §2
- Q2 [fact] Does GitHub take the first release's section as a Release's
  text? | default: no, it is about 900 KB and the limit is 125,000
  characters, so it is cut and `CHANGELOG.md` is attached | settled by
  agent: ADR-0251 §8
- Q3 [technical] How does a publish that stopped part way go on, when the
  tag's workflow can't be edited? | default: the job, run again, leaves out
  the crates the index shows | settled by agent: ADR-0251 §4

## Scope

**In:**
- **`release.yml`, on a tag `vX.Y.Z`,** in this order:
  1. `cargo xtask game-green "$GITHUB_SHA"` (3551), then a check that the
     tag is `v` and the workspace's `version`, then the gates.
  2. Every file of the GitHub Release, uploaded to a **draft**: the four
     `shuyi` archives, Hello, Grid's packages, `llms-full.txt`, and one
     `SHA256SUMS`. Each is attested as the template's `release.yml` does
     (`actions/attest` with `subject-checksums`; `id-token`,
     `attestations` and `artifact-metadata: write` on that job only).
  3. `cargo publish --workspace --locked`, which publishes the crates of
     `cargo xtask check-publish --order` in dependency order.
  4. The draft is made public, then the checks that read the public
     Release run (the install scripts, `cargo binstall --dry-run`).

  A failure stops the run there. No `--clobber`: a file that is already
  on the release fails the run.
- **The publish job** runs in the `release` environment with
  `permissions: id-token: write`, and gets a short-lived token through
  crates.io's trusted publishing (`rust-lang/crates-io-auth-action`,
  pinned by SHA). No crates.io token is stored (2011's ADR). No job of a
  tag's run reads the Actions cache.
- **`binaries.yml` is called, not triggered.** `release.yml` calls it
  with the tag. Its `push` trigger goes, and so does `cargo xtask
  check-install`'s check of that trigger
  (`crates/xtask/src/install_lines.rs`, `workflow`), so a tag doesn't
  build the archives twice.
- **A dry run by `workflow_dispatch`:** the same jobs on a branch's
  commit, with `cargo publish --dry-run --workspace`, a draft that stays
  a draft, and `game-green`'s answer as a warning. It can't publish: the
  publish job runs on a tag only.
- **The workspace's `publish` turns on**, so CI's package step drops its
  `sed` and `--allow-dirty`.
- **`CHANGELOG.md`**, written whole by `cargo xtask changelog --format
  keep-a-changelog` (2804) from the tags and the history (`fetch-depth:
  0`). The Release's text is the section under the tag's `## [X.Y.Z]`.
- **Docs at the release's version (2808):** `cargo xtask llms --full-only
  --out <dir>` at the tag makes `llms-full.txt`. `pages.yml` downloads,
  for each minor version, the newest release's copy into
  `public/v<x.y>/` before `cargo xtask llms` runs, which lists it under
  *Released versions*. A release without the file is skipped with a
  notice.
- **Hello, Grid's packages (3050):** for each `build` entry of `cargo
  shuyi export --plan --json` in `examples/hello-grid`, a call of
  `.github/workflows/export.yml`.
- **One trial of `binaries.yml` as it is, first:** `gh workflow run
  binaries.yml --ref main`. Read the draft it makes: the four archives
  `docs/releasing.md` lists, `SHA256SUMS`, and both licenses and
  `NOTICES.txt` in each. Delete the draft and link the run in the notes.
- `docs/releasing.md` says what the workflow does, in place of "2005's",
  and how a rehearsal is started. The `security-release` skill's "(2005
  writes it)" goes.
- **Either order with 3907:** if 3907 is done, step 1 also runs `cargo
  xtask api-text --check --require-index`; if not, nothing to do (3907
  adds that step to `release.yml`).

**Out (do not do):**
- The tag, the sign-off, the publish and what is read after it (2005).
- How `shuyi-app` is published while its package can't be verified: 2005
  settles it. Until then the dry run leaves out `shuyi-app` and `shuyi`
  and says so.
- What the packages hold (4247).
  - **Either order with 4247:** if 4247 is done, the dry run compiles
    each package; if not, it passes `--no-verify`, and 4247 takes that
    out of `release.yml`.
- A public preview release on GitHub, and signed programs (3051).
- Any new check on pull requests.

**Estimated size:** about 550 lines (workflows about 300, code and tests about 130, docs about 120).

## Implementation steps

1. The trial of `binaries.yml`. Fix what it shows.
2. `release.yml` with its dry run, then `binaries.yml`'s triggers and
   `check-install`.
3. `CHANGELOG.md`, `llms-full.txt` and Hello, Grid's packages.
4. Run the dry run on the branch, read its draft, and delete the draft.
   GitHub starts a `workflow_dispatch` only for a file that is already on
   `main`, so give `release.yml` a `push` trigger on this branch alone for
   the trial, and take it out before the merge.

## Acceptance criteria

- [x] A dry run on this PR's branch is green, linked in the notes, and
      its draft held every file of step 2 with checksums and
      attestations (`gh attestation verify` passes on one archive).
- [x] The notes link the trial of `binaries.yml` and say what its
      archives held.
- [x] Every step that can fail runs before `cargo publish`, and only a
      tag's run can reach that job.
- [x] No workflow uploads to a release with `--clobber`, and
      `binaries.yml` has no `push` trigger.
- [x] `cargo xtask check-workflows`, `check-pins` and `check-install`
      pass, and zizmor reports nothing new.
- [x] `pages.yml` skips a release that has no `llms-full.txt` with a
      notice, held by a test or a run linked in the notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `install_lines`' `workflow` without the `push` trigger, and with
  one, which fails.
- Property: none.
- Snapshot / integration: the dry run.

## Completion notes

Done on 2026-12-21. `release.yml` runs a release from its tag, and the
same file rehearses one. [ADR-0251](../../docs/adr/0251-the-release-workflow.md)
has the choices, `docs/releasing.md` the use.

- **The trial of `binaries.yml`, as it was on `main`**
  ([run 50968402408](https://github.com/ibasho-corp/shuyi-engine/actions/runs/50968402408),
  at `3c2522671`): green, nothing to fix. Its draft held the four archives
  and `SHA256SUMS`, and the sums matched. Each archive held `shuyi`,
  `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICES.txt`. The draft is deleted.
- **The dry run on this branch**
  ([run 50968931882](https://github.com/ibasho-corp/shuyi-engine/actions/runs/50968931882),
  at `27cb8cc2e`, `main`'s tip `3c2522671` below it): green the first
  time. Its draft held eleven files: the four archives, Hello, Grid for
  Linux, macOS, the web and Windows, `llms-full.txt`, `CHANGELOG.md` and
  `SHA256SUMS`. Every sum matched, and `gh attestation verify` passed on
  all ten files it lists. The draft is deleted; the attestations stay
  public.
- **Changed since that run, and not rehearsed again:** the temporary
  `push` trigger went, and the `hello` jobs' names got shorter. From
  CodeRabbit's review: `binaries.yml` takes the planned commit and fails on
  another, a tag's `draft` job checks that the tag still names that commit,
  `draft` hands the digest of `SHA256SUMS` to `public`, which checks the
  draft against it, and a rehearsal's local tag replaces an older one.
  What a rehearsal's draft holds and attests is the same. `public`'s check
  was run by hand on the rehearsal's files: it passed on them, and failed
  on a changed file, on new sums and on an added file.
- **Not run by any rehearsal:** `publish`, `public` and `installs`, which
  only a pushed tag starts, so 2005 runs them first. The steps of
  `installs` are `binaries.yml`'s own from before, moved.
- **What the dry run doesn't check:** `shuyi-app` and `shuyi`, left out
  (2005 takes them in), and whether each package compiles (4247).
- `fetch-released-docs.sh` was also run on a public repository whose
  releases have no `llms-full.txt`: a notice each, and no failure. It
  serves only a file `release.yml` attested for the tag; the same `gh
  attestation verify` was tried on the rehearsal's file, which passed for
  its branch and failed for a tag. Its test, with a stub `gh`, runs on CI's
  Linux and macOS. No real release has gone through it yet.

Deviations:
- "The gates" of step 1 are `main`'s CI on the commit, which `game-green`
  requires, plus the advisories and the names on crates.io (Q1).
- `CHANGELOG.md` is one more file of the Release. The first release's
  section is about 900 KB and GitHub takes 125,000 characters, so the
  Release's text is cut and names the file (Q2). `cargo xtask changelog`
  gained `--release <X.Y.Z>` for it.
- A publish job that is run again leaves out the crates already live (Q3).
  The runbook asked for that by hand, which a tag's workflow can't do.
- It is about twice the size estimated: the ADR, the tests and the
  runbook. The workflow and what it calls couldn't be rehearsed apart.

For Nick: the manifests no longer stop a `cargo publish` typed by hand on
a machine signed in to crates.io, as this ticket asks. 2005 lists the
click on crates.io that refuses such a publish.

Coordinated: told 2847 and 3079 before the first edit (3079 owns the root
`Cargo.toml`'s `[patch]` section and 4250 its `publish` line; 2847 owns its
new step in `ci.yml`'s `tickets` job and 4250 the package step)

Book: none, a release of the engine is the maintainers' work, and no public item changes
Skills: none, no schema, template, format or problem code changes
Follow-ups: none
