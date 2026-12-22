---
id: "3914"
title: "Research: the coordination tools show their worth over the 50 PRs after #830 (messages sent, overlaps caught, conflicts avoided, lines and CI minutes spent), and each one that doesn't pay becomes advisory or is cut"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 3914 — Research: the coordination tools show their worth over the 50 PRs after #830

## Context

**Starts when** at least 50 PRs have merged after #830 (merged
2026-12-04 17:59 UTC). This prints the count:

```powershell
gh pr list --state merged --base main --search "merged:>2026-12-04T18:00:00Z" --limit 200 --json number --jq length
```

Below 50, leave the ticket `todo`: the tools have too few PRs to judge.
**Met:** the command printed 101 on 2026-12-14.

The retro of PRs #720–#830 (2026-12-04) found that the tools added for
parallel sessions cost a lot, and that nobody has measured what they
return. These are the tools:

| Tool | Ticket, PR | Files today (lines, `wc -l` on `0839c3e5`) |
| ---- | ---------- | ------------------------------------------ |
| Reserved ticket and ADR numbers | 3564, #781 | `crates/xtask/src/ids.rs` 1,317, `ids/git_tests.rs` 487, `tickets/reserved.rs` 440 |
| The ADR index written by a bot on `main` | 3565, #752 | `crates/xtask/src/adr_index.rs` 339 and its tests 287, `.github/workflows/adr-index.yml` 127 |
| Footprints | 3567, #794 | `crates/xtask/src/tickets/footprint.rs` 1,507, `tools/resources.ron` 188 |
| `tickets conflicts` | 3568, #799 | `conflicts.rs` 527 and its tests 376 |
| `tickets doubt` | 3570, #806; 3596, #810 | `doubt.rs` 963 and its tests 566 |
| Sessions tell each other (`[shuyi-intent]`) | 3729, #791; 3754, #827 | `peers.rs` 720 and its tests 685; `work-ticket` §2 *Tell the other sessions*, 3,932 bytes |
| The conflict report, its learned weights and precision, and its weekly job | 3571, #855; 3599, #884; 3941, #887 | `crates/xtask/src/conflict_report*`, `tickets/weights.rs`, `tools/conflict-weights.ron`, `tools/conflict-precision.ron`, `.github/workflows/conflict-report.yml` (added after `0839c3e5`: count them with `wc -l` on the report's commit) |

What the retro found:

- **Cost.** In the window, `crates/xtask/src/tickets*` grew by about
  8,000 lines and `ids*` by about 1,500 (`git diff --numstat 6c9d3233
  0839c3e5 -- crates/xtask`). That is about 14% of the window's 71.7k
  added lines of Rust. The `work-ticket` skill, read on every ticket,
  grew from 22,000 to 31,989 bytes in the same five days.
- **Tools fixing tools.** 4 of the window's 16 tooling PRs fixed a tool
  from the same week:
  - #773 (3592): two PRs took ADR 0183, and `main` broke;
  - #810 (3596): `doubt` precision;
  - #815 (3753): the pre-push hook refused ticket-only branches;
  - #827 (3754): one "ask all sessions" messaged all 32 local
    sessions, merged ones too (`tickets/done/3754-sessions-told-only-of-their-own-repository.md:27`).
- **Precision.** `doubt`'s lines held 6 of 21 the day it landed, and
  6 of 17 after 3596 (`.claude/skills/write-ticket/SKILL.md`, *Doubt the
  new ticket's edges*).
- **What the messages caught.** The `Coordinated:` lines of #791–#834's
  PR bodies (`gh pr list --state merged --limit 60 --json number,body`)
  break down like this:
  - 15 PRs name an overlap with another session's ticket;
  - nearly every agreement is an order of landing, or adjacent lines
    that both sides keep ("the second to land merges `main` and keeps
    both": #800, #801, #803, #817, #819, #820, #823). git's merge
    would have shown that anyway;
  - none records a plan that changed. The closest is #792: where 3573
    put its bullet in a section that 3729 owned.
- **No evidence of a conflict avoided.** No PR of the window records a
  merge conflict that a message or `conflicts` prevented. 3571's
  backtest (open) measures `conflicts` against history, but nothing
  measures the messages.

**What the retro of PRs #838–#941 (2026-12-14) added.** The conflict
tools kept growing after they had measured themselves at about chance.
Each number below was checked on `18d91cff`:

- **The measurement.** `tools/conflict-precision.ron`, written by `cargo
  xtask conflict-report --write-precision` on 2026-12-12, gives the
  share of the pairs held apart that went on to conflict, in permille,
  over the backtest's later half:
  - `Exclusive` 162 (support 37);
  - `Word` 176 (support 17);
  - `Score` 240 (support 125).

  Pairs conflict at a base rate of 142 per thousand (0.142,
  `tickets/done/3941-conflict-weights-learn-resource-rates.md`, the
  notes' report: 826 pairs, 118 conflicted). No kind reaches `TRUST_PERMILLE`, 500
  (`crates/xtask/src/tickets/conflicts.rs:69`), so no `apart` is
  trusted, and §1 of the `work-ticket` skill switches nothing on one.
- **Growth after the measurement.** #855 (3571) measured the predictor
  at about the base rate (`Exclusive` 0.130 against 0.146,
  `tickets/done/3571-weekly-conflict-report-and-backtest.md`). Then #884 (3599, +1,809 −261 lines) and
  #887 (3941, +408 −147) grew it by about 2.2k more lines. #855 itself
  added 9,586.
- **No effect from #887.** #887's own table shows recall 0.330 with the
  resources' learned rates and 0.338 without them (3941's notes).
- **The weekly report has no reader.** `conflict-report.yml` writes
  only the job's step summary (`cargo xtask conflict-report >>
  "$GITHUB_STEP_SUMMARY"`, line 48). It has run once, on 3599's
  branch, as run 48892711547 (`gh run list --workflow
  conflict-report.yml`).
- **Shuyi Crew already does two of the tools that 3569 and 3572 plan.**
  The pinned program's `shuyi-crew plan --agents <n>` picks the items
  that may run together and says why each held one waits. Its
  `shuyi-crew claim` claims an item's resources before a PR exists.
  Both are in Shuyi Crew's `docs/shuyi-crew-ron.md` at the pin,
  `92715055`, and CI's `crew` job runs `plan --agents 4` on every PR.
  The decision of 2026-12-03 (*the orchestrator and the studio's mod
  leave the engine*) names "the planner, the live state and claims" as
  Shuyi Crew's. Yet 3569 (`tickets ready --parallel N`) and 3572
  (claims before a PR exists) still plan both in `crates/xtask`.

**Order.** This report runs before any more coordination work in the
engine, 3569 and 3572 included. Those two extend the tools it judges.
Each may also belong to Shuyi Crew, which already does its work. Its
verdict settles both (*Scope*). This note says what must come first,
not which track Nick works first: the milestone stays his.

Nick asked for the messages on 2026-12-02 (`docs/decisions.md`, *the
studio's layers serve the engine too, and sessions talk while they
work*), to cut merge conflicts and duplicated work. His 2026-11-28
decision put 3564, 3565, 3567 and 3568 in the MVP as "pieces that fix
major problems". This ticket doesn't question that they were worth
trying. It measures whether they now pay, and settles what happens to
those that don't.

## Nick input

**Decision**, only if the messages don't pay (step 6's rule): the
report shows their count, what they caught and their cost. The
question: do sessions keep telling each other before each ticket (your
2026-12-02 rule), or only when a ticket's footprint overlaps a running
session's, or only when you ask? Recommend what the numbers support. The
other verdicts are technical, the agent's to make.

## Scope

**In:**
- A report, `docs/research/3914-coordination-tools.md`, over the 50
  PRs merged after #830. For each tool of the Context:
  - **What it returned:** messages sent and answered; overlaps caught;
    conflicts or duplicated work avoided; misses (a conflict between two
    concurrent PRs that nothing flagged); incidents it prevented (two
    PRs on one id, a red `main`).
  - **What it cost:** lines added and changed in its files over the 50
    PRs; PRs that fixed it; CI minutes of its steps and workflows; red
    `main` runs it caused; and the bytes of `work-ticket` that ask for
    it, times the tickets worked.
  - **Verdict:** pays, advisory or cut, by step 6's rule. The rule is
    fixed before the numbers are read.
- Every command and query the report ran, in code blocks, so a later
  session can run it again. No new xtask command.
- The verdicts applied in the same PR:
  - an *advisory* tool's required step in the `work-ticket` skill
    becomes one optional line;
  - a *cut* tool gets a follow-up ticket, written in this PR, that
    removes it;
  - the messages wait for Nick's answer if they don't pay.
- The conflict report, with its learned weights and precision and its
  weekly job (the table's last row), gets a verdict by `tickets
  conflicts`' line of the rule: it exists to tune that line. If
  `tickets conflicts` doesn't pay, they become advisory with it, or are
  cut with it, but only when their own citations (step 6) are zero too:
  with any, they stay advisory. Either way, the weekly job then stops, or its report
  reaches a reader: an issue, or a file in the repository. The replay
  the report runs, and this report's step 4, stay while this report
  uses them.
- 3569 and 3572 get a verdict each. The *Order* paragraph gives the
  facts it starts from. Each one is one of these:
  - **retired** as Shuyi Crew's work: deleted, and listed `"retired"`
    in `tools/moved-tickets.ron`, as that file's one retired ticket was;
  - **rescoped** to what the engine must offer Shuyi Crew for its
    `plan` or its `claim`, through the commands the engine owns
    (`docs/ticket-commands.md`);
  - **kept** as it is, with the reason.

  The PR edits each ticket to match. 3572 blocks on 3569 and uses its
  `--parallel`: if 3569 is retired, 3572 is retired or rescoped too,
  with 3569 out of its `blocked_by` and nothing left that needs
  `--parallel`.

**Out (do not do):**
- Changing what a tool computes, its weights or its thresholds.
- Moving the commands out of `xtask`: that plan was retired by 3758,
  and Shuyi Crew reads them through its `shuyi-crew.ron`.
- The studio journal's messages and hooks (crew#3730, crew#3731), in
  Shuyi Crew. If Nick makes the messages optional, a ticket is filed in
  Shuyi Crew to match their Scope; nothing here waits on it.
- Deleting a tool's code in this PR: the follow-up does it.

**From 3571 (done):** read the 50 PRs' concurrent pairs, their
replayed conflicts and the backtest of `tickets conflicts` from `cargo
xtask conflict-report --since 2026-12-04 --json`. It replays from the
PRs' own heads, as step 4 does, and counts a conflict only in a file
both PRs' squash commits change (A's head also holds the `main` it
merged).

**From 3513 (done):** when this ticket's edits shrink the `work-ticket`
skill, lower its cap in `tools/context-budget.ron` to the skill's new
size times 1.05, rounded up to the next 100, and the `total` to the
capped files' sizes together times 1.05, rounded up once (`cargo xtask
check-context` prints both, and fails the PR otherwise).

A report, skill edits and follow-up tickets; no code. It has no size
estimate (a `research` ticket).

## Implementation steps

1. **The PRs.** List the first 50 PRs merged after #830, with each PR's
   number, title, ticket id (from `[NNNN]`), `createdAt`, `mergedAt`,
   merge commit and body:

   ```powershell
   gh pr list --state merged --base main --search "merged:>2026-12-04T18:00:00Z" --limit 1000 --json number,title,createdAt,mergedAt,mergeCommit,body
   ```

   Check that it returned fewer than 1,000 PRs, so the list is complete
   (if not, narrow the search's upper bound, `merged:2026-12-04T18:00:00Z..<date>`,
   until it does). Then sort all of them by `mergedAt` and keep the
   first 50. Write their numbers in the report, so a later run takes the
   same 50 by number, not by search.
2. **The messages.** For each PR, read its body's `Coordinated:` lines
   and its ticket's completion notes, and put each in one class:
   - no peers, or unreachable;
   - told, no overlap;
   - overlap, order only (one lands first, or both keep adjacent lines);
   - overlap, plan changed (one side changed what it built or where);
   - duplicated work found (both planned the same piece, one dropped it).

   A *plan changed* or *duplicated work* line counts as **avoided** only
   with evidence of what it avoided, written in the report beside it:
   - **a conflict:** the changing side's head from before the change
     (its branch's commit before the message, or the force push's
     `beforeCommit` as in step 4), replayed against the other PR's head
     with step 4's `git merge-tree`, conflicts;
   - **a duplicate:** the same piece (a function, type, file or registry
     row, by name) is in both tickets' steps, or in both branches'
     diffs before the change, and only one PR merged it.

   Without that evidence, the line is *plan changed, unproven*: it is
   reported, and no verdict counts it.

   Count the messages sent and their answers (`me too`, `tell me`,
   `concern`) from the sessions' own record. In the Claude desktop app,
   search the session transcripts for `[shuyi-intent]` over the 50 PRs'
   dates. In a harness that can't, write "messages: not counted" and
   count only the PR lines. Never estimate a count you didn't read.
3. **Reservations and the ADR bot.** Over the 50 PRs:
   - two PRs on one ticket or ADR number on `main`
     (`cargo xtask check-docs`'s duplicate check, run on each merge
     commit, or `git log` of renumber commits);
   - the ADR index workflow's runs and failures
     (`gh run list --workflow adr-index.yml --json conclusion,createdAt,updatedAt`);
   - the lint's refusals of an unreserved number in the PRs' CI runs.
4. **Conflicts.** The concurrent pairs are pairs of the 50 whose open
   windows overlap. Replay each pair from the PRs' own heads, never
   from their squash commits on `main`. A squash commit holds the
   branch after it merged `main` and resolved the other PR's lines, so
   a replay of it can show no conflict where there was one. For a pair
   where A merged first:
   - fetch both heads: `git fetch origin refs/pull/<A>/head
     refs/pull/<B>/head` (GitHub keeps them after the branch is
     deleted);
   - B0 is B's newest commit that doesn't yet hold A's squash commit:
     walk `git rev-list --first-parent <B's head>`, and take the first
     commit `c` for which `git merge-base --is-ancestor <A's squash
     commit> c` fails. A0 is A's head;
   - **a B rebased onto A.** If B was rebased onto `main` after A's
     squash commit, every commit of B holds it. The walk then falls off
     B's own commits, and B0 holds none of B's changes. Detect it: the
     walk's B0 is already in `main`'s history
     (`git merge-base --is-ancestor B0 <A's squash commit>` succeeds),
     or no commit of the walk qualifies. Then recover B's head from
     before the rebase, from the PR's force pushes:
     `gh api graphql -f query='{ repository(owner:"ibasho-corp", name:"shuyi-engine") { pullRequest(number: <B>) { timelineItems(itemTypes: HEAD_REF_FORCE_PUSHED_EVENT, last: 50) { nodes { ... on HeadRefForcePushedEvent { beforeCommit { oid } } } } } } }'`.
     Take the newest `beforeCommit` that `git fetch origin <oid>` can
     fetch and that doesn't hold A's squash commit, then walk it as
     above;
   - **unreplayable.** If no such head exists or none can be fetched
     (B was never pushed before its rebase, or GitHub dropped the
     commit), mark the pair `unreplayable` with the reason. It is
     counted apart in the report, never as a clean pair, and no
     verdict's numbers include it;
   - `git merge-tree --write-tree --merge-base=$(git merge-base A0 B0)
     A0 B0`. A non-zero exit and its `CONFLICT` lines are a conflict.

   (Or use 3571's report, as the context says.) Then compare with the
   messages:
   - a pair that conflicts and that no message named is a miss;
   - a pair a message named whose plan changed is a conflict avoided.

   For `tickets conflicts`, count two things, each with how many of its
   pairs conflicted: the pairs it said `apart`, and those it marked
   `trusted`, the only ones the `work-ticket` skill's §1 switches on.
   Step 6's verdict reads the trusted count, the raw one beside it.
   Count over the pairs whose two PRs are
   both among the 50 recorded in step 1: run it on each such pair's two
   tickets in a scratch clone at the earlier-opened PR's parent commit,
   with that clone's `origin/main` set to the same commit (`footprint`
   reads its co-change history from `origin/main`), so it reads the
   tickets and the repository as they stood when the work started, as
   the messages did. A PR's parent commit is the first parent of its
   first commit of its own. When one of the two tickets isn't there yet
   at the earlier PR's parent, run the pair at the later PR's parent,
   and count it. When neither holds both tickets (each came in with its
   own PR), the pair isn't runnable and is left out of the count. The
   report names each pair of either kind. 3571's
   `backtest` totals cover every PR merged in its window, not only those
   50, and read the tickets after the work, so they don't stand in for
   this count.
5. **Costs.**
   - Lines: `git log --numstat <first>^..<last> --` the files of the
     Context's table, and the PRs among the 50 that changed them.
   - CI minutes: for each PR's last CI run, the time of the `tickets`
     job's *Run ticket lint* step (its steps' `started_at` and
     `completed_at` in `gh api
     repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs`), plus the
     ADR index workflow's minutes.
   - Red `main`: the runs of CI on `main` whose failing step is one of
     these tools' checks, each with its run id.
   - Reading: the bytes of `work-ticket`'s sections that ask for the
     tools, times the number of tickets worked.
6. **The rule**, written at the top of the report before any number:
   - the messages **pay** when they avoided at least 3 conflicts or
     duplicated pieces in the 50 PRs: step 2's *plan changed* and
     *duplicated work* lines with their evidence, never the unproven
     ones;
   - `tickets conflicts` and footprints **pay** when they hold apart at
     least half of the conflicting pairs while holding apart at most one
     pair in five;
   - `doubt` **pays** when at least half its lines hold (its count on
     `main` the day the report is written);
   - reservations and the ADR bot **pay** when they caused no red
     `main` and no PR among the 50 was blocked by them for more than one
     CI round; they already stopped a real incident (#773).

   A tool that doesn't pay becomes **advisory**: its step in
   `work-ticket` becomes one optional line, and nothing fails without
   it. It is **cut** when it is also unused: no PR among the 50 cites it.
   A citation is the tool's command, or a line of its output, in a PR's
   body or in its ticket's completion notes (for the messages: a
   `Coordinated:` line naming an overlap). Count the citations with
   `rg` over the bodies of step 1 and the done tickets of the 50,
   searching for each tool's command name (`next-id`, `tickets
   footprint`, `tickets conflicts`, `conflict-report`, `tickets doubt`,
   `tickets peers`),
   and write the counts in the report. Messages that don't pay go to Nick (*Nick input*) with the
   recommendation.
7. **Apply.** Edit the `work-ticket` skill for each advisory verdict.
   Its bytes go down, and the completion notes give the before and after.
   Write a follow-up ticket per cut tool, and record Nick's answer if he
   was asked.

## Acceptance criteria

- [ ] `docs/research/3914-coordination-tools.md` covers exactly 50 PRs
      merged after #830, named by number: the first 50 by `mergedAt` of
      a list shown complete (fewer results than its limit).
- [ ] Each conflict or duplicate counted as avoided has its evidence
      beside it (a replay that conflicts, or the piece named in both
      tickets or branches). The others are listed as unproven and count
      in no verdict.
- [ ] Each cut verdict gives the tool's citation count over the 50 PRs
      (zero) and the search that found it.
- [ ] For each tool of the Context, it gives what it returned and what
      it cost, each number with the command that produced it.
- [ ] The rule of step 6 is written before the numbers, and each
      verdict quotes the line of the rule it follows.
- [ ] Every overlap a `Coordinated:` line names is classified, and every
      replayed conflict is either matched to a message or listed as a
      miss.
- [ ] Every pair is replayed from the PRs' own heads, a rebased B from
      its head before the rebase. A pair whose head can't be recovered
      is listed `unreplayable` with its reason, and no number of a
      verdict counts it as clean.
- [ ] The messages' count is read, never estimated: from the sessions'
      record, or marked "not counted".
- [ ] Each advisory verdict changes the `work-ticket` skill, and the
      skill's bytes don't grow overall.
- [ ] Each cut verdict has its follow-up ticket in `tickets/open/`.
- [ ] The conflict report and its weekly job have a verdict, citing
      `tools/conflict-precision.ron`. 3569 and 3572 are each retired,
      rescoped or kept, with the reason.
- [ ] If the messages don't pay, Nick's answer is in
      `docs/decisions.md`, and a Shuyi Crew ticket asks crew#3730's and
      crew#3731's Scope to match it.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (the repository's own process).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None in code: no code changes. The report's commands are its tests: a
  later session that runs them on the same 50 PRs gets the same numbers,
  except the message counts read from the sessions' record.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
