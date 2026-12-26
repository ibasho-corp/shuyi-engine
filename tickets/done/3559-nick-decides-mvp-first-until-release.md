---
id: "3559"
title: "Nick decides what sessions work on until the first release: MVP tickets first or only, and whether the outside review's docs and lines tickets join the MVP"
type: decision
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-14
---

# 3559 — Nick decides what sessions work on until the first release

## Context

On 2026-11-05 Nick made the first release (2005) the public launch: it
comes after every other ticket of phase 2 (`docs/ROADMAP.md`,
`docs/decisions.md`). An outside review of the repository on
2026-11-28 (by a Claude session that read the code, docs and history
and built nothing) named the release as the project's biggest unknown:
"whether one owner plus agents can stay focused enough to ship a first
release." It noted the open work beyond the MVP (recipient watermarks,
publishing to Steam, GOG and Epic, DOOM, Bad Apple, Bevy parity) while
real-time movement, physics and 3D are parked.

What the tickets show (counted 2026-11-28 on `origin/main`, `049b8cf6`):

- **17 open MVP tickets.** 14 are ready now (status `todo`, every
  blocker done): 2020, 2035, 2409, 2786, 2842, 2843, 3442, 3458, 3459,
  3461, 3511, 3512, 3518 and 3520. 2847 waits on 3529 (a decision of
  Nick's), 3551 on `game#1426`, and 2005 on 14 of the others (all but 3458 and 3461).
- **Done tickets by milestone.** 14–20 November: 35 MVP, 44 others.
  21–28 November: 24 MVP, 98 others (81 `After MVP`, 10 `Engine:
  networking`, 7 more). The MVP's share fell from about 44% to about
  20%, while MVP tickets were ready all week.
- **The work the review named isn't in the MVP.** DOOM (2780–2784)
  and Bad Apple (2779) are `Engine: demos`; Steam, GOG and Epic
  publishing (3321–3323), the store watch (3301) and the blind
  benchmark (3432) are `After MVP`; the A/B against Bevy (2562) is
  `Engine: real time`. So the question is not what the MVP holds but
  what sessions pick while it is open. `tickets/README.md`, *Picking
  the next ticket*, says only "Prefer the order in `docs/ROADMAP.md`".
- **What this doesn't ask.** What 1.0 is for (3525), the community
  files and the project's legal stance (3529), and platform and service
  scope (3527) are asked there. 3525's answers (2026-12-01) added
  2139, 2231, 2359 and 3282 to the MVP, which moves 2005 later.

The same review gave four tickets: 2873 (contract.md's operations
table as one-line rows), 3558 (a cap on table cells), 2921 (where
Snake's lines go) and 3464 (a cap on the eval references' lines). They
are `After MVP` until Nick says otherwise (question 2).

## Nick input

**Decision:** two questions, asked with the `ask-nick` skill, in plain
words as below. Neither is technical.

1. **Until the first release ships, what may a session start?**
   - **A. MVP only:** like a feature freeze before a release (Python's
     beta period, Rust's beta channel). A session starts an MVP ticket,
     a bug, a bot's or Sonar's batch, or a request from the game, and
     nothing else. Other tickets can still be written. Costs: every
     other chain stops until 2005 ships. At last week's 24 MVP tickets,
     the 14 ready ones are under a week's work, but 2847 and 3551 wait
     on a decision and the game.
   - **B. MVP first:** a session starts a non-MVP ticket only when no
     MVP ticket is ready (or every ready one is already in progress in
     another session). Today that means MVP only; it loosens by itself
     as MVP tickets wait on Nick or the game.
   - **C. As now:** sessions prefer the roadmap's order, and pick
     freely.
   - **My recommendation:** B. It keeps the 2026-11-05 rule (the
     release first) without idling sessions when the MVP's last tickets
     are blocked on a decision or on the game.
   - **Or describe your own.**
2. **Do the outside review's tickets join the MVP?**
   - **A. 2873 only:** contract.md is the first thing an agent outside
     the project reads after launch, so its operations table is
     readable at launch. About one PR. 3558, 2921 and 3464 stay `After
     MVP`.
   - **B. All four:** the docs cap and the line cap ship with the
     release too. About four PRs, and 2921 may write more tickets.
   - **C. None:** all four stay `After MVP`.
   - **My recommendation:** A. It fixes the cost every outside agent
     pays at launch, and adds one PR to the release.
   - **Or describe your own.**

## Scope

**In:**
- Ask the two questions; record the answers in `docs/decisions.md`
  (the `ask-nick` skill: his words verbatim, then the rule).
- Question 1, A or B: say the rule in `tickets/README.md` (*Picking the
  next ticket*), the `work-ticket` skill's step that picks a ticket,
  and `docs/ROADMAP.md`'s phase 2. Write a follow-up ticket for a check
  that enforces it (for example, CI's ticket check warning on a `[NNNN]`
  PR for a non-MVP ticket while an MVP ticket is ready), in the same
  PR.
- Question 2: set the chosen tickets' `milestone: MVP`, add them to
  2005's `blocked_by`, and name them in `docs/ROADMAP.md`'s phase 2.

**Out (do not do):**
- Questions 3525, 3527 and 3529 ask.
- Parking or dropping any ticket beyond what an answer says.
- Building the enforcement check (its follow-up ticket).

## Implementation steps

1. Recount the numbers in *Context* on the day, and update any that
   moved.
2. Ask question 1, then question 2.
3. Record the answers and make the edits above, in one ticket-only PR
   (`Ticket 3559: …`).

## Acceptance criteria

- [x] `docs/decisions.md` has both answers, dated, verbatim, with the
      rule each sets.
- [ ] ~~For 1A or 1B: `tickets/README.md`, the `work-ticket` skill and
      `docs/ROADMAP.md` say the rule, and the follow-up ticket for its
      check exists.~~ (not done: dropped, the answer is C, so no rule
      changes)
- [ ] ~~For question 2: each chosen ticket has `milestone: MVP` and is in
      2005's `blocked_by`.~~ (not done: dropped, the answer is C, so none
      joins)
- [x] `cargo xtask ticket-lint` passes.

## Tests required

- None: a decision ticket.

## Completion notes

Closed from the retro of PRs #838–#941 (2026-12-14), in its ticket-only
PR. Nick's answers, verbatim, are in `docs/decisions.md`, *2026-12-14:
the default sound waits for the game, sessions pick as before, and
follow-ups join the release on their own*.

- **Question 1, C (as now):** the decision of 2026-11-28 (*Nick picks
  the tickets*: "I will work on whatever I like") already answered it,
  and Nick agreed it closes this ticket. No skill, README or roadmap
  rule changes, and no check is written.
- **Question 2, C (none):** 2873 and 2921 were done before the question
  was asked. 3558 and 3464 stay `After MVP`: "they arent very mvp
  feeling to me".
- **Not asked in the ticket's words.** The retro put both questions to
  Nick in chat as part of its findings, not through `ask-nick`'s
  question form. The numbers in *Context* (11-28) were not recounted:
  the retro of #838–#941 counted the window instead (11 of 93 PRs were
  MVP tickets).

Follow-ups: none
