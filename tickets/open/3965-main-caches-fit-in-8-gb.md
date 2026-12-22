---
id: "3965"
title: "`main`'s caches fit in 8 GB, so the weekly jobs' caches survive a week"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3965 — `main`'s caches fit in 8 GB, so the weekly jobs' caches survive a week

## Context

The retro of PRs #838–#941 (2026-12-14) found the Actions cache over
GitHub's limit again, after 3923 (done, ADR-0207) made every cache
`main`'s. Checked on 2026-12-14 at 05:28 UTC:

- `gh api repos/ibasho-corp/shuyi-engine/actions/cache/usage`:
  10,908,200,757 bytes (the retro read 11.13 GB a few hours earlier),
  against the repository's 10 GB.
- `gh api "repos/ibasho-corp/shuyi-engine/actions/caches?per_page=100&sort=size_in_bytes"`:
  36 entries, every one `refs/heads/main`, every one of one dependency
  generation (the key's last part, `…-2b203c9c`). The largest: the
  three eval legs, `v0-rust-eval-{1,2,3}-eval-Linux-x64-…`, 617, 540
  and 494 MB (1.65 GB); `export-windows` 512; `checks` 459;
  `template-grid` 451 and `template-blank` 420; `export-linux` 407;
  `modules` 400; `skills-0` and `skills-2` 363 and 357; `wasm` 354;
  `export-macos` 354; the three `test` legs 339, 332 and 278. Ten
  more hold 110 to 220 MB each (`tickets`, `crew`, `site`, `clippy`,
  `no-std`, `determinism`, both `compile-times`, both `trails-server`).
- **What is missing** is what `main` saves rarely: no key of
  `mutants.yml` (`mutants`, `mutants-adapters`, `weekly-baseline`),
  `fuzz.yml`, `long-run.yml`, `sound-parity.yml`'s four jobs,
  `conflict-report.yml`, `pages.yml`, `flaky-rerun.yml`, nor `coverage`,
  `web-render`, `bench`, `api` or `skills-1`. `fuzz.yml`'s scheduled run
  of 2026-12-13 21:10 (run 49164341567) saved one; it was gone eight
  hours later.

Why the rare ones go:

- **Eviction is least recently used.** Past the limit, GitHub "will
  begin evicting caches until the total size is less than the repository
  limit", "in order of last access date" (docs.github.com, *Dependency
  caching reference*, usage limits and eviction). A cache only a weekly
  run restores was last read days ago, so it goes before any of the
  every-push jobs'.
- **Every key changes with the workspace's manifests.** The last part of
  a rust-cache key is its dependency hash, of `Cargo.lock` and the
  manifests, the same in every key (`…-2b203c9c` today). `Cargo.lock`
  alone changed in 40 commits on `main` from 2026-11-14 to 12-14 (`git
  log origin/main --since=2026-11-14 --oneline -- Cargo.lock`). After
  each such change, `main`'s next run saves a new generation of every
  key while the old one is still there: about twice today's size, so
  the rare caches are evicted on most days whatever else is done, until
  one generation is well under half the limit.
- **A cache not read for 7 days is removed too** (the same page). A
  weekly job's cache, saved at the end of its run, survives to the next
  week's start only when that run starts less than its own duration
  late. GitHub's schedule runs hours late (`security.yml`'s Monday 06:00
  ran at 15:25, 15:48, 17:48 and 18:52 on the last four Mondays), so a
  short weekly job's own cache rarely lives to be read, unless a pull
  request's run reads it in between (a PR's run reads `main`'s caches,
  ADR-0207).

The cost lands on pull requests: `mutants.yml`'s PR shards share the
`mutants` key with the weekly run (#873, ticket 3923), and only the
weekly run saves it, so every PR's mutation shards build cold. The
sound gate's jobs, which run only when the sound's paths change, do the
same.

3508 planned the cache's ceiling (`cache_bytes: 8_000_000_000`, 80% of
the limit) and the prune of superseded generations, and left merging
caches under one key "until the ledger's numbers say whether it is worth
it". The numbers are above, so that part moves here, and 3508 keeps the
timeouts, the composite setup step, and the weekly budget of the runs.

**Either order with 3508:** if 3508 is done, `crates/xtask/src/ci_budget.rs`,
`tools/ci-budget.ron` and `.github/workflows/ci-budget.yml` exist with
the runs' ceilings: add `cache_bytes` and `generation_bytes` to its
ledger, the `cache` and `prune` subcommands to its command, and the
`cache` job to its workflow; and set each shared key below through its
composite's `shared-key` input. If not, create the three files with the
cache parts only (the module's and the ledger's header comments say 3508
adds the runs' ceilings), and set the shared keys on the rust-cache
steps; 3508 adds its ceilings and carries the keys into its composite.

**Either order with 4211:** if 4211 is done, use its variant counts for the cache sizes; if not, 4211 gives its counts in this ticket's terms.

## Nick input

None.

## Scope

**In:**
- **Measure** each of `main`'s cache key groups: its size, and the
  minutes its job saves with it (cold against warm).
- **Shrink one generation of `main`'s caches to 3.5 GB or less**, by the
  rules of step 2: a cache that saves too little per byte goes, and
  jobs that build the same dependencies share one key saved by one of
  them. Then a regeneration (old and new) and the rare caches stay under
  10 GB, and once the old one is pruned, all of it stays under 8 GB.
- **The prune**: `cargo xtask ci-budget prune` deletes `main`'s
  superseded generations, after each CI run on `main` and daily.
- **The check**: `cargo xtask ci-budget cache` fails past
  `cache_bytes` (8 GB, all of `main`'s caches) or `generation_bytes`
  (3.5 GB, the newest generation), daily.
- **The weekly-only caches**: each is either read often enough to beat
  the 7-day removal, or not saved at all.
- An ADR (`write-adr`) for the policy, beside ADR-0207 and ADR-0130.
- What changes for a game: nothing. The template's workflows keep their
  own rust-cache steps; a game's cache is its own repository's.

**Out (do not do):**
- The eval legs' keys (`eval-<i>`, 1.65 GB): 3930 measures the legs on
  them first. Count them as they are; if 3.5 GB can't be reached without
  them, say so in the notes and leave them.
- Timeouts, the composite setup step, and the runs' budget: 3508.
- Changing what any job checks, its runner, or ADR-0130's guard
  (`cache-targets` on a job with the private files).
- Raising the repository's cache limit: it costs money, which is Nick's
  (`ask-nick`), and would not stop the eviction order above.
- Noticing a red scheduled run of the check: 3968, whose daily check
  lists a scheduled workflow whose last run failed.

**Estimated size:** about 900 lines (code 300, tests 300, workflows 150,
docs 150).

## Implementation steps

1. **The table.** For each of `main`'s key groups (the key less its last
   `-<hex>` part), from `gh api
   "repos/ibasho-corp/shuyi-engine/actions/caches?ref=refs/heads/main&per_page=100"`
   and the jobs API: its size; its job's warm time (the median of three
   push runs of `main` whose rust-cache step logged a restored cache)
   and cold time (the first push run of `main` after a `Cargo.lock`
   change, where every key missed, or a run whose step logged "No cache
   found"); the minutes saved a run, and per GB. For a missing key,
   measure it from the run of its workflow that last saved one. Put the
   table in the completion notes.
2. **The cuts**, decided from step 1's table, in this order, until the
   table's sum of one generation is 3.5 GB or less. The PR's own runs
   can't show a cut's warm time: a PR saves no cache (ADR-0207), so a key
   renamed or shared here is cold on every PR run until `main` saves it.
   The daily check of step 6 is what reads the result after the merge.
   1. Legs of one matrix whose rust-cache `workspaces:` is the same (it
      names no matrix value) and whose key's middle hash is the same
      share one key (`shared-key:`; the `save-if:` stays `SAVE_IF`, and
      the first leg to save writes it, as rust-cache saves no key that
      exists): `skills` today. Legs whose `workspaces:` names a matrix
      value (`tutorial`, `templates`, `export`, if theirs do) keep a key
      naming it: `check-workflows`' rule 3 (`workflows.rs`) refuses
      otherwise, and stays as it is.
   2. Jobs whose rust-cache steps have the same `workspaces:` and the
      same middle hash in the key (`7ec55000` today: the same toolchain
      and environment) share one key, saved by the job of the group whose
      cache is largest in step 1's table.
   3. A key that saves less than 1 minute of its job a run, or less than
      2 minutes per GB, loses its rust-cache step (its job builds cold).
   No cut touches a job of a full run's longest chain (`web-render`,
   `coverage`, `sound-parity`'s jobs and the three `test` legs, 3909),
   whatever its numbers. Each cut is one commit naming the bytes and
   minutes it moves.
3. **The weekly-only keys.** For each key that only a scheduled run saves
   (`mutants.yml`'s, `fuzz.yml`'s, `long-run.yml`'s,
   `conflict-report.yml`'s), find from its workflow's `on:` and its last
   four weeks of runs whether another run reads it (a pull request's
   `fuzz` and `mutants` runs read it) at least every 6 days. One that is
   read so stays; one that isn't gets `save-if: false` with a comment
   saying why (it would be removed unread), and `workflows.rs`'s
   `SAVE_IF` rule accepts that literal value on a step whose comment
   names this ticket. `check-workflows` stays green.
4. **The ledger** `tools/ci-budget.ron` (see the 3508 clause), read by
   `crates/xtask/src/ci_budget.rs` with `serde` and `ron`, as `flaky.rs`
   reads `tools/flaky.ron`: `cache_bytes: 8_000_000_000` and
   `generation_bytes: 3_500_000_000`, with a header comment saying what
   reads it, why each number (the eviction order and the regeneration
   above), and that a ticket raising one says why.
5. **The command.** `cargo xtask ci-budget cache [--repo <owner/name>]`
   lists the default branch's caches through one small function over
   `gh api` (so tests take JSON fixtures), sums them, and sums the newest
   generation (the entries whose last key part is that of the most
   recently created entry; a rare cache saved before the last change
   counts in the total only). Without `--repo` it reads
   `$GITHUB_REPOSITORY`, then `gh repo view`. It writes a Markdown table to stdout and to
   `$GITHUB_STEP_SUMMARY` when set (both sums, their ceilings, the five
   largest groups) and fails past either ceiling, naming it. `cargo xtask
   ci-budget prune [--dry-run]` groups the same list by key less its last
   `-<hex>` part and deletes every entry of a group but the most recently
   created (`gh api -X DELETE repos/<repo>/actions/caches/<id>`), never an
   entry of another ref.
6. **The workflow** `.github/workflows/ci-budget.yml` (see the 3508
   clause), `permissions: {}` at the top: a `prune` job (`actions:
   write`) on `workflow_run` of `CI` completed on `main`, daily (`cron:
   "17 4 * * *"`) and on `workflow_dispatch`; a `cache` job (`actions:
   read`) after it on the daily schedule and on dispatch, running
   `cargo xtask ci-budget cache`. Both with `GH_TOKEN: ${{ github.token
   }}`, a `timeout-minutes`, pinned actions and `persist-credentials:
   false`; zizmor, `check-pins` and `check-workflows` pass it. A
   `workflow_run` job checks out `main`, never the run's code, as
   `flaky-rerun.yml` does. A `concurrency:` group keeps two prunes from
   racing. GitHub dispatches only a workflow on the default branch, so
   for the PR the workflow also runs on `pull_request` on its own paths
   (the workflow and `crates/xtask/src/ci_budget.rs`) as a dry run,
   `prune --dry-run` and `cache` with `actions: read` only, as
   `crew-watch.yml`'s `dry-run` job does.
7. **The ADR** (`write-adr`): one generation of `main`'s caches at 3.5 GB
   or less and all of them at 8 GB; the prune after each run of `main`;
   the cut rules of step 2; a weekly-only cache read every 6 days or not
   saved. It names ADR-0207 and ADR-0130 as rules it sits beside, and
   amends neither.
8. **The docs** (`document`): a row in `docs/README.md` for
   `tools/ci-budget.ron`, beside `tools/flaky.ron`'s; the `run-gates`
   skill's line on caches says where the budget lives and that a new
   job's cache comes out of it. Then `pwsh -File
   scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] Step 1's table and each step 2 cut, with its bytes and minutes, are
      in the completion notes.
- [ ] Step 1's table, with step 2's cuts applied, sums one generation to
      3.5 GB or less; or the notes say what is left over it and why (the
      eval clause in **Out**). After the merge, the daily `cache` job
      measures it, and fails past either ceiling.
- [ ] Each weekly-only key is either read every 6 days by another run,
      per step 3's four weeks of runs, or saved no more (the table in the
      notes).
- [ ] Guard: `ci-budget cache` fails a fixture of 8,000,000,001 bytes and
      passes one of 8,000,000,000; the same at `generation_bytes`' edge.
- [ ] `ci-budget prune` on a fixture keeps each group's newest entry,
      deletes the older generations, and never an entry of another ref.
- [ ] `ci-budget.yml`'s dry run ran on the PR and deleted nothing (link
      and output in the notes).
- [ ] The ADR, the docs map's row and the `run-gates` line are written.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ci_budget.rs`): the ledger parses; the two sums from a
  caches-API fixture (two generations, two refs); each ceiling's edge;
  the prune's grouping (two legs of a matrix are two groups unless they
  share a key).
- Unit (`workflows.rs`): `save-if: false` passes only with the comment
  naming this ticket.
- Integration: the PR's dry run of `ci-budget.yml`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
