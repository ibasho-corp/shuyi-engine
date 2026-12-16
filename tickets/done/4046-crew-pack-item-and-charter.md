---
id: "4046"
title: "Shuyi Crew's context packs get the ticket and a short charter: `cargo xtask tickets show <NNNN> --json` and `cargo xtask charter`"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4046 — Shuyi Crew's packs get the ticket and a short charter

## Context

A request from Shuyi Crew: crew#0041
([`tickets/open/0041-the-engines-packs-get-their-item-and-rules.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/tickets/open/0041-the-engines-packs-get-their-item-and-rules.md)),
which waits on this ticket (`engine#4046` in its `blocked_by`). This
ticket doesn't wait on it.

**The job:** a worker starting a ticket gets, in one pack of at most
24,576 bytes (3513's reading budget, ADR-0187 §4), the ticket itself and
the standing rules it must keep, without reading the 94 KB
standing-rules page.

**The generic shape:** two read-only commands a work orchestrator can
run on any checkout: one prints a work item (its title, text and
acceptance) as JSON; the other prints the project's standing rules
short enough to repeat in every pack.

**An example outside games:** a docs site whose agent works one page's
issue at a time would answer the same two questions: "what is this
item and when is it done", and "which house rules hold while I do it".

**What Shuyi Crew does with them.** `shuyi-crew context <item>` builds
a pack whose sections come from commands a project's `shuyi-crew.ron`
names (Shuyi Crew's
[`docs/context.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/docs/context.md)).
The engine's profile ([`shuyi-crew.ron`](../../shuyi-crew.ron)) names only
`context.decisions` (`adrs-for`, 3516). Without `context.item` the
pack's item section is the ticket's id alone; without
`commands.charter` it has no standing rules. Naming
[`docs/standing-rules.md`](../../docs/standing-rules.md) (98 KB on
2026-12-16, 382 rules once each) as the charter puts every engine pack
near 102 KB, four times the budget: the rules are never cut, and
`shuyi-crew charter` reprints them every 25 state-changing calls
(crew#3705 asked for a shorter command too). Shuyi Crew never reads the
engine's files (its `AGENTS.md`, rule 4), so both answers are the
engine's to give.

The pinned Shuyi Crew (0.1.0, `docs/crew-pins.md`) already reads
`context.item` and `commands.charter`: no pin move is needed.

**The formats Shuyi Crew reads:**

- `context.item`, `{id}` the ticket: one JSON object,
  `shuyi-crew/item/v1`
  ([`docs/schemas/item.v1.json`](https://github.com/ibasho-corp/shuyi-crew/blob/main/docs/schemas/item.v1.json)):
  `title` (string, required), `acceptance` (array of strings,
  required), `goal` (string or null: the title when null), `text`
  (string or null). Other fields are ignored, so the engine's `schema`
  field (3770) may stay.
- `commands.charter`: text. A **rule** is a list line (`- ` or `* `)
  whose first thing is a code span, which may be a link's text: the span
  is its id. Every line is printed; only rules are counted (Shuyi Crew's
  [`docs/charter.md`](https://github.com/ibasho-corp/shuyi-crew/blob/main/docs/charter.md)).

**How big.** A selection measured on 2026-12-16 from the page (topics
`process`, `licenses`, `security` and `money`, each rule once, links
stripped to their text, the "(narrowed by …)" notes left out): 113
rules, 8,171 bytes. With `crew` too: 132 rules, 9,253 bytes. Open
tickets: median 6,157 bytes, 90th percentile 16,057, the largest
33,547, whole files.

## Nick input

None.

## Scope

**In:**
- `cargo xtask tickets show <NNNN> --json`: the open or done ticket
  `NNNN` as `shuyi-crew/item/v1`, with this repository's `schema` field
  (3770) and a schema in `tools/ticket-commands/` like the other ticket
  commands' answers:
  - `title`: the front matter's `title`;
  - `goal`: null;
  - `text`: the sections `## Context`, `## Open questions` (when there
    is one), `## Scope`, `## Implementation steps` and `## Tests
    required`, in the file's order, each with its heading, verbatim;
  - `acceptance`: each box of `## Acceptance criteria`, its text without
    the `- [x] ` or `- [x] `, a criterion's continuation lines joined
    by one space.

  An unknown id: exit 1, an error naming it. Without `--json`: the same
  as text (the title, the sections, then the criteria as a list), for a
  person.
- `cargo xtask charter`: the standing rules every pack carries, as
  text: the rules of the topics `tools/charter.ron` names (first:
  `process`, `licenses`, `security`, `money`), each rule once, in the
  page's order, as ``- `D-2026-10-14.1`: <its text>``, links reduced to
  their text and the "(narrowed by …)"/"(revised by …)" note left out,
  read from `docs/decisions.md` as `cargo xtask adrs` reads it (not from
  the generated page). A line at its head says what it is and where the
  whole is (`docs/standing-rules.md`).
- A cap: `cargo xtask charter --check` fails when the answer is over
  10,240 bytes, naming its size and `tools/charter.ron`; CI's `tickets`
  job runs it. A topic added to `tools/charter.ron` carries a comment
  saying why every ticket needs it.
- Name both in [`shuyi-crew.ron`](../../shuyi-crew.ron):
  `context.item: Some("cargo xtask-process tickets show {id} --json")`
  and `commands.charter: Some("cargo xtask-process charter")`.
- Both in [`docs/ticket-commands.md`](../../docs/ticket-commands.md),
  as the other commands Shuyi Crew reads are.

**Out (do not do):**
- Any change to `docs/standing-rules.md` or its generator.
- A cap on a ticket's size: crew#0041 checks one ready ticket's pack;
  refusing an over-budget pack is an arm of crew#3717's.
- Outlines and docs hits for a pack: 4047. **Either order with 4047:**
  if 4047 is done, add these two beside its lines in `shuyi-crew.ron`
  and `docs/ticket-commands.md`; if not, nothing to do (4047 adds its
  own).

## Implementation steps

1. `crates/xtask/src/tickets/show.rs`: read the ticket as `tickets.rs`'s
   `parse_ticket` does, its sections by heading; the `Report` type with
   `serde` and `schemars` like `ready.rs`'s; wire `tickets show` in
   `main.rs`'s `tickets_command`.
2. `crates/xtask/src/charter.rs`: the topics from `tools/charter.ron`,
   the rules from `decisions.rs`'s parse; print; `--check`. Wire
   `charter` in `main.rs`.
3. The schema in `tools/ticket-commands/`, the docs page, the profile,
   the CI step.

## Acceptance criteria

- [x] `cargo xtask tickets show <NNNN> --json` answers `shuyi-crew/item/v1` for an open and a done ticket: its title, its text's five sections and every acceptance box; an unknown id exits 1.
- [x] `cargo xtask charter` prints the rules of `tools/charter.ron`'s topics, each once, every one a list line led by its id's code span, and `--check` fails above 10,240 bytes; CI's `tickets` job runs it.
- [x] `shuyi-crew.ron` names both, and CI's `crew` job passes on it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `tickets show` on a fixture ticket with an `## Open questions`
  section and a criterion over two lines; one with no acceptance box
  (an empty array).
- Unit: `charter` on a fixture `decisions.md`: a rule under two
  topics printed once; a narrowed rule without its note; the cap.
- Integration (`crates/xtask/tests/cli.rs`): `tickets show --json`'s
  answer against its schema in `tools/ticket-commands/`.

## Completion notes

- `cargo xtask tickets show <NNNN> [--json]` (`crates/xtask/src/tickets/show.rs`):
  the ticket as `shuyi-crew/item/v1`, with `schema`
  (`shuyi-tickets/show/v1`, `tools/ticket-commands/show.v1.schema.json`)
  and `id` beside it. Sections are read outside fences (a `## Scope`
  inside a code block is text). It reuses the ticket lint's criteria
  parser (`tickets/criteria.rs`) and `tickets footprint`'s lookup of a
  ticket's file, now `footprint::ticket_file`.
- `cargo xtask charter [--check]` (`crates/xtask/src/charter.rs`, the
  topics in `tools/charter.ron`): 113 rules, 8,011 bytes on 2026-12-16,
  as the ticket measured. Each rule's text is the standing-rules page's
  (its bold lead, or its first sentence), links reduced to their text.
  `--check` also fails a topic with no `//` comment above it, the guard
  for *a topic added carries a comment*. Both commands are in the light
  build (`cargo xtask-process`).
- `shuyi-crew.ron` names `context.item` and `commands.charter`; the
  pinned Shuyi Crew 0.1.0's `Commands::charter` and `Context::item` read
  them (its `src/config.rs`), so no pin move.
- 4047's either-order clause now says what holds.

Follow-ups: none
Book: none, `xtask` is the repository's tooling, not a published crate's API.
Skills: none, the new schema is a ticket command's (`tools/ticket-commands/`), which no shipped skill reads.
