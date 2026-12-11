---
id: "3767"
title: "`tickets peers` finds a session's ticket on its worktree's own branch, not the harness's first name for it, and reads no ticket in an identifier like `RUSTSEC-2026-0649`"
type: bug
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3767 — Peers read a session's ticket from its worktree's branch

## Context

3754 (done) made `cargo xtask tickets peers` pick the sessions a
`[shuyi-intent]` reaches (the `work-ticket` skill, §2 *Tell the other
sessions*): a session is told when it works an open ticket of this
repository, found from its branch (`t<NNNN>-`), its PR's title or its
own title.

Its branch is the one the desktop app's `list_sessions` gives, and the
app keeps a session's **first** branch name: a session starts on
`claude/<slug>` and renames it to `t<NNNN>-<slug>` (`work-ticket` §1),
but the app still reports `claude/<slug>`. Checked 2026-12-11: the
session of 3084 is listed on `claude/in-house-sound-backend-default-173fac`,
while its worktree is on `t3084-in-house-sound-default`, the head of
#852. 3754 saw this and worked round it with the app's `prNumber`
(`the_harness_pr_number_finds_the_pr_of_a_renamed_branch`), which
exists only once the session has opened its PR, at the end of the
work. Before that, a session whose app-made title names no ticket
("Typing names in any language") is left out as `no-ticket`.

So two sessions that start together never see each other until one
opens its PR, which is the case the messages are for. On 2026-12-05,
the sessions of 2176 (#851), 2346 (#853), 3902 (#854), 2877 (#856) and
3516 (#857) ran at once, and each PR body says `Coordinated: no peers`;
#858's notes that 3902's session "wasn't on `tickets peers`' list, its
branch and title naming no ticket yet". Nick asked on 2026-12-11 why
sessions no longer message each other.

The same run shows a second way a session's ticket is misread: the
advisory session titled "Fix the serde_json advisories
(RUSTSEC-2026-0649/0650/0659)" is left out as `done`, "ticket 2026 is in
tickets/done/", because `title_ids` reads the year of an advisory's id
as a ticket.

The class is "where `tickets peers` reads a session's ticket", and its
members are the harness's branch name, the PR lookup by that branch, and
the ids read in a title. 3754's fix held for one of them (a session with
a PR) and left the others.

## Nick input

None.

## Scope

**In:**

- `crates/xtask/src/tickets/peers.rs`:
  - `read_repository` keeps each worktree's branch from `git worktree
    list --porcelain` (its `branch refs/heads/<name>` line; a
    `detached` worktree has none), in a new `Repository::branches`
    (worktree root, normalized → branch name). No new git call.
  - `eligible` counts the listed sessions in each worktree (the deepest
    worktree holding their `cwd`), every one of them whatever its
    verdict, `--me` included. A session alone in its worktree has
    that worktree's branch as its **live branch**. A worktree two or
    more sessions share (the main checkout, when sessions work in it
    without a worktree of their own) gives none: its branch is the last
    switcher's.
  - A session with a live branch is judged on it alone: its ticket is
    the live branch's `t<NNNN>-`, then its PRs' titles, then its title,
    and a PR matches the live branch only. The harness's branch and its
    `prNumber` may be an earlier ticket's, merged since, so they count
    only for a session with no live branch (a shared worktree, a
    detached one), which keeps its own `t<NNNN>-` branch; with a live
    branch, `prNumber` still finds a PR whose head, a fork's too, has
    the live branch's name.
  - `title_ids` reads an id only from a word that is four digits alone,
    or four-digit runs joined by ASCII `-` or `/` (`3717-3718`,
    `3717/3718`); a word joined by `-`, `/` or `_` to letters or to
    other numbers (`RUSTSEC-2026-0649/0650`, `CVE-2026-1234`,
    `2026-12-05`, `t3754-peers`, `3754-peers`) names none.
- The skill's sentence on what the command reads (`work-ticket` §2).

**Out (do not do):**

- Reading the branch of a session's `cwd` with a git call per session:
  the porcelain list has it.
- Telling advisory or Dependabot sessions: they work no ticket, and are
  `no-ticket` after this fix, as any session with none.
- The journal's addressing (3730, moving to Shuyi Crew): it takes
  `eligible` whole and gets this with it.

## Implementation steps

1. `Repository::branches: BTreeMap<String, String>`; fill it in
   `read_repository` from the porcelain blocks.
2. `worktree_of(cwd, repositories) -> Option<(&Repository, String)>`,
   the deepest worktree's repository and normalized root;
   `repository_of` calls it.
3. In `eligible`, count sessions per worktree root; pass `judge` the
   live branch of a session alone in its worktree.
4. `judge` uses the live branch alone when there is one: `ticket_of`
   reads it, PRs match it, and `prNumber` counts only for a PR whose
   head (a fork's too, `Pr::head`) has its name. With no live branch,
   the harness's branch and `prNumber` count as before.
5. `title_ids` over words (alphanumerics, `-`, `_`), as the Scope says.
6. Update the `work-ticket` skill's sentence: the command reads the
   worktree's own branch too.

## Acceptance criteria

- [x] A session listed on `claude/x`, alone in a worktree that is on
      `t<NNNN>-…` of an open ticket with no PR, is told.
- [x] Two sessions sharing a worktree on `t<NNNN>-…` don't take its
      ticket from it.
- [x] A PR whose head is the live branch is found, with no `prNumber`.
- [x] `title_ids("RUSTSEC-2026-0649/0650")` names no `2026`; a date
      names none; `Tickets 3717-3718` names both.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `crates/xtask/src/tickets/peers/tests.rs`: the four criteria
  above; the porcelain parse (a branch, a detached worktree).
- Integration over the fake runner: the command, given worktrees on
  their own branches, tells the session whose app branch is stale.

## Completion notes

`tickets peers` now reads each worktree's branch from the `git worktree
list --porcelain` it already ran (`parse_worktrees`, `Repository::branches`),
and a session alone in its worktree is judged on that branch first, for
its ticket and its PR. `title_ids` reads words, not digit runs.

Run against the 200 sessions the desktop app listed on 2026-12-11, two
verdicts changed, both now right: the serde_json advisory session went
from `done` (ticket 2026) to `no-ticket`, and "Retro with 10 agents",
listed on `claude/…`, was found on its worktree's `t3905-…` branch
(ticket 3905, done). The three sessions told stayed the same. The fixture
of 2026-12-03 keeps its counts: its sessions share the main checkout in
the fake, and the hooks worktree now carries `t3731-hooks`.

Found while answering Nick's "are sessions not messaging each other
anymore?" (2026-12-11): the rules of 3729 and 3754 were in place, but the
parallel batch of 2026-12-05 (#851, #853, #854, #856, #857) each wrote
`Coordinated: no peers`.

Follow-ups: none
Guard: `a_session_alone_in_its_worktree_is_read_on_the_worktrees_branch`, `a_shared_worktrees_branch_is_no_sessions_own`, `the_worktrees_branch_finds_its_pr_with_no_pr_number`, `a_merged_pr_of_the_harness_branch_never_marks_the_worktrees_ticket_done`, `the_command_reads_a_stale_harness_branch_from_its_worktree` and `title_ids_skip_identifiers_and_dates_but_read_ranges` in `crates/xtask/src/tickets/peers/tests.rs` fail if a session's ticket is read from the harness's stale branch again, or an identifier's year is read as a ticket.
No break: `xtask` is internal, and no game crate changes.
Book: none, `tickets peers` is the engine repository's own tooling, which the book doesn't cover.
Skills: none, the skill pack for games is untouched; the repository's `work-ticket` skill says what the command now reads (§2).
Coordinated: local_d800664e-7b8f-4d25-89e7-e94ada619436 (3084) and local_99eb5867-9965-4dc1-bf07-eb887f1c8194 (3901) told, delivered; no overlap answered.
Coordinated: 3571 (#855) answered `me too`: it rewrites a bullet of the `work-ticket` skill's §1, this PR a sentence of §2; #855 lands first and this PR merges `main` after it.
Coordinated: 3918 told us it edits the `work-ticket` skill's §6; this PR changes a sentence of §2, no shared lines, and whichever lands second merges `main`.
