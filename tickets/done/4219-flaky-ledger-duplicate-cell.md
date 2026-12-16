---
id: "4219"
title: "`tools/flaky.ron` lists the macOS Ogg decode's slowdown cell once, for 4044 and 4218"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4219 — `tools/flaky.ron` lists the macOS Ogg decode's slowdown cell once, for 4044 and 4218

## Context

`main` (at `4544d5365`) fails `cargo xtask ticket-lint` and two of
`xtask`'s tests, `flaky::tests::the_checked_in_ledger_parses_and_names_open_tickets`
and `tickets::tests::real_repo_tickets_pass`, with:

```text
tools/flaky.ron: cell `macos slowdown:decode_ogg_ms`: listed twice
```

Ticket 4044 added an entry for
`Matrix(platform: "macos", check: "slowdown:decode_ogg_ms")`, and ticket
4218 added a second for the same cell. Each PR passed on its own base,
where the other entry wasn't, and they were merged one after the other.
`crates/xtask/src/flaky.rs`'s `parse` refuses a cell listed twice, and an
entry names one `ticket`.

The class is two PRs each adding an entry for one cell to the ledger: a
merge race, which `main`'s ruleset doesn't stop before the merge
([D-2026-11-28.46](../../docs/decisions.md#2026-11-28-no-up-to-date-branch-rule-for-main):
no up-to-date branch rule, no merge queue). It blocks every session's
pre-push hook, whose fast gates run the ticket lint.

4044 and 4218 are one flake: the same cell, failing in the same
calibration run (49663325364, run 2), and 4044's scope (every macOS
`slowdown:` metric reading under 1.5) holds 4218's.

## Nick input

None.

## Scope

**In:**
- One entry for the cell in `tools/flaky.ron`, keeping both tickets'
  evidence: every run either named, the latest seen date, a rate over
  the calibrations, and one comment naming 4044 and 4218.
- The entry names 4044: the field holds one ticket, and 4044 is the one
  whose scope covers the class (every macOS `slowdown:` cell). 4218 says
  its entry went into 4044's.

**Out (do not do):**
- Any change to `flaky.rs`, or to the cell, the budget or the burn
  (4044's and 4218's work).
- Closing 4218 as a duplicate.

## Implementation steps

1. Replace the two entries with one naming 4044, its runs the union of
   both lists, its rate 3 failures in the 40 runs of calibrations
   49663325364 and 49724715213; the PR run 49744629360 is named as a
   sighting outside the rate.
2. Note in 4218's Context that its entry is 4044's.

## Acceptance criteria

- [x] `cargo xtask ticket-lint` reports no `listed twice`.
- [x] `cargo test -p xtask --bin xtask flaky` passes.
- [x] Both tickets' runs are in the entry, and its comment names 4044 and 4218.
- [x] The completion notes have a `Guard:` line.
- [x] `gates --fast` passes locally.

## Tests required

- Unit: the existing `the_checked_in_ledger_parses_and_names_open_tickets`.

## Completion notes

- The two entries for `macos slowdown:decode_ogg_ms` are one, naming
  4044: runs 2 and 7 of calibration 49724715213, run 2 of 49663325364,
  and run 49744629360 of PR #1011; seen 2026-12-16; a rate of 3 in the
  two calibrations' 40 runs, with the PR's run named as a sighting
  beside it; one comment naming 4044 and 4218.
- An entry holds one `ticket`. It names 4044, not 4218: both are open,
  4044 came first, and its scope (every macOS `slowdown:` metric reading
  under 1.5) holds 4218's one cell. 4218's Context says so, and its
  acceptance box on the ledger now holds. 4218 reads as a duplicate of
  4044; No ticket: closing it is a call for whichever of the two is
  worked first, which will find the other in `tickets/open`.
- Book: none, no public API changed.
- Skills: none, no schema, template, format or problem code changed.
- No break.

Guard: none, two PRs each adding an entry for one cell pass on their own bases, and `main`'s ruleset holds no up-to-date branch rule (D-2026-11-28.46), so no PR-time check sees the pair; on `main` the ledger check (`cargo xtask ticket-lint`, `the_checked_in_ledger_parses_and_names_open_tickets`) fails it, and 3580 makes that red `main` open an issue.

Follow-ups: none
