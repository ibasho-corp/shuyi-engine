---
id: "3906"
title: "The bot on `main` writes the roadmap's done marks and its list *Left before the release*, and a PR only warns about them"
type: bug
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 3906 — The bot on `main` writes the roadmap's generated parts

## Context

The retro of PRs #720–#830 (2026-12-04) found that each new check over
repository-wide state broke `main` on the very next merge, because no PR
re-runs on its base before it merges (Nick, 2026-11-28: no up-to-date
rule, no merge queue). Two of the four races in the window came from
`docs/ROADMAP.md`'s generated parts:

- **The list *Left before the release*** (2099, #793). CI on `main` at
  `a0d4ca69` (run 47156767547, 2026-12-03 16:57 UTC) failed:
  `docs/ROADMAP.md: the list *Left before the release* isn't what
  tickets/ says is left: run cargo xtask roadmap`. `tickets` failed, then
  `test` on three systems (`tickets::tests::real_repo_tickets_pass`,
  `ticket_lint_passes_on_the_repository`), `coverage` and
  `sound-give-up`.
- **The `(done)` marks** (3514, #819). #819 merged at 06:24 UTC on
  2026-12-04, and #822 (3282), branched before it, at 06:49. Run
  47284844676 at `dba41ed2` failed: `docs/ROADMAP.md:268: 3282 is done
  and its row isn't marked 3282 (done)`. `main` stayed red until #834 at
  22:25, with six merges on top.

3514's own Context predicted this: "34 of the last 60 first-parent
commits on `main` changed `docs/ROADMAP.md` … Each such edit is a
conflict waiting for the next parallel PR" (`tickets/done/3514-…`, line
34). It still made the marks a PR's job, checked on the PR. The ADR
index had the same problem, and 3565 (#752, ADR-0182) had fixed it two
days earlier: a bot on `main` writes the table after each merge, and
the PR checks leave it alone. 3592 (#773) then fixed the check that
still read the bot's table on a PR. Its `Guard:` line says "The race
itself has no guard before the merge".

**Earlier fixes of this class:** 2026, 2276 and 3550 each fixed one red
`main`; 3565 and 3592 fixed it for the ADR index alone; 3597 (#809) for
the sound footprint, and #809 then broke `main` itself, next to #808,
which #815 fixed. Each one fixed its own instance. This ticket moves the
roadmap's generated parts to the bot. Its guard is a test that replays
two parallel PRs, and a rule in the `run-gates` skill for every future
check of this kind. 2876 (#834) closed the size-budget instance with a
margin.

What the lint reads today: `release::check`
(`crates/xtask/src/tickets/release.rs:291`), called by the ticket lint
(`crates/xtask/src/tickets.rs:289`), returns `check_blockers` (the release's
blockers and their milestones), `check_roadmap` (the list) and `marks::check_marks`
(`crates/xtask/src/tickets/marks.rs:141`). All three are errors
everywhere. `cargo xtask roadmap` (`crates/xtask/src/main.rs:670`,
`release::run`) writes both the marks and the list.

**Either order with 3905:** if 3905 is done, each of the bot's commits
on `main` gets a full CI run of its own. Count them on one burst in the
completion notes. If not, nothing to do (3905's notes count them).

**Either order with 3516:** if 3516 is done, `adr-index.yml` runs
`cargo xtask adrs --write` (or its alias) and writes the changed-by
blocks too. Add the roadmap's step after its steps, in the same commit.
If not, add the step to today's workflow, and 3516 keeps it when it
replaces the generator.

**Either order with 3513:** if 3513 is done, the marker-block helpers
are in `crates/xtask/src/generated.rs`. Use them for `--untouched`, and
put the `run-gates` rule in the reference file of the `tickets` job's
section. If not, use `release.rs`'s `block_span` and put the rule in
`run-gates` beside *A new CI job, or a step of one*. 3513 moves both
when it lands.

## Nick input

None. The bot reuses the `adr-index` environment and its deploy key
(ADR-0182 §4), so there is no new setup.

## Scope

**In:**
- **The bot writes them.** `.github/workflows/adr-index.yml` runs
  `cargo xtask roadmap` after `adr-index --write`. It commits whatever of
  `docs/adr/README.md` and `docs/ROADMAP.md` changed in one commit (`Indexes:
  refresh after <short sha>`), with the same three-try push. It also
  triggers on `tickets/**`, `docs/ROADMAP.md` and the generator's sources
  (`crates/xtask/src/tickets/release.rs`, `tickets/marks.rs`). It skips a
  push whose head commit is its own (`github.event.head_commit.author.name
  != 'shuyi-bot'`), so it never starts itself. Its last step checks both
  (`adr-index --check`, `roadmap --check`).
- **When main keeps moving.** If all three pushes are refused, the run
  doesn't just fail. The `refresh` job sets an output `exhausted` and
  fails, so the miss shows. A second job, `redispatch`, then dispatches
  the workflow once more on `main` (`gh workflow run adr-index.yml --ref
  main -f redispatched=true`). It has `needs: refresh`, `if: failure()
  && needs.refresh.outputs.exhausted == 'true' && !inputs.redispatched`,
  and `permissions: actions: write` and nothing else. GitHub starts a run
  for a `workflow_dispatch` sent with `GITHUB_TOKEN`. A redispatched run
  never dispatches again. A daily
  `schedule` runs the workflow as well, so an index or a roadmap left
  stale by a failed dispatch, or by pushes outside its `paths`, is
  refreshed within a day. A run with nothing to write ends green, as
  today.
- **A PR leaves them alone.** `cargo xtask roadmap --untouched <base>`
  fails a PR that changes the list's block, or the mark of a row its base
  has. A new row, written with no mark, passes. It runs where
  `adr-index --untouched` does (`check-docs`, through a base chosen as
  `adr_index::guard_base` chooses it), so `gates --fast` and CI's
  `tickets` job read it.
- **Stale is a warning off the bot.** The ticket lint, `cargo test`'s
  `real_repo_tickets_pass` and `ticket_lint_passes_on_the_repository`
  only warn on a stale list or mark, on a PR, on a push to `main` and
  locally. `cargo xtask roadmap --check` fails it, and only the bot runs
  that. A row whose id is in neither folder stays an error everywhere:
  it comes from the PR's own diff. `check_blockers` stays an error too,
  though two PRs can still break it together: one adds ticket X to
  2005's chain, the other moves X's milestone to `After MVP`. No bot
  can settle that, because only a person chooses between the milestone
  and the blocker. So on `main` it stays red, and 3580's issue reports
  it. The ticket's notes say so, and the `run-gates` rule names it as
  the third case.
- **The guard for the class:**
  - the replay test (Tests);
  - a `run-gates` rule, *A new check over repo-wide state*. A check whose
    answer can change when another PR merges is one of three kinds:
    - written by the bot on `main`;
    - tolerant of a parallel merge (a warning within a margin, as 2876's
      `FULL_MARGIN_BYTES` does);
    - one only a person can settle (`check_blockers`), which stays an
      error and leaves a red `main` for 3580's issue.

    The rule says which kind the new check is, and why.
- The skills and docs that tell a session to run `cargo xtask roadmap`
  say the bot does it: `work-ticket` lines 101–104 and step 5 (line 498),
  `write-ticket` lines 258–266, `tickets/README.md` lines 280–283, the
  list's marker comment (`release.rs:37`, `docs/ROADMAP.md:44`) and
  ADR-0182, amended as the `write-adr` skill says.

**Out (do not do):**
- Editing `docs/ROADMAP.md` by hand, or writing its marks in this PR
  beyond what the new command writes.
- Skipping CI's code jobs on the bot's commits: 3905's Out.
- 2005's `blocked_by` and the 2099 lint on it: they are a PR's own edit.
- The ADR changed-by blocks: 3516.
- The red `main` issue: 3580.

**Estimated size:** about 800 lines (code 250, tests 300, workflow 80,
docs and skills 170), doubled from the steps.

## Implementation steps

1. `release.rs`: split `check` into `check_errors` (blockers, unknown
   ids) and `check_fresh` (list and marks). The ticket lint
   (`tickets.rs:289`) reports `check_fresh`'s lines as warnings, with a
   hint that the bot writes them after the merge.
2. `main.rs`'s `roadmap`: arguments `--check` (fails on any
   `check_fresh` line) and `--untouched <base>`. With `--untouched`, read
   `docs/ROADMAP.md` at `base` with `git show`, as `adr_index::base_index`
   does. Compare the list's block, and the mark of every row whose id is
   on both sides. A base with no list or no file passes. The usage text
   lists both.
3. `check-docs` (`crates/xtask/src/docs.rs`) runs the roadmap's
   `--untouched` beside the ADR index's, with the same `guard_base`.
   Nothing runs on `main`.
4. `adr-index.yml`: the Scope's trigger, skip and step. Write both files,
   commit, push, retry; the freshness check runs last. Add the
   `workflow_dispatch` inputs `redispatched` (default false) and `tries`
   (default 3; 0 tests the exhaustion path), the `redispatch` job and
   the daily `schedule`. Update its header
   comment.
5. The skills and docs of the Scope. Then run `pwsh -File
   scripts/sync-agent-skills.ps1`.
6. ADR-0182: an amendment, per the `write-adr` skill, saying the bot
   writes the roadmap's generated parts too, and why (this Context).
7. After the merge, check that the bot's first run wrote the marks of
   the PRs merged since. Put its run id in the notes.

## Acceptance criteria

- [x] A PR that moves a listed ticket to `done/` without touching
      `docs/ROADMAP.md` passes the ticket lint, `check-docs` and
      `cargo test -p xtask`, with a warning naming the stale mark.
- [x] A PR that edits the list's block, or an existing row's mark, fails
      `check-docs`, naming the bot.
- [ ] ~~Exhausted retries are recovered from. After the merge, a run
      dispatched on `main` with `tries: 0` fails, and its `redispatch`
      job starts one run that writes the files (or finds nothing to
      write) and ends green. The first scheduled run ends green too. The
      run ids are in the notes.~~ (not done: moved to 3916)
- [ ] ~~On `main`, the bot's run writes the marks and the list after a
      merge, and `roadmap --check` passes after it (the run id is in the
      notes).~~ (not done: moved to 3916)
- [x] Guard: the replay test below fails if a stale list or mark is
      again an error on a PR, or on `main` before the bot's run.
- [x] Guard: `run-gates` has the rule *A new check over repo-wide
      state*, and `pwsh -File scripts/sync-agent-skills.ps1 -Check`
      passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`release.rs`, `marks.rs`): `check_fresh` against
  `check_errors`. `--untouched` passes a new unmarked row, and fails a
  changed mark or block; a base with no list passes.
- Integration (the replay, in `crates/xtask/src/tickets.rs`'s tests or
  `tests/cli.rs`): a temporary git repository with
  `tickets/open/1001-…`, `tickets/open/1002-…` (both in the list), and a
  current `docs/ROADMAP.md` on `main`. Branch A moves 1001 to `done/`,
  branch B moves 1002, both from that base. Each passes the ticket lint
  and `roadmap --untouched <base>`. Their merge passes the ticket lint
  with two warnings. `roadmap` then writes both marks and drops both from
  the list, and `roadmap --check` passes.

## Completion notes

What was done:

- `release.rs`: `check` is split. `check_errors` holds what a PR's own
  diff breaks (`check_blockers`, the list's markers broken, a row naming
  a ticket in neither folder, outside the list); `check_fresh` holds what only a merge
  makes stale (the list, the `(done)` marks). The ticket lint reports
  the first as errors and the second as warnings (`release::lint`), each
  warning saying the adr-index bot writes it on `main` after the merge.
  `marks::check_marks` is split the same way (`stale_marks`,
  `unknown_rows`). The list's marker comment says the bot writes it.
- `cargo xtask roadmap --check` fails on any `check_fresh` line, and
  `roadmap --untouched <base>` (`crates/xtask/src/tickets/roadmap_guard.rs`)
  fails a changed list block, a row of the base whose mark changed, and a
  new row written `NNNN (done)` when the base marks no row of NNNN. A new
  unmarked row passes, and so do a base with no list and a base with no
  file. Rows are matched across the two sides by their line without the
  mark, so a row whose text a PR rewords keeps passing with its base's
  mark, and fails when the rewording drops a `(done)` the base's row had.
  `roadmap --check` fails on broken list markers too.
- `check-docs` runs it beside `adr-index --untouched` through
  `adr_index::guard_with`, against the base `guard_base` chooses, so a
  base that can't be chosen is reported once. It reads the base with
  `adr_index::base_file`, `base_index`'s reading made general.
- `.github/workflows/adr-index.yml` (now named *Indexes*) runs `cargo
  xtask roadmap` after `adr-index --write` and commits both files in one
  commit (`Indexes: refresh after <short sha>`), with the same pushes. It
  triggers on `tickets/**`, `docs/ROADMAP.md`, `release.rs` and
  `marks.rs` too, skips a push whose head commit's author is `shuyi-bot`,
  and checks both last. When its pushes run out, `refresh` sets
  `exhausted` and fails, and `redispatch` (`actions: write` only)
  dispatches it once more with `redispatched: true`, which never
  dispatches again. `workflow_dispatch` takes `tries` (3; 0 tests the way
  out), and a daily `schedule` (04:41 UTC) runs it. actionlint and zizmor
  (offline, with `.github/zizmor.yml`) report nothing.
- ADR-0200 amends ADR-0182 §3 and §5, whose `Status:` line names it. The
  `work-ticket` (§2's status line, §5 step 5), `write-ticket` and
  `run-gates` skills, `tickets/README.md` and the docs map say the bot
  writes the marks and the list. `run-gates` has *A new check over
  repo-wide state*, beside *A new CI job, or a step of one*, naming the
  three kinds and `check_blockers` as the third. `pwsh -File
  scripts/sync-agent-skills.ps1 -Check` passes.
- The clauses naming 3906 in 3513, 3516 and 3905 say what now holds
  (`From 3906 (done)`), and 3913's step 7 and 3758 no longer tell a PR
  to run `cargo xtask roadmap`.

`check_blockers` stays an error, though two PRs can still break it
together: one adds ticket X to 2005's chain, the other moves X's
milestone to `After MVP`. No bot can settle that, as only a person
chooses between the milestone and the blocker, so on `main` it stays red
and 3580's issue reports it. The `run-gates` rule names it as the third
kind.

Deviations:

- Facts fixed before the code: `check-docs` is run from `main.rs` (now
  its own `check_docs` function), not `docs.rs`. The skills' lines the
  Scope named had moved: `work-ticket` §2 is at line 133 and §5 step 5
  at line 529, `write-ticket` at 328, `tickets/README.md` at 319.
- The Scope said `gates --fast` reads `check-docs`. It doesn't: the
  *tickets' checks* gate isn't a fast one, so the roadmap's guard runs
  where the ADR index's does, in CI's `tickets` and `sound-give-up`
  jobs and by hand. Making it fast was left out, as it adds a gate to
  every push: No ticket: CI's `tickets` job holds every PR to it, and
  the ADR index's guard has run that way since 3565.
- The replay is in `crates/xtask/src/tickets/roadmap_guard/tests.rs`
  (`two_parallel_prs_finishing_listed_tickets_leave_main_green`), with
  tickets 2100 and 2101, as the lint's fixtures use. Their merge warns
  three times, not two: the list and the two marks. A row inside the
  list is not warned about on its own: the list's line covers it, and
  the bot drops the row.
- The amendment is a new ADR (0200) that amends ADR-0182, as the
  `write-adr` skill's step 5 says, rather than text in ADR-0182.
- Either order: 3905, 3516 and 3513 are open, so their *if not* branches
  were taken. The roadmap's step is in today's workflow, which 3516
  keeps; the guard uses `release.rs`'s `block_span` and the rule is in
  `run-gates`, which 3513 moves. The bot's commits get no runs of their
  own until 3905: nothing to count here.
- Acceptance criteria 3 and 4 need runs of the workflow on `main`, which
  only exist after the merge: they moved to 3916 (in 2005's
  `blocked_by`).

Notes for Nick: nothing to set up. The bot uses the `adr-index`
environment's deploy key, as it did. Most merges are now followed on
`main` by a bot commit, within a few minutes.

Size: about 1,150 counted lines, under the 1,500 that needs a reason.
It would split cleanly between the code (the lint's warnings and
`roadmap --untouched`) and the workflow with its docs; it wasn't split,
as the code alone would leave the marks stale on `main` with nothing to
write them.

Book: none, the change is in `xtask` and a workflow; no public API, no
format a game reads.
Skills: none, no schema, template, format or problem code changed; the
repository's own skills (`.claude/skills/`) are updated.
Guard: `two_parallel_prs_finishing_listed_tickets_leave_main_green`
(`crates/xtask/src/tickets/roadmap_guard/tests.rs`) fails if a stale list
or mark is an error again on a PR or on `main` before the bot's run, and
`check-docs` (`roadmap --untouched`) fails a PR that writes them, which
is how they went stale. For a new check of the class, `run-gates`' *A
new check over repo-wide state*.
Coordinated: 3741 (#841 lands first and this PR merges `main` after it;
both touch `tickets.rs`, `main.rs` and the `run-gates` skill, in
different places)
Follow-ups: 3916
