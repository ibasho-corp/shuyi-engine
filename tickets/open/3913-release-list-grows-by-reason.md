---
id: "3913"
title: "Only Nick's decision or a follow-up of a listed ticket adds to 2005's `blocked_by`: each open blocker carries a `release:` reason the ticket lint checks"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3913 — Only Nick's decision or a follow-up of a listed ticket adds to 2005's `blocked_by`

## Context

**When it is worth doing.** The ticket lint reads nothing about the
release's blockers when 2005 is in `tickets/done/` (`check_blockers`,
`crates/xtask/src/tickets/release.rs:73`). If 0.1.0 is out when this is
picked up, close it with no work.

The retro of PRs #720–#830 (2026-12-04) found that the first release's
list grew faster than it drained: 2005's `blocked_by` went from 92 to 110
ids in that window, and about 10 of the 18 were choices made by the
session at hand. 2099's lint steers that way. Its error for an open `MVP`
ticket the list doesn't name says "add it to 2005's `blocked_by`, or give
it the milestone it really has" (`release.rs:88`), and nothing asks why a
ticket joins.

**Nick's rule** (`D-2026-12-14.3`): a split or a follow-up of a ticket
already in 2005's `blocked_by` may join it without asking. Any other
ticket joins only by his decision. `D-2026-12-16.5` keeps the rule and
says this ticket goes on as written for the tickets still open.

**What is left to guard, on 2026-12-22:** two open blockers, 4247 and
4249. Each says "Split out of 2005" in its Context. Every other id
`D-2026-12-16.4` kept is done. So this ticket keeps Nick's rule and checks
it in a smaller way than it first planned.

**Decisions have ids now** (3917, done), so a reason names a rule, not a
date.

**A mention is not a selection.** `D-2026-12-16.4` names 3907 beside
"2005's `blocked_by`", in the sentence that takes it off the list. A test
that only looked for the id near `2005` would read it as Nick's choice.
Two sentences do select: the one in that same rule that starts "2005 waits
for" and lists 2359, and "3079 is unparked and joins 2005's `blocked_by`"
in `D-2026-12-21.2`.

Amended 2026-12-22 (audit): the date form, the `git blame` of a decision's
lines, the rewriting of old decisions and the question to Nick are gone,
and a split of 2005 itself is a reason.

## Nick input

None. The question this ticket held was about 3529, 3560, 3563 and 3583;
`D-2026-12-16.4` settled them. The PR's body tells Nick that his rule is
unchanged and that the check is smaller than the one he was told of: what
it doesn't catch is under *Scope*.

## Scope

**In:**
- **A frontmatter field, `release:`,** required on every open ticket that
  2005's `blocked_by` names, in one of three forms:
  - `release: D-YYYY-MM-DD.N`: that rule of `docs/decisions.md` has a
    sentence that holds the ticket's id and says `2005 waits for` or
    `joins 2005's`. An id elsewhere in the rule doesn't count;
  - `release: follow-up of NNNN`: NNNN is in 2005's `blocked_by`, and the
    ticket's Context says `follow-up of NNNN` or `split out of NNNN` (any
    case). If NNNN is open, its own reason must hold too, so two new
    tickets can't vouch for each other;
  - `release: split of 2005`: the ticket's Context says it was split out
    of 2005. Its work was the release's already, so it adds none.
- **The lint's errors** (`release.rs`, beside `check_blockers`), each with
  the file and the fix: a blocker with no `release:`; a `release:` in no
  form; one whose claim doesn't hold (for a decision that names the id
  without selecting it, "named, not selected"); a `release:` on an open
  ticket 2005 doesn't name.
- **2099's first message, reworded** so that the milestone comes first:
  "an open `MVP` ticket that 2005's `blocked_by` doesn't name: give it the
  milestone it really has (most tickets: `After MVP`); only a decision of
  Nick's, or a follow-up of a ticket 2005 names, adds it to 2005's
  `blocked_by`, with its `release:` reason". The second message (a
  blocker's blocker of another milestone) gets the same order.
- The `release:` line on each open blocker of the day (4247 and 4249 on
  2026-12-22: `split of 2005`).
- **Docs:** one line in `tickets/README.md`'s frontmatter block, and the
  `write-ticket` skill's *An `MVP` ticket goes in 2005's `blocked_by`*
  rewritten in place, no larger.

**What it doesn't catch, on purpose:**
- `split of 2005` and `follow-up of` rest on the ticket's own words, which
  any session can write. The lint makes the session claim a reason where a
  reader sees it. `D-2026-12-14.3` speaks of splits of tickets in the
  list, and a split of 2005 itself is this ticket's reading of it.
- A work PR that adds a selecting sentence to one of Nick's rules (#817
  once changed a decision's text). It shows in that PR's diff of
  `docs/decisions.md`.

**Out (do not do):**
- Ranking tracks or deciding what sessions pick before the release.
- Capping the backlog, or the number of tickets in the release.
- The roadmap's *Left before the release* block and its done marks.
- Done tickets: a `release:` line on one is never read.

**Estimated size:** about 400 lines (code 150, tests 200, docs 50),
estimated from the steps.

## Implementation steps

1. `crates/xtask/src/tickets.rs`: `TicketFields` gains
   `release: Option<String>` (`scalar_string(map, "release")`).
2. `crates/xtask/src/decisions.rs`: `Rule` holds a summary and no text;
   give it its whole text (`push_rule` already joins it, as `whole`).
3. `release.rs`: `enum Reason { Decision(String), FollowUp(String),
   SplitOfRelease }`, `parse_reason`, and `selects(rule_text, id)`, which
   reads the rule a sentence at a time (a `.`, then a space or the end).
4. `check_reasons(tickets, decisions) -> Vec<String>`, called beside
   `check_blockers`, with the errors above. A follow-up's chain is walked
   through open tickets, and a cycle fails.
5. Reword 2099's two messages, and the tests that match them.
6. The `release:` lines, `tickets/README.md` and the skill.

## Acceptance criteria

- [ ] An open ticket in 2005's `blocked_by` with no `release:` fails the
      lint, naming the file and the three forms.
- [ ] With the text of `D-2026-12-16.4` as the fixture, the reason passes
      for 2359 and fails for 3907 with "named, not selected". With
      `D-2026-12-21.2`'s, it passes for 3079.
- [ ] `follow-up of NNNN` passes when NNNN is a done ticket on the list
      and the Context names it. It fails when NNNN isn't on the list, is
      the ticket itself, or when two open tickets name each other.
- [ ] `split of 2005` fails on a ticket whose Context doesn't say so.
- [ ] A `release:` on an open ticket 2005 doesn't name fails as stale.
- [ ] With 2005 done, no reason is read (test).
- [ ] 2099's error for an open `MVP` ticket outside the list offers
      the milestone first, then the two reasons.
- [ ] The ticket lint passes on the repository, and the `write-ticket`
      skill is no larger in bytes than before.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (the repository's own process).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`release.rs`): `parse_reason` on the three forms, a bad id and
  free text; `selects` on the two rules above and on a sentence wrapped
  over two lines; `check_reasons` for each error from a small set of fake
  tickets, and for a set that passes.
- Integration: the lint passes on the repository after step 6.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
