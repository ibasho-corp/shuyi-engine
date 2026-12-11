# ADR-0200: The roadmap's done marks and its list *Left before the release* are written by the adr-index bot on main, and a PR only warns about them

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 3906 (this); 2099 (the list), 3514 (the marks),
  3565 (the bot), 3580 (the red `main` issue)
- **Amends:** [ADR-0182](0182-the-adr-index-written-by-a-bot-on-main.md) §3
  and §5 (the bot writes a second file, guarded the same way; the bot writes
  the roadmap's done marks and list too)
- **Governs:** `.github/workflows/adr-index.yml`,
  `crates/xtask/src/tickets/release.rs`,
  `crates/xtask/src/tickets/marks.rs`, `docs/ROADMAP.md`

## Context

No PR re-runs on its base before it merges: Nick chose no up-to-date rule
and no merge queue (2026-11-28). So a check over the whole repository,
which a PR passes on its own base, can fail on `main` once another PR
merges beside it. The retro of PRs #720–#830 (2026-12-04) found four such
red `main`s, and two came from `docs/ROADMAP.md`'s generated parts:

- **The list *Left before the release*** (2099, #793). CI on `main` at
  `a0d4ca69` (run 47156767547, 2026-12-03) failed: the list wasn't what
  `tickets/` said was left. `tickets`, `test` on three systems, `coverage`
  and `sound-give-up` went red with it.
- **The `(done)` marks** (3514, #819). #819 merged at 06:24 UTC on
  2026-12-04, and #822 (3282), branched before it, at 06:49. Run
  47284844676 at `dba41ed2` failed: `docs/ROADMAP.md:268: 3282 is done and
  its row isn't marked`. `main` stayed red until #834 at 22:25, with six
  merges on top.

Both were a PR's job, checked on the PR: each PR wrote the list or the
marks from its own base, and the merge of two left them stale. 3514
predicted it ("34 of the last 60 first-parent commits on `main` changed
`docs/ROADMAP.md`"). ADR-0182 had settled the same race for the ADR index
two days before: a bot on `main` writes the table after each merge.

## Decision

1. **The adr-index bot writes both.** `.github/workflows/adr-index.yml`
   (now named *Indexes*) runs `cargo xtask roadmap` after `adr-index
   --write`, and commits whatever of `docs/adr/README.md` and
   `docs/ROADMAP.md` changed in one commit (`Indexes: refresh after <short
   sha>`), with the same pushes and the same deploy key (ADR-0182 §4). It
   also runs on a push that changes `tickets/**`, `docs/ROADMAP.md`, or
   the generator's sources (`crates/xtask/src/tickets/release.rs`,
   `marks.rs`). Its commit changes `docs/ROADMAP.md`, which those paths
   name, so `refresh` skips a push whose head commit's author is
   `shuyi-bot`. Its last step runs `adr-index --check` and `roadmap
   --check`.
2. **When `main` keeps moving.** When every push is refused, `refresh`
   sets the output `exhausted` and fails, so the miss shows, and a second
   job, `redispatch` (`actions: write` and nothing else), dispatches the
   workflow once more on `main` with `redispatched: true`; GitHub starts a
   run for a `workflow_dispatch` sent with `GITHUB_TOKEN`, and a
   redispatched run never dispatches again. A dispatch's `tries` (3 by
   default; 0 tests the way out) sets the pushes. A daily `schedule`
   refreshes what a failed dispatch, or a push outside the paths, left
   stale.
3. **A PR leaves them alone.** `cargo xtask roadmap --untouched <base>`
   (`crates/xtask/src/tickets/roadmap_guard.rs`) fails when the list's
   block differs from the base's, when a row the base has (matched by its
   line without the mark) has another mark, when a marked row is rewritten
   without its mark, or when a new row is written `NNNN (done)` while the
   base marks no row of NNNN. A new row written with no mark passes, and
   so does a base with no list or no file. A row is known only by its
   line, so a rewritten row is matched to a gone row of its ticket, marked
   rows first: a PR that drops one row's mark while adding another marked
   row of the same done ticket passes, as it keeps the ticket's marked rows
   as many, and the lint warns on the unmarked one until the bot's run
   marks it. A new marked row of a ticket the base already marks done
   passes too: its mark is the one the bot writes. `roadmap --check` also fails on
   the list's markers broken, which would hide a stale list.
   `check-docs` runs it beside `adr-index --untouched`, against the base
   `adr_index::guard_base` chooses (ADR-0182 §5), through
   `adr_index::guard_with`, so a base that can't be chosen is reported
   once.
4. **Stale is a warning off the bot.** The ticket lint
   (`release::check_fresh`), and so `cargo test`'s
   `real_repo_tickets_pass` and `ticket_lint_passes_on_the_repository`,
   only warn on a stale list or mark, on a PR, on `main` and locally; only
   `roadmap --check`, which only the bot runs, fails on them. What only a
   PR's own diff makes stays an error everywhere (`release::check_errors`):
   a row outside the list naming a ticket in neither folder (a listed ticket a PR deletes is the bot's to drop), the list's markers broken, and
   `check_blockers`.
5. **What no bot can settle stays red.** `check_blockers` can still break
   on `main` from two PRs: one adds ticket X to 2005's chain, the other
   moves X's milestone to `After MVP`. Only a person chooses between the
   milestone and the blocker, so it stays an error, and 3580's issue
   reports the red `main`. The `run-gates` skill's rule *A new check over
   repo-wide state* names the three kinds a new such check can be: written
   by the bot, tolerant of a parallel merge within a margin, or settled by
   a person.

## Consequences

- Two PRs that each finish a listed ticket, or write a ticket row, no
  longer break `main` together; the replay test
  (`two_parallel_prs_finishing_listed_tickets_leave_main_green`) holds
  that, and fails if a stale list or mark is an error again.
- Between a merge and the bot's run, the roadmap's marks and list lag
  `tickets/` by a few minutes; `tickets ready` reads `tickets/`, not the
  list, so the pick is unchanged.
- Nearly every merge now starts the bot (most PRs touch `tickets/`), and
  each run builds `xtask`: a few runner minutes a merge. A bot commit on
  `main` starts CI's own run on it, as the ADR index's did.
- A session no longer runs `cargo xtask roadmap`; the `work-ticket` and
  `write-ticket` skills, `tickets/README.md` and the docs map say so.

## Alternatives considered

- **Keep the marks and the list a PR's job, and rebase before merging.**
  Needs the up-to-date rule or a merge queue, which Nick declined
  (2026-11-28).
- **A warning everywhere, written by nobody.** The list and the marks
  would drift until a person ran the command, and `tickets ready` orders
  by the roadmap's rows.
- **A workflow of its own for the roadmap.** A second bot, a second
  concurrency group and a second commit a merge, racing the ADR index's
  pushes to `main`; one bot writing both files makes one commit.
