---
id: "4294"
title: "The indexes bot's commit starts no website build, no game watcher and no Scorecard run"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4294 — The indexes bot's commit starts no website build

## Context

From the audit of 2026-12-22 (three auditors found it apart).

After most merges `.github/workflows/adr-index.yml` pushes a second commit
to `main`, "Indexes: refresh after …", which changes only `docs/adr`,
`docs/ROADMAP.md` and `docs/standing-rules.md` (its `files=(…)`, line 153).
It pushes with a deploy key, and such a push starts workflows. Three of
them run on every push to `main` with no path filter:

- **`pages.yml:15-18`** builds the whole site again: the API docs, a
  nightly's listings of each crate, and 13 release web builds. Nothing the
  site shows is made from those three paths. The site's generators only
  link two of them on GitHub (`crates/xtask/src/llms.rs:1769-1770`). Pages
  runs one at a time (`cancel-in-progress: false`), so the next merge's
  site stands behind it in the queue.
- **`notify-dependents.yml:13`** starts each listed game's watcher again, a
  minute or two after the merge's own notice.
- **`scorecard.yml:6`** scores the repository again, report only. It has a
  weekly schedule too.

The auditor's count over each workflow's last 200 runs (2026-12-15 to
12-23, from the Actions API; nobody counted it a second time): 58 of the
200 Pages runs were the bot's, 43 of those built and deployed, and the
median push run took 23.3 minutes. That is 43 × 23.3 = about 1,000
job-minutes in 8 days. Scorecard ran 199 times.

**A trap.** A job-level `if:` on the commit's author, as `adr-index.yml`
has, would lose a merge's site. A skipped run still enters the
`pages-<ref>` group, and a newer run cancels the one queued there
(ADR-0169, *Context*). A bot's run would cancel the merge's queued run and
then skip. A filter on the trigger creates no run at all.

**What a skip costs.** The change feed ends at the last built commit. A
game whose `cargo update` lands on the bot's commit is past the feed's end:
`shuyi changes` answers `SH3022`, and the template's weekly
`engine-changes.yml` (Mondays 06:17 UTC) fails. Today that lasts one build.
With the filter it lasts to the next merge, over a weekend too, so one
scheduled build a day bounds it.

## Nick input

None.

## Scope

**In:**
- `pages.yml` and `notify-dependents.yml`: `paths-ignore:` on the push
  trigger, with the three paths the bot writes.
- `pages.yml`: a daily `schedule`, 05:11 UTC, after the bot's own daily run
  (04:41) and before Monday's `engine-changes.yml`.
- `scorecard.yml`: no push trigger; the weekly schedule stays.
- A `check-workflows` rule that holds the lists together.
- A short ADR amending ADR-0037 §4 (Scorecard weekly only) and ADR-0045 §1
  (a push that changes only the generated indexes sends no notice), and
  extending ADR-0169 (a skipped commit joins the next build's entry, which
  its §2 already allows).
- `site/README.md:481` ("builds the whole site again on every push to
  `main`"), `docs/change-feed.md:92` and `scorecard.yml`'s header comment.

**Out (do not do):**
- How `pages.yml` builds what it builds (4295 for the book's steps).
- Which of CI's jobs run on the bot's commit (4260 does it).
- `shuyi changes` treating a pin a few bot commits past the feed as
  current: the daily build bounds the gap.

## Implementation steps

1. Count again: `gh api
   "repos/ibasho-corp/shuyi-engine/actions/workflows/pages.yml/runs?branch=main&per_page=100"`,
   two pages: the runs whose head commit is by `shuyi-bot`, how many of
   them deployed, and the median minutes. Below 1 bot build a day, stop:
   the notes give the count, and the ticket closes as not worth it.
2. Confirm that no step of `pages.yml` reads the three paths: grep
   `docs/adr`, `ROADMAP` and `standing-rules` in `site/`, `crates/xtask/src`
   (`llms.rs`, `changelog.rs`, `site_data.rs`, `guides.rs`, `how_to.rs`,
   `changes.rs`) and `crates/*/src`' `include_str!`s.
3. The triggers. `docs/adr/**` also covers a hand-written ADR in a
   docs-only merge: such a merge publishes at the next build, which the
   README line says.
4. The rule in `crates/xtask/src/workflows/`, as the next numbered rule of
   `workflows.rs`' module doc: it reads `files=(…)` from `adr-index.yml`
   and fails when `pages.yml` or `notify-dependents.yml` doesn't ignore each
   of them on push (a folder as `<folder>/**`), or ignores another path. A
   generated file the site really reads goes in a const of the rule with
   why. It fails too when a job of `pages.yml` has an `if:` that reads
   `head_commit` or `github.actor`, naming the trap above.
5. The ADR and the docs.
6. After the merge, read `gh run list --commit <sha>` of the next bot
   commit.

## Acceptance criteria

- [ ] After the merge, a bot commit's runs hold no `Pages`, `Notify
      dependents` or `Scorecard`, and the merge before it was published
      (the run ids are in the notes, or in the note of the ticket's
      follow-up when the first bot commit comes later).
- [ ] **Guard:** `check-workflows` fails a fixture whose `files=(…)` holds a
      path `pages.yml` doesn't ignore, one that ignores a path the bot
      doesn't write, and one with a job-level author `if:` in `pages.yml`.
- [ ] `pages.yml` runs daily and on `workflow_dispatch`, and a scheduled
      build at a commit that has its feed entry adds none (ADR-0169 §2; the
      existing test of `changes.rs` is named, or one is added).
- [ ] The notes give step 1's numbers.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`workflows`): the three failing fixtures and one that passes; the
  repository's own workflows pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
