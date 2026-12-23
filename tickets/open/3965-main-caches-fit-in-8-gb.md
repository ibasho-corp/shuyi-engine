---
id: "3965"
title: "`main`'s caches fit in 8 GB, so the jobs that run on every push start warm and the weekly ones' caches survive"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3965 — `main`'s caches fit in 8 GB, so jobs start warm

## Context

3923 (done, ADR-0207) made every cache `main`'s. The Actions cache is
still over GitHub's 10 GB limit. Checked on 2026-12-21:

- `gh api repos/ibasho-corp/shuyi-engine/actions/cache/usage`:
  10,946,012,135 bytes. On 2026-12-14 it was 10,908,200,757.
- `gh api "repos/ibasho-corp/shuyi-engine/actions/caches?per_page=100&sort=size_in_bytes"`:
  every key listed is on `refs/heads/main` and of one dependency
  generation (the key's last part, `…-2616267c`). The largest, in MB:

| Key group | MB |
| --- | --- |
| the eval legs, `eval-1`, `-2`, `-3` | 554, 621, 483 |
| `build` (Linux) | 608 |
| `export-windows`, `-linux`, `-macos`, `-web` | 486, 411, 314, 291 |
| `sound-parity-windows`, `sound-parity`, `sound-parity-macos` | 540, 478, 277 |
| `template-grid`, `template-blank` | 483, 427 |
| `coverage`, `bench` | 480, 434 |
| `test`: Windows, Linux, macOS | 414, 375, 353 |
| `skills-2`, `-0`, `-1` | 360, 356, 333 |
| `sound-give-up`, `web-render`, `tutorial-tries` | 339, 333, 326 |
| `perspectives`, `web-tutorial`, `xtask-tests` | 304, 295, 271 |

- **One generation alone is over the limit**, so jobs that run on every
  push lose their caches too, not only the weekly ones. In `main`'s CI
  run 50916380063, `clippy`, `coverage`, `bench` and the macOS tests
  logged `No cache found`. `coverage` compiled 287 crates and `bench` 292.
- On 2026-12-14 the keys of the weekly and rare workflows (`mutants.yml`,
  `fuzz.yml`, `long-run.yml`, `conflict-report.yml`, `pages.yml`) were
  missing. `fuzz.yml`'s run of 2026-12-13 21:10 (run 49164341567) saved
  one, and it was gone eight hours later.

Why the rare ones go:

- **Eviction is least recently used.** Past the limit, GitHub "will
  begin evicting caches until the total size is less than the repository
  limit", "in order of last access date" (docs.github.com, *Dependency
  caching reference*, usage limits and eviction). A cache only a weekly
  run restores was last read days ago, so it goes before any of the
  every-push jobs'.
- **Every key changes with the workspace's manifests.** The last part of
  a rust-cache key is its dependency hash, of `Cargo.lock` and the
  manifests, the same in every key (`…-2616267c` today). `Cargo.lock`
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

The cost lands on pull requests: the sound gate's jobs, which run only
when the sound's paths change, start cold. `mutants.yml`'s PR shards
build cold too, but a saved key would not warm them. They share the
`mutants` key with the weekly run (#873, ticket 3923), which alone saves
it. cargo-mutants builds in copies under `/tmp`, and `mutants.yml` passes
no `--copy-target`, so a restored `target/` is never used: the cache
gives the shards the registry only.

**Two inputs of the key change no build.** The key's middle part hashes
what rust-cache lists as `Environment considered`:

- **The image's own Rust.** A `test` job's log of 2026-12-22 lists 1.100.0,
  the pin, and 1.100.1, the stable that GitHub's image comes with. So a
  new image changes every key though nothing changed here. While an image
  rolls out, old and new runners probably look for different keys (not
  seen in a log).
- **`CARGO_TARGET_DIR`.** `skills` and `tutorial` set it for the whole job,
  to the `target` folder cargo uses anyway. That alone gives them the hash
  `6d6601c7` against `e92492fd` of the plain Linux jobs (the audit of
  2026-12-22, run 51173559694), so they could never share a key with those.
  `templates` and `eval` set it in a step before rust-cache.

**The first job to finish writes a shared key.** Every job carries the
same `save-if` (`check_rust_cache` requires it), and rust-cache doesn't
overwrite a key that exists. So the shortest job of a group would save its
small cache, and the larger ones would restore part of what they need on
every run, with no `No cache found` to show it.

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
composite's `shared-key` input, and who saves it through its `save` input.
If not, create the three files with the
cache parts only (the module's and the ledger's header comments say 3508
adds the runs' ceilings), and set the shared keys on the rust-cache
steps; 3508 adds its ceilings and carries the keys into its composite.

**Either order with 4211:** if 4211 is done, use its variant counts for the cache sizes; if not, 4211 gives its counts in this ticket's terms.

**Either order with 3930:** if 3930 is done, its warm times are the eval legs' numbers in step 1; if not, give 3930 the keys' new names, if a cut renames them, and it measures the legs on those.

**Either order with 4204:** if 4204 is done, its saved base side of the
`api` job (listings and rustdoc JSON) is one more key group in step 1's
table, and a dependency cache for `api` is judged by step 2's rules; if
not, nothing to do (4204 adds no dependency cache before this ticket).

**Either order with 3553:** if 3553 is done, `mutants.yml`'s weekly jobs
and the keys `mutants` and `mutants-adapters` are gone, so step 3 has
none of its keys to judge; if not, leave those two keys to 3553, which
deletes them.

Amended 2026-12-22 (audit): one named job saves each shared key, the two
inputs that split identical caches leave the key first, and the pull
request's mutation shards use no saved build output.

## Nick input

None.

## Scope

**In:**
- **Take out of the key what changes no build:** the image's own Rust, and
  a `CARGO_TARGET_DIR` that names the default folder (*Context*).
- **Measure** each of `main`'s cache key groups: its size, and the
  minutes its job saves with it (cold against warm).
- **Shrink one generation of `main`'s caches to 3.5 GB or less** (or to
  the number step 2 ends on), by the
  rules of step 2: a cache that saves too little per byte goes, and
  jobs that build the same dependencies share one key saved by one of
  them, which `check-workflows` holds. Then a regeneration (old and new)
  and the rare caches stay under 10 GB, and once the old one is pruned, all of it stays under 8 GB.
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
- The eval legs' times and their ledger row: 3930. Their keys are in
  *Scope* like any other.
- Timeouts, the composite setup step, and the runs' budget: 3508.
- Changing what any job checks, its runner, or ADR-0130's guard
  (`cache-targets` on a job with the private files).
- Raising the repository's cache limit: it costs money, which is Nick's
  (`ask-nick`), and would not stop the eviction order above.
- Noticing a red scheduled run of the check: 3968, whose daily check
  lists a scheduled workflow whose last run failed.
- Building the mutation shards' dependencies once inside each shard,
  which needs no saved cache: 4267.

**Estimated size:** about 1,050 lines (code 350, tests 370, workflows 180,
docs 150).

**Split:** past 1,000 lines, split off the check, the prune and their
workflow (steps 4–6) into a new ticket, and keep the keys here.

## Implementation steps

0. **The keys first**, so that step 1 measures the final ones:
   - after `scripts/install-rust.sh` installs the pinned Rust, the
     engine's jobs on GitHub's runners uninstall every other toolchain,
     before rust-cache runs. A nightly a job installs after that stays: it
     is a real input. `msrv` installs its own version by name; check that
     it still does. The template ships a copy of that script, which runs
     in games: either only the engine's workflows ask for the uninstall,
     or it goes in a script of the engine's own. Read a job's
     `Environment considered` lines before and after, and drop this step
     if the second Rust isn't gone from them;
   - `skills`, `tutorial`, `templates` and `eval` write `CARGO_TARGET_DIR`
     to `$GITHUB_ENV` in a step after rust-cache;
   - `check-workflows` refuses a job-level `CARGO_*` or `RUST*` variable
     that isn't in a short list with a reason.
1. **The table.** For each of `main`'s key groups (the key less its last
   `-<hex>` part), from `gh api
   "repos/ibasho-corp/shuyi-engine/actions/caches?ref=refs/heads/main&per_page=100"`
   and the jobs API: its size; its job's warm time (the median of three
   push runs of `main` whose rust-cache step logged a restored cache)
   and cold time (the first push run of `main` after a `Cargo.lock`
   change, where every key missed, or a run whose step logged "No cache
   found"); the minutes saved a run, and per GB. For a missing key,
   measure it from the run of its workflow that last saved one. Record
   each key's `Environment considered` lines too, so a later split is
   seen. Put the table in the completion notes.
2. **The cuts**, decided from step 1's table, in this order, until the
   table's sum of one generation is 3.5 GB or less. Start with 2, which
   moves the most. The PR's own runs
   can't show a cut's warm time: a PR saves no cache (ADR-0207), so a key
   renamed or shared here is cold on every PR run until `main` saves it.
   The daily check of step 6 is what reads the result after the merge.
   1. Legs of one matrix whose rust-cache `workspaces:` is the same (it
      names no matrix value) and whose key's middle hash is the same
      share one key (`shared-key:`; the `save-if:` stays `SAVE_IF`, and
      the first leg to save writes it, as rust-cache saves no key that
      exists), when step 1 shows that they build the same registry
      crates: `skills` today. Legs whose `workspaces:` names a matrix
      value (`tutorial`, `templates`, `export`, if theirs do) keep a key
      naming it: `check-workflows`' rule 3 (`workflows.rs`) refuses
      otherwise, and stays as it is.
   2. Jobs whose rust-cache steps have the same `workspaces:` and the
      same middle hash in the key (the same toolchain and environment)
      share one key, saved by one job: one that runs on every push to
      `main` (not a path-filtered one, as the sound jobs are) and whose
      dependencies cover the others', most often the largest cache of
      step 1's table. Every other job of the group gets `save-if: false`
      with a comment naming the saver. `check-workflows` holds it: among
      a workflow's rust-cache steps with one `shared-key`, exactly one job
      has `SAVE_IF` and the rest have `false` (a matrix's legs are one
      job). `mutants.yml` shares `mutants` and `mutants-adapters` between
      a pull request's job and a weekly one: the pull request's gets
      `false`, which changes nothing, as it never saves. On 2026-12-21
      about a dozen Linux jobs have the hash `e92492fd`: `test`,
      `web-render`, `web-tutorial`, `tutorial-tries`, `perspectives`,
      `xtask-tests`, `coverage` and `bench` among them. Those that build the plain dev
      profile share one key. `coverage` and `bench` build other profiles,
      and keep a key each unless the table says otherwise.
   3. A key that saves less than 1 minute of its job a run, or less than
      2 minutes per GB, loses its rust-cache step (its job builds cold).
   No job is left out of the cuts for being on a full run's longest chain:
   those jobs start cold today. If the sum is still over 3.5 GB, raise
   `generation_bytes` to what is left, 4.5 GB at most, so that two
   generations still fit in 10 GB until the old one is pruned, and say so
   in the ledger. Past that, cut the keys that save least per GB. Each cut is one commit naming the bytes and
   minutes it moves.
3. **The weekly-only keys.** For each key that only a scheduled run saves
   (`mutants.yml`'s, `fuzz.yml`'s, `long-run.yml`'s,
   `conflict-report.yml`'s), find from its workflow's `on:` and its last
   four weeks of runs whether another run reads it (a pull request's
   `fuzz` run does) at least every 6 days. A pull request's mutation
   shards are no reader of the build output of `mutants` or
   `mutants-adapters` (*Context*), so those keys go unless 4267's measure
   finds a use for one (its `--copy-target` way would). One that is
   read so stays; one that isn't gets `save-if: false` with a comment
   saying why (it would be removed unread), and `workflows.rs`'s
   `SAVE_IF` rule accepts that literal value on a step whose comment
   names this ticket, or, on a shared key, its saver (step 2.2).
   `check-workflows` stays green.
4. **The ledger** `tools/ci-budget.ron` (see the 3508 clause), read by
   `crates/xtask/src/ci_budget.rs` with `serde` and `ron`, as `flaky.rs`
   reads `tools/flaky.ron`: `cache_bytes: 8_000_000_000` and
   `generation_bytes: 3_500_000_000` (or step 2's number), with a header comment saying what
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
7. **The ADR** (`write-adr`): one generation of `main`'s caches at `generation_bytes`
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
      `generation_bytes` or less, 4.5 GB at most. After the merge, the daily `cache` job
      measures it, and fails past either ceiling.
- [ ] On the second `main` run after the merge, no job that keeps its
      cache logs `No cache found` (a run of the ticket that closes this
      one, or the notes added after the merge). The cold and warm minutes
      of `clippy`, `coverage` and `bench` are in the notes.
- [ ] On that same run, each job that shares a key compiles no registry
      crate that its saver builds too (the `Compiling` lines of both logs
      compared, in the notes): a partial cache is a hit, so the box above
      can't see one.
- [ ] A job's `Environment considered` lines name the pinned Rust and what
      the job itself installs, and no other; `skills` and `tutorial` have
      the middle hash of the plain Linux jobs.
- [ ] Guard: `check-workflows` fails two jobs of one workflow with one
      `shared-key` and both `SAVE_IF`, and a job-level `CARGO_TARGET_DIR`.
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
  naming this ticket or the shared key's saver; one saver a shared key
  (none, one, two; two legs of a matrix); the job-level variable.
- Integration: the PR's dry run of `ci-budget.yml`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
