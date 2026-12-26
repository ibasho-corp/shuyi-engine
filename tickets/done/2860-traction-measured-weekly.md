---
id: "2860"
title: "Traction as a number: GitHub stars, forks, issues, views and clones and crates.io downloads, collected weekly and kept"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: setup
completed: 2026-12-25
---

# 2860 — Traction as a number, collected weekly

## Context

The community files (1132) and outside pull requests come back if the
engine "gets traction" (`docs/decisions.md`, 2026-11-01), and 2859 asks
Nick for the number. Nothing measures it today.

GitHub keeps a repository's traffic (views, unique visitors, clones,
unique cloners, top referrers and paths) for 14 days only
(<https://docs.github.com/en/rest/metrics/traffic>), so it has to be
collected at least weekly from **before** the launch, or the launch week
is lost. Stars, forks, watchers and issues are public through the API,
and crates.io gives each crate's total and recent downloads
(<https://crates.io/data-access>).

The website has no analytics and the engine promises no telemetry. Page
views, feed subscribers and plays of the browser examples stay
unmeasured, and this ticket says so instead of adding a tracker.

Amended 2026-12-25 (Nick approved it "only if it doesnt collect telemetry"):
it also counts the downloads of each release file, with the
`shuyi-<version>-<platform>` archives as their own total, and the public
repositories outside `ibasho-corp` whose `Cargo.toml` depends on the engine
(a count, never a list). The page says what crates.io downloads and clones
are not, and a test keeps trackers out. It only reads totals GitHub and
crates.io already keep (`D-2026-11-28.32`).

Amended 2026-12-22 (audit): it no longer waits for Nick's number, since a baseline can't be fetched later, and a missing token leaves the traffic fields empty instead of stopping the run.

## Nick input

**Setup.** The traffic endpoints want a token that may read the
repository's administration, and a workflow's `permissions:` has no such
key for its own `GITHUB_TOKEN` (known, not checked online: the session
confirms it in GitHub's docs first and links the page in the PR):

1. On github.com: Settings → Developer settings → Personal access tokens →
   Fine-grained tokens → Generate new token.
2. Repository access: only `ibasho-corp/shuyi-engine`.
3. Permissions: Repository → Administration: read-only. Nothing else.
4. Expiration: 1 year. Generate, and copy it.
5. In the repository: Settings → Secrets and variables → Actions → New
   repository secret, with the name the PR gives. Paste and save.

## Scope

**In:**
- A collector, `cargo xtask traction` (in `crates/xtask/`), that reads:
  - GitHub: stars, forks, watchers; issues opened in the window by anyone
    other than `Zafnok` and bots; traffic views and unique visitors,
    clones and unique cloners, the top referrers;
  - crates.io: total and recent downloads of each published `shuyi`
    crate.
- A weekly scheduled workflow, `.github/workflows/traction.yml`, that runs
  it and appends one dated row to a CSV kept on a branch of its own
  (`traction-data`, never `main`), plus the run's row as an artifact. The
  data stays in this repository.
- **Without the secret the run still collects.** The row has its other
  fields, the traffic fields are empty, never zero, and the run's summary
  has a warning that names the setup step.
- **Either order with 2859:** if 2859 is done, the run's summary prints
  Nick's number beside the current value; if not, it prints the value
  alone (2859 files the small ticket that adds the number).
- Downloads of each release file (GitHub's releases API), the archives
  totalled apart, and the count of outside public dependents (code search,
  with the secret; unavailable is empty, never zero). Per-day views and
  clones too.
- A test that fails a tracker on the website or a telemetry library in the
  lock file.
- A short page saying what is measured, what is not (site page views,
  feed subscribers, plays of the web examples) and why: no tracker, no
  telemetry. Placed where the docs map says, with its row there.

**Out (do not do):**
- Any analytics, tracker or pixel on the website or in the engine.
- Any third-party analytics service or sign-up.
- Measuring social posts and threads (Nick reads those).

## Implementation steps

1. Confirm in GitHub's docs which token reads
   `/repos/{owner}/{repo}/traffic/views`, name the secret, and give Nick
   the setup above.
2. Write `cargo xtask traction`, parsing the API answers into one row;
   tests over recorded answers in `crates/xtask/tests/fixtures/`, no
   network in tests.
3. Write `traction.yml`: weekly cron and `workflow_dispatch`, least
   permissions (`contents: write` only for the data branch), pinned
   actions, zizmor clean.
4. Run it once by hand for a baseline before the first release (2005).
5. Write the page and its docs-map row (the `document` skill).

## Acceptance criteria

- [ ] ~~A run on `main` with the secret appends one row with a date and every field in *In*.~~ (not done: moved to 4411)
- [x] A run without it appends a row whose traffic fields are empty, and its summary warns and names the setup step.
- [x] A second run adds a second row and keeps the first.
- [x] The collector's tests pass with no network.
- [x] zizmor reports no finding on `traction.yml`.
- [x] The page lists site page views, feed subscribers and plays of the web examples under what is not measured.
- [x] A baseline row with its traffic fields filled, dated before the first release, exists (or, if 2005 lands first, the completion notes say so and give the first row's date).
- [x] The completion notes have `Book:` and `Skills:` lines saying why neither changes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a row parsed from recorded GitHub and crates.io answers; issues by
  `Zafnok` and bots not counted; a missing traffic answer (no permission)
  gives empty fields and a warning that names the setup step, never zeros.
- Integration: the CSV append keeps earlier rows.

## Completion notes

Done: `cargo xtask traction` (`crates/xtask/src/traction.rs`), a light
command; `.github/workflows/traction.yml`, weekly, with a dry run on a PR
that changes the collector; `docs/traction.md` with its rows in the docs map
and `docs/repository.md`. The secret is `TRACTION_TOKEN`: GitHub's docs list
the traffic endpoints under a fine-grained token's Administration: read.

The first release (2005) landed first. The first row is dated 2026-12-26
(UTC), made by hand with an admin's `gh` sign-in and kept on Nick's PC; its
daily traffic covers 2026-12-11 to 2026-12-24, not the release day.

Deviations:
- One row holds the per-day views and clones (`views_by_day`,
  `clones_by_day`), not a second file.
- Nick's own account is left out of the dependents count, as his issues are.
- The dependents count reads each match's `Cargo.toml`, as other projects are
  named shuyi. A search that shows no other repository counts as unavailable:
  GitHub's docs don't say how far a one-repository token's code search sees,
  and no run with such a token has been seen.
- Without the secret, a workflow doesn't try the admin's reads at all.
- A number that fails with the secret present, or a public one, fails the run
  after the row is written, so an expired token is noticed.

Public once the workflow runs, admins only until then: views, unique
visitors, clones, unique cloners, the top referrers and the per-day figures.

It is past 1,000 counted lines; the collector, its tests, the workflow and
the page only work together, so it was not split.

Follow-ups: 4411

Book: none, a repository tool; no game sees it.

Skills: none, no schema, template, format or problem code changes.
