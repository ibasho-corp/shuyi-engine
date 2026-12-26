---
id: "3919"
title: An advisory CI finds before the weekly check gets its issue first, and the dependency-upkeep skill says how
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3919 — An advisory CI finds before the weekly check gets its issue first, and the dependency-upkeep skill says how

## Context

The `dependency-upkeep` skill (ADR-0037) works an advisory from the
`advisory` issue the weekly check files (`.github/workflows/security.yml`),
and the PR's title names it: `[advisory #<n>] …`, which the ticket lint
requires (`crates/xtask/src/tickets/pr.rs`, `title_kind`).

On 2026-12-11 three advisories against `serde_json` 1.0.154 were found by
CI's `lint` and `fuzz` jobs on #852, not by the weekly check: they were
published while GitHub had blocked the organization's Actions. No issue
existed, the skill has no steps for that case, and the PR (#860) was
first titled `[advisory] …` and failed the `tickets` job. Its issue,
#861, was filed by hand afterwards, with the weekly check's title and
body.

The advisory can also be found by a local run of `cargo deny check
advisories` (3920 adds one at a ticket's start), with the same gap.

The audit of 2026-12-22 proposes to close this ticket: the workflow
already does its job, and the skill's missing step goes to 3922.
`security.yml` has `workflow_dispatch`, and its last step opens the
`advisory` issue or comments on the open one, so `gh workflow run
security.yml --ref main` files the issue with the right title and body,
and with no new command. Today that run reads only the root's lock; 3922
makes it read every kept lock.

Amended 2026-12-22 (audit): the proposal to close it, above; its scope is
unchanged.

## Nick input

None.

## Scope

**In:**
- `cargo xtask advisory-issue [--found <text>]`: when an `advisory`
  issue is open, prints its number (the first, as `security.yml`'s
  `.[0]`) and, given `--found`, comments the finding on it (`Found
  again: <text>`, as `security.yml`'s "failed again" comment), so a
  newer advisory isn't lost behind an older issue. Otherwise it files
  one and prints its number; filing needs `--found` (where it was found:
  a run's URL, a PR), and without it the command fails, naming the flag.
  Before filing it runs the same `gh label create advisory --force …` as
  `security.yml`, with the same description. Every `gh` call passes
  `--repo <owner>/<name>` read from `origin`'s URL (`git remote get-url
  origin`): without it `gh` may pick another remote, such as an
  `upstream` (`AGENTS.md` rule 12).
- `security.yml` and the command keep one title and body, in
  `tools/advisory-issue.md`: the title on its first line, `label:
  <the label's description>` on its second, a blank line, then the
  body, with `{found}` where the run's URL or `--found`'s text
  goes. xtask reads it with `include_str!`. The workflow substitutes
  `{found}` with `awk -v found="$RUN_URL"` (a URL's `&` and `/` break a
  `sed` replacement), keeping `RUN_URL` in `env`. A test checks the
  workflow reads the file and no longer holds the title inline. The
  comment path ("failed again") is unchanged.
- The `dependency-upkeep` skill's *An `advisory` issue* gains a first
  step for an advisory with no issue: run `cargo xtask advisory-issue
  --found …`, then work the issue it names. Its step 1 reads the
  issue's comments as well as the run it links, and the PR fixes every
  advisory named in either (or ignores it with a reason, as step 2
  says) before it says `Closes`. Its front-matter description
  and the line "The weekly check … opens it" say an advisory issue may
  come from a local or CI run too; so does `security.yml`'s header
  comment. ADR-0037 is unchanged: it doesn't say the weekly check is the
  only source.

**Either order with 3922:** if 3922 is done, `security.yml`'s text
already says daily, and the file and the label description carry it as
they are; if not, nothing to do (3922 updates `tools/advisory-issue.md`
and the label description where this ticket put them).

**Out (do not do):**
- Checking the PR's title before the PR (3918).
- Checking advisories locally at a ticket's start (3920).
- Allowing advisory PRs without an issue number.

## Implementation steps

1. Move the issue body in `security.yml` into `tools/advisory-issue.md`,
   with `{found}` where the run's URL goes, and have the workflow
   substitute it (`sed`, through `env`, never into the script itself, as
   it does now).
2. Add `crates/xtask/src/advisory_issue.rs`: `gh issue list --repo …
   --label advisory --state open --json number`; when one is open and
   `--found` is given, `gh issue comment`; when empty, `gh issue create
   --repo … --label advisory --title … --body-file …`. The label's
   description is the file's `label:` line, which the workflow reads
   too, so the two can't drift.
3. Update the skill and run `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] With an open `advisory` issue, `cargo xtask advisory-issue` prints its number and files nothing.
- [ ] With none, it files one with `security.yml`'s title, and the body names `--found`'s text.
- [ ] `security.yml` and the command read the same body file; a test fails if the workflow stops reading it.
- [ ] The `dependency-upkeep` skill has the step, and `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the body's substitution; choosing between commenting on an open issue and filing one, over `gh`'s JSON; the `--repo` value read from an `origin` URL (HTTPS and SSH forms).
- Integration: a test reads `security.yml` and checks it uses `tools/advisory-issue.md`.

## Completion notes

