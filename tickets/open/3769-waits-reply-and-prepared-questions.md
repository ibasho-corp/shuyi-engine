---
id: "3769"
title: "A session that waits on another says so with a waits reply, and a decision or setup ticket's question is prepared before it is asked"
type: feature
milestone: "Engine: studio"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3769 — A waits reply, and a question prepared before it is asked

## Context

Ticket 3758 moved the studio's tickets to Shuyi Crew
(`ibasho-corp/shuyi-crew`, ADR-0210) and carved out of two of them the
parts that are the engine's own skill text, which stays the protocol
whether or not Shuyi Crew is installed (ADR-0210 §5):

- **From crew#3752** (a landing reaches the runs that wait): a session
  that waits for another's PR to land says so in prose today. The
  `work-ticket` skill's §3 answers an incoming `[shuyi-intent]` with
  `me too`, `tell me` or `concern`, and none of them says "I wait for
  yours to land". On 2026-12-03 two sessions said it in prose to the
  3351 session, which went idle; nothing told them when #809 landed
  (crew#3752's Context). The `Waits on: #N` line in the PR body, the
  background `cargo xtask tickets wait`, the wake and the lint's
  missed-wake warning are 3760's, which already plans them; this
  ticket adds only the reply kind that leads to them.
- **From crew#3751** (a ticket that waits on the user): a `decision` or
  `setup` ticket's question is asked as written, with no worker first
  reading the code to check its options and their costs. Nick's decision
  of 2026-12-03 (`docs/decisions.md`, *a ticket that waits on the user
  blocks only what needs its answer*) wants the question asked early and
  kept current; crew#3751 builds the planning and the waiting in Shuyi
  Crew, and leaves to the engine the step its worker follows: prepare
  the question, as the `ask-nick` skill's format already asks, and write
  it down, before asking.

Shuyi Crew's copies name this ticket as `engine#3769` (3758's step 4).

**Either order with 3778:** if 3778 is done, §3's answers go through
Shuyi Crew's journal, and `waits` is sent the same way; if not, nothing
to do (3778 moves `waits` onto the journal with the other answers).

**Either order with 3760:** if 3760 is done, a `waits` reply is followed
by its `Waits on: #N` line and its background `cargo xtask tickets
wait`, and §3's text for `waits` says so; if not, nothing to do (3760
writes the line at a `waits` reply, beside *me too*).

## Nick input

None.

## Scope

**In:**
- **`waits`**, a fourth answer in the `work-ticket` skill's §3
  (*Answering*), beside `me too`, `tell me` and `concern`, and in §2's
  message's `answer:` line:
  `[shuyi-reply] 3912 → 3911: waits: #812 (merges main once it lands)`.
  It says the sender's branch waits for the receiver's PR to land, and
  why. The receiver goes on with its own work; the sender records it as
  a `Coordinated:` line (§3, *The record*), as for an agreement:
  `Coordinated: 3911 (waits for #812, then merges main)`.
- **A wait on a ticket with no PR yet:** the reply names the ticket
  (`waits: 3911`), and the waiter writes the wait down at once, so a
  compaction or a restart doesn't lose it: its `Coordinated:` line, and
  3760's `Waits on: 3911` line in its PR body or, with no PR of its
  own, in its ticket's `## Progress`, which §0 reads again after a
  compaction. Once 3760 is done, it starts 3760's background wait on
  it at once: `wait` finds the ticket's PR by its title, so an idle
  waiter needs no message. The receiver also sends one line when it
  opens its PR, `[shuyi-reply] 3911 → 3912: opened #812`, and the waiter
  rewrites its lines with the number. Until 3760 is done, a waiter looks
  the PR up itself at each of its own steps (`gh pr list --state all
  --limit 1000 --search "[3911] in:title"`, past `gh`'s default of 30
  results), keeping only a PR whose title starts
  with `[3911]` exactly, open or merged (one closed unmerged may be
  replaced).
- **The preparation step**, in the `work-ticket` skill's §0.4 (the
  question pass, *Product questions*): before a ticket waits on Nick
  (`nick_input: decision`, or `setup`), its session prepares what it
  asks. For a `decision`: it reads what the question needs and writes
  each question in the `ask-nick` skill's format (options from real
  projects, their costs, the default, "or describe your own", at most
  three) into the ticket's `## Open questions` lines. For a `setup`: it
  writes the exact steps into the ticket's *Nick input*. It does nothing
  that depends on the answer, writes its `## Progress` line (§3), and
  only then asks. A question asked before it was prepared, and not yet
  answered, is revised in place (its `Q<n>` kept) when the preparation
  finds its options or costs were wrong, and asked again with what
  changed. An answer is final: a question answered before the
  preparation is neither revised nor asked again, and the session
  works from the answer.
- `pwsh -File scripts/sync-agent-skills.ps1` after the edit.

**Out (do not do):**
- The `Waits on: #N` line, `cargo xtask tickets wait`, the wake and the
  lint's missed-wake warning: 3760.
- Anything of Shuyi Crew: the journal's `waits` and `landed` events
  (crew#3752), the planner's two phases of a human item and the
  question inbox (crew#3751). The `work-ticket` skill is the engine's
  development, so a step of it may name Shuyi Crew (ADR-0214 §1): this
  ticket names its journal only when 3778 landed first (the either-order
  clause above).
- A lint check of its own: the `waits` reply is a message between
  sessions, not a file, and 3760's warning reads the line it leads to.

**Estimated size:** about 120 lines (docs 120: two skill sections and
their loaders).

## Implementation steps

1. The `work-ticket` skill's §2 (the message's `answer:` line) and §3
   (*Answering*: `waits`, and its `Coordinated:` line), with the
   example above.
2. §0.4's preparation step for a `decision` or `setup` ticket.
3. `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

## Acceptance criteria

- [ ] §3 lists `waits` beside `me too`, `tell me` and `concern`, with its
      form and its `Coordinated:` line, and §2's `answer:` line names it.
- [ ] §0.4 says a `decision` or `setup` ticket's question is prepared
      (in `ask-nick`'s format, or as setup steps) and written into the
      ticket before its session asks it; that a question already asked
      as written (by a conductor) and still unanswered is revised in
      place by the preparation, keeping its `Q<n>`, while one already
      answered is final and never asked again; and that the preparation
      does nothing that depends on the answer.
- [ ] §3 says a `waits` reply names the other's ticket while it has no
      PR; that the waiter writes the wait into its `Coordinated:` line
      and a `Waits on:` line (its PR body, else its `## Progress`) at
      once; that it starts 3760's background wait if 3760 is done, and
      otherwise looks the PR up at each of its steps, keeping only a
      title that starts with the exact `[NNNN]`; and that the receiver
      sends `opened #N` when it opens its PR, after which the waiter
      writes the number.
- [ ] `cargo xtask check-siblings` passes.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None in code: skill text only. `check-siblings` and the loaders' sync
  check run in `gates --fast`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
