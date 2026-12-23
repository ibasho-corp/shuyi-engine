---
id: "3920"
title: A preflight at a ticket's start finds advisories and red jobs on main before the first push
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3920 — A preflight at a ticket's start finds advisories and red jobs on main before the first push

## Context

A RustSec advisory published against a crate in `main`'s lock fails CI's
`lint` job (`ci.yml`, cargo-deny) and the `fuzz` jobs (`fuzz.yml`) of
every PR, whatever the PR changes. Today a session learns it only from
its own PR's CI. On 2026-12-11 PR #852 (ticket 3084) failed `lint` and
three `fuzz` jobs on three advisories against `serde_json` 1.0.154; the
weekly check (`security.yml`) hadn't run, because GitHub had blocked the
organization's Actions for several days. Nothing local runs
`cargo deny check advisories`: it isn't in `gates --fast`
(`crates/xtask/src/gates.rs`).

The same holds for any job already red on `main`: a session finds it as
a failure of its own PR and may spend a CI run, or a fix, on it.

The audit of 2026-12-22 proposes to close this ticket: with 3922
auditing every kept lock daily and filing the issue, and 3580 keeping a
`main-red` issue, one `gh issue list` at a ticket's start shows both, and
3580 already adds that call for `main-red` to `work-ticket` §1.

Amended 2026-12-22 (audit): the proposal to close it, above, and it no
longer needs 3919 first: `security.yml` can be started by hand and files
the issue itself.

## Nick input

None.

## Scope

**In:**
- `cargo xtask preflight`, warnings only, exit 0 unless it can't run:
  - `cargo deny --all-features --manifest-path <m> --format json --config deny.toml
    check advisories` (the root's `deny.toml`; `--config` before
    `check`, where newer cargo-deny reads it) over every kept
    `Cargo.lock`: a tracked `Cargo.lock` with a `Cargo.toml` beside it
    (17 on 2026-12-11: the root, `fuzz/`, the ten `site/tutorial/*/`
    steps, `research/ecs/`, `tools/export-check/lune-cafe/`; the three
    under `site/tutorial-steps/locks/` have no manifest and are copies of
    steps' locks, so they are left out);
  - on a failure: the advisory ids and crates, the open `advisory` issue
    and any open PR on an `advisory/` branch (`gh`), or, when neither
    exists, that one must be filed and worked first (the
    `dependency-upkeep` skill's *An `advisory` issue*; how to file it is
    in step 5), and which of this PR's jobs will fail until it lands, if
    they run (CI's path filters skip them for some diffs, a ticket-only
    PR's among them), by the lock: the root's fails `lint` (`ci.yml`),
    `fuzz/`'s the `fuzz` jobs (`fuzz.yml`), the tutorial steps' locks
    `lint` (its *Tutorial steps' advisories* step, 3921), and any
    other lock no job, which the report says;
  - when a kept lock differs from `origin/main`'s (`git diff --quiet
    origin/main -- <lock>` fails: `main` moved since the branch was
    made), it doesn't report that lock clean: it says to merge
    `origin/main` and run again, as the branch's lock may miss an
    advisory `main`'s holds;
  - the jobs whose conclusion is `failure` (not cancelled or skipped)
    in `main`'s latest finished `ci.yml` run (`gh run list --branch
    main --workflow ci.yml --status completed --limit 1`, then `gh run
    view <id> --json jobs`), by name.
- The `work-ticket` skill's §2 (*Start*) runs it before any code, and
  says what to do with each warning.

**Either order with 3922:** if 3922 is done, every kept lock is audited
by `lint`'s *Every kept lock's advisories* step
(`scripts/audit-locks.sh`): report each lock's advisory as failing
`lint`, and no lock as checked by no job; if not, nothing to do (3922
updates this report and its test when it lands after this ticket).

**Either order with 4296:** if 4296 is done, the tutorial steps keep no
`Cargo.lock`: `kept_locks` lists none of theirs, 4 locks in all, and the
report has no row for a step's advisory; if not, report it as failing
`lint`, and 4296 drops that row.

**Out (do not do):**
- Running advisories in `gates --fast` or the pre-push hook: an
  advisory isn't the push's fault, and refusing every push for it stops
  the fix too.
- A command of its own that files the advisory issue: 3919 does it.
- Updating the locks (3921).
- Checking the tutorial locks in CI (3921).

**From 3921 (done):** `kept_locks` in `crates/xtask/src/locks.rs`
lists the locks (every tracked `Cargo.lock` with a `Cargo.toml` beside
it): use it, and report a tutorial step's advisory as failing `lint`.

## Implementation steps

1. `crates/xtask/src/preflight.rs`: fetch `main` into `origin/main`
   whatever `origin`'s fetch refspec maps (`git fetch --no-tags -q origin
   +refs/heads/main:refs/remotes/origin/main`, as `fetch_main` in
   `crates/xtask/src/ids.rs` does; reuse it), warning and going on
   offline; then for each kept lock run the cargo-deny command above in
   the checkout. At a ticket's start the branch
   is fresh from `origin/main`, so its locks are `main`'s; when a lock
   differs from `origin/main`'s (`git diff --quiet origin/main -- <lock>`
   fails), say so beside its result.
2. Parse cargo-deny's JSON lines (`--format json`) for advisory ids
   (`RUSTSEC-…`) and crates; a captured sample is the test's fixture.
3. Ask `gh` for the open `advisory` issue, open PRs whose head starts
   with `advisory/`, and `main`'s latest finished CI run's failed jobs.
4. Print one short report; wire `preflight` into `main.rs`.
5. Update the `work-ticket` skill's §2, right after the branch is made:
   an advisory with an issue or PR: if they don't name this advisory,
   record it where the fix is tracked: a comment on the issue when one
   is open (and on the PR when there is one); when only a PR exists, a
   comment on the PR, and an issue filed as the `dependency-upkeep`
   skill says, which the PR's body then names; then go on, and expect the jobs the report names red until
   it merges; none: file the issue and work it first (its
   own PR), then the ticket. To file it, use the step the
   `dependency-upkeep` skill has for an advisory with no issue; where it
   has none, run `gh workflow run security.yml --ref main`, which files
   the issue itself. That workflow reads only the root's lock today: for
   an advisory in another lock it doesn't read, file the issue by hand
   with its title, label and body. A red job on `main`: don't spend a CI run
   or a fix of this PR on it. Run `pwsh -File
   scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] On a checkout whose lock holds a crate under a current advisory, `cargo xtask preflight` names the advisory, the crate and the lock, and the open `advisory` issue or PR, or says none exists.
- [ ] On a clean checkout it says the advisories are clean, and lists `main`'s failed jobs (or none).
- [ ] Offline, or without `gh` or `cargo-deny`, it says what it couldn't check and exits 0.
- [ ] The `work-ticket` skill's §2 runs it, and `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: parsing cargo-deny's advisory output (a captured sample with two advisories, and a clean one); the report for each case (advisory with an issue, with an open PR, with neither; failed jobs on main).

## Completion notes

