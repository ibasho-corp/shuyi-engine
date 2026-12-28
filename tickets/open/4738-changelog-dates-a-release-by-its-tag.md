---
id: "4738"
title: "The changelog and a release's post have the date of the tag, not of the commit it is on"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4738 — A release has its tag's date

## Context

0.1.1 (4727) was tagged and published on 2026-12-28. Its `CHANGELOG.md` says
`## [0.1.1] - 2026-12-27`, the day of the commit the tag is on. The site's
Changelog page and the release's News post take the same date.

`cargo xtask changelog` reads the history with `git log … --format=%cs`
(`LOG_ARGS`, `crates/xtask/src/changelog.rs`), which is the commit's date, and
`build` gives it to the release, whose field says "The tag's date". A release
waits for its checks and for Nick's go, so the two can lie days apart. 0.1.0
had both on one day in UTC, so nothing showed.

The Release's own `CHANGELOG.md` can't be changed (immutable releases). The
site's page and post are written anew by each build.

## Nick input

None.

## Scope

**In:**
- A release's date is its tag's: an annotated tag's own date
  (`git for-each-ref refs/tags --format=…`, `creatordate`, which is the
  commit's for a tag that isn't annotated), in UTC.
- The order and the content of the releases stay as they are: `place_by_date`
  and `months_before_first_tag` compare a ticket's `completed` day with the
  release's date. A ticket finished after the tagged commit and before the tag
  isn't in that release, so they go on with the commit's date, or show why the
  tag's gives the same.
- The post's address stays (`/news/generated/release-v0-1-1/`).

**Out (do not do):**
- The counts and the areas: 4297.

## Implementation steps

1. A failing test: a tag a day after its commit.
2. Read the tags' dates beside the log, and keep both dates of a release.
3. `cargo xtask changelog --site <a scratch folder>` on `main`, before and
   after: only 0.1.1's date changes.

## Acceptance criteria

- [ ] 0.1.1 is dated 2026-12-28 on the Changelog page, in the Keep a Changelog
      form and in its post; 0.1.0 stays 2026-12-25.
- [ ] A test fails if a release takes its commit's date where the tag has another.
- [ ] A ticket done between the commit's day and the tag's isn't put in that release.
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: the three cases above, over a made log and made tags.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
