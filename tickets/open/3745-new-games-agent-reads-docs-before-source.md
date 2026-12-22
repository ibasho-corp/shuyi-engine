---
id: "3745"
title: "A new game's agent asks the docs before it reads the engine's source in cargo's checkout"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3745 — A new game's agent asks the docs before the engine's source

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, misses 2
and 7) gave a fresh agent the box-pushing task, the website's `llms.txt`
and the `shuyi` MCP server (61 tools, connected). It made a game that
passed 17 of the eval's 18 checks in 15 minutes, and in all that time it:

- never fetched `llms.txt`;
- never called one MCP tool, `docs` included, though the server's
  instructions say "Before guessing a type's, a function's or a file's
  name, call `docs`";
- never ran `cargo shuyi docs`, though the game's `AGENTS.md` lists it
  ("run it before guessing a type's or a function's name"), on line 101,
  in a table of commands;
- read the engine's source in `~/.cargo/git/checkouts/shuyi-engine-*/`
  23 times (the log lists each: `ActionSet`, `Menu`, the menu's glyph
  painter, the `.map` format, `solve_keyed`, `bots::play`, `Pos`/`Dir`,
  `MapUnit`, `MapScene::to_text`, `GameTools`, `PlaytestPlan`,
  `check_keys`'s markers…), and made a throwaway `grid` game to copy
  from;
- guessed two names wrong and learned them from the compiler
  (`scene.data.unwrap()`, `TryKept::outcome`).

Every one of those answers is in the docs: `cargo shuyi docs ActionSet`,
`PlaytestPlan`, `solve_keyed`, `MapUnit` and `check-keys key_files` each
put the right page first, and the book's project *a box-pushing puzzle*
is this very game, step by step. The docs are there; the agent didn't
reach for them. Friction, not a break: it found its way, through the
source. But the engine's end goal (`docs/decisions.md`, 2026-10-19)
counts on an agent that reads the docs, and every later API change makes
the source path costlier.

Related: 3486 gives a new game a read-only docs subagent and writes
`.mcp.json`; 3489 mines agent runs for words the docs search misses;
3487 records common mistakes. This ticket is the first thing an agent
reads in a new game.

## Nick input

`None.`

## Scope

**In:**
- **The game's `AGENTS.md`**
  (`templates/shuyi-default/base/AGENTS.md`) opens, above its tables,
  with a short section *Before you write code*: the engine's docs answer
  at the game's pinned revision (`cargo shuyi docs <query>`, or the MCP
  tool `docs`; `cargo shuyi explain <code>`), the book's projects to
  follow when the game matches one (the box pusher for a grid puzzle),
  and that the engine's source in cargo's checkout is the last place to
  look, after a `docs` query that found nothing (and that miss is worth
  telling the engine: 3489).
- **`shuyi docs` answers a type's signature.** Check what
  `cargo shuyi docs PlaytestPlan` and `docs MapUnit` print: if they give
  pages and examples but not the item's signature, add the item's line
  from the API's text (`/api/<crate>.txt`, `cargo xtask api-text`) when
  the query is a public item's name, so the one answer the agent went to
  the source for is in the first result.
- **The template's line cap** (`tools/line-budget.ron`): the new section
  is prose in `AGENTS.md`, not game code; check it doesn't count.
- Re-run the release smoke test's box pusher (the `release-smoke-test`
  skill) and record in the completion notes how many times the agent read
  the engine's source and how many `docs` calls it made.
- **Either order with 3763:** 3763 makes a smoke run that never reaches
  `llms.txt`, the MCP server or `docs` a break. If 3763 is done, the run
  above is judged by its rule, and a run with no `docs` reach is filed
  as the break §6 says, naming this ticket as the fix that didn't hold;
  if not, nothing to do (record the counts as above, and 3763 makes the
  next such run a break).

**Out (do not do):**
- 3486's hook, `.mcp.json` and docs subagent.
- Changing the eval's task words.
- Blocking reads of cargo's checkout: the source stays readable.

**Estimated size:** about 250 lines (code 120, tests 60, docs 70).

## Implementation steps

1. Write *Before you write code* in the template's `AGENTS.md`, and
   `docs/templates.md`'s note if it lists the sections.
2. Look at `docs`'s answer for a public item's name; add the item's
   signature line when it is missing (`crates/cli/src/docs*`), with a
   test.
3. Run the smoke test (no tickets needed from it but new misses), and
   write the numbers in the notes. Run it once if 3763 isn't done; if it
   is, run it as 3763's rule says: two fresh sessions, or one with a
   log line saying why only one ran.

## Acceptance criteria

- [ ] A new game's `AGENTS.md` sends an agent to `docs` and the book's
      projects before the engine's source, above its first table.
- [ ] `cargo shuyi docs <public item>` shows the item's signature in its
      first result.
- [ ] A smoke-test run after the change is recorded, with its count of
      source reads and `docs` calls against this run's 23 and 0.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed template, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `docs` on a public item's name returns its signature.
- Integration: the template's `AGENTS.md` has the section (the template
  tests that read it).

## Completion notes
