# ADR-0182: The ADR index is written by a bot on main from the ADR files, and no PR edits its table

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 3565 (this); 3516 (the changed-by lists, which the
  same bot will write)
- **Extends:** [ADR-0001](0001-record-architecture-decisions.md) (how ADRs
  are recorded and indexed; the index is generated from the ADR files on
  `main`)
- **Governs:** `crates/xtask/src/adr_index.rs`,
  `.github/workflows/adr-index.yml`, `docs/adr/README.md`

## Context

The study of 2026-11-28 replayed 762 concurrent ticket PR pairs with
`git merge-tree`: 120 conflicted, and 66 of them only in
`docs/adr/README.md`. Two edits collided there: each new ADR appended its
row at the table's end, and a PR that extended an old ADR rewrote that
ADR's row, which repeated its `Status:` line. The two copies drifted:
121 rows said more than their file's `Status:` line, and one named the
wrong ADR (ADR-0020's row said "amended by ADR-0129"; it is ADR-0127).

`merge=union` in `.gitattributes` was the first plan. GitHub's
mergeability check ignores merge drivers, so the PR still shows a
conflict, and a union keeps both sides of an edited row, which
`check-docs` then fails as two rows of one ADR.

Nick chose (2026-11-30, in ticket 3565's PR) that the table stays
committed and readable on GitHub, and that a bot refreshes it on `main`
after each merge.

## Decision

1. **The ADR files are the source.** A row is the file's number, its
   heading after `ADR-NNNN: `, and its `- **Status:**` bullet with its
   wrapped lines joined. The table sits between
   `<!-- adr-index: generated on main by .github/workflows/adr-index.yml -->`
   and `<!-- /adr-index -->`; the text around it is hand-written. To
   change a row, change the ADR's own file.
2. **`cargo xtask adr-index`** (`crates/xtask/src/adr_index.rs`):
   `--write` writes the block, `--check` fails when it differs from what
   `--write` makes, and `--untouched <base-ref>` fails when it differs
   from the block at `<base-ref>`, or when `<base-ref>` can't be read. A heading without its file's
   `ADR-NNNN: ` or a file without a `Status:` bullet fails all three.
3. **The bot**, `.github/workflows/adr-index.yml`, runs on a push to
   `main` that changes an ADR file other than the index, the generator
   or the workflow, and by hand. One
   `concurrency` group, never cancelled, so a queued run starts from the
   newest `main`. It checks out `main`'s tip, runs `--write`, stops if
   nothing changed, else commits as `shuyi-bot`
   (`ADR index: refresh after <short sha>`) and pushes. A push refused as
   not fast-forward fetches, writes again and retries, three pushes at
   most. Its last step is `--check`: a stale table on `main` is a red run
   of this workflow, the one place that can fix it. Its own commit
   changes only `README.md`, which its paths leave out, so it never
   starts itself.
4. **It pushes with a deploy key.** `ADR_INDEX_DEPLOY_KEY`, the private
   half of the `adr-index bot` deploy key (write access), is a secret of
   the `adr-index` environment, which only `main` may deploy to. The
   `protect main` ruleset's bypass list holds **Deploy keys**, mode
   Always. That bypass is for every deploy key with write access, not
   this one, so this key is the **only write-enabled deploy key the
   repository may hold**; check the list before adding another. The key
   is written to the runner only for each push, then deleted, and the generator runs without it in its environment, with GitHub's published
   ed25519 host key as the only one trusted. Without the secret the run
   writes a notice and ends green, as `notify-dependents.yml` does.
5. **The PR guard is `check-docs`.** It picks its mode from where it runs:
   in CI on a PR, `--untouched` against the PR's base branch
   (the merge ref's first parent, the base it was built from, else
   `origin/$GITHUB_BASE_REF`); by hand
   on any branch but `main`, against its merge base with `origin/main`;
   on `main`, nothing. A shallow clone without the base (CI's `test` and
   `mutants` jobs) warns and passes; CI's `tickets` job fetches the whole
   history and holds the PR to it. A PR that edits a row, or removes the markers,
   fails with a message naming the bot. The PR whose base has no markers
   yet (ticket 3565's own) passes. The `write-adr` skill says not to
   touch the index; a new ADR has no row until its PR merges.
6. **Rollback.** If the bot is ever removed, the same PR removes the
   guard from `check-docs`, regenerates the table by hand, puts back the
   `write-adr` skill's steps 4–5 and the docs map's row as they were
   (a PR adds its ADR's row, and updates an old one's), and Nick deletes
   the deploy key and the ruleset's bypass.

## Consequences

- Two PRs that each add an ADR, or extend one, no longer conflict in the
  index; `check_adr_numbers` still fails two ADRs with one number.
- The `Status:` line is the one place an ADR's status is written; the
  row can't drift from it. 121 files' `Status:` lines took the clauses
  only their rows had, so the table only rewords.
- Between a merge and the bot's run (a few minutes, mostly building
  `xtask`), the index lacks the new row.
- Every deploy key with write access can bypass `protect main`; §4's
  rule of one such key is a sentence, not a guard. A GitHub App named
  alone on the bypass list would be.
- Without Nick's setup the guard stops PRs adding rows and nothing else
  writes them, so the setup comes before this ADR's PR merges.

## Alternatives considered

- **`merge=union` on the index.** GitHub's mergeability check ignores
  `.gitattributes` merge drivers (community discussion 9288), so the PR
  still shows a conflict, and a union keeps both sides of an edited row,
  turning a conflict into a red `check-docs`.
- **No committed table; the index built where it is read** (the site,
  `llms.txt`). Lost: Nick wants the table readable on GitHub.
- **A GitHub App of our own, alone on the bypass list.** Stricter than
  the deploy-key actor, but more setup: an app, its private key, and a
  step that turns it into a token. Kept as the way to tighten §4.
- **The workflow's own `GITHUB_TOKEN`.** A push with it starts no
  workflow, so `main`'s CI would not run on the bot's commit, and putting
  GitHub Actions on the bypass list would let any workflow push to
  `main`.
- **Generating in each PR** (a PR writes its row with `--write`). The
  rows of two PRs still meet at the table's end and conflict.
