---
id: "4236"
title: "A docs-only push runs again the tests that read the docs it changed, instead of reusing their result"
type: bug
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4236 — A docs-only push runs again the tests that read the docs it changed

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

## Open questions

- Q1 [fact] Which docs and site paths do the reused jobs' tests read? |
  default: a handful under `site/content/` and `docs/` | settled by doc:
  nearly all of them. xtask's tests check the real tree:
  `real_repo_tickets_pass` (`crates/xtask/src/tickets.rs:3510`) reads every
  ticket, `docs/decisions.md`, `docs/ROADMAP.md` and `docs/**/*.md`;
  `real_repo_links_pass` (`crates/xtask/src/links.rs:702`) reads every
  `*.md`; `this_repository_passes` (`crates/xtask/src/no_bpy/tests.rs:64`)
  reads every tracked file. Outside xtask, `crates/cli/build.rs:64` embeds
  `site/content/learn/` in `shuyi`, `crates/cli/src/contract/docs.rs:163`
  includes `site/data/how-do-i.toml`, and three cli tests read
  `THIRD_PARTY_ASSETS.md`, `.claude/settings.json` and the names in
  `tickets/open/`.
- Q2 [technical] (needs Q1) Class every path Q1 found as `code`, as step 2
  said? | default: no: that is every path, so no docs push would reuse
  and every docs-only PR would run all of CI, which Nick ruled out
  (2026-12-19, in this ticket's chat) | settled by agent: §Scope. xtask's
  tests leave `test` and `coverage` for a job of their own that runs on
  every push and is never reused; what `shuyi`'s build and the cli's
  tests read becomes `code`.
- Q3 [fact] Does `ci_classify <path>` class one path, as step 1 said? |
  default: yes | settled by doc: no, it takes `<base> <head>`
  (`scripts/ci-changes.sh:12`); the guard uses `gates::classify`, the
  Rust reading of the same `case` arms (`crates/xtask/src/gates.rs:830`).

## Scope

**In:**
- Find every repository path that a test in a reused job (the `reuse`
  job's `JOBS`) reads at run time: `include_str!` and `include_bytes!`,
  `fs::read*` and `read_dir` of a path built from the workspace root, and
  `Command`s run on repository files (Q1).
- xtask's tests, which read the whole tree, run in a job of their own,
  `xtask-tests`, on every push and never reused, as `tickets` and `site`
  do; `test` and `coverage` leave xtask out (Q2).
- Class the paths the other crates' tests and builds read as `code` in
  `ci_classify` (or in 4201's table): `site/content/learn/`,
  `site/data/how-do-i.toml`,
  `THIRD_PARTY_ASSETS.md`, `.claude/settings.json`. A push that changes
  one of them then runs the code jobs again.
- **Guard:** a test of `crates/xtask/src/ci_reuse.rs` that fails a
  reused job running xtask's tests, and scans the sources of the
  workspace's other crates for repository-relative path literals. It
  fails one that `ci_classify` classes `docs` or `site`, naming the file
  and the line. An exemption list says why per entry.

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

- [x] **Guard:** the scan fails when a test reads a path classed `docs`
      or `site` (shown by a fixture, or by removing step 2's book line),
      and passes on the tree.
- [x] A push changing only `site/content/learn/book/` reuses no run
      (`decide` test).
- [x] A push changing only a ticket or `docs/` prose that no test reads
      still reuses (an existing `decide` test still passes).
- [x] An ADR amends ADR-0226 §1.
- [x] `gates --fast` and xtask's tests pass locally.

## Tests required

- The guard over the tree, plus one failing fixture.
- `decide`: the book page case, and the docs case still reusing.

## Completion notes

Done on 2026-12-19.

- **What the tests read** (step 1, Q1): two read-only surveys of every
  test that reaches the real tree. xtask's tests read nearly every docs
  path: the ticket lint, links, bpy, docs map, decisions, ADR index,
  reading budget, guides, book, glossary, sound footprint and ticket
  commands each check the repository as it is. Outside xtask,
  `crates/cli/build.rs` embeds `site/content/learn/` in `shuyi`,
  `site/data/how-do-i.toml` is included in it, and cli tests read
  `THIRD_PARTY_ASSETS.md`, `.claude/settings.json` and the names in
  `tickets/open/`.
- **xtask's tests run in `xtask-tests`** (`.github/workflows/ci.yml`), on
  every push with no `if:`, so no reuse skips it: Linux always, Windows
  on a push with code, a reuse or off pull requests. `test` and
  `coverage` pass `--exclude xtask`; `ci-result` needs the new job;
  `tools/ci-jobs.ron` has its row (600 s, until measured), and `GATES`
  a gate `xtask` (`cargo test -p xtask`), written into the run-gates
  skill's table.
- **`scripts/ci-changes.sh`** classes `site/content/learn/*`,
  `site/data/how-do-i.toml`, `THIRD_PARTY_ASSETS.md` and
  `.claude/settings.json` as `code`. The cli's check of the skill pack against `tickets/open/` moved
  to xtask's `the_skill_pack_waits_only_for_open_tickets`.
- **Guards:** `check-workflows`' rule 5 (`workflows/reuse.rs`) fails a
  job that skips on a reuse and runs xtask's tests, but `sound-give-up`
  (`XTASK_ALLOWED`, with why); a test holds `xtask-tests` to being the
  one job that runs them. `ci_reuse.rs`' `the_paths_the_crates_name_are_code`
  fails a literal of any crate but xtask that names a tracked path not
  classed code, but the 12 `NOT_READ` entries (each a game's or a scratch
  folder's path, with why), and a stale entry; its fixture
  `the_guard_fails_a_page_the_classifier_calls_site` takes the book's line
  out of the classifier and sees `crates/cli/build.rs` fail.
  `what_shuyis_build_reads_is_code` holds `origin::INPUTS` to `code`.
- **`decide`:** `a_page_the_tests_read_ends_the_walk_after_a_failed_run`
  (after a failed run and after a green one).
- **ADR-0243** amends ADR-0226 §1 and §2.

Deviations:

- Steps 2 and 3 as written classed every path the tests read as `code`,
  which is every path: no docs push would reuse, and every docs-only pull
  request would run all of CI, which Nick ruled out when asked in this
  ticket's chat. The Scope now says what shipped (Q2): xtask's tests in a
  job never reused, and only what the other crates read classed as
  `code`. The title says the tests, not every code job.
- The guard scans all of the other crates' code, not only their tests:
  `shuyi`'s build is not test code and embeds the book.
- Step 1's `ci_classify <path>` takes `<base> <head>` (Q3); the guard uses
  `gates::classify`, the Rust reading of the same arms, so it runs on
  Windows too.
- `coverage` no longer measures xtask (4240 puts it back from
  `xtask-tests`).
- `cargo xtask` commands that reused jobs run (`checks`' `check-layers`,
  `check-context`; `sound-give-up`'s) still read docs. xtask's tests run
  the same checks on every push, so a docs push that breaks one fails
  there, but a reused job can still fail on an old result: 4239.

Follow-ups: 4239, 4240
Guard: `check-workflows`' rule 5 fails a reused job that runs xtask's tests, and `ci_reuse.rs`' `the_paths_the_crates_name_are_code` fails a docs or site path another crate's code names
Book: none, no public API changed
Skills: none, no schema, template, format or problem code changed
Behaviour: none, CI's jobs only
No break.
Coordinated: no overlap with 4235, 4237 or 4049 (told; 4049 answered with its own files, none of these)
Coordinated: 2843 (#1079 shares ci.yml, gates.rs and the run-gates skill; it adds no gate row, only a step in `tickets` and the `tickets' checks` gate; whichever lands second merges main and runs `cargo xtask check-context --write`)
