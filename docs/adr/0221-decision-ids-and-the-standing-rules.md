# ADR-0221: Each of Nick's rules has an id and topics, a later rule says what it replaces on the older one, and the bot writes the rules in force

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related tickets:** 3917 (this); 3516 (the ADRs' forward lines, which
  this follows)
- **Amends:** ADR-0182 §3 and §5 (the bot writes a third file,
  `docs/standing-rules.md`, guarded the same way)
- **Governs:** `crates/xtask/src/decisions.rs`, `docs/decisions.md`,
  `docs/standing-rules.md`, `.claude/skills/ask-nick/SKILL.md`

## Context

`docs/decisions.md` keeps Nick's product decisions in dated parts: his
words verbatim, then the rules the agent wrote from them, about 380 of
them over 3,700 lines by 2026-12-14. No rule had an id, and only one line
said that a later part replaced an earlier rule. A session that must stop
when the decisions don't answer its question (the `work-ticket` skill)
could only know by reading the whole file, and an old parking rule read
the same as the one that unparked its tickets.

ADR-0205 settled the same problem for the ADRs: the newer one says what it
changes, and the bot on `main` writes the older one's side. Decisions are
not ADRs: Nick's words are never edited, and a decision is read by rule,
not by section.

## Decision

1. **Every rule has an id and topics, after its bold lead.** A rule is a
   `**Rule:**` or `**Rules:**` line (a label in brackets allowed, as
   `**Rules (the loop):**`) with its text (one rule, with any list under
   it), and each top bullet after such a line up to the next heading or
   lead, prose and Nick's words between the bullets included. Rules
   written after a bare "So:" got a `**Rules:**` lead. Its id is `D-` with its part's date and its number in that day,
   counted in file order across the day's parts: `` **Rule:** `D-2026-10-14.1`
   (scope, game) …`` or ``- **The MVP is parity.** `D-2026-10-14.2`
   (scope) …``. A bold lead that wraps takes the id after its closing
   `**`. The topics come from the `**Topics:**` list before the first
   part. Ids never change and are never reused.
2. **The later rule's id goes on the older rule.** A rule a later one
   replaces whole ends with `**Revised by:** D-….`; one a later rule
   changes only in part ends with `**Narrowed by:** D-….` (several ids
   separated by commas). It is the only edit an older part gets, and it
   touches the agent's rule, never Nick's words or a heading, so links to
   a part keep working. Unlike an ADR's forward line, the mark sits on
   the older rule: a new decision is one PR that already edits this file,
   and a rule is too small to carry a generated block of its own.
3. **The bot writes `docs/standing-rules.md`.** `cargo xtask adrs
   --write` makes it from the file: for each topic, each rule no later one
   revises, its id linked to its part, its bold lead (or its first
   sentence, cut at 160 characters) and the rules that narrow it. The
   adr-index bot runs it on `main` after a change to `docs/decisions.md`
   or `crates/xtask/src/decisions.rs`, and commits the page with the
   indexes. It sees a page written for the first time with `git status
   --porcelain` and adds it before the commit, since `git diff --quiet`
   doesn't see an untracked file. It refuses to write from decisions that
   fail the lint (point 5): the run then fails before it pushes, and no
   page maps one id to two rules. `adrs --check`, the bot's last step,
   fails a stale page.
4. **A PR leaves the page alone.** `adrs --untouched <base>`, which
   `check-docs` runs through `adr_index::guard_with` (ADR-0182 §5), fails
   a page that differs from the base's, CRLF read as LF; a base without it
   passes. `pr-size` counts it as generated.
5. **The checks.** `check-docs` fails a rule without an id or topics, an
   id whose date isn't its part's, a duplicate id, a topic not in the
   list, and a `Revised by:` or `Narrowed by:` naming an id no rule has,
   the rule itself or an earlier one. The ticket lint fails a ticket that
   names a `D-YYYY-MM-DD.N` the file doesn't hold.

## Consequences

- A session reads `docs/standing-rules.md` first (the `work-ticket`
  skill, §0) and opens only the parts it links; a ticket cites a rule by
  its id, which the lint holds.
- Recording a decision (the `ask-nick` skill) numbers its rules, gives
  them topics and marks what they replace; a new topic joins the list.
- The page is long (each rule under each of its topics, about 660 lines
  in 2026-12), and nobody edits it by hand. A branch may hold a page
  older than its decisions, between a merge and the bot's run or while a
  PR adds a decision; the skills also read what `git diff` shows the
  file gained since the commit that last wrote the page.
- Whether a later rule replaces an older one whole or in part is the
  recording session's reading; the lint checks only that the id exists
  and is later.
- Two PRs that record decisions on the same day may take the same id.
  Each passes alone; on `main` the lint fails and the bot writes no page
  until the second PR's rules take the next numbers. Decisions are rare enough that no
  reservation (as `next-id` gives tickets) is built.

## Alternatives considered

- **Forward lines on the newer rule and a generated mark on the older**,
  as ADR-0205 does for ADRs — a rule is a bullet, not a file: a generated
  block per rule would double the file, and the newer rule is written in
  the same PR that can mark the old one.
- **Ids by a running number** (`D-0001`) — the date says where the rule
  is, and two PRs recording decisions on different days can't take the
  same id.
- **One topic per rule** — a parking rule about networking belongs under
  both; the page lists it under each.
