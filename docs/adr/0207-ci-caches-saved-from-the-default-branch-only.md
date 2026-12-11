# ADR-0207: CI's caches are saved from the default branch only, and `check-workflows` keeps it so

- **Status:** Accepted
- **Date:** 2026-12-11
- **Related tickets:** 3923, 3508
- **Governs:** `crates/xtask/src/workflows.rs`, `.github/workflows/`,
  `templates/shuyi-default/base/.github/workflows/`

## Context

GitHub keeps 10 GB of Actions caches a repository and evicts the least
recently used entries past it. A pull request's run can restore the
caches of its own ref (`refs/pull/<n>/merge`) and of its base branch,
never another pull request's.

On 2026-12-11 (ticket 3923), the cache API listed 36 entries, every one
a pull request's, for 12,040,447,023 bytes, and none of `main`'s. No
`Swatinem/rust-cache` step set `save-if`, so each run of each pull
request saved its own copy of up to 46 caches of 100–700 MB (one run of
#862 wrote 14, about 5 GB). Those copies, which no other pull request
can read, evicted `main`'s, which every pull request can. So every job
of PR #860's run logged "No cache found", and `test (windows-latest)`
spent 12 min 17 s of its 22.2 minutes compiling.

`fuzz.yml` saved its corpus with `actions/cache/save` on every run that
wasn't a pull request's, a dispatch on any branch included.

ADR-0130 already rules which caching steps a job with a game's private
files may have (`cache-targets`); this sits beside it and amends
nothing.

## Decision

1. **A cache is saved from the default branch only.** Every
   `Swatinem/rust-cache` step of the engine's workflows and of the
   template's carries
   `save-if: ${{ github.ref == format('refs/heads/{0}', github.event.repository.default_branch) || github.event_name == 'schedule' }}`.
   - The default branch, not `main`: a game's may be named otherwise.
   - `github.event_name == 'schedule'` is named apart: a scheduled run
     always runs on the default branch, but its event isn't known to
     carry `repository`, and the weekly runs (mutants, fuzz) are the
     only saver of their caches.
   - A pull request's run, and a run on any other branch, restores the
     default branch's caches and saves none.
2. **`actions/cache` is not used**: it saves on every ref. A cache is
   restored with `actions/cache/restore` and saved with
   `actions/cache/save` whose `if:` holds the condition above as one of
   its top-level `&&` terms, with no top-level `||`.
3. **A job that runs only on a pull request** shares the cache of a job
   that runs on the default branch and builds the same thing, by one
   `shared-key`, or builds cold. Today: mutants' `pr` and `weekly`
   (`shared-key: mutants`), `adapters` and `weekly-adapters`
   (`mutants-adapters`); `fuzz.yml`'s already shared its key with its
   weekly run. `api` and mutants' `baseline` have no twin (ticket 3923's
   notes).
4. **A key names each matrix value its `workspaces:` names**, so legs
   that build different workspaces don't overwrite each other's cache.
   The effective key is `shared-key:` when set and not empty (the pinned
   rust-cache then ignores `key:`, `src/config.ts`), `key:` otherwise; a
   `shared-key:` made only of expressions may evaluate empty, so then
   both must name it. A matrix value is named inside a `${{ }}`, as
   `matrix.<name>` or `matrix['<name>']`.
5. **The guard:** `cargo xtask check-workflows`
   (`crates/xtask/src/workflows.rs`) reads every workflow file that
   `check-pins` reads, parses it, and fails on a step that breaks 1, 2
   or 4, naming the file, the job and the step, and on a file that
   doesn't parse. It is a step of `ci.yml`'s `tickets` job and of the
   `tickets' checks` gate.

## Consequences

- The 10 GB hold the default branch's caches, and a pull request's
  jobs build warm from them once a push to the default branch has saved
  them.
- A pull request that changes `Cargo.lock` or the toolchain still builds
  cold, as nothing of its own is saved; its next push does too. Its
  merge then saves the new caches.
- A branch's runs between pushes (a re-run, a second push) never reuse
  their own build: the price of keeping the default branch's caches.
- A new rust-cache step without the `save-if` fails CI's `tickets` job,
  and a game made from the template starts with the condition.
- A composite action's rust-cache step isn't read; ticket 3508 moves
  the step into one and extends the rule to it.

## Alternatives considered

- **`save-if: ${{ github.ref == 'refs/heads/main' }}`** — wrong for a
  game whose default branch has another name, and the template is
  shared.
- **Keep saving, and prune pull requests' caches after each run** — the
  pull request's own entries still push the default branch's out while
  they live, and a prune needs a token that can delete caches.
- **A sentence in the `run-gates` skill** — a rule nobody checks came
  back in every new job (ADR-0130's history); a gate holds.
