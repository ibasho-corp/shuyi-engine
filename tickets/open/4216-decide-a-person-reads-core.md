---
id: "4216"
title: "Nick decides whether a person reads shuyi-core, and what the first release says about how its code is checked"
type: decision
milestone: After MVP
tier: 1
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 4216 — Nick decides whether a person reads shuyi-core, and what the first release says about how its code is checked

## Context

An outside review of the engine (2026-12-16, a code read with no build)
named its main risk for anyone who adopts it as "a growing codebase
that no human reviews", and advised putting "a person on reviewing the
~30k-line core before more is built on it". Checked at `91ee7e46e`:

- **Size.** The repository tracks 603,902 lines of Rust
  (`git ls-files '*.rs'`), all added since its first commit on
  2026-10-14. The code carved from the game came in with its history
  (`docs/carve.md`). `crates/core` (`shuyi-core`) has 29,798 of those
  lines: 16,172 of code and 13,626 in test files. Its largest module is
  the bots (4,800 lines, behind the `bots` feature), then story
  (1,346), paths (908) and fixed-point numbers (904).
- **Who writes it.** 924 of the 1,002 commits carry a `Co-Authored-By:`
  trailer naming a Claude model. Most of the other 78 are the index
  bot's (49) and Dependabot's (19).
- **Who reviews it.** No person (`AGENTS.md`, rule 6: "Tests are the
  review"). The one review agent, CodeRabbit, now reviews only a PR
  that adds an ADR and changes code, and only on request
  (`D-2026-12-15.2`).
- **What has been read.** Agents have read across the whole tree, each
  time with one prompt or one window of PRs. The `retro` skill reads
  windows of merged PRs. The sweep in `0ee43023a` (30 agents) filed 110
  tickets, and 18 of them name `crates/core` paths. One is 2191, which
  found that a loaded `SimRng { state: 0, inc: 0 }` returns 0 forever.
  Nobody, person or agent, has read one crate start to end and judged
  it as a whole.
- **What the machines don't yet say.** The weekly full mutation run has
  never finished: its last six scheduled runs, from 2026-11-02 to
  2026-12-15, failed or were cancelled. 3553 (After MVP) fixes it. The
  per-PR mutation check of changed code does run.
- **What the release says about any of this:** nothing yet. 2861's page
  (*How it is built*) waits for 2859's launch decisions, and both are
  After MVP. The README doesn't say how the code is made.

The legal side (who owns agent-written code, and a policy for it) is
3529's question 2, which is separate. Ask both in one `ask-nick`
session if both are open.

These are Nick's because each one is money, who takes part in the
project, what the first release waits for (decision of 2026-12-14:
apart from follow-ups of listed tickets, only Nick adds to 2005's
list), or what the project says in public.

**What a person's read costs, roughly.** A careful code review goes at
about 200 to 400 lines an hour. The core's 16,172 lines of code would
take one reviewer about 40 to 80 hours, with the tests skimmed. The
price is a quote Nick gets himself. Under `D-2026-12-15.3` it is a flat
or fixed price, never by usage.

2927 (agents, no money) prepares for
either answer. It files what a whole read finds, and writes a brief so
that a person's hours go to judgment rather than to finding their way
around.

**Filed After MVP.** Apart from follow-ups of listed tickets, only
Nick adds to 2005's list (decision of 2026-12-14), so this ticket is
filed After MVP. Its Q1 and Q3 say whether anything joins the
release. Ask it in the same `ask-nick` session as 4215 (the release's
cut) and 3529 (the legal stance) when they are open.

## Nick input

**Decision:** three questions, asked with the `ask-nick` skill, one at
a time, in plain words. None of them is about code.

1. **Should the first release wait for an agent read of the whole core?**
   It costs no money and takes about one session, and it will likely
   file a few tickets.
   - **A. Yes, but only the findings that change what games call join
     the release.** The rest come after it. This follows *no run of
     breaking versions after the MVP* (2026-11-14). Without this limit,
     the 2026-12-14 rule would add every finding to the release on its
     own, because a follow-up of a listed ticket joins automatically.
     Recommended.
   - **B. Yes, with all its findings.**
   - **C. No.** It runs after the release.
2. **Should a person read shuyi-core, and when?**
   - **A. Yes: after the first release, before the engine leaves 0.x,
     paid at a fixed price.** The first release doesn't wait. Until the
     read is done, the README says no person has read the code.
     Recommended.
   - **B. Yes, before the first release.** The release waits for the
     reviewer's weeks, and it costs money.
   - **C. A volunteer, after the launch.** Their findings come as
     issues, which are open; outside pull requests stay closed
     (2026-11-01). Free, but there is no date and no promise.
   - **D. No.** The README says so.
3. **Should the README say at the first release how the code is made
   and checked, and what hasn't been done yet?** A short section: agents
   write almost all of it, Nick reviews no code, the checks that every
   change passes, and the limits (no person has read it, the full
   mutation run isn't finished, the legal stance).
   - **A. Yes, at the first release** (2889).
     Recommended.
   - **B. No.** It waits for 2861's page after the launch.

## Open questions

- Q1 [product] Does the first release (2005) wait for 2927, with only its findings that break the public API joining the release? | default: yes, only the API-breaking findings join | open
- Q2 [product] Does a person read shuyi-core, and when: before the first release, before the engine leaves 0.x, by a volunteer, or never? | default: yes, paid at a fixed price, after the first release and before 0.x ends | open
- Q3 [product] Does the README say at the first release how the code is made and checked, and what has not been done? | default: yes, at the first release | open

## Scope

**In:**
- Ask the three questions and record each answer in Nick's words in
  `docs/decisions.md`, under one dated heading, with a rule id for each
  rule (`D-YYYY-MM-DD.n`). If any ticket joins the release, write the
  `2005 waits for` sentence naming it (the form 3913 reads).
- Q1: if A or B, set 2927 to
  milestone `MVP` and tier 1, add it to 2005's `blocked_by`, and put
  the limit (A) in its Scope. If C, leave it After MVP.
- Q2: if A or B, write the ticket that tracks the person's read
  (`write-ticket`, block 42, `nick_input: setup`). Its steps: Nick
  hires the reviewer; the reviewer gets the brief from
  2927; their findings are filed as
  tickets; the README section changes when the read is done. Its
  milestone follows the answer. If C, add one line to
  `site/content/community.md` inviting a read of `shuyi-core` through
  issues. If D, nothing else.
- Q3: if A, set 2889 to milestone `MVP`
  and tier 1 and add it to 2005's `blocked_by`. If B, move it to
  `tickets/done/` as not wanted, with a line saying so, and leave 2861
  as it is.
- Settle the three `## Open questions` lines as `settled by nick:` with
  the heading.

**Out (do not do):**
- Hiring, paying or briefing anyone. Nick does that himself.
- The legal stance and the copyright line: 3529.
- Who may send code: 1132 (parked). A reviewer who reports through
  issues sends no code.
- The agent read itself (2927) and the
  README text (2889).

## Implementation steps

1. Check the Context's facts again on the current `main`. Count the
   lines with `git ls-files`, the trailers with `git log
   --format='%(trailers:key=Co-Authored-By,valueonly)'`, and the
   mutation runs with `gh run list --workflow mutants.yml --event
   schedule`. Correct any fact that changed before asking.
2. Ask the three questions with `ask-nick`, in 3529's session if 3529
   is open.
3. Record the answers and their rules in `docs/decisions.md`.
4. Make the ticket changes *Scope* lists for each answer, in this PR.

## Acceptance criteria

- [ ] `docs/decisions.md` has the three answers in Nick's words, each
      with its rule id.
- [ ] The milestones and tiers of 2927
      and 2889, and 2005's `blocked_by`,
      match the answers.
- [ ] If Q2 is A or B, the ticket for the person's read exists and
      names the brief it starts from.
- [ ] The three open questions are settled by Nick.
- [ ] The completion notes have a `Book:` line saying why the book does
      not change.
- [ ] `gates --fast` passes.

## Tests required

- None (a decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
