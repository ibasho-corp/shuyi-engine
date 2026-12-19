---
id: "4236"
title: "A docs-only push runs again every code job whose tests read the docs it changed, instead of reusing that job's result"
type: bug
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4236 — A docs-only push runs again every code job whose tests read the docs it changed

## Context

3991 (ADR-0226) lets a pull request's docs-only push reuse the code jobs
of the PR's last CI run. `scripts/ci-changes.sh`'s `ci_classify` decides
what is docs-only. Every path not under `crates/`, `templates/`,
`examples/`, `skills/`, a few `site/` folders and a few `docs/` files is
`docs` or `site`, and `ci_touches_code` ignores both.

Some tests in those code jobs read files that the classifier calls docs:

- xtask's `book::tests::the_book_s_pages_pass`
  (`crates/xtask/src/book/tests.rs`, about line 471) reads
  `site/content/learn/book/`. It runs in the `test` and `coverage` jobs
  and in mutants' baseline.
- Many other tests read repository files by path. Path literals for
  `site/content`, `docs/` or `tickets/` appear in the tests of
  `crates/xtask/src/{adrs,adr_index,api,api_text,book,book/terms,changes,conflict_report,…}`
  and `crates/cli/src/{catalog,contract/docs,…}`. The first step below
  lists them all.

**What happened, on 2026-12-19 (PR #1057, ticket 4120):**

1. The first push added a paragraph to `site/content/learn/book/frame-and-skins.md`
   that broke the book's word cap and glossary rule.
2. Run 50458902238 failed `site`, `test`, `coverage` and mutants'
   baseline, all on that book check.
3. The fix touched only the book, which the classifier calls `site`. So
   the next run reused 50458902238's code jobs, and its `reuse` job
   failed on the old `test` and `coverage` failures. The new head had
   fixed both, and `cargo test -p xtask the_book_s_pages_pass` passed on
   it locally.
4. Only a later push under `crates/` ran them again.

The other direction is worse. A docs push that breaks such a test, after
a green run, reuses the green result, so the PR's `ci-result` passes and
`main` breaks at the merge.

No earlier ticket fixed this. 3991 classed paths by which jobs might
read them, but it didn't look at what the tests inside a code job read.
This is the first sighting.

**Either order with 4201:** if 4201 is done, the paths a job's tests read
(step 1) go in that job's `paths` list in its per-job table, and the guard
reads that table; if not, this ticket classes them in `ci-changes.sh`,
and 4201 carries those classes into its table.

## Nick input

None.

## Scope

**In:**
- Find every repository path that a test in a reused job (the `reuse`
  job's `JOBS`) reads at run time: `include_str!` and `include_bytes!`,
  `fs::read*` and `read_dir` of a path built from the workspace root, and
  `Command`s run on repository files.
- Class each such path, or its folder, as `code` in `ci_classify` (or in
  4201's table). A push that changes one of them then runs the code jobs
  again.
- **Guard:** a `cargo xtask check-workflows` rule, or a test of
  `crates/xtask/src/ci_reuse.rs`, that scans the test sources of the
  workspace's crates for repository-relative path literals. It fails one
  that `ci_classify` classes `docs` or `site`, naming the file and the
  line. An exemption list, if one is needed, says why per entry.

**Out (do not do):**
- Reusing only successful runs. That would fix this PR's direction and
  not the other: a docs push that breaks a test would still reuse green.
- Changing which jobs read docs (`tickets`, `site`, `crew`, `api`):
  ADR-0226 §1 runs them on every push already.
- Moving the book's checks out of xtask's tests.

## Implementation steps

1. List the test sources' path literals:
   `grep -rnE '"(site|docs|tickets|tools|\.github|\.claude)/' crates/*/src crates/*/tests`,
   kept to test code (`*tests*.rs`, `#[cfg(test)]` modules), and each
   `include_str!` in test code. Record each path, the job that runs the
   test, and its class today (`bash -c 'source scripts/ci-changes.sh; ci_classify <path>'`).
2. In `scripts/ci-changes.sh`, add each path or folder to the `code`
   class line (`class=code; code=true`). Prefer the narrowest folder:
   `site/content/learn/book/`, not `site/`. If 4201 is done, put them in
   the per-job table instead.
3. Write the guard: a test in `crates/xtask/src/ci_reuse.rs`, or a rule
   in `crates/xtask/src/workflows/reuse.rs`. It walks the crates' test
   sources, extracts repository-relative path literals with the same
   prefixes as step 1, runs them through `ci_classify` (as the file's
   existing tests run `ci-reuse.sh`), and fails each that comes back
   `docs` or `site`.
4. Add a case to `ci_reuse.rs`'s `decide` tests: a push that changes only
   `site/content/learn/book/<page>.md` after a failed run reuses nothing.
5. Amend ADR-0226 with a new ADR, which says that a code job's inputs
   include the files its tests read.

## Acceptance criteria

- [ ] **Guard:** the scan fails when a test reads a path classed `docs`
      or `site` (shown by a fixture, or by removing step 2's book line),
      and passes on the tree.
- [ ] A push changing only `site/content/learn/book/` reuses no run
      (`decide` test).
- [ ] A push changing only a ticket or `docs/` prose that no test reads
      still reuses (an existing `decide` test still passes).
- [ ] An ADR amends ADR-0226 §1.
- [ ] `gates --fast` and xtask's tests pass locally.

## Tests required

- The guard over the tree, plus one failing fixture.
- `decide`: the book page case, and the docs case still reusing.
