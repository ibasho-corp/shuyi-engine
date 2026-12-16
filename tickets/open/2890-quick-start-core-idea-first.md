---
id: "2890"
title: "Quick start ends on the engine's one idea at about half its length, and a word budget keeps the book's pages from growing back"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2890 — Quick start ends on the engine's one idea at about half its length, and a word budget keeps the book's pages from growing back

## Context

An outside review of 2026-12-16, read from the website, found the book's
chapter it read "very long for one page", covering about nine topics, "so a
beginner is likely to get lost before reaching the core idea". Measured on
`main`:

- Chapter 1, `site/content/learn/book/quick-start.md`, is 4,069 words in
  12 sections: Try it, Install the tools, Install Rust, Make a game, Run it,
  Change something, What it is made of, When it goes wrong, In the browser,
  On GitHub, Next and Check yourself. Outside the newcomer notes, checks and
  exercises it is about 2,990 words.
- It never says the engine's one idea: the rules change only through
  commands, so the same seed and commands replay the same game, and a screen
  gives a view that a skin paints. A grep for `deterministic`, `replay` and
  `TurnRules` finds nothing. The idea is first taught in chapter 5,
  `rules-as-commands.md`, about 27,800 words into the book's order: Before
  you start, chapter 1, the project's intro, step 1, chapters 2 and 3, step
  2, then chapter 4.
- *What it is made of* (lines 279–404, 966 words) reads the files of a
  new game. Project step 1 (`box-pusher/01-new.md`, *The folder, from the
  outside in* through *The rest of the files*) reads the same files again.
- *On GitHub* (lines 440–486, 469 words) covers `cargo shuyi repos`,
  private file repositories, git's hooks, and `seed-target` and
  `trim-targets` for worktrees' build caches. None of that is needed on the
  first day.
- Readers from another engine meet "the frame" and "a skin" here and in
  chapter 2. Appendix A, `from-another-engine.md`, maps Shuyi's words to
  Godot's, Unity's, Bevy's, GameMaker's and PICO-8's
  (`site/data/engine-terms.toml`, 44 rows). Only chapter 10 links it, and it
  begins "you can skip it".

Nothing holds a page's length. The chapters run 2,952 to 7,325 words
(`targets-and-export.md`), and nothing stops them growing. So the fix comes
with a guard (`AGENTS.md` rule 14): a word budget per page of the book,
lowered and never raised, as `tools/context-budget.ron` holds what agents
read (ADR-0220's 5 % rule) and `tools/line-budget.ron` holds the template.

2891 does the same for chapter 2, using this ticket's
budget.

## Nick input

None.

## Open questions

- Q1 [technical] Where does *On GitHub* go? | default: its repository part (`cargo shuyi repos`, private files, `shuyi new`'s GitHub questions) into chapter 9, `targets-and-export.md`, as a section *On GitHub* beside the release build; its worktree paragraph (`seed-target`, `trim-targets`, hooks) into the appendix `fast-compiles.md` | open
- Q2 [technical] What does the budget count? | default: whitespace-separated words of the page's Markdown outside its front matter and outside `newcomer`, `check` and `exercise` blocks, code fences included, on pages with `[extra] chapter` or `[extra] step` | open

## Scope

**In:**
- **A section `## The idea`** in chapter 1, after *Change something*, in
  under 300 words. It says that the game's state changes only through
  commands, plain data, so the same seed and the same commands give the same
  game on every machine, and that this is where replays, undo, the bots and
  the state's hash come from (link chapter 5). It says that a screen says
  what it shows as plain data, a view, which a skin paints, and that tests
  read the view (link chapter 2). It ends with one line for a reader who
  knows another engine, linking appendix A.
- **What it is made of** leaves chapter 1. A paragraph of under 120 words
  takes its place, naming the folder's parts and linking step 1's *The
  folder, from the outside in*. Anything the section says that step 1
  doesn't goes into step 1, and the completion notes list what moved.
  `site/snippets/src/quick_start.rs` anchors that no page uses any more are
  deleted.
- **On GitHub** leaves chapter 1, as Q1 settles. Chapter 1 keeps one
  sentence linking it.
- **Install Rust** stays, with its platform-by-platform linker notes kept
  as they are, or folded into the `newcomer` notes they belong to.
- **Chapter 1 is at most 1,800 words** as the budget counts, from about
  2,990.
- **The budget:** `tools/book-budget.ron`, read by `cargo xtask
  check-book` (`crates/xtask/src/book.rs`):
  - one row per chapter and project step, `(page: "quick-start.md", words:
    1800)`, its cap;
  - a `default` cap of 3,500 for a page with no row;
  - a page over its cap fails, naming the page, its count and its cap;
  - a page 10 % or more under its cap fails too, naming the number to lower
    the cap to, as `template-lines --check` does;
  - a raise needs a `//` comment on its row saying why the words can't
    go to another page.
  The first caps are today's counts rounded up to the next 100, chapter 1's
  being 1,800.
- **Chapter 1 links chapters 2 and 5:** `check-book` fails the page with
  `chapter = 1` when it has no link to `rules-as-commands.md` and
  `frame-and-skins.md`.
- Links into moved anchors are repointed. Nine pages link
  `quick-start.md#what-it-is-made-of` (among them `assets-and-formats.md`,
  `games-and-screens.md`, `glossary.md` and `tools-for-agents.md`), and one
  links `#on-github`.
- The docs map (`docs/README.md`) gets a row for `tools/book-budget.ron`,
  beside `tools/context-budget.ron`'s. `site/README.md`'s *The rules* gets
  one line on the budget.
- **Either order with 3744:** if 3744 is done, its sentence in *Build the
  tools from source* stays. If not, leave that section as it is: 3744 edits
  it.

**Out (do not do):**
- Chapter 2's split (2891).
- Changing the order of the chapters or the project's steps.
- The project's steps matching a new game (2850), or the glossary's
  missing words (2851).
- The README (2843).

**Estimated size:** about 1,100 lines (code 150, tests 150, docs 800 with
moved passages counted twice), counted from the steps below and doubled.

**Split:** past 1,000 lines, split off the move of *On GitHub* (step 4) into
a new ticket, leaving chapter 1's cap at its count after the rest.

## Implementation steps

1. Read `site/README.md` (*The rules*, the newcomer marks, the quick
   checks), ADR-0090 and `docs/README.md`'s rows for the book.
2. Write `## The idea` in `quick-start.md`, in the book's voice. Bold no
   new word unless it has a glossary row, since `check-book`'s terms rule
   fails one without.
3. Compare *What it is made of* with step 1, paragraph by paragraph. Move
   what is only in chapter 1 into step 1's matching section, then replace
   the section with the short paragraph. Remove unused anchors from
   `site/snippets/src/quick_start.rs`, and run the `book-snippets` crate's
   build.
4. Move *On GitHub* as Q1 settles, and leave one sentence in chapter 1.
   Move any check in chapter 1's *Check yourself* that asks about a moved
   passage along with it. Chapter 1 keeps two or more, as `check-book`
   requires.
5. `crates/xtask/src/book.rs`: read `tools/book-budget.ron` (a `serde`
   struct read with `ron`, as `crates/xtask/src/context.rs` reads its
   file), count each chapter's and step's words as Q2 settles, and add the
   two rules (the cap, and chapter 1's links). Update the module's doc
   comment.
6. Write `tools/book-budget.ron` with every page's row from the check's own
   count.
7. Repoint the links. Run `cargo xtask check-book`, `cargo xtask
   check-links`, `cargo xtask check-docs` and the `llms` tests
   (`cargo test -p xtask llms`), and accept a changed twin snapshot with
   `cargo insta review` if the quick start's twin changed.

## Acceptance criteria

- [ ] `quick-start.md` has `## The idea`, under 300 words, linking chapter
      5, chapter 2 and appendix A.
- [ ] `quick-start.md` is at most 1,800 words as the budget counts it.
- [ ] *What it is made of* and *On GitHub* are no longer sections of
      chapter 1. Each passage they held is in step 1, chapter 9 or *Fast
      compiles*, and the completion notes list where.
- [ ] `cargo xtask check-book` fails a chapter or step over its cap, one
      10 % or more under it (naming the new cap), and chapter 1 with no
      link to chapter 5 or 2.
- [ ] Every chapter and step has a row in `tools/book-budget.ron`, or is
      under the default.
- [ ] `check-links` passes. No link points at a removed anchor.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/xtask/src/book/tests.rs`), on a temporary book folder: a
  page under its cap passes; one over fails with its count and cap; one
  10 % under fails naming the lower cap; a page with no row is held to the
  default; words in a `newcomer` block, a check and the front matter are not
  counted; chapter 1 without a link to `rules-as-commands.md` fails.
- The real book passes `cargo xtask check-book`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to 2890)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
