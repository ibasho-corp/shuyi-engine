---
id: "4746"
title: "The engine moves to Shuyi Crew 0.4.1, which watches the pull requests itself, and a ready one is no longer called waiting for good"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4746 — Shuyi Crew 0.4.1 watches the pull requests itself, and a ready one is called ready

## Context

`shuyi-crew.ron`'s `land` names three commands of ours (ticket
[4740](../done/4740-finished-tickets-land-side-by-side.md)): `pr_ready`,
`pr_state` and `pr_wait`, `cargo xtask tickets pr-ready`, `pr-state` and
`pr-wait`.

**The bug, seen 2026-12-30 and each day since.** After a merge GitHub keeps
a pull request's trial merge on the old `main`, while it answers
`mergeable: MERGEABLE`. `judge` in `crates/xtask/src/tickets/pr_ready.rs`
then answers `pending GitHub hasn't worked out yet whether it merges`,
without end, so the owner is told to wait for something that may never come.

**Shuyi Crew 0.4.1** (released 2027-01-01) reads pull requests itself: a few
at a time (its ticket 0294), a merge within seconds (0291), a pull request
opened in a course joins it by itself (0295). Nick kept `pr_state` and
`pr_wait` only until it was out. Tried 2027-01-01 with the three lines taken
out of the profile, `shuyi-crew pr <item>` answered right in 3 seconds for a
running, a just pushed and a conflicting pull request.

So the plan was to delete our reading, not to mend it. The comparison below
kept one command of the three, `pr-ready`, mended (*Completion notes*).

## Nick input

None. Nick, 2026-12-31: keep `land.pr_state` and `land.pr_wait` until Shuyi
Crew 0.4.1 is out. Nick, 2027-01-01: it is.

## Scope

**In:**
1. The pin: `tools/crew/Cargo.toml` and its lock, `=0.3.1` to `=0.4.1`, and
   a section in `docs/crew-pins.md` for 0.3.1 → 0.4.1 with a row for each
   Shuyi Crew PR between `v0.3.1` and `v0.4.1`, as its earlier sections and
   `cargo xtask crew-pin` ask.
2. `shuyi-crew.ron`: no `pr_state` or `pr_wait`, and `pr_ready` only if the
   comparison keeps it. `host_checks`
   stays, and its comments say what holds now.
3. `tickets pr-state` and `pr-wait`, with `hosted.rs`, its tests, their help
   and their docs: deleted, with whatever only they used; `pr-ready` and
   `pr_ready.rs` too, unless the comparison keeps them.
4. `cargo xtask crew-pin --check`: no longer asks for the three. It keeps
   what `D-2026-12-28.1` is for, that every pull request is watched: where
   0.4.1's profile can turn the watching off, the check refuses that.
5. `docs/decisions.md`: a new rule that replaces `D-2026-12-28.1`, in the
   file's way for a replaced rule: every pull request stays watched, now by
   Shuyi Crew's own reading.

**First, compare.** List each condition `judge` holds (a draft, checks, the
`ci-result` check on the head, open review threads, a list cut short, a
conflict, `main` moved since) and what 0.4.1 does for it, from its released
source or docs. Put the table in the completion notes. A condition 0.4.1
doesn't hold that could call a pull request ready too soon is a reason to
keep only the command for it, mended as below, and to say so.
**If `pr_ready` must stay:** a clean merge by git with `MERGEABLE` or
`UNKNOWN` answers `ready`, noted as git's own; `CONFLICTING` with a clean
merge stays `pending`; a merge that couldn't be tried stays `pending`.

**Out (do not do):** any change in Shuyi Crew's repository; the ticket
lint's move there (3448).

## Acceptance criteria

- [x] `cargo xtask crew-pin --check` passes on 0.4.1, and a test shows what
      it refuses.
- [x] `shuyi-crew pr <item>` on this branch answers for an open pull request
      of the course without our watching commands (say which, and the
      answers).
- [x] No text in the repository outside `tickets/done`, `docs/crew-pins.md`,
      the replaced rule and the check that refuses them names the two deleted
      commands or their fields.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

`crates/xtask/src/crew/tests.rs`: the profile without the two passes, and
what the check still refuses is refused, naming it.
`crates/xtask/src/tickets/pr_ready/tests.rs`: the merge GitHub is behind on.

## Completion notes

**Done.** The pin is 0.4.1, with a ledger row for each of the 72 Shuyi Crew
pull requests it passes. `shuyi-crew.ron` names no `pr_state` or `pr_wait`,
the two commands and `hosted.rs` are gone, and Shuyi Crew's own listeners
watch every pull request. `crew-pin --check` refuses either field, since a
named `pr_state` turns those listeners off, and `to: LocalMain`, which has no
pull request to watch. `D-2027-01-01.1` replaces `D-2026-12-28.1`.

**Deviation: `pr_ready` stays, mended.** The comparison, from 0.4.1's
released source (`src/github.rs`, `src/ready.rs`) and its
`docs/shuyi-crew-ron.md`:

| `judge` holds | 0.4.1 by itself |
|---|---|
| a draft, closed or merged is never ready | the same |
| a failed check is a fix, one that runs is waited for | the same, CodeRabbit's check counted too |
| `ci-result` passed on the head commit | **not held**: any check will do, and with none for 2 minutes it says `ready`, noting that no check ran |
| no review thread open | **not held**: it reads the review's decision, never a thread |
| a list cut short is never ready | held: past 100 checks it waits (we read 2,000) |
| a conflict, by git when GitHub's answer is old | the same |
| `main` moved since the checks ran is a note | not said, but it asks for the base to be taken in where both sides changed one file, over our `ready` too |
| GitHub's test merge is on an old `main` | **the bug itself**: it waits, `the host hasn't worked out yet whether it merges` |

`main`'s ruleset asks for no check and no resolved thread, so GitHub's own
word covers neither of the first two. Either could call a pull request ready
too soon, which the Scope made the reason to keep the command. The last row
was seen on 2027-01-01: without our commands `shuyi-crew pr` called #1150,
#1153, #1154 and #1295, all green, waiting, and #1150 again 45 seconds
later, while GitHub said `MERGEABLE` of a test merge on an old `main`.

`pr-ready` now answers `ready` where git merges the two cleanly and GitHub
says `MERGEABLE` or `UNKNOWN`, and its note says the merge is git's own.
`CONFLICTING` with a clean merge, and a merge that couldn't be tried, stay
`pending`.

**Seen on this branch, 2027-01-01,** `shuyi-crew pr` with the profile as it
lands: of the course, 3472 (#1274) `waiting: running: test (macos-latest),
coverage`, 4652 (#1299) `needs a fix: failed: api, …`, 3256 (#1300) `needs a
fix: failed: no-std`. Of the four stuck above, #1153, #1154 and #1295 are
`ready, no conflict by git's own merge into main, …`, and #1150 `needs a fix:
take in the base`, as #1259 changed `ci.yml` too. The watcher itself wasn't run
from this branch: a course reads the main checkout's profile.

Breaking: none, nothing of the public API changed.
Guard: `a_clean_merge_by_git_is_ready_while_github_is_behind` (the stale merge) and `a_command_that_replaces_the_own_watching_is_refused` (the watching).
Book: none, the repository's own tools and its Shuyi Crew profile are in no chapter.
Skills: none, no schema, template, format or problem code changed.
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
