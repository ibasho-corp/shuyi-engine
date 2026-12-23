---
id: "4707"
title: "One tested script keeps a workflow's GitHub issue: the five copies of find, edit, comment and close call it, and the five planned ones will"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4707 — One tested script keeps a workflow's GitHub issue

## Context

From the audit of 2026-12-22. Five workflows each write out "keep one
open issue with this label": make the label, find the open issue, then
edit it, comment on it, create it or close it:

| Where | On a repeat | When it passes again |
| --- | --- | --- |
| `.github/workflows/security.yml:47` | comments | leaves it open |
| `.github/workflows/long-run.yml:78` | comments | leaves it open |
| `.github/workflows/dependabot-waiting.yml:55` | rewrites the body | closes it |
| `scripts/flaky-sightings.sh:47` | rewrites the body | closes it |
| `scripts/crew-watch.sh:70` | rewrites the body | closes it |

They have drifted. `crew-watch.sh:70-80` edits only an issue that the
workflow's token opened and that carries its marker, and closes
duplicates. It reads the issues endpoint, as its comment says that `gh
issue list` reads the search index and can miss an issue made a moment
before. The other four take the first open issue with the label, whoever
opened it. That is a risk read from the comment: no duplicate or wrongly
edited issue was seen. Three of the five are inline in YAML, with no dry
run and no test.

Few lines go today. The point is the copies still to come: the open
tickets 3580 (`main-red`), 3553 (`mutants`), 3968 (`missed-run`), 3515
(`stale-tickets`) and 2619 (`server-down`) each plan to write the same
steps again.

## Nick input

None.

## Scope

**In:**
- `scripts/keep-issue.sh`, used by all five.
- `long-run` closes its issue when a later run passes. A leak that is
  fixed leaves an open issue behind today.
- A test with a stub `gh`.
- **Either order with 2619:** if 2619 is done, its workflow calls
  `scripts/keep-issue.sh`, and assigns `Zafnok` after the call; if not,
  nothing to do (2619 does it).

**Out (do not do):**
- Closing the `advisory` issue on a green run: the weekly check reads the
  root's lock only (3922 widens it), and a person may have filed the
  issue for another lock. Its pull request closes it.
- `cargo xtask advisory-issue`: 3919, which the audit proposes to close.
- The template's `engine-changes.yml`: it runs in games, which have no
  copy of this script.
- The issues' titles and texts, and `sonar-triage.ps1`.
- The planned tickets' own workflows.

**Estimated size:** about 260 lines (script 80, tests 130, callers 50).

## Implementation steps

1. `scripts/keep-issue.sh <label> <color> <description> <title>
   <body file> [--comment] [--anyone]`, from `crew-watch.sh`'s code:
   - it lists `repos/$GH_REPO/issues?labels=<label>&state=open`, leaves
     out pull requests, and keeps the oldest;
   - it takes only issues opened by `github-actions[bot]`, unless
     `--anyone`: `security.yml` passes it, as an agent may file the
     `advisory` issue by hand (#861 was);
   - it closes the other issues it would take as duplicates, never with
     `--anyone`;
   - an existing issue is rewritten (title and body), or with `--comment`
     gets the body as a comment;
   - an empty body file closes the issue, with a comment naming
     `RUN_URL`;
   - `APPLY` other than `true` prints what it would do;
   - every value comes in as an argument or through the environment, and
     is never part of a script's text.

   The author check replaces `crew-watch.sh`'s marker: a label has one
   workflow, and that workflow's token is the only bot that uses it. Keep
   the marker in that issue's body, which its own text needs.
2. Point the five at it. `dependabot-waiting.yml` checks nothing out on
   purpose: give it a sparse checkout of the one script, with
   `persist-credentials: false`. `long-run.yml` calls it on success too,
   with an empty body.
3. `ci.yml`'s fixture near line 1240 reads the template's own copy: leave
   it.
4. A test module in `crates/xtask/src/` that runs the script under a stub
   `gh`, as `ci_reuse.rs` does (Unix only, skipped with a message
   elsewhere).
5. A line in the script's header: a new workflow that keeps an issue
   calls this.

## Acceptance criteria

- [ ] Tests: no issue (creates the label and the issue); one (rewrites
      it; with `--comment`, comments); two of the bot's (keeps the
      oldest, closes the other); one opened by a person (left alone and a
      new one made; with `--anyone`, taken); an empty body (closes it;
      with none open, does nothing); a dry run writes nothing.
- [ ] The dry runs of `crew-watch.yml` and `flaky-sightings.yml` on the
      pull request print what they printed before.
- [ ] Guard: a test fails when a file under `.github/workflows/` or
      `scripts/`, but `keep-issue.sh`, holds `gh issue create`.
- [ ] `long-run.yml` and `dependabot-waiting.yml` ran once by dispatch on
      `main` after the merge, or the notes say who will look.
- [ ] zizmor and `cargo xtask check-workflows` pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: the script under the stub `gh`, the cases above.
- Integration: the two workflows' dry runs on the pull request.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
