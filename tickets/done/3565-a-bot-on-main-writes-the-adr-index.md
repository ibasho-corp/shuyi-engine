---
id: "3565"
title: "A bot on main writes the ADR index, and no PR edits its table, so two PRs that each add an ADR no longer conflict"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: setup
completed: 2026-11-30
---

# 3565 — A bot on main writes the ADR index

## Context

The study of 2026-11-28 replayed 762 concurrent ticket PR pairs with
`git merge-tree`. 120 conflicted, and 66 of them conflicted only in
`docs/adr/README.md`. On `main`, 111 of the 477 first-parent commits
since 2026-11-01 touched that file, and 107 merge commits did. Two
edits collide:

1. **Each new ADR appends its row** at the table's end, so any two PRs
   that add an ADR conflict there.
2. **Old rows are edited.** When an ADR extends or amends ADR-0003,
   0007 or 0008, its PR rewrites that ADR's Status column, which repeats
   the old ADR's own `Status:` line. Two PRs that each extend 0008
   conflict on its row. The two copies also drift: 3516 counted 19 ADRs
   whose row and Status line name different ADRs.

This ticket first planned `merge=union` in `.gitattributes`. That fails
on both counts:

- GitHub's mergeability check ignores `.gitattributes` merge drivers,
  `union` included ([community discussion 9288](https://github.com/orgs/community/discussions/9288);
  GitLab and Bitbucket have the same open requests), so the PR still
  shows a conflict and only a local merge resolves itself.
- A union keeps both sides of an edited row (2). `duplicate_adrs`
  (`crates/xtask/src/ids.rs`) then fails "ADR-NNNN has 2 rows", which
  turns a conflict into a red build.

Nick chose (2026-11-30, this ticket's PR) that the table stays committed
and readable on GitHub, and that a bot refreshes it on `main` after each
merge, so a PR never edits it. The considered alternative, no committed
table and the index built only where it is read (the site,
`llms.txt`), lost because the table on GitHub is wanted.

**3516 waits for this ticket** (its `blocked_by`): it generates the
Status column's changed-by list and the changed-by blocks in old ADR
files, and only this ticket's bot may write generated text. 3516 then
extends this ticket's generator and has the bot write those blocks too,
so no PR edits an old ADR (that removes edit 2 inside the ADR files as
well).

## Nick input

**Setup**, once, before the workflow can push (the session that works
the ticket gives Nick these steps with the exact values):

1. Repository settings → Deploy keys → add the public half of a new
   ed25519 key, named `adr-index bot`, with **Allow write access**.
2. Settings → Environments → `adr-index`: deployment branches `main`
   only; secret `ADR_INDEX_DEPLOY_KEY` = the private half.
3. Settings → Rules → `protect main` → Bypass list → add **Deploy
   keys**, mode **Always**. (Today the list holds only Nick, in
   pull-request mode.)

Until it is set up, the workflow writes a notice and exits green, as
`notify-dependents.yml` does without its token. So the setup comes
**before this ticket's PR merges**: the guard below stops PRs adding
rows, and without the bot nothing else would.

The bypass is for the **Deploy keys** actor, not one key: any deploy
key with write access could push to `main` past the ruleset. This
key is the only write-enabled deploy key the repository may hold; the
ADR says so, and the setup steps check the list first. A GitHub App of
our own, named on the bypass list alone, is the stricter choice; the
ADR weighs it (more setup: an app, its private key, a token step).

## Scope

**In:**
- **The ADR files are the source.** Each row is the file's number, its
  heading after `ADR-NNNN: `, and its `Status:` line (the bullet's text,
  joined onto one line). The table sits between
  `<!-- adr-index: generated on main by .github/workflows/adr-index.yml -->`
  and `<!-- /adr-index -->`; the text above it and the template line
  below stay hand-written.
- **`cargo xtask adr-index`** (`crates/xtask/src/adr_index.rs`):
  `--write` writes the block, `--check` fails when it differs from what
  `--write` would make, and `--untouched <base-ref>` fails when the block
  differs from the block at `<base-ref>` (a PR edited it).
- **The migration**, in this PR: where a row says more than its file's
  Status line (3516's 19 disagreements, and statuses like "(was game
  ADR-0064)"), read both ADRs and write the true text into the file's
  `Status:` line; then `--write`, and the table only rewords.
- **`.github/workflows/adr-index.yml`:** on a push to `main` whose paths
  include `docs/adr/*.md` other than `README.md`, and by hand. One
  `concurrency` group without `cancel-in-progress`, so a queued run
  starts from the newest `main`. It checks out `main`'s tip (not the
  event's commit) with the deploy key from the `adr-index` environment,
  runs `--write`, and stops if nothing changed; else commits as
  `shuyi-bot` with the message `ADR index: refresh after <short sha>`
  and pushes. A push refused as not fast-forward fetches, rewrites and
  tries again, three times at most, then fails the run. Pinned actions,
  `persist-credentials: false` until the push, least permissions:
  zizmor reads it.
- **The PR guard.** `check-docs` picks its mode from where it runs:
  - in CI on a PR, `--untouched` against the PR's base branch
    (`GITHUB_BASE_REF`);
  - by hand on any branch but `main`, `--untouched` against its merge
    base with `origin/main`, so a new-ADR branch whose index is left
    alone passes locally, though its row isn't there yet;
  - on `main`, nothing: the freshness check, `--check`, is the bot's
    run's last step, so it runs only where something can fix the table.
    A stale table on `main` is a red bot run. Without Nick's setup the
    run writes its notice instead, and `main` stays green.

  A PR that edits a row fails and says the bot writes them. This is the
  guard of hard rule 14.
- **Rollback.** If the bot is ever removed, the same PR removes the
  guard, regenerates the table by hand, and Nick deletes the deploy key
  and the bypass; the ADR says so.
- **The migration's own PR.** `--untouched` passes when the base's
  index has no `adr-index` markers yet: the first PR adds them and
  rewrites the rows, and the guard holds for every PR after it.
- **The skills and the map.** `write-adr` step 4 becomes "don't touch
  the index; the bot adds the row after the merge", and step 5 changes
  only the old ADR's `Status:` line (no row). The docs map's row for the
  ADR index says the table is generated on `main`.
- An ADR (the `write-adr` skill): the index is generated from the ADR
  files and written only by the bot on `main`; deploy-key bypass of
  `protect main` for that one workflow, and why not `merge=union` or no
  committed table.

**Out (do not do):**
- The changed-by lists and blocks, `Governs:`, and decision ids: 3516.
- `docs/ROADMAP.md` and other often-conflicting files: 3568 and 3571
  look at those.
- `merge=union` for any file.

## Implementation steps

1. `adr_index.rs`: parse the heading and the Status bullet (wrapped
   lines joined), render the rows, the three modes; wire it into
   `main.rs` and `check-docs`.
2. The migration of the Status lines; `--write`; check the table reads
   right.
3. The workflow and its environment; dry-run it on a fork or with
   `workflow_dispatch` on a scratch branch whose push is replaced by a
   `git diff`.
4. The skills, the docs map, the ADR.
5. After Nick's setup: merge, then confirm the first bot commit on
   `main` and that `--check` passes on it.

## Acceptance criteria

- [x] Two branches that each add an ADR, and one that extends an old
      ADR, merge with each other and with `main` without a conflict in
      `docs/adr/README.md` (none of them edits it).
- [x] After they merge, the bot's commit lists all three, and
      `cargo xtask adr-index --check` passes on `main` (the integration
      test, and a local dry run of the bot's push loop).
- [x] A PR that edits a row fails `check-docs` with a message naming
      the bot.
- [x] Two ADRs with one number still fail `check_adr_numbers`.
- [x] zizmor passes on the new workflow.
- [x] Nick's setup was done before the merge (checked with `gh api`
      on 2026-12-01: the one deploy key, `adr-index bot`, with write
      access; the `adr-index` environment, `main` only, holding
      `ADR_INDEX_DEPLOY_KEY`; Deploy keys on `protect main`'s bypass
      list, Always, beside the Admin role).
- [ ] ~~The first bot run after the merge pushed (or found nothing to
      change) and ended green.~~ (not done: dropped, it runs only once
      this PR is on `main`, after the ticket is archived; that run is
      the check, and a red run is GitHub's notice to Nick)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`adr_index.rs`): a wrapped Status bullet joined; a heading
  without the `ADR-NNNN: ` prefix refused; rows sorted by number; the
  hand-written text around the block kept byte for byte; `--untouched`
  passing on an untouched block and failing on an edited row.
- Integration: a temporary repository with three ADR branches, merged
  with `git merge-tree --write-tree`, exits 0, and `--write` on the
  result lists all three.

## Completion notes

- `cargo xtask adr-index` (`crates/xtask/src/adr_index.rs`, its tests
  in `adr_index/tests.rs`): `--write`, `--check`, `--untouched <base>`.
  `check-docs` runs the guard, picking its base as the ticket says
  (`adr_index::guard_base`).
- `.github/workflows/adr-index.yml`: the bot. zizmor 1.31.1 finds
  nothing in it.
- The migration: 120 ADR files' `Status:` lines took the clauses only
  their rows had (the row's "extends ADR-X", "extended by ADR-Y",
  "its tickets are parked" and so on, appended to the line), each
  checked against the other ADR's file; three rows that half-matched
  (0004, 0008, 0024) were merged by hand. Then `--write`; the table
  only rewords.
- ADR-0182 (the bot, the deploy-key bypass and why, the guard, the
  rollback); ADR-0001's `Status:` line names it. `write-adr` steps 4–5
  and the docs map's ADR row say the table is generated on `main`.

Deviations:

- ADR-0020's row said "amended by ADR-0129"; ADR-0129 doesn't name it,
  and ADR-0127 amends it, as ADR-0020's own `Status:` line said. The
  row was wrong, and the generated row now says ADR-0127.
- ADR-0111's row said "carries game ADR-0040 and ADR-0117"; both are
  the game's, so its `Status:` line says "game ADR-0117".
- The workflow checks `main` out over HTTPS without credentials and uses
  the deploy key only for the push (and the fetch after a refused one),
  written to the runner then, not at the checkout as the ticket's scope
  said: the key is on disk for the shortest time.
- The dry run (implementation step 3) ran the workflow's push script
  locally against a bare repository whose `main` moved under it: the
  first push was refused (`fetch first`), the loop fetched, wrote both
  new rows and pushed as `shuyi-bot`. A run on GitHub needs the file on
  `main` first.
- CI's `sound-give-up` job checks out at depth 2, so `check-docs` finds
  the merge ref's first parent there.
- The ruleset's bypass list holds the Admin role, mode Always, not Nick
  in pull-request mode as the ticket said (read with `gh api`, 2026-11-30);
  the setup adds Deploy keys beside it.
- `tools/sound-parity/footprint.ron`'s cut of `main.rs`'s doc list now
  ends at `mod adr_index;`, the first module since this ticket, so CI's
  `sound-give-up` keeps it.
- From the review: `--untouched` also parses every ADR file (a bad new
  ADR fails on its PR, not in the bot's run) and fails on a base it
  can't read; the workflow writes the key only around each push and runs
  `cargo` without it; ADR-0032's Status line says it amends ADR-0024 §1,
  as its body does.
- `check-docs` runs in CI's shallow `test` and `mutants` jobs too (its
  test `check_docs_passes_on_the_repository`), where the PR's base isn't
  fetched: there the guard warns and passes, and the `tickets` job, at
  full depth, enforces it.
- The last criterion was split: the setup is checked before the merge;
  the first run can only be after it.
- Open tickets that say "its row in `docs/adr/README.md`" (2028, 2110,
  2121 and about thirty more) were left as written. No ticket: the guard
  fails such a PR with a message naming the bot, and `write-adr` says
  not to.

Size: 1,261 counted lines, the generator and the migration it regenerates
can't land apart (the table's 181 rows and 121 Status lines are most of
it, and the guard holds only once both are in).

Follow-ups: none

Book: none, nothing public changed: the ADR index is the repository's own.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no direction, module or move.

Nick input: the setup of the ticket's *Nick input*, before this PR merges.
