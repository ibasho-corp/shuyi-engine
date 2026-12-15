---
id: "3988"
title: "`llms-full.txt` is back under its byte budget, and CI's `site` job passes on `main`"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3988 — `llms-full.txt` back under its budget

## Context

Found while working 3974 (#973). CI's `site` job fails on `main` at
`dbf20cb26`: `cargo xtask llms` says `llms-full.txt is 400396 bytes,
over its budget of 400000 (FULL_BUDGET_BYTES in
crates/xtask/src/llms.rs)`. Every PR's `site` job fails with it, as
CI builds the PR merged into `main`. PRs merged close together each fit
on their own base and passed together, the case `FULL_MARGIN_BYTES`
warns of (ticket 2876); the warning did not stop them.

**Estimated size:** about 60 lines.

## Nick input

None.

## Scope

**In:**
- Bring `llms-full.txt` under `FULL_BUDGET_BYTES` with room to spare:
  shorten Learn pages that say a thing twice, or raise the budget in
  this PR saying why (the constant's doc says a raise is on purpose).
- The class: the budget broken by PRs that each passed on their own
  base. Look at whether the guard can catch it before the merge (for
  example, failing a PR that leaves less than a set margin, not only one
  over the budget), and add that guard.

**Out (do not do):**
- Removing a Learn page or chapter from `llms-full.txt`.

## Implementation steps

1. Measure as CI's `site` job in `.github/workflows/ci.yml` does, its
   steps in its order (the job is the source if they move): `bash
   site/errors.sh` (the problem-code list), `cargo xtask site-data
   --site site` (the guide pages), `bash site/copy-playground.sh`, `bash
   site/copy-previews.sh` and `bash site/copy-shots.sh` (files the
   pages link), `zola build` the site into `<out>`, then `cargo xtask
   llms --public <out> --base-url https://shuyi.dev/ --commit "$(git
   rev-parse HEAD)"`.
2. Trim or raise, then the guard.

## Acceptance criteria

- [ ] CI's `site` job passes on the PR's merge with `main`.
- [ ] The completion notes have a `Guard:` line.
- [ ] A guard, named on the notes' `Guard:` line, fails a PR whose
      merge with `main` leaves `llms-full.txt` over `FULL_BUDGET_BYTES`
      or within the margin the guard sets, and a unit test holds it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard's, if one is added in `crates/xtask/src/llms.rs`.

## Completion notes
