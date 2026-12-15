---
id: "3585"
title: Judge the CodeRabbit trial and keep, tune or remove it
type: research
milestone: After MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3584"]
nick_input: decision
completed:
---

# 3585 — Judge the CodeRabbit trial and keep, tune or remove it

## Context

Ticket 3584 set CodeRabbit to review every PR as a trial
([ADR-0174](../../docs/adr/0174-coderabbit-reviews-every-pr-as-advice.md),
[`docs/decisions.md`](../../docs/decisions.md), *2026-11-29*). Its
comments are advice, and under Auto-fix each review wakes a session, so it
earns its place only if enough of them find something real. Start this
ticket on or after 2026-12-20, three weeks after 3584 merged.

## Nick input

**Decision:** keep, tune or remove CodeRabbit, given the numbers this
ticket reports (asked with the `ask-nick` skill, in product words: does
it find enough real problems to be worth the extra agent turns).

## Scope

**In:**
- Count, over the PRs merged since 3584: CodeRabbit's inline comments;
  those followed by a fix commit on the branch; those answered as wrong;
  those that became a ticket. List the fixes worth naming (a real bug,
  a wrong ticket claim).
- Count the agent turns its reviews woke, the cost under Auto-fix. A
  PR has one session, and Auto-fix wakes it once per CodeRabbit review
  (its summary, `pulls/<n>/reviews`), so a turn is a review followed by
  a reply or a commit from that session. Several comments of one review
  answered together are one turn: one Auto-fix event, as on #714. If
  a review is seen waking more than one turn, count each, and say so.
  Also give the PRs that had a turn at all.
  The replies carry the line `Addressed by [Claude Code]`, which is the
  evidence; name the reviews and replies in the notes.
- Recommend keep, tune (which settings in `.coderabbit.yaml`, and why)
  or remove, and ask Nick.
- Carry out his answer: tune the file, or delete it with the rules
  ADR-0174 added (a new ADR superseding it), and record the decision.
  On removal, first ask Nick to uninstall the GitHub App and wait for
  him to confirm it: without the file, the app reviews at its defaults,
  which edit PR bodies and reply in threads.

**Out (do not do):**
- No change to CI's gates.
- Uninstalling the GitHub App is Nick's click, not the agent's.

## Implementation steps

1. List the PRs: `gh pr list --state merged --search "merged:>=<3584's mergedAt, as 2026-11-29T18:04:00Z>" --limit 1000 --json number,title,mergedAt`.
   Take the timestamp from `gh pr view 714 --json mergedAt` (3584's PR),
   not the day: a PR merged earlier that day is not in the trial.
   If it returns 1,000, the list was cut: split the date range and list
   each part.
2. For each, read CodeRabbit's review comments, every page
   (`gh api --paginate repos/ibasho-corp/shuyi-engine/pulls/<n>/comments --jq '.[] | select(.user.login=="coderabbitai[bot]")'`)
   and the replies and commits after them.
3. Tabulate the counts above, turns included, as a table in the completion notes.
4. Recommend, ask Nick (`ask-nick`), carry out his answer.

## Acceptance criteria

- [ ] The counts are in the completion notes, with the PR numbers they
      came from.
- [ ] Nick's answer is in `docs/decisions.md`.
- [ ] `.coderabbit.yaml` and ADR-0174 match his answer (tuned, kept, or
      removed and superseded).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None: a count and a decision.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
