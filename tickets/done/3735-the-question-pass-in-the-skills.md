---
id: "3735"
title: "The question pass in the skills: a new ticket is read cold for what it would make a worker ask, a worker settles facts and technical choices before code, and only product questions reach Nick, numbered with a default"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 3735 — The question pass, in the skills

## Context

Nick, in ticket 2925's session (`docs/decisions.md`, 2026-12-03, *which
of others' agent habits the studio's loop takes*): Matt Pocock's
interviewing skills "on a loop". The report,
[`docs/research/2925-skills-as-glue.md`](../../docs/research/2925-skills-as-glue.md)
§4, reads them at `mattpocock/skills` `fe3b143d` (MIT). In our own
words: open questions form a dependency tree; each round asks every
question whose parents are settled, each with a suggested answer; facts
the repository can settle are looked up, never asked; it ends only when
nothing is left open and the owner confirms. There the user calls it by
name, and the source admits a model skips the confirmation, guesses
which questions are ready, and sometimes answers its own questions.

Here nobody calls it. This ticket is the part that needs no new crate:
the skills take the pass at fixed moments, and the ticket lint guards
the rules a model would skip (`AGENTS.md` rule 14: a sentence is not a
guard). 3736 later holds the tree as data in `shuyi-work`.

What exists: `write-ticket` aims for a ticket "a model can finish
without asking" but never tests it; `work-ticket` §0.3 re-checks a
ticket's names against the code; `ask-nick` asks at most three product
questions with options and a recommendation. The studio's word for this
is the *question pass*; no file, section or skill is named after the
source's skills (decision of 2026-12-03).

## Nick input

None. AGENTS.md already settles who decides what: Nick the product, the
agent everything technical.

## Scope

**In:**
- **A ticket's `## Open questions` section**, one line per question
  node, while any is open:
  `- Q<n> [<kind>] (needs Q<a>, Q<b>) <question> | default: <answer> | <state>`.
  - `<kind>` is `fact`, `technical`, `product` or `look`.
  - `<state>` is one of:
    - `open`;
    - `held: <why>`;
    - `settled by doc: <ref>`, where the ref is a path with a line, an
      ADR, a decisions.md heading or a ticket id;
    - `settled by agent: <where it is written>`;
    - `settled by nick: <decisions.md heading>`.
  - A settled question is folded into the ticket's text. The section is
    deleted when every line is settled.
- **The ticket lint** (`crates/xtask/src/tickets/`) checks the section:
  - it appears only in `tickets/open/`;
  - each line parses;
  - a `product` line is never `settled by agent`;
  - a `fact` line settled by doc names a ref;
  - an open `product` line needs `nick_input: decision` on the ticket;
  - a `needs` id exists in the section.
- **`write-ticket`, a new last step: the cold read.** A fresh subagent
  is given only the new ticket and the files it links. It lists every
  question it would have to ask to finish it. Each one is then settled
  in the ticket (facts by lookup, technical choices by the writer) or
  written as an open line in the section.
- **`work-ticket` §0, the question pass**, beside §0.3's stale-name check
  and reusing its lookups. The worker:
  - turns the ticket's doubts and the cold read's lines into the
    section;
  - settles, in this order:
    - facts by lookup (grep, `shuyi docs`, done tickets, the game's
      repository), citing where;
    - questions a standing decision covers (decisions.md, ADRs), cited
      and never asked;
    - technical questions, decided and written in the ticket before any
      code, and in an ADR when `write-adr`'s bar is met;
  - sends product questions to `ask-nick`, the ones that free the most
    lines first;
  - on a `look` question, attaches a picture or clip (the MCP's
    `frame_png`) to the product question instead of describing it.
  A question that only Nick can settle stops the ticket as §1 already
  says; no code is written on a guessed product answer.
- **`ask-nick`'s wording:**
  - each question gets a stable id (`Q<n>`, the section's) and names
    which of the skill's product categories it is;
  - the options are numbered, and the recommendation is the default:
    a one-word reply ("yes") takes every default in the message;
  - its picker stays (the report's row 8: Nick's questions are choices
    between options with costs).
- `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.

**Out (do not do):**
- The tree as data in `shuyi-work`, the planner holding an item whose
  tree is open, journal events, a game's question files, and the pass in
  the conductor's skills: 3736.
- A goal with no tickets becoming tickets: 3737.
- Changing the routing table or the floor (3712, ADR-0187 §5).
- Prototype items for `look` questions, beyond attaching a picture.

**Estimated size:** about 900 lines (code 300, tests 300, skills and
docs 300).

## Implementation steps

1. Parse the `## Open questions` section in the ticket lint's model of a
   ticket; add the checks above with one message each.
2. Unit tests per check: a passing section, then one bad line each.
3. `write-ticket`: the cold read as its last step, with the subagent's
   brief (only the ticket and its links) and how each line is settled.
4. `work-ticket` §0: the pass, merged with §0.3; §1's stop names it.
5. `ask-nick`: ids, categories, numbered options, one word takes the
   defaults.
6. `tickets/README.md`: the section's format. `sync-agent-skills.ps1`.
7. A trial: run the cold read on three open tickets of different blocks
   and record in the completion notes how many questions each raised,
   split by kind, and how many reached Nick.

## Acceptance criteria

- [x] The ticket lint fails each of:
  - a `product` line `settled by agent`;
  - a `fact` line settled by doc with no ref;
  - an open `product` line on a ticket without `nick_input: decision`;
  - the section in a done ticket;
  - a `needs` id that isn't in the section.
- [x] A well-formed section with open `fact` and `technical` lines
      passes the lint.
- [x] `write-ticket` ends with the cold read; `work-ticket` §0 has the
      pass; `ask-nick` numbers its options and takes "yes" for every
      default.
- [x] `sync-agent-skills.ps1 -Check` passes.
- [x] The trial's counts are in the completion notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each lint check, passing and failing.
- Integration: the ticket lint over a temporary `tickets/` holding one
  good and one bad section.

## Completion notes

What was done:

- **The ticket lint** reads a ticket's `## Open questions`
  (`crates/xtask/src/tickets/questions.rs`, called from `run` in
  `tickets.rs`; `TicketFields` now keeps `nick_input`). It fails the
  section in a done ticket, a line that doesn't parse (each part has its
  own message), an id twice, a `product` line `settled by agent`, a line
  `settled by doc` citing no ref (a file with its line, an ADR, a
  decision's heading, a ticket), an open or held `product` line without
  `nick_input: decision`, and a `needs` id not in the section. It warns
  about a section whose every line is settled. Unit tests per check, and
  `run_reads_each_tickets_open_questions` runs the lint over a temporary
  `tickets/` with one good and one bad section.
- **`write-ticket`** ends with *The cold read*: the fresh subagent's
  brief (the ticket and its links only), how each line is settled, and
  the section's format.
- **`work-ticket` §0.4** is the question pass, beside §0.3's stale-name
  check (whose names are facts it settles): facts by lookup, standing
  decisions cited, technical choices written before the code, product
  questions to `ask-nick` (the ones the most lines need first), a
  `look` question with a `frame_png` picture. §1's product stop names it.
- **`ask-nick`**: each question is `Q<n> (<category>)`, with the
  section's id and the category of *What counts as his*; options are
  numbered, the recommendation is the default, and a one-word "yes"
  takes every default in the message. The picker stays. Recording an
  answer writes `settled by nick: <heading>` in the ticket.
- **`tickets/README.md`**, *Open questions*: the format, the refs, and
  what the lint fails. `sync-agent-skills.ps1 -Check` passes (no
  description changed, so no loader did).

Deviations:

- A `settled by doc` line must cite a ref whatever its kind, not only a
  `fact` line: a standing decision covering a technical question is
  cited too (the pass's step 2).
- A `held` product line needs `nick_input: decision` as an `open` one
  does: held is not settled, and only Nick settles it.
- Three checks the ticket didn't list, each a rule the Scope states: a
  `settled by nick` line names a heading of `docs/decisions.md` (the
  state's own shape), `needs` that lead back to their own question fail
  (a tree), and an id twice fails. The all-settled warning holds the
  Scope's "the section is deleted when every line is settled".
- A long line may wrap onto indented lines, as a criterion does: the
  repository wraps Markdown at about 72 columns.
- After the trial, the cold read's brief asks the reader to read the
  linked files before listing, and to leave out the repository's own
  process (below).

The trial (step 7): the cold read's first brief, on a Sonnet subagent,
over three ready tickets of three blocks.

| Ticket | Block | Questions | fact | technical | product | look | Reached Nick |
| ------ | ----- | --------- | ---- | --------- | ------- | ---- | ------------ |
| 2359 | 23xx, frame and skins | 10 | 6 | 4 | 0 | 0 | 0 |
| 3511 | 35xx, foundation | 23 | 9 | 13 | 1 | 0 | 0 |
| 2843 | 28xx, docs | 33 | 21 | 8 | 1 | 3 | 0 |

None reached Nick. 3511's product line ("is the four-release lag his?")
is settled by doc: the ticket's `Nick input: None` and the decision of
2026-11-28, *the first release's guards*. 2843's is its own sign-off
(`nick_input: sign-off`), a review of the PR and no question; its three
`look` lines (the README's first screen, the search box, the how-to
pages' first line) go to him as pictures with that sign-off. Of the 66
lines, 36 were facts, most a file the ticket links that the reader
named instead of reading, and 4 asked how this repository works a ticket
(gates, archiving, `Guard:`/`Behaviour:` lines). The brief now says to
read the links first and to leave the process to the skills.

Docs: the section's format is in `tickets/README.md`, the one place a
ticket's format lives (the docs map); the skills carry the workflow.
Book: none, no public API changed: the change is the xtask's ticket lint
and the repository's own skills.
Skills: none, no shipped skill's schema, template, format or problem
code changed: only the repository's own `.claude/skills/`.
No break: the xtask is not published, and no ticket on `main` has the
section (the lint passes over `tickets/`).
Nick input: none.
Coordinated: 3087 (told on starting; no overlap: the section is optional, so its new 3365 needs none); 3291 (told on starting; no overlap).
Coordinated: 3741 (both edit `crates/xtask/src/tickets.rs`; this PR, further along, lands first, and 3741 merges after it).

Follow-ups: none
