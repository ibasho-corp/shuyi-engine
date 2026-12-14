---
id: "3917"
title: Decisions get ids and topics, a rule a later one replaces says so, and a generated standing-rules page lists the rules in force
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["3516"]
nick_input: none
completed:
---

# 3917 — Decisions get ids and topics, a rule a later one replaces says so, and a generated standing-rules page lists the rules in force

## Context

Split from 3516 at its **Split:** point (steps 7–9 there): 3516 made the
ADRs say what they change and govern, and its PR was past 2,000 counted
lines without the decisions.

Nick's decisions have the problem the ADRs had. `docs/decisions.md` is
about 3,700 lines in dated parts. Each part has his words verbatim and
the rules that follow from them: some parts have one `**Rule:**` line,
most a `**Rules:**` list of bullets, each opening with a bold phrase
("- **The MVP is parity.** …"). No rule has an id, and nothing marks one
as revised (only one line in the file says a rule is superseded). The
`work-ticket` skill tells a session to stop when `decisions.md` doesn't
hold an answer, and the only way to know is to read the whole file.

Builds on 3516 (done): `cargo xtask adrs --write` and its check
(`crates/xtask/src/adrs.rs`, ADR-0205), the generated-block helpers in
`crates/xtask/src/generated.rs`, and the bot on `main` that runs it
(`.github/workflows/adr-index.yml`, ADR-0182).

Shuyi Crew's crew#3705 and crew#3706 read `docs/standing-rules.md` as
the charter (crew#3705 waits on this ticket, as `engine#3917`); nothing
here waits on them.

## Nick input

None. Nick's words in `docs/decisions.md` stay exactly as they are. This
ticket adds ids and links only to the rules (the `**Rule:**` lines and
the `**Rules:**` bullets), which the agent writes.

## Scope

**In:**
- **Decision ids.** Each rule gets an id and topics in a code span after
  its bold lead: ``**Rule:** `D-YYYY-MM-DD.N` (topic, topic) …`` for a
  single rule, and ``- **The MVP is parity.** `D-2026-10-14.1` (scope)
  …`` for a bullet of a `**Rules:**` list. The id is the part's date and
  the rule's number within that day. Topics come from a list at the top
  of the file (about 15: `scope`, `licenses`, `parking`,
  `contributions`, `targets`, `networking` …). A rule a later decision
  replaces whole gets, at its end, `**Revised by:** D-YYYY-MM-DD.N.`
  and leaves the standing-rules page. A rule a later one changes only in
  part (2026-10-20's unparking of the real-time tickets, against
  2026-10-14's parking rule that also covers networking and visual
  scripting) gets `**Narrowed by:** D-YYYY-MM-DD.N.` instead and stays
  on the page, with that link beside it. The headings don't change, so links to
  `docs/decisions.md#2026-11-10-no-prs-or-issues-on-other-projects`
  keep working.
- **`docs/standing-rules.md`**, written by `cargo xtask adrs --write`
  (so by the bot on `main` only, as the ADRs' generated text is): for
  each topic, the rules no later one revises, each a line with its id
  and a link to its part. A page or two. `check-docs` fails it when it
  differs from the base's on a PR, and from what `--write` makes on
  `main`, as 3516's blocks; and fails a duplicate id, a rule without an
  id, an unknown topic, and a `Revised by:` naming an unknown id.
- **The ticket lint** fails a `D-YYYY-MM-DD.N` in a ticket that
  `docs/decisions.md` doesn't hold.
- **The migration**, in this PR: ids and topics on all the rules, and
  `Revised by:` on each rule a later part replaces. Read the file through
  once, oldest first (for example a parked area that a later part
  unparks).
- **The skills and the map.** `ask-nick`: a new part's rule gets its id
  and topics, and a rule it replaces gets `Revised by:`. `work-ticket`
  §0: read `docs/standing-rules.md` first and the decision parts it
  links. The docs map gets a row for `docs/standing-rules.md`
  (generated).

**Out (do not do):**
- Editing Nick's words in `docs/decisions.md`, or any heading there.
- An MCP tool or a search over the decisions: the docs search is 3412's.
- A byte budget on the agents' required reading: 3513's
  `tools/context-budget.ron`, where `docs/decisions.md` is a report-only
  row. **Either order with 3513:** if 3513 is done,
  `docs/standing-rules.md` is required reading (the `work-ticket` change
  above), so add it to `tools/context-budget.ron` as a report row, not
  a capped one: only the bot on `main` writes it, so no PR could keep it
  under a cap. If not, nothing to do (3513's step 2 adds the report row
  when the page exists).
- The short list of ADRs to read first, part 5 of
  `docs/architecture.md`, is 2844's. **Either order with 2844:** if 2844
  is done, the header that `adrs --write` puts on
  `docs/standing-rules.md` links that list, and part 5 links
  `docs/standing-rules.md`; if not, nothing to do (2844 adds the link
  when it lands).

**Estimated size:** about 1,000 lines (code 300, tests 200, docs 100,
hand-written data 400: the ids on about 300 rule lines, counted as
removed and added).

## Implementation steps

1. `crates/xtask/src/decisions.rs` (new): parse `docs/decisions.md`'s
   rules, their ids and topics, the topic list, and `**Revised by:**`.
   A rule is a `**Rule:**` line with its text, each bullet of a
   `**Rules:**` list, each bullet under a bare `**Rule:**` line (as the
   part of 2026-10-14's), and a `**Rules:**` paragraph with no list (as
   lines 1306 and 1343 read today), which is one rule. Every form gets
   its id and topics in the same place, after its bold lead.
2. Add ids and topics to every rule, oldest first, and mark each rule a
   later part replaces.
3. Render `docs/standing-rules.md` in `adrs --write` (beside the ADRs'
   blocks, through `generated.rs`), and check it, the ids, topics and
   `Revised by:` in `check-docs`, with the base guard of
   `adr_index::guard_with`. Add `docs/decisions.md` and
   `crates/xtask/src/decisions.rs` to the paths of
   `.github/workflows/adr-index.yml`, `docs/standing-rules.md` to the
   files it commits, and the page to the docs map. The workflow's "nothing
   to push" test is `git diff --quiet`, which doesn't see an untracked
   file: test with `git status --porcelain -- "${files[@]}"` and
   `git add` the files before the commit, or the first run never
   publishes the page.
4. In `crates/xtask/src/tickets.rs`, fail a ticket that names a
   `D-YYYY-MM-DD.N` that `docs/decisions.md` doesn't hold. Update the
   `ask-nick` and `work-ticket` skills, then run
   `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] Every rule in `docs/decisions.md` (each form step 1 names) has a
      unique id and known topics, and Nick's
      quoted words and the headings are byte-for-byte unchanged (a diff
      of the file adds only ids, topics, `**Revised by:**`,
      `**Narrowed by:**` and the topic list).
- [ ] `docs/standing-rules.md` lists each topic's unrevised rules, the
      bot writes it on `main`, and `check-docs` fails it when stale or
      edited in a PR.
- [ ] A ticket naming an unknown `D-…` id fails `cargo xtask ticket-lint`.
- [ ] The `ask-nick` and `work-ticket` skills say the new steps, and
      `scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (decisions): a rule's id and topics parsed; a duplicate id, an
  unknown topic and a `Revised by:` or `Narrowed by:` to a missing id
  each found; a revised rule left out of `standing-rules.md`, and a
  narrowed one kept on it with its link.
- Unit (`tickets.rs`): a known and an unknown `D-…` id in a ticket.
- Integration: `check-docs` passes on the repository after the
  migration.

## Progress

- Step 2 (migration) done first: 346 rules got ids and topics, 11 `Revised by:` and 29 `Narrowed by:`; the diff adds nothing else (checked by a script). Next: step 1, `decisions.rs`.
- Steps 1, 3 (code) and 4 (lint): `decisions.rs` parses and lints, `adrs --write/--check/--untouched` cover `docs/standing-rules.md`, check-docs lints, the ticket lint fails an unknown id; tests pass. Bold leads that wrap now carry the id after them. Next: the workflow, the ADR, the skills and the map.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
