---
id: "3917"
title: Decisions get ids and topics, a rule a later one replaces says so, and a generated standing-rules page lists the rules in force
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3516"]
nick_input: none
completed: 2026-12-14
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

- [x] Every rule in `docs/decisions.md` (each form step 1 names) has a
      unique id and known topics, and Nick's
      quoted words and the headings are byte-for-byte unchanged (a diff
      of the file adds only ids, topics, `**Revised by:**`,
      `**Narrowed by:**` and the topic list).
- [x] `docs/standing-rules.md` lists each topic's unrevised rules, the
      bot writes it on `main`, and `check-docs` fails it when stale or
      edited in a PR.
- [x] A ticket naming an unknown `D-…` id fails `cargo xtask ticket-lint`.
- [x] The `ask-nick` and `work-ticket` skills say the new steps, and
      `scripts/sync-agent-skills.ps1 -Check` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (decisions): a rule's id and topics parsed; a duplicate id, an
  unknown topic and a `Revised by:` or `Narrowed by:` to a missing id
  each found; a revised rule left out of `standing-rules.md`, and a
  narrowed one kept on it with its link.
- Unit (`tickets.rs`): a known and an unknown `D-…` id in a ticket.
- Integration: `check-docs` passes on the repository after the
  migration.

## Completion notes

What was done:

- **The migration.** All 381 rules of `docs/decisions.md` (every form
  step 1 names, and the ones below) have an id and topics after their
  bold lead; 10 rules a later one replaces whole end with `**Revised
  by:**` and 35 changed in part end with `**Narrowed by:**`, read through
  oldest first. A script
  checked the diff against `main`: with the ids, topics, marks and the
  topic list taken out, the file is byte for byte `main`'s.
- **`crates/xtask/src/decisions.rs`** reads the rules, the topic list and
  the marks, lints them, and renders `docs/standing-rules.md`. `cargo
  xtask adrs --write` writes the page, `--check` (the bot's last step)
  fails it stale, and `--untouched <base>` (in `check-docs`, through
  `adr_index::guard_with`) fails a PR that edits it; a base without the
  page passes. `check-docs` and `adrs` also fail a rule without an id or
  topics, an id whose date isn't its part's, a duplicate id, an unknown
  topic, and a mark naming an id no rule has, the rule itself or an
  earlier one.
- **The ticket lint** fails a `D-YYYY-MM-DD.N` a ticket names that
  `docs/decisions.md` doesn't hold, in code spans too.
- **The bot** (`.github/workflows/adr-index.yml`) runs on a change to
  `docs/decisions.md` or `decisions.rs`, commits `docs/standing-rules.md`
  with the indexes, and tests "nothing to push" with `git status
  --porcelain` and `git add`s the files first, so a page written for the
  first time is published.
- **The skills and the map.** `ask-nick` numbers a new part's rules,
  gives them topics and marks what they replace; `work-ticket` §0 reads
  `docs/standing-rules.md` first and cites a rule by its id. The docs
  map has a row for the page, and the loaders are synced.

Deviations:

- **20 topics, not about 15**: `security`, `money`, `crew`, `game` and
  `benchmarks` each gathered enough rules that folding them into another
  hid them.
- **The page is about 660 lines, not a page or two**: 371 rules stand,
  each under each of its topics. A rule shows its bold lead, or its first
  sentence cut at 160 characters.
- **A bold lead that wraps** takes the id after its closing `**` (on its
  second line), and a bullet with no bold lead takes it first; the
  ticket named only the one-line form.
- **ADR-0221**, not planned by the ticket: the ids, the marks on the
  older rule (unlike ADR-0205's forward lines), the page and its guard
  amend ADR-0182 §3 and §5 as ADR-0200 did. A second `next-id adr` run
  also reserved 0222; the command guard refuses deleting the ref, so it
  stays. No ticket: a spare reservation, which later numbers skip.
- **`pr-size` counts `docs/standing-rules.md` as generated**, as it
  counts the conflict report's files.
- **From CodeRabbit's review of #963:** the first reading missed 35
  rules. Prose or Nick's words between a lead and its bullets ended the
  list (2026-10-21, 2026-11-10, 2026-11-24, 2026-12-12), and a lead with a
  label (`**Rules (the loop):**`, 2026-12-02) wasn't one. Now every top
  bullet after a lead, up to the next heading or lead, is a rule, and four
  parts whose rules followed a bare "So:" (2026-10-20's achievements, the
  two Spine parts and Bevy's homepage) got a `**Rules:**` lead, the only
  line added to the file besides ids, topics and marks. The 2026-10-20
  list "What the terms say about it" stays a reading of the terms, not
  rules. Ids were renumbered in file order (none had reached `main`).
  `D-2026-11-03.6` is narrowed, not revised, by the popup rule: the bar
  on every page stays. The bot refuses to write the page from decisions
  that fail the lint, and the skills also read what the file gained
  since the commit that last wrote the page (`git diff`).
- The clauses that waited on this ticket in 2844 and 3513 now say what
  holds. 3513 isn't done (no `tools/context-budget.ron` on `main`) and
  2844 isn't, so the **Out** section's either-order items were nothing to
  do here; both tickets name their part.
- Docs: the docs map's row, ADR-0221 and the two skills (the `document`
  skill's homes for a new generated page and a process change).

Notes for Nick: which later rule revises or narrows an older one, and
each rule's topics, are the agent's reading of your decisions, not your
words. `docs/standing-rules.md` is where to look when one reads wrong;
fixing it is a line in `docs/decisions.md`.

Size: 2,180 counted lines, the migration (about 900 lines: 381 rules, where
the ticket estimated about 300) and the check that reads it can't land
apart: the check fails every rule without an id, and ids no check reads
drift.

Coordinated: told the sessions of 3513, 3949, 3792, 3948, 3950, 3783,
3796, 3945, 3818, 3951 and 3947 (`tickets peers`).
3513's session was told its ticket's clause now holds.
Coordinated: 3513 (#960; if it lands first, this PR adds
`docs/standing-rules.md` as a report row of `tools/context-budget.ron`
and keeps 3513's clause text; if this lands first, 3513 adds the row; #960
moves 3513 to done, so the second to land drops the other's edit of
`tickets/open/3513-…`).
Coordinated: 3945 (#954 rewrites `work-ticket` §0 steps 1–2 and trims the
docs map; the second to land merges, this PR's §0 sentence going after
its step 2).
Coordinated: 3947, 3948, 3949 (#955), 3951 (`main.rs`, `tickets.rs` and
`work-ticket` touched in separate hunks; the second to land keeps both).

No break: `xtask` isn't published, and no game reads these checks.

Follow-ups: none
