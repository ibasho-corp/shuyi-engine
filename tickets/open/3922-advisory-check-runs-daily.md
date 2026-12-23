---
id: "3922"
title: Every kept `Cargo.lock` is audited for advisories, on every PR and daily, from one list
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3922 — Every kept `Cargo.lock` is audited for advisories, on every PR and daily, from one list

## Context

`.github/workflows/security.yml` (ticket 2011, ADR-0037 §3) runs
`cargo deny check advisories` on Mondays at 06:00 UTC and files an
`advisory` issue when it fails. An advisory published on a Tuesday
reaches the queue up to six days later. Until then, the first sign is a
PR's red `lint` and `fuzz` jobs, as on #852 (2026-12-11, three
advisories against `serde_json`). The job takes about a minute.

That check also reads only the root's lock. The repository tracks 17
`Cargo.lock` files (`git ls-files | grep -E '(^|/)Cargo\.lock$'` on
`main` at `18d91cf`). 14 of them are *kept*: a tracked `Cargo.lock`
with a `Cargo.toml` beside it, which `kept_locks` in
`crates/xtask/src/locks.rs` lists (ticket 3921). They are the root,
`fuzz/`, the ten `site/tutorial/*/` steps, `research/ecs/` and
`tools/export-check/lune-cafe/`. The three under
`site/tutorial-steps/locks/` have no manifest: they are copies of the
steps' locks.

Which kept lock is audited depends on three lists, and none of them is
`kept_locks`:

| Lock | On a PR | On a schedule |
| ---- | ------- | ------------- |
| the root's | `ci.yml`'s `lint` (`cargo deny --offline --all-features check`, every check) | `security.yml`, weekly |
| `fuzz/` | `fuzz.yml`, only when `changes.yml`'s `assets` output is true | `fuzz.yml`, Sundays |
| `site/tutorial/*/` | `lint`'s *Tutorial steps' advisories*: a `for step in site/tutorial/*/` glob (`ci.yml:96-109`, 3921) | none |
| `research/ecs/`, `tools/export-check/lune-cafe/` | none | none |

Two kept locks are audited by nothing. The tutorial steps' locks and
`fuzz/` are never audited on a schedule. 3921 added the tutorial glob
as a third list, beside `kept_locks`, instead of reading `kept_locks`.
That is how the last two locks were left out (`AGENTS.md` rule 14: fix
the class, leave a guard).

The audit of 2026-12-22 proposes to close 3919 and give this ticket its
skill step.

Amended 2026-12-22 (audit): the skill's step for an advisory with no
issue came in from 3919, and the checks follow 4232: the
`./.github/actions/cargo-deny` action fetches, and every check runs
`--offline`.

## Nick input

None.

## Scope

**In:**
- `scripts/audit-locks.sh`: lists the kept locks by `kept_locks`'s rule
  (each `git ls-files` `Cargo.lock` with a `Cargo.toml` beside it). With
  `--list` it only prints their folders, one a line, the root's as `.`
  (`folder` in `locks.rs` returns `""` for it: the test maps one to the
  other). Otherwise it runs
  `cargo deny --all-features --manifest-path <folder>/Cargo.toml
  --config deny.toml check advisories` on each (`--config` before
  `check`, as 3921's step does) and keeps going after a failure. It
  ends by naming each failing lock with `::error::` and exits 1 if any
  failed.
- `ci.yml`'s `lint` job: its *Tutorial steps' advisories* step becomes
  *Every kept lock's advisories* and runs the script. The glob goes.
  The root's full check stays: it covers licenses, bans and sources
  too. `lint` keeps its `if:` on `changes.yml`'s
  `code` output, which every PR that can change a kept lock sets: a
  `Cargo.lock`, a `Cargo.toml`, `deny.toml` or anything under `fuzz/`,
  `research/`, `tools/` or `site/tutorial/` falls to its `code` arms
  (`changes.yml:148-151`). A ticket-only PR changes no lock, so "every
  PR" in the title means every PR that can change one. Auditing a
  ticket-only PR would only turn it red on an advisory it didn't bring;
  the daily run finds that one and files it.
- **The script passes `--offline`**, and `ci.yml` and `security.yml`
  give `./.github/actions/cargo-deny` its `manifests` from
  `scripts/audit-locks.sh --list` (a step before the action turns the
  folders into `<folder>/Cargo.toml` lines), so each lock's index is
  fetched and there is one list. The root's full check stays as `lint`'s
  `run: cargo deny --offline --all-features check`.
- `security.yml` runs the script instead of its root-only
  `cargo deny --offline --all-features check advisories` step (**from
  4233 (done):** `cargo xtask check-workflows` rule 9 fails
  `taiki-e/install-action`). Its schedule becomes daily (`0 6 * * *`). Its
  header comment, its label's description ("found by the weekly
  check") and its issue body ("The weekly advisory check failed") say
  daily and "every kept lock". The issue's title stays as it is.
- **The guard:** a test in `crates/xtask/src/locks.rs` runs `bash
  scripts/audit-locks.sh --list` in the checkout and asserts it prints
  exactly `kept_locks`' folders. It runs `bash` and fails, never skips,
  when `bash` can't start (Git Bash on Windows, as `book_pad.rs` runs
  scripts). A second test reads `ci.yml` and `security.yml` and
  asserts that each runs `scripts/audit-locks.sh`, that the only
  `cargo deny` in a `run:` step of `ci.yml` is the root's full `check`,
  and that `security.yml` has none. The glob alone is no test: the
  tutorial job keeps its own `site/tutorial/*/` loop. `fuzz.yml`'s full
  `cargo deny … check` of `fuzz/` stays, and the test doesn't read it.
- **The skill's step** (takes 3919's work): the `dependency-upkeep`
  skill's *An `advisory` issue* gains a first step for an advisory a
  local or CI run found with no open issue: `gh workflow run
  security.yml --ref main`, wait for that run to end, read the issue it
  filed with `gh issue list --label advisory --state open`, and work it,
  its comments too. It lands in the same PR as the script, since the
  workflow reads only the root's lock today.
- A short new ADR (the `write-adr` skill): `- **Amends:** ADR-0037 §3
  (the advisory check runs daily, over every kept lock, on PRs and on
  schedule)`, `- **Governs:** `.github/workflows/security.yml`,
  `scripts/audit-locks.sh``. ADR-0037's own text is not rewritten: its
  changed-by link is generated (ADR-0205).
- The pages that call this check weekly or root-only are updated:
  - `AGENTS.md` (the rule 1 exceptions' "weekly advisory check");
  - the `dependency-upkeep` skill: its description, step 3 ("CI's `lint`
    job checks the steps' advisories" becomes every kept lock's), and
    *An `advisory` issue*;
  - `README.md:130` (the repository map's "the weekly advisory check")
    and `deny.toml:28`'s comment;
  - any other match of `grep -rn "weekly advisory\|weekly check"
    docs .claude/skills .github AGENTS.md README.md deny.toml site`.
    The `.agents/skills/` loaders follow from the sync script. Open
    tickets' text is left to their own PRs.

  Left as they are: ADR-0037 (its title, file name and text), the
  generated `docs/adr/README.md` row, `docs/ROADMAP.md` (3919's row is
  its title), and every "weekly" about Dependabot or Scorecard.

**Either order with 3919:** if 3919 is done, the issue's title and body
live in `tools/advisory-issue.md` and the label's description beside
them (3919's steps say where): change "weekly" there too, add `tools`
to the grep, and keep the skill's first step 3919 wrote (`cargo xtask
advisory-issue`) in place of the one above; if not, nothing to do (3919
carries this ticket's text into the file when it moves it).

**Either order with 3920:** if 3920 is done, `cargo xtask preflight`
says which job fails for each lock. Every kept lock now fails `lint`'s
*Every kept lock's advisories*, and none is checked by "no job": update
its report and its test. If not, nothing to do (3920 reads this
ticket's step when it writes the report).

**Either order with 4296:** if 4296 is done, the kept locks are 4 (the
root, `fuzz/`, `research/ecs/`, `tools/export-check/lune-cafe/`) and
`ci.yml` has no *Tutorial steps' advisories* step: add the script's step
to `lint` and expect 4 folders from `--list`; if not, they are 14 as
written, and 4296 lowers the number with no change to the script.

**Either order with 3959:** if 3959 is done, `locks.rs` is plain text
and the tests go in as they are; if not, `locks.rs` still holds a raw
NUL byte at line 28 (git reads it as binary, and some editing tools
refuse it): first write that char literal as `'\0'`, as 3959's Scope
says, and say so in the notes.

**Out (do not do):**
- The local preflight (3920), the issue's filing (3919), moving the
  locks (3921, done).
- Running it on pushes to `main`: `ci.yml`'s `lint` job already does.
- Licenses, bans and sources of the locks other than the root's and
  `fuzz/`'s: an advisory is what changes with no push.

**Estimated size:** about 350 lines (script 60, workflows 40, tests 120,
ADR and docs 130).

## Implementation steps

1. Write `scripts/audit-locks.sh` (LF line endings,
   `set -euo pipefail`, `git ls-files -z`).
2. Replace `ci.yml`'s tutorial step with the script. In `security.yml`,
   use the script, set the cron, and change the comment and texts. Run
   `cargo xtask check-workflows` and zizmor's rules as CI does.
3. Add the two tests to `locks.rs`'s `mod tests`, next to
   `kept_locks_lists_the_root_fuzz_and_every_tutorial_step`.
4. Write the ADR (`cargo xtask next-id adr`), update the pages, and run
   `pwsh -File scripts/sync-agent-skills.ps1`.
5. Run the script locally, or show it on a scratch branch, to see that
   `research/ecs/` and `lune-cafe/` pass today. If one holds a crate
   under an advisory, it is the `dependency-upkeep` queue's: file the
   issue (that skill's *An `advisory` issue*) and say so in the notes.
   Never skip the lock.
6. Leave the issue step's behaviour as is: on a daily run, a failure
   still comments once a day on the open issue, which is the queue
   working.

## Acceptance criteria

- [ ] `bash scripts/audit-locks.sh --list` prints every kept lock's folder (14, or 4 with 4296 done), `tools/export-check/lune-cafe` among them, and a test holds it equal to `kept_locks`.
- [ ] `ci.yml`'s `lint` and `security.yml` both run the script, the only `cargo deny` in a `run:` step of `ci.yml` is the root's full `check`, `security.yml` has none, and a test fails if one comes back.
- [ ] The `dependency-upkeep` skill has the step for an advisory with no issue, and `sync-agent-skills.ps1 -Check` passes.
- [ ] `security.yml` runs daily at 06:00 UTC.
- [ ] A kept lock holding a crate under an advisory fails `lint` and names the lock (shown once on a scratch branch, its run linked in the completion notes).
- [ ] No page calls the advisory check weekly (`grep` above, the matches listed in the completion notes), apart from the records Scope keeps: ADR-0037 and its generated `docs/adr/README.md` row.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration (`locks.rs`): the script's `--list` equals `kept_locks`;
  the workflows run the script and run no `cargo deny` of their own but
  `lint`'s full check of the root.
- The schedule itself: none beyond the gates (zizmor and `check-docs`
  read the workflow and the ADR).

## Completion notes

