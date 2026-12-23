---
id: "2898"
title: "Each page of the box pusher shows or links every line its step adds, and its hints pass"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2850"]
nick_input: none
completed:
---

# 2898 — Each page of the box pusher shows every line its step adds

## Context

A newcomer types the box pusher from its ten pages
(`site/content/learn/book/box-pusher/`). Each step's finished code is in
`site/tutorial/<step>/`. A script compared each step's folder with the
one before and looked for each added line on the step's page (2026-12-21,
comments and lock files left out, and files the page links left out).
These lines are on no page, so a reader who types what they see gets a
build that fails:

- **Step 3:** `board.rs:7`, `use shuyi::core::{Dir, TurnRules};`, and
  `:17`, `use crate::rules::{Command, Puzzle};`.
- **Step 4:** the text of two refusals (`rules.rs:67-68`).
- **Step 6:** 12 lines of `level.rs` (imports, tests), 4 of
  `tests/board.rs`. **Step 7:** 5 lines of `tests/board.rs`.
- **Step 8:** `use` lines in `board.rs:20` and `stages.rs:8` and `:13`,
  and the 22 lines of `tests/it/main.rs` that hold the sound's test,
  which the page's own table promises.
- **Step 9:** `ron` in both `Cargo.toml`s (`Cargo.toml:27`,
  `crates/game/Cargo.toml:46`). `tools.rs:167` calls `ron::from_str`, and
  the step's table of files names neither. Also the imports of `rules.rs`.

The very first exercise has a wrong hint. `01-new.md:641` says to put
`"p"` "in place of `"z"`, or beside it". Beside it, the game refuses the
file: `action "Confirm" has 4 keys; at most 3 are allowed`
(`crates/assets/src/keymap/tests.rs:805`). `site/exercises/01-new.rs`
tests only the replacement.

CI's `cargo xtask tutorial-steps --check` compares the folders with the
patches. Nothing compares either with the pages.

2850 comes first because it changes every step's files and the prose of
steps 1, 2, 5 and 6: this comparison made before it would be made twice.
Take the list above again from the check, not from this page.

Amended 2026-12-22 (audit): blocked by 2850, a link to a folder no longer
counts as showing a file, and the walk covers every step.

## Nick input

None.

## Scope

**In:**
- **The pages.** Each added code line is shown, or its file is linked at
  that step (`site/tutorial/<step>/…`) with a line saying to copy it. A
  test file or a long table may be linked. An import a reader needs is
  shown with the code that needs it. Step 9's table gets its two
  `Cargo.toml` rows and the `ron` line.
- **The guard:** `cargo xtask check-book` (`crates/xtask/src/book.rs`)
  compares each step's folder with the one before it. It fails on an
  added line of code that is neither in the page's text, nor in a snippet
  the page includes, nor in a file the page links. Only a link to the file
  itself counts (`blob/main/site/tutorial/<step>/<file>`); a link to a
  folder doesn't. Step 2's page links its whole folder twice
  (`02-board.md:38` and `:437`), so it would pass with nothing shown.
  The failure names the page, the file and the line. Comments, blank
  lines, lock files and `ANCHOR` marks don't count. A change a page tells in prose ("replace `UiAction` with
  `Action`", step 5) is shown as one line of code.
- **Hints:** step 1's says "in place of" alone. Read every other hint and
  try what it says. Where a hint offers two ways, `site/exercises/` tests
  both.
- **Step 10** (`10-ship.md`): *Where next* links the chapters its ideas
  need (Time in rules and Luck in chapter 5, then 6 and 7). *Put it on
  Pages* links chapter 9's *On GitHub*, and says how to upload the zip of
  `cargo shuyi export web --release` to a host by hand. **Either order
  with 2786:** if 2786 is done, its links are there: leave them; if not,
  write these, and 2786 adds its recipes beside them. **Either order with
  3357:** if 3357 is done, *Put it on Pages* has its exact commands:
  leave it; if not, write this short route, and 3357 replaces it.
- **Chapter 6** (`games-and-screens.md:228`) teaches
  `play_music("garden")`. One sentence says it needs a game with its own
  `GameData` today. **Either order with 2384:** if 2384 is done, add no
  such sentence; if not, add it, and 2384 takes it out.

**Out (do not do):**
- Explaining every line, or raising a page's word cap to fit
  (`tools/book-budget.ron`): link the file instead.
- The steps' files against the game `shuyi new` writes (2850 does it).

**Estimated size:** about 500 lines (code 170, tests 130, docs 200).

## Implementation steps

1. Write the check first, and take its list as the work.
2. Fix the pages step by step, then the hints, step 10 and chapter 6.

## Acceptance criteria

- [ ] **Guard:** `check-book` fails when a line of code is added to a
      step's folder and not to its page, and names the page, the file and
      the line. It passes on all ten pages.
- [ ] A game made with step 1's `shuyi new` command and typed from the
      pages alone compiles after each of steps 2 to 10 (walked once, said
      in the completion notes).
- [ ] Every hint, followed as written, passes its exercise, and
      `site/exercises/01-new.rs` covers the hint's own answer.
- [ ] No page is over its cap in `tools/book-budget.ron`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the check on a fixture of two steps: a line shown, a line in a
  linked file, a line in an included snippet, a comment, a missing line,
  and a line whose page links only the step's folder (it fails).
- The exercises' tests for each way a hint gives.

## Completion notes

*(Filled in by the session that completes the ticket.)*
