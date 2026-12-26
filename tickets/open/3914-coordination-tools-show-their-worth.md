---
id: "3914"
title: "Research: the coordination tools show their worth over the 50 PRs after #830 (messages sent and what they cost, overlaps caught, conflicts avoided, lines and CI minutes spent), and each one that doesn't pay becomes advisory or is cut"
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
| `tickets doubt` | 3570, #806; 3596, #810 | `doubt.rs` 963 and its tests 566 |
| Sessions tell each other (`[shuyi-intent]`) | 3729, #791; 3754, #827 | `peers.rs` 720 and its tests 685; `work-ticket` §2 *Tell the other sessions*, 3,932 bytes |

The conflict predictor isn't judged here. `tickets conflicts`, its learned
weights, the report that measures them and its weekly job went to 4253 on
2026-12-21, on the report's own numbers. `tickets footprint` stays: Shuyi
Crew and `adrs-for` read it.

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
  merge conflict that a message prevented, and nothing measures the
  messages.

**What the messages cost** (the audit of 2026-12-21, 170 main sessions from
2026-12-13 to 12-21, tokens at list price):

- 964 of the 1,176 turns that received messages started or joined took at
  most three requests, with no edit and no commit. They cost $161 of the
  sessions' $2,278, about 7%.
- 536 messages reached a session that had been idle for over 90 seconds,
  and 24 of those had to load an expired context again ($53).
- Sending took 1,544 calls and about 3 hours of tool time.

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
2026-12-02 rule), or only when `tickets conflicts` shows that the two share
something, or by a note the other session reads at its next turn instead of
being woken, or only when you ask? Recommend what the numbers support. The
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
- The messages' cost is set against what they avoided, in tokens and in
  tool time: the numbers of the Context, counted again over the 50 PRs'
  dates if the transcripts are still there.
- **Either order with 4253:** if 4253 is done, nothing to do; if not,
  nothing to do (4253 removes the predictor on its own numbers, and no
  step here runs it).

**Out (do not do):**
- `tickets conflicts`, its weights and its report (4253).
- Changing what a tool computes.
- Moving the commands out of `xtask`: that plan was retired by 3758,
  and Shuyi Crew reads them through its `shuyi-crew.ron`.
- The studio journal's messages and hooks (crew#3730, crew#3731), in
  Shuyi Crew. If Nick makes the messages optional, a ticket is filed in
  Shuyi Crew to match their Scope; nothing here waits on it.
- Deleting a tool's code in this PR: the follow-up does it.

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

   Then compare with the messages:
   - a pair that conflicts and that no message named is a miss;
   - a pair a message named whose plan changed is a conflict avoided.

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
   searching for each tool's command name (`next-id`, `tickets doubt`,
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
- [ ] The report sets the messages' cost beside what they avoided.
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
