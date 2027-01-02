---
id: "3745"
title: "A new game's agent asks the docs before it reads the engine's source in cargo's checkout"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3439"]
nick_input: none
completed:
---

# 3745 — A new game's agent asks the docs before the engine's source

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:39] and [2:34]: in the last smoke run the agent read 311 KB before its first line, 141 KB of it source and the grid template, and called `docs` never.

- The "parked" wording is 2899's, and the order of `AGENTS.md` after the first section is 4907's. This ticket keeps *Before you write code* and the move of the new-game steps.
- **3439 first**, no longer in either order: `docs` must answer a signature before the file sends an agent there.

Steps to add:

a. `templates/shuyi-default/base/AGENTS.md`, *Which skill for what*: "Before a task, read its skill's `SKILL.md`" becomes "`cargo shuyi docs <what you want>` finds the part that answers. Open a whole `SKILL.md` only when that isn't enough."
b. `evals/discovery.ron`: "move freely", "camera follows" and "car that drifts" each find 2899's *Free movement today*.

**Done when**, besides the criteria below: the smoke run reads at most 80 KB before its first edit (it was 311 KB) and the engine's source 0 times (it was 17). A miss is written down, not hidden.

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, misses 2
and 7) gave a fresh agent the box-pushing task, the website's `llms.txt`
and the `shuyi` MCP server (61 tools, connected). It made a game that
passed 17 of the eval's 18 checks in 15 minutes, and in all that time it:

- never fetched `llms.txt`;
- never called one MCP tool, `docs` included, though the server's
  instructions say "Before guessing a type's, a function's or a file's
  name, call `docs`";
- never ran `cargo shuyi docs`, though the game's `AGENTS.md` listed it
  ("run it before guessing a type's or a function's name"), on line 101
  of that day's file, in a table of commands;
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

3792 (done) has since rewritten the game's `AGENTS.md`: 126 lines with no
table, held to 1,200 words by a test (`AGENTS_WORDS`,
`crates/cli/src/template/tests.rs`), since every session of every game
loads it. The `docs` line now stands in *Looking things up*, after the
layers and the gates. Nothing in the file says that the engine's source
is the last place to look, or names a book project to follow. No smoke
run has been made since, so whether the order of the file changes what an
agent does is what the run below finds out.

Related: 3486 gives a new game a read-only docs subagent and writes
`.mcp.json`; 3489 mines agent runs for words the docs search misses;
3487 records common mistakes. This ticket is the first thing an agent
reads in a new game.

The other file an agent reads first is the `shuyi-new-game` skill:
`README.md`'s step 2 for coding agents says to read it after `shuyi new`,
when about 100 of its 330 lines (installing `shuyi`, picking a linker,
answering the wizard) are already done.

Amended 2026-12-22 (audit): it moves the `docs` line to the top of the
file 3792 rewrote, in place of adding a second one above a table that is
gone, and moves the skill's making-a-game steps to a reference file.

**Seen again** in 0.1.1's smoke test (2026-12-27, `evals/smoke/0.1.1.md`,
misses 3 and 5), after 3792's shorter `AGENTS.md`: 0 web fetches, 0 MCP calls
and 0 `docs` runs, against 17 calls that read the source.

## Nick input

`None.`

## Scope

**In:**
- **The game's `AGENTS.md`**
  (`templates/shuyi-default/base/AGENTS.md`) has a short section *Before
  you write code* first after its introduction, of three points:
  - `cargo shuyi docs <query>`, or the MCP tool `docs`, before guessing a
    name: the bullet of *Looking things up*, moved here, not copied. The
    exit codes, `explain` and the MCP install line stay where they are;
  - the book's project to follow when the game matches one (the box
    pusher for a grid puzzle), named without a second link to the book,
    which the introduction gives;
  - the engine's source in cargo's checkout (`~/.cargo`) is the last
    place to look, after a `docs` query that found nothing.
- **A type's signature.** `cargo shuyi docs PlaytestPlan` gives a skill's
  page and not the signature, which is what the agent went to the source
  for. **Either order with 3439** (API items as `docs` hits): if 3439 is
  done, `docs` answers it, and *Before you write code* says so; if not, it
  names the API's text files on the site (`/api/<crate>.txt`), and 3439
  changes that line when it lands.
- **The word budget:** the file stays within `AGENTS_WORDS`, which isn't
  raised. If it passes, shorten another line.
- **`skills/shuyi-new-game/SKILL.md` leads with what a game already made
  needs.** Steps 1 and 2 (lines 47-158) move to
  `references/make-a-game.md`, with a one-line pointer in their place.
  The paragraph *On Linux, in a dev container or in a cloud agent's
  container* (lines 86-95) stays, since the game's `AGENTS.md` sends an
  agent to this skill for Linux setup.
  - `DOCS` in `crates/xtask/src/install_lines.rs` asks for the install
    lines in this `SKILL.md`: point it at the new file.
  - Keep the section names that open tickets cite.
  - Check that `cargo shuyi docs` and `skill://` serve the reference.
  - The saving is about 100 of 330 lines a read; tokens not measured.
- Re-run the release smoke test's box pusher (the `release-smoke-test`
  skill) and record in the completion notes how many times the agent read
  the engine's source and how many `docs` calls it made.
- **Either order with 4414:** if 4414 is done, the `docs` line this ticket
  moves also names `docs --read`: move it whole; if not, 4414 adds that
  where the line then is.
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

**Estimated size:** about 320 lines (tests 30, docs 290, most of it the
skill's moved text).

## Implementation steps

1. Write *Before you write code* in the template's `AGENTS.md`, and
   `docs/templates.md`'s note if it lists the sections. Bless
   `shuyi-cli`'s `plans.golden`, which a template edit changes.
2. Check whether 3439 is done, and write where signatures are found.
   Then move the skill's steps 1 and 2 to its reference file, point
   `DOCS` at it, and run `cargo xtask check-install`.
3. Run the smoke test (no tickets needed from it but new misses), and
   write the numbers in the notes. Run it once if 3763 isn't done; if it
   is, run it as 3763's rule says: two fresh sessions, or one with a
   log line saying why only one ran.

## Acceptance criteria

- [ ] In a new game's `AGENTS.md`, *Before you write code* is the first
      section and names `docs`, the book's project and the engine's
      source, in that order; `cargo shuyi docs` is explained nowhere else
      in it, and the word budget's test passes with its cap unchanged.
- [ ] The section says where an item's signature is found, and a session
      that follows it for `PlaytestPlan` reads the signature.
- [ ] `shuyi-new-game`'s `SKILL.md` keeps the Linux paragraph and points
      at `references/make-a-game.md` for installing and making a game;
      `cargo xtask check-install` passes, and `cargo shuyi docs` finds the
      reference's text.
- [ ] A smoke-test run after the change is recorded, with its count of
      source reads and `docs` calls against this run's 23 and 0.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed template, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the template's `AGENTS.md` has the section first (the
  template tests that read it).

## Completion notes
