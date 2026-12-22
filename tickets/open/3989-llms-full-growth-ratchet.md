---
id: "3989"
title: A PR that grows llms-full.txt inside its budget's margin fails, not every PR once it is over
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3989 — A PR that grows llms-full.txt inside its budget's margin fails, not every PR once it is over

## Context

`cargo xtask llms` (`crates/xtask/src/llms.rs`) fails CI's `site` job
when `llms-full.txt` passes `FULL_BUDGET_BYTES` (400 000), and since
ticket 2876 (ADR-0197) warns, as a `::warning::` annotation, within
`FULL_MARGIN_BYTES` (20 000) of it. Twice now the file went over on
`main` and failed every open PR's `site` job, whatever the PR changed:
2876 on 2026-12-04, and ticket 2886 on 2026-12-15, ten days after 2876
made 38 981 bytes of room.

2886's notes say why 2876's guard didn't hold: once `main` was inside
the margin, the warning showed on every PR alike, the ones that grew
Learn and the ones that didn't, for about two days, and none acted on
it. Learn grows on most merges (90 to 2 400 bytes each, about 8 000 a
day in December), so any room made by trimming lasts days to weeks, and
the PR that crosses the line is just the next one (#961, +518 bytes,
for 2886).

What would hold is a check that fails the PR that **grows** the file
while it is inside the margin, and only that one: the PR adding to Learn
trims as it adds, or raises the budget in a PR that says why, while a PR
that doesn't touch Learn stays green. Two PRs merged together can still
pass it together (decision of 2026-11-28: no merge queue), but only by
the margin's 20 000 bytes, not by whatever `main` drifted to.

## Nick input

None.

## Scope

**In:**
- CI's `site` job learns the size `llms-full.txt` has on the PR's base
  (the merge base with `main`), built the same way (`site/errors.sh`,
  `cargo xtask site-data`, the copy scripts, `zola build`, `cargo xtask
  llms --full-only`), from a checkout of the base's Learn sources.
- `cargo xtask llms --base-size <bytes>`: an error when the file is
  over `FULL_BUDGET_BYTES - FULL_MARGIN_BYTES` **and** larger than the
  base's, naming both sizes and what to trim; the margin's warning
  stays for a PR that doesn't grow it. Over the budget stays an error
  for every PR, as today.
- `crates/xtask/src/llms.rs` takes the repository's root from its
  options or the working directory rather than only `CARGO_MANIFEST_DIR`
  if building the base needs it (decide in the ticket's work; note it).
- On a push to `main` (no base), the check is as today.
- ADR-0197 amended (or a new ADR amending it) and `site/README.md`.

**Out (do not do):**
- Raising `FULL_BUDGET_BYTES` or `FULL_MARGIN_BYTES`.
- Trimming Learn (2886 does it this time).
- `main`'s cancelled runs (3905) and a red `main`'s issue (3580).

**Estimated size:** about 500 lines (code 200, tests 200, CI and docs 100).

## Implementation steps

1. `crates/xtask/src/llms.rs`: `Options.base_size: Option<usize>` from
   `--base-size`; in `run`, after the budget check, the growth check
   above. Tests in `llms/tests.rs` at each edge: inside the margin and
   grown by one byte (error), inside and equal (warning), outside the
   margin and grown (nothing), no base (as today).
2. `.github/workflows/ci.yml`, `site` job, on `pull_request`: build the
   base's `llms-full.txt` in a second worktree with the same steps, read
   its size from the `llms-full.txt: N bytes` note, and pass
   `--base-size`. Keep the job's time in mind: measure it, say it in
   the notes.
3. ADR and `site/README.md`.

## Acceptance criteria

- [ ] A PR that adds a byte to Learn while `main` is inside the margin
      fails its `site` job, naming the base's size, its own and the
      margin.
- [ ] A PR that changes nothing of Learn, with `main` inside the
      margin, passes with the warning.
- [ ] Over the budget still fails every PR.
- [ ] The `site` job's added time is measured and in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the growth check at each edge (step 1).
- Integration: the `site` job on this ticket's own PR shows the base's
  size in its log.

## Completion notes
