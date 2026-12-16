---
id: "3585"
title: CodeRabbit stays on its free plan and reviews only PRs that add an ADR and change code, on request
type: research
milestone: After MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3584"]
nick_input: decision
completed: 2026-12-15
---

# 3585 — CodeRabbit stays on its free plan and reviews only PRs that add an ADR and change code, on request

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

- [ ] ~~The counts are in the completion notes, with the PR numbers they
      came from.~~ (not done: dropped, Nick decided on 2026-12-15 on the
      end of the paid trial and the free plan's limit, before the counts)
- [x] Nick's answer is in `docs/decisions.md`.
- [x] `.coderabbit.yaml` and ADR-0174 match his answer (tuned, kept, or
      removed and superseded).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None: a count and a decision.

## Completion notes

Nick decided before the trial's three weeks were up: on 2026-12-15
CodeRabbit's paid trial ended and the free open-source plan left one
review an hour, with reviews only on request (the repository has 0
stars). Shown the paid plans, a Claude review in CI and removal, he
kept CodeRabbit on the free plan "w a strict rule": big changes get a
review, bug fixes don't (`docs/decisions.md`, *2026-12-15*,
`D-2026-12-15.1` to `.3`).

What changed:

- **ADR-0233** amends ADR-0174 §1 and §4: a PR gets a CodeRabbit review
  if and only if it adds a file under `docs/adr/` and changes one under
  `crates/`, `templates/` or `examples/`, asked for once with
  `@coderabbitai review` after its last planned push; never `resume`,
  never again after a fix push. Over 2026-11-15 to 2026-12-15 that
  picks 98 of 553 merged PRs, about 23 a week (109 with ADRs of process
  alone, which Nick asked to leave out), against feature
  tickets' 194 and 600+ counted lines' 278.
- **`.coderabbit.yaml`**: `reviews.auto_review.enabled: false`, so the
  rule holds past 10 stars and on a paid plan; the header says why.
- **work-ticket §6** says when to ask; **`AGENTS.md` rule 6** names
  ADR-0233.
- **`docs/decisions.md`**: the 2026-12-15 part; `D-2026-11-29.1` and
  `.2` end with **Revised by**.

Deviations:

- The counts of the trial (the In's first two bullets and steps 1–3)
  were not made: Nick's decision came first and didn't rest on them.
- The ticket said to start on or after 2026-12-20; the trial ended early
  with the paid plan.
- Nothing was removed, so the app's uninstall (the Out's last line)
  didn't arise.

Notes for Nick: the CodeRabbit app stays installed; nothing to click.
Shuyi Crew's own rule (PRs of 3,000 lines or more, as it has no ADRs) is
its repository's to write.

Book: none, no public API changed.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 3775 (#1000 edits only work-ticket's *A Crew pin PR* section, this ticket only §6's CodeRabbit bullet; whichever lands second merges main; 3775 has ADR-0232, this one ADR-0233)
Follow-ups: none
