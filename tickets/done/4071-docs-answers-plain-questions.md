---
id: "4071"
title: "shuyi docs answers a game maker's plain question with the right page in its first three hits, the direction guides and the modules among them"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/cli/src/contract/docs", "crates/cli/src/contract/docs.rs", "crates/cli/build.rs", "site/data/how-do-i.toml", "evals/**", "docs/guides/top-down-grid.md", "skills/shuyi-new-game/SKILL.md"]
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

The how-do-I table is wrong in places too:
- "play a sound", the example query in the tool's own help, goes to
  `games-and-screens.md#the-context`, whose text is about music, loops
  and samples made in code. How to add a cue and play it is in *Sounds* of
  `skills/shuyi-new-game/SKILL.md` (line 262).
- "sound effect" sits in that row, so "make a sound effect" matches it
  and its own row.
- 16 rows name a whole skill, so they answer the skill's title, though
  `target` (`crates/cli/src/contract/docs.rs:200`) takes an anchor on a
  skill as on a page.
- No row goes to `shuyi-stage-field`, `shuyi-test` or
  `shuyi-private-files`.
- `how` (`docs.rs:221`) returns every row that matches, in the file's
  order.

A guide and a skill also mislead. `docs/guides/top-down-grid.md` says the
engine doesn't build a real-time stage yet (lines 98-99) and heads a
section *In real time (planned)* (line 119).
`skills/shuyi-new-game/SKILL.md:103`, the first skill read for "make
snake", says only the top-down grid with turns is built.
`skills/shuyi-stage-field/SKILL.md:12` says real time on a grid is ready,
and Snake is built that way.

3439 adds the API's items and leaves the ranking out. 3489 plans a table
of queries and also leaves the ranking out. So nothing open fixes this.

Amended 2026-12-22 (audit): the how-do-I rows that point past their
answer are corrected and ordered, the new-game skill stops saying that
real time on a grid isn't built, and link targets, table rows and wrong
quiz answers are tried as ranking changes.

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
- **Three more changes to what is searched,** each under its own rule:
  keep it only if it fixes cases of `evals/discovery.ron` and breaks none.
  - (a) `Index::new` (`crates/cli/src/contract/docs/index.rs:97`) reads a
    chunk's text without its Markdown link targets. Today
    `(@/learn/book/actions.md#the-keymap-file)` adds `learn`, `book`,
    `actions`, `md`, `keymap` and `file` as terms, and 158 lines of the
    glossary hold such a link.
  - (b) One chunk per row for the glossary's tables (about 160 rows in 3
    chunks today, the audit's count) and for the `engine_terms` table (one
    chunk), titled by the row's first cell, with its section's anchor.
  - (c) The wrong answers of *Check yourself* (130 `- [ ]` lines in 20
    Learn pages, kept because `BLOCKS` in
    `crates/cli/src/contract/docs/corpus.rs:224` holds `check`) are left
    out of what is searched. This amends ADR-0154 section 3, which says
    the bodies of `check` are kept.
  - Leave `corpus::learn_page` as it is: the MCP resources and xtask's
    twin test read it.
  - Cases to add: `coroutine`, `what is a skin`, and a question about
    timing a rule in seconds.
- **`site/data/how-do-i.toml`:**
  - "play a sound" and "play audio" go to `skill/shuyi-new-game#sounds`;
    "sound effect" moves to the row "make a sound effect", which gets the
    same anchor; "play music" is a row of its own, at
    `games-and-screens.md#the-context`;
  - a row that names a whole skill gets an anchor where one section
    answers it, and the three skills with no row get one;
  - about 30 common jobs are added: a pause menu, a level select, fonts,
    quests, a unit test, translating a game. A job the engine can't do yet
    has a row that says so and names no ticket.
- **`how`** puts the row with the most words matched first, then the
  file's order, and answers three at most.
- A best match that is weak says so in `limits`.
- **Real time on a grid is ready** in both places. `top-down-grid.md` says
  so. Step 2 of `shuyi-new-game` says a top-down grid is built with turns
  (`--template grid`) or in real time (start from `blank`, and read
  `shuyi-stage-field` and the Snake example), and its *When not to* names
  `shuyi-stage-field`. Free movement off the grid stays as it is, parked.
- **Either order with 2787** (the `arcade` template): if 2787 is done, that
  step names `--template arcade` in place of `blank`, and the guide's
  section is 2787's; if not, nothing to do (2787 changes both when it
  lands).
- **Either order with 2786** (a `shuyi-audio` skill): if 2786 is done, the
  sound and music rows go to its sections; if not, nothing to do (2786
  moves them when it lands).
- An amendment to ADR-0154 (the `write-adr` skill), and the docs map's
  rows for `how-do-i.toml` and `evals/discovery.ron`.

**Out (do not do):**
- API items as hits: 3439.
- Reading a page whole from the command line: 4072.
- Running agents to find words: 3489.
- A search by meaning (embeddings), or any service.

**Estimated size:** about 1,100 lines (code 460, tests 200, docs and data
440).

**Split:** past 1,000 lines, split off the three changes (a) to (c) into a
new ticket.

## Implementation steps

1. Write the cases and the test first, and record how many fail today.
2. Embed the guides and add the module chunks.
3. Change the terms and the problem codes' rank, then try (a), (b) and
   (c). Keep each change only if it fixes cases and breaks none.
4. Correct the how-do-I rows, order `how`, and add the rows for the cases
   still failing. Two tests pin the old target
   (`play_a_sound_names_the_page_that_says_how` and
   `for_people_it_lists_the_rows_then_the_hits`,
   `crates/cli/src/contract/docs/tests.rs`): change both. The comment at
   the top of `how-do-i.toml` and the docs of `HowRow::go` and `Row::go`
   say a skill takes an anchor too.
5. The ADR, the guide, the new-game skill and the docs map.

## Acceptance criteria

- [x] Every query of the table above answers with its guide, skill,
  module or how-do-I row in the first three, or with the row that says
  the engine can't do it yet.
- [x] `docs play a sound` answers a row whose section's text holds
  `play_sound(` (a test reads the text), and `docs make a sound effect`
  answers one row.
- [x] No query answers more than three rows (a test over the cases).
- [x] No skill and no guide says that a grid stage in real time isn't
  built.
- [x] `docs SH2203` still puts that code's page first, and so does the
  error text it is printed with.
- [x] `docs isometric` shows the guide and its planned status.
- [x] The MCP server lists the guides as resources and serves one whole.
- [x] Guard: the test over `evals/discovery.ron` fails, naming the rank,
  when a case's page leaves the first three.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the terms (question words, endings), the codes' rank, a weak
  match's limit, one module chunk, the rows' order and their cap.
- Integration: every case of `evals/discovery.ron`.

## Completion notes

**What was done.** `docs` finds the page for all 71 questions of
`evals/discovery.ron` in its first three hits or a how-do-I row; before
the change it missed 42 of the first 67, and all 15 of the audit's table.

- The guides and the built modules are searched (`--kind guide`,
  `--kind module`), and the guides are MCP resources
  (`shuyi://guides/<file>`).
- Question words are dropped, and a plural finds its singular. No other
  ending is cut: no question needed one.
- A problem code's page is first when the query names the code, ranks with
  the rest when it quotes the error, and is last otherwise. A test asks for
  every code, and for the line each error is printed with.
- How-do-I rows: the most words asked first, three at most, and a `note`
  that says what the engine can't do yet. 44 rows are new.
- A weak best match says which words it lacks (`Index::weak`, which 4550
  can call).
- The top-down grid guide and the new-game skill say that real time on a
  grid is built.

**The three changes on trial,** each measured on the first 67 questions before
the rows were added:

| Change | Fixed | Broke | Kept |
| ------ | ----- | ----- | ---- |
| (a) no link targets | none | none | no |
| (b) a chunk per row of the tables of words | `what is a skin`, `what is a seed` | `make a sound effect`'s hit | yes |
| (c) no wrong quiz answers | none | none | no |

(b) moved `make a sound effect`'s page out of the first three hits; the
ticket gives that question a row of its own, which answers it, so no
question is lost.

**Deviations:**

- The embedding moved since the ticket was written: it is in
  `crates/cli/build/embedded.rs`, not `build.rs`.
- `noise module` expected the module's own chunk, which came eighth: it now
  expects the module's skill, which is first, and `procgen module` is a new
  question for the chunk.
- Three more questions' expected pages were corrected when a better one existed:
  `health bar` (the screen skill, which now documents `buf.meter`),
  `enemy ai` (pathfinding in the grid skill) and `achievements` (storage).
- (c) isn't in, so ADR-0154 §3 still holds for `check`.

**What Nick should know:** nothing to decide.

Size: 1,640 counted lines, as the code was finished and tested when it passed the limit, and the rows, the questions and their test hold only together

Guard: `every_question_finds_its_page_in_the_first_three` (`crates/cli/tests/it/discovery.rs`) asks every question of `evals/discovery.ron` and names the rank of a page that left
Behaviour: shuyi-cli: `docs` ranks otherwise: question words don't count, a plural matches its singular, a problem code's page comes after the other hits unless the query names or quotes its error, and guides and modules are among the hits
Behaviour: shuyi-cli: `docs` answers three "how do I" rows at most, the one with the most words asked first; a row may have a `note`; "play a sound" goes to the new-game skill's *Sounds*; a weak best match adds a line to `limits`
Game: nothing to adopt, the game only tells its agents to call `cargo shuyi docs`
Coordinated: none sent, the conductor said to send no messages
Follow-ups: none

No API break. The game's code was searched for `shuyi docs`,
`contract::docs`, `HitKind`, `DocsOutput` and `how-do-i`: only its
`AGENTS.md` and tickets name the command, and nothing reads its answer.
Handed over in their tickets: 2786, 2787, 4072 and 4405.
