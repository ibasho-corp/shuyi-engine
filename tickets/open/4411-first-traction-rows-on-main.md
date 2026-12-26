---
id: "4411"
title: "The first traction rows on main: the baseline on traction-data, the secret and a dispatched run"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["2860"]
nick_input: setup
completed:
---

# 4411 — The first traction rows on main

## Context

2860 built `cargo xtask traction` and `.github/workflows/traction.yml`, which
runs only from `main`, so its first real runs come after that PR's merge.
GitHub keeps traffic for 14 days: the release day's (2026-12-25) is lost
after about 2027-01-08, and the baseline of 2026-12-26 UTC ends at
2026-12-24, as GitHub's traffic runs a day or more behind. So this is done in
the first week of January.

## Nick input

**Setup.** The `TRACTION_TOKEN` secret, as [`docs/traction.md`](../../docs/traction.md),
*Setup*, says.

## Scope

**In:**
- The baseline row of 2026-12-26 pushed as `traction.csv` on the
  `traction-data` branch (*By hand*, in the same page), before the first run.
- One dispatched run with the secret, and one later run, checked.

**Out (do not do):**
- Any change to what a row holds.

## Implementation steps

1. If `traction-data` does not exist, push the baseline to it. The file is on
   Nick's PC, `.worktrees/crew-briefs/2860-baseline.csv`; if it is gone, the
   first run makes the branch.
2. Run *Traction* by hand on `main`, and read its summary.
3. Check `traction.csv`: the new row has every column, `views_by_day` holds
   2026-12-25, and the baseline row is still there.

## Acceptance criteria

- [ ] A run on `main` with the secret appends one row with a date and every column.
- [ ] A later run adds another row and keeps the earlier ones.
- [ ] A kept row holds the traffic of 2026-12-25, or the completion notes say it was lost.

## Tests required

- None: the collector's tests are 2860's.

## Completion notes

*(Filled in by the session that completes the ticket.)*
