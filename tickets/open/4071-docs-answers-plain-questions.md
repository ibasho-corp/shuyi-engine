---
id: "4071"
title: "shuyi docs answers a game maker's plain question with the right page in its first three hits, the direction guides and the modules among them"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/docs", "crates/cli/build.rs", "site/data/how-do-i.toml", "evals/**"]
---

# 4071 — shuyi docs answers a game maker's plain question

## Context

Found by the audit of 2026-12-21. `docs` is the tool every agent is told
to call before it guesses. Run on `main` at `5494238bb`:

| Query | First answer |
| ----- | ------------ |
| `pathfinding`, `gravity`, `inventory`, `shader`, `tooltip`, `isometric`, `ecs`, `modding` | no hit at all |
| `health bar` | `SH2209`, a problem code |
| `score`, `pause menu`, `title screen` | `SH2205`, `SH2203`, `SH2201` |
| `how do I move the player` | `SH2104` |
| `idle game` | the animate skill |
| `visual novel` | *A text editor* |

Why:
- `crates/cli/build.rs:64-68` embeds the Learn pages without
  `book/guides`, and nothing embeds `docs/guides/` (27 KB). So no
  direction guide can be found.
- No chunk describes a module (`docs/modules.ron`).
- `crates/cli/src/contract/docs/index.rs:22` drops eight common words.
  "how", "do" and "I" count as terms, and `animations` doesn't match
  `animation`.
- A problem code's page ranks like any other page.

One guide also misleads: `docs/guides/top-down-grid.md` says the engine
doesn't build a real-time stage yet (lines 98-99) and heads a section
*In real time (planned)* (line 119). `skills/shuyi-stage-field/SKILL.md:12`
says real time on a grid is ready, and Snake is built that way.

3439 adds the API's items and leaves the ranking out. 3489 plans a table
of queries and also leaves the ranking out. So nothing open fixes this.

## Nick input

None.

## Scope

**In:**
- **`evals/discovery.ron` and its test start here.** Each case is
  `(words, expect, seen)`: the query, the page or chunk that answers it,
  and where the words came from. About 60 plain phrases: jobs, kinds of
  game and module names. A case passes when `expect` is in the first
  three hits or is the how-do-I row. The test is one of `shuyi-cli`'s
  own, so no gate is added. 3489 adds words from agents' runs to the
  same table.
- **The guides:** `docs/guides/*.md` embedded from their source,
  searched, each with its ready or planned status, and served as MCP
  resources beside the Learn pages.
- **The modules:** one chunk for each module that is built, from
  `docs/modules.ron`, naming `shuyi add <module>`.
- **Ranking:** question words are dropped; simple endings match
  (`animations`, `animation`); a problem code's page ranks below the
  rest unless the query holds a code or words of its error.
- **`site/data/how-do-i.toml`** gains about 30 common jobs. A job the
  engine can't do yet has a row that says so and names no ticket.
- A best match that is weak says so in `limits`.
- `top-down-grid.md` says real time on a grid is ready.
- An amendment to ADR-0154 (the `write-adr` skill), and the docs map's
  rows for `how-do-i.toml` and `evals/discovery.ron`.

**Out (do not do):**
- API items as hits: 3439.
- Reading a page whole from the command line: 4072.
- Running agents to find words: 3489.
- A search by meaning (embeddings), or any service.

**Estimated size:** about 900 lines (code 350, tests 150, docs and data
400).

## Implementation steps

1. Write the cases and the test first, and record how many fail today.
2. Embed the guides and add the module chunks.
3. Change the terms and the problem codes' rank. Keep each change only
   if it fixes cases and breaks none.
4. Add the how-do-I rows for the cases still failing.
5. The ADR, the guide and the docs map.

## Acceptance criteria

- [ ] Every query of the table above answers with its guide, skill,
  module or how-do-I row in the first three, or with the row that says
  the engine can't do it yet.
- [ ] `docs SH2203` still puts that code's page first, and so does the
  error text it is printed with.
- [ ] `docs isometric` shows the guide and its planned status.
- [ ] The MCP server lists the guides as resources and serves one whole.
- [ ] Guard: the test over `evals/discovery.ron` fails, naming the rank,
  when a case's page leaves the first three.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the terms (question words, endings), the codes' rank, a weak
  match's limit, one module chunk.
- Integration: every case of `evals/discovery.ron`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
