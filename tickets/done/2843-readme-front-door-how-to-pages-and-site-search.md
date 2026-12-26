---
id: "2843"
title: The README is a front door, and the site has how-to pages
type: infra
milestone: MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: sign-off
completed: 2026-12-19
---

# 2843 — The README is a front door, and the site has how-to pages

## Context

A blind-spot audit of the engine (2026-11-23) found three gaps in how a
newcomer finds their way in. Each was checked against the code.

1. **The root README is a map for insiders.** `README.md` is 289 lines
   and about 2,900 words. It has no picture and no Rust code block. It
   links the website once (line 216, *Fast compiles*) and never links
   the book's quick start, `/api/` or `/examples/`. Its repository map
   spends rows on Dependabot, the advisory check, CodeQL, Scorecard and
   SonarCloud (lines 118–119). *The crates* says "game ADR-0063 §2"
   (line 132), an ADR of another repository. About 15 lines explain
   `DEPENDENT_WORKFLOWS` to a game's maintainer (lines 167–181). A
   reader from crates.io or a search meets all this before one line of
   Rust. Bevy, macroquad, Godot and LÖVE all lead with a picture, a few
   lines of code and links. The material for a better first screen
   already exists: `examples/hello-grid/preview.png` is an animated
   picture that a test keeps current (`examples/hello-grid/shuyi.ron`,
   `preview`), and the book's quick start has its code in
   `site/snippets/src/quick_start.rs`, which CI builds and tests.
2. **Task knowledge reaches agents only.** The skill pack, `skills/`,
   has 18 task guides (about 174 KB of `SKILL.md`), each with a worked
   example CI runs on a new game ([ADR-0043](../../docs/adr/0043-the-skill-pack-skills-at-the-root-worked-examples-run-by-the-xtask-check-skills-in-the-cli-and-the-pack-folder-as-the-plugin.md)).
   The website never publishes them. A person who wants "add a screen"
   or "import art" has the book's concept chapters, and nothing task by
   task.
3. **The site can't be searched.** `site/config.toml` line 11 has
   `build_search_index = false`. 2801 left search as a follow-up "if
   Learn grows" (`tickets/done/2801-*.md`, line 160). Learn now holds
   the book (27 pages), the problem codes' pages (`site/errors.sh`) and
   the book's project. No open ticket plans site search: the only
   search in `tickets/open` is a module registry (2526, 2809).

The docs map (`docs/README.md`, the `document` skill) gives each fact one
home. The README's row is "What the engine is, its crates, and where to
start". The skill stays the home of a task's steps: the site's how-to
page is generated from it, as `cargo xtask llms` generates the twins
(2808) and `site/errors.sh` the problem codes' pages (2802).

**Milestone:** MVP. Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it.

## Nick input

**Sign-off:** open the README on GitHub, read its first screen, and
say whether a stranger would know what the engine is and how to start.

## Open questions

- Q1 [fact] Are the ticket's names still right (it was written 2026-11-23)? | default: fix what moved | settled by doc: 19 skills in `skills/` (not 18); `README.md` is 320 lines; `quick_start.rs` has no anchor (`game` is at lines 35–41); 2786, 2844, 2880 and 3488 are open, so their *if not* branches hold
- Q2 [technical] Who writes the how-to pages: a new `cargo xtask how-to` or `site-data`? | default: `site-data`, which already copies the book's guides before Zola in `ci.yml`, `pages.yml` and the `site` gate | settled by agent: step 5
- Q3 [technical] The agent block holds the install line, but `site/llms-header.md` may not name the site's host (`check-build.sh`): how are the two "the same text"? | default: the header gives it by `install_line`, and `check-readme` compares after writing the shortcode out at the site's address, as `llms.txt` shows it | settled by agent: step N
- Q4 [technical] A link to a file of the skill "at the commit being built": `site-data` has no commit | default: `blob/main/`, as the book's guides link | settled by agent: step 5
- Q5 [technical] How are the how-to pages kept out of `llms-full.txt`? | default: `extra.skills = true` on the section, a `Kind` beside `project` in `llms.rs` | settled by agent: step 6

## Scope

**In:**
- **The README as a front door.** In this order, on its first screen:
  a one-line pitch; the status line, kept short; Hello, Grid's
  `preview.png`; a Rust block of about 15 to 20 lines; three commands
  (install the CLI, `shuyi new`, `cargo run`); and links to the quick
  start, the book, `/api/`, `/examples/`, the playground and `llms.txt`.
  Then, kept: what the engine is for, the crates in a short table, the
  first example, the license and the name.
- **What the first release is for** (Nick, 2026-12-01, `docs/decisions.md`,
  *what 1.0 is for*). The README's *what the engine is for* and the book's
  introduction say plainly that this release is for turn-based and grid
  games drawn as pixel art. Real time (free movement, collision, cameras
  and scrolling) and smooth, non-pixel 2D come in later releases. Say
  it in a sentence or two, and link the roadmap.
- **The README's code is tested.** Its Rust block is an anchored region
  of a file in `site/snippets/` (the crate `book-snippets`, which CI
  builds and tests), named by a comment above the block. A new xtask
  check fails when the block and the region differ.
- **The insiders' material moves out.** The repository map, the upkeep
  rows, the dependents' dispatch (`DEPENDENT_WORKFLOWS`) and the
  `api:` labels go to a new `docs/repository.md`. `CONTRIBUTING.md` and
  `AGENTS.md` link it. The README links it once, under *Working on the
  engine*. The game ADR citation goes, and so does any other mention of
  this repository's process (tickets, the game's tickets, Nick): the
  docs map's rule 4.
- **How-to pages generated from the skill pack.** A new Learn section,
  `site/content/learn/how-to/`, titled *How-to*: one page a skill, made
  from its `SKILL.md` before Zola runs and never committed. It is named
  apart from the book's *Guides* part (2004's direction guides), which
  answers another question.
- **How-to pages for the cookbook.** The how-to pages for people are
  also made from `examples/cookbook/` (2786): one page a recipe, from
  its `//!` task line and its code.
  **Either order with 2786:** if 2786 is done, generate them; if not,
  nothing to do for the cookbook pages (2786 writes the recipes, and
  this ticket's generator picks them up).
- If 2844 is done, the README's contributor links include
  `docs/architecture.md`.
- **Site search:** moved to 2893 at the **Split** line (steps 7 and 8).

- **The agent's first screen.**
  - Under the three commands, the README gets a block headed *For a coding agent*, of at most
    ten lines.
  - It is the same text as a new last paragraph of `site/llms-header.md`, which becomes the
    top of `llms.txt`.
  - It holds, in order:
    1. the one install line;
    2. `shuyi new <folder> --template blank` (one screen), or `--template grid` (a turn-based
       grid game);
    3. read the new game's `AGENTS.md` and `.claude/skills/shuyi-new-game/SKILL.md` before
       writing code;
    4. `cargo shuyi docs <words>` before guessing a type's or a function's name;
    5. `cargo shuyi check`, `cargo test` and `cargo shuyi run --act Confirm --frames 30` to see
       it work.
  - It ends with one sentence: "A request of one line is built as asked, with no questions;
    write what you assumed in `design.ron`."

  Why: Defold's agent manual and Roblox's `.md` pages give an arriving agent its steps. The
  blind race (3432) gives the agent nothing else.

  **From 3562 (done):** the install line is its one-command install, the install
  script's one-liner then the next command, as `cargo xtask check-install`
  (`crates/xtask/src/install_lines.rs`) holds it: add the README's *For a coding agent*
  block to that check's `DOCS`. **From 3582 (done):** the line ends with `shuyi setup
  --yes` (`install_lines.rs`'s `NEXT`). **Either order with 3488:** if 3488 is done, keep the `design.ron`
  sentence; if not, drop it, and 3488 adds it.

**Either order with 2880:** if 2880 is done, `cargo xtask check-docs`
fails a crate under `crates/` with no row in the README's crate table,
and a row naming no crate: keep one row a crate in the short table, and
point that check at the table if its heading changes; if not, nothing to
do (2880 adds the rows and the check).

**Out (do not do):**
- The `shuyi` crate root's whole-game example, the entry-point doc
  examples are 2842's (done), the docs.rs metadata 2872's (done). The README
  may reuse the crate root's game (`crates/shuyi/src/lib.rs`, *A whole
  game*).
- The examples gallery and writing the cookbook: 2786. The how-to pages
  pick up any skill it adds with no change here.
- An in-session docs search for agents (the `docs` contract operation
  over the CLI and MCP, and MCP resources) is 3412's; this ticket's
  search is the website's.
- The architecture overview, `docs/architecture.md`: 2844.
- Links from the book's item names to the API: 2845.
- `SECURITY.md`: 2005; the code of conduct and the issue forms: 1132
  (parked).
- Each crate's `readme` metadata for crates.io: 2005.
- Rewriting any skill. The skill is the source; a page that reads badly
  is fixed in the skill, in its own ticket.
- A search service, a hosted index, or a JavaScript build step.

**Estimated size:** about 1,200 lines (code 500, tests 300, docs 400).

**Split:** past 900 lines, split off steps 6–8 (site search) into a new
ticket.

## Implementation steps

1. **The README's code.** Pick the anchor in
   `site/snippets/src/quick_start.rs` that shows a whole small game
   (`game` is lines 37–58 today), or add a `readme` anchor there. Above
   the README's block write `<!-- snippet: src/quick_start.rs#<anchor> -->`.
   Add `crates/xtask/src/readme.rs`, run as `cargo xtask check-readme`
   and from `cargo xtask gates` (`crates/xtask/src/gates.rs`, the
   gates' table, and the `run-gates` skill's list). It fails, with the
   file and line:
   - a Rust block without the comment, or whose text differs from the
     region the comment names (read with the same anchor rule as the
     `snippet` shortcode, `crates/xtask/src/llms.rs`'s `anchored`);
   - a README with no image, or without links to the quick start,
     `/api/`, `/examples/` and `llms.txt`;
   - the words `game ADR`, `game's ticket` or `ticket NNNN` in the
     README.
2. **`docs/repository.md`.** Move there the *Map of the repository*
   table, the upkeep rows, the paragraphs on the `api:` labels and on
   `DEPENDENT_WORKFLOWS`, and any other part only a maintainer of the
   engine or of a dependent game needs. Grep the repository for links
   to the README's anchors that move (`README.md#`) and repoint them.
   `cargo xtask check-links` finds a broken one.
3. **The README.** Rewrite it in the order of the Scope. The commands
   are the quick start's own (`site/content/learn/book/quick-start.md`:
   `cargo install --locked --git … shuyi-cli`, `shuyi new …`, `cargo
   run`). Site links are absolute (`https://shuyi.dev/…`),
   as line 216's is today. Keep the crates table, and its rule "adds a
   crate, or changes what one is for" in the docs map. Aim for under
   150 lines.
4. **The docs map.** In `docs/README.md`: the README's row says what it
   holds now; a new row for `docs/repository.md` under *Engine
   developers*; a row for the how-to pages (generated from `skills/`,
   never edited). `cargo xtask check-docs` passes.
5. **The how-to pages.** Add `crates/xtask/src/how_to.rs`, run as
   `cargo xtask how-to --site site`, beside the problem codes' script:
   in `pages.yml` and `ci.yml`'s `site` job before `zola build` (and
   before `cargo xtask llms`), and in `site/check-build.sh`. The folder
   `site/content/learn/how-to/` goes in `.gitignore`. For each
   `skills/<name>/SKILL.md` it writes `<name>.md`:
   - front matter: `title` from the skill's first `# ` heading,
     `description` from its `description`, a `weight` in the pack's
     order (`skills/README.md`'s list, or by name);
   - a first line saying the page is written for a coding agent, that a
     person follows the same steps by hand, and linking its source on
     GitHub;
   - the body after the skill's front matter. A link to another skill's
     `SKILL.md` becomes that how-to page. A link to a file in the skill's
     folder (`example.ron`, `example/…`, `references/…`) becomes its
     GitHub URL at the commit being built. `{{` and `{%` are escaped
     for Zola: `skills/shuyi-balance-bots/SKILL.md` quotes a workflow's
     `${{ … }}`, which Zola would read as a shortcode.
   If 2786 is done, it also writes one page for each
   `examples/cookbook/examples/<task>.rs`: the title from the `//!`
   first line, the rest of the `//!` comment as text, then the code in a
   Rust block and a link to the file on GitHub.
   And an `_index.md`: a short paragraph on what the section is, then
   the list. Add a *How-to* heading to Learn's page
   (`site/templates/learn.html`).
6. **The twins.** The how-to pages get their twins and `llms.txt` lines
   like every Learn page. Leave them out of `llms-full.txt`, as the
   book's project is (`for_agents` in `crates/xtask/src/llms.rs`): an
   agent has the skills themselves, and 174 KB would crowd the 400 KB
   budget. Say so in the `NOT_FOR_AGENTS` comment and in
   `site/README.md`, *The docs for agents*.
7. **The search index.** In `site/config.toml`: `build_search_index =
   true`, and a `[search]` table with `index_format =
   "elasticlunr_javascript"` (Zola 0.21 writes `search_index.en.js` and
   `elasticlunr.min.js`). Turn `in_search_index` off for the playground
   and the News feed pages if they crowd the results. Check
   `elasticlunr.min.js`'s license from the file Zola 0.21.0 writes
   (elasticlunr.js is MIT), commit its text under `site/static/`, and add
   its row to `THIRD_PARTY_ASSETS.md`.
8. **The search box.** `site/static/search.js`, plain JavaScript with
   no build step, as the site's other scripts: a box in `base.html`'s
   menu that loads the index on first focus, lists the top results with
   their section (book, problem code, how-to), works from the keyboard
   alone, and ends with "Search the API docs for …" linking
   `/api/shuyi/?search=<query>`. Without JavaScript the box is hidden.
   In `site/check-build.sh`, check that the index exists and is under a
   budget: measure it once, set the budget at 1.5 times that, and write
   both in `site/README.md`.
9. **Docs.** `site/README.md`: the how-to section and the search (its
   rows in *What is where*). `skills/README.md`: one line saying each
   skill is also a page of the site.

N. `cargo xtask check-readme` also fails when the README's *For a coding agent* block differs from `site/llms-header.md`'s last paragraph.

## Acceptance criteria

- [x] The README's first screen has the pitch, Hello, Grid's picture, a
      Rust block, the three commands and the links of the Scope.
- [x] `cargo xtask check-readme` passes, and fails on a README whose
      Rust block differs by one character from its anchor, on one with
      no image, and on one that says "game ADR".
- [x] The README cites no game ADR, game ticket or ticket number, and is
      under 150 lines.
- [x] `docs/repository.md` holds the map and the upkeep material; the
      docs map has its row; `cargo xtask check-links` and `cargo xtask
      check-docs` pass.
- [x] The built site has `/learn/how-to/` and one page for each of the
      19 skills, each linking its source; a link between two skills goes
      from page to page; `zola check` passes.
- [x] `llms-full.txt` holds no how-to page and stays under its budget;
      each how-to page has its twin.
- [ ] ~~Searching the built site for "quick start" lists the quick start
      first, "SH0001" lists that problem code's page, and "rebinding"
      lists the input how-to page.~~ (not done: moved to 2893)
- [ ] ~~`search_index.en.js` is under the budget written in
      `site/README.md`, and `check-build.sh` fails past it.~~ (not done: moved to 2893)
- [ ] ~~`elasticlunr.min.js` has its row in `THIRD_PARTY_ASSETS.md` and its
      license text committed.~~ (not done: moved to 2893)
- [x] The README's *For a coding agent* block and `site/llms-header.md`'s last paragraph are
  the same text, and `cargo xtask check-readme` fails a test copy where they differ.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/readme.rs`): a README whose block matches its
  anchor passes; one character off fails with its line; a block with no
  comment fails; a missing image or link fails; "game ADR" fails.
- Unit (`crates/xtask/src/how_to.rs`): the title from the heading; a
  link to another skill becomes its page; a link to `example.ron`
  becomes a GitHub URL; `${{ x }}` comes out escaped; the skill's front
  matter is gone.
- Unit (`crates/xtask/src/llms.rs`): a page under `learn/how-to/` keeps
  its twin and is out of the full file.
- ~~Integration: `site/tests/search.mjs`~~: moved to 2893 with the search.

## Completion notes

**What was done.**

- **The README** is a front door of 148 lines: the pitch, a short status
  line, Hello, Grid's `preview.png`, a 15-line Rust block (the quick
  start's `game` and `main`), the install line, `shuyi setup --yes`,
  `shuyi new` and `cargo run`, the block *For a coding agent*, and links
  to the quick start, the book, the how-to pages, `/api/shuyi/`,
  `/examples/`, the playground and `llms.txt`. Then what the first release
  is for (turn-based and grid games drawn as pixel art, with real time and
  smooth 2D after it, linking the roadmap), the crates one line each, the
  first example, *Working on the engine*, and the license, owner and name.
- **`docs/repository.md`** holds what moved out: the map of the
  repository (with the upkeep rows), working on the engine (Linux setup,
  Codespaces, a game beside the repository, the examples' commands, the
  minimum Rust), and how a game follows the engine (the `git` dependency,
  the `api:` labels, `DEPENDENT_WORKFLOWS`). `CONTRIBUTING.md`,
  `AGENTS.md` and the README link it; the docs map has its row.
- **`cargo xtask check-readme`** (`crates/xtask/src/readme.rs`, in the
  `tickets` gate, CI's `tickets` job and `run-gates`' `tickets.md`): a
  Rust block needs `<!-- snippet: <file>#<anchor> -->` above it and the
  anchor's lines (`llms::anchored`, the shortcode's rule); a picture; the
  four links; no `game ADR`, `game ticket`, `game's ticket` or `ticket
  NNNN`; and the agent block equal to `site/llms-header.md`'s last
  paragraph. The anchor is `readme` in `site/snippets/src/quick_start.rs`.
- **The how-to pages** (`crates/xtask/src/how_to.rs`): `cargo xtask
  site-data` writes `site/content/learn/how-to/` from the 19 skills
  (git-ignored), ordered by `skills/README.md`, each with its title,
  description, a first line for whom it is written with its source on
  GitHub, its links to other skills made pages and to its files made
  GitHub addresses. Learn's page has a *How-to* heading; the section has
  `extra.skills = true`, which `cargo xtask llms` keeps out of
  `llms-full.txt` (a new `Kind::Skills`), with their twins and `llms.txt`
  lines kept.
- **The book's front page** says what this release is for.

**Deviations.**

- **The split:** steps 7 and 8 (the site's search, its index, box,
  license row and `search.mjs`) moved to 2893, at the ticket's **Split**
  line: this PR counts 1,383 lines without them. The title drops the
  search.
- **No `cargo xtask how-to` command:** `cargo xtask site-data` writes
  the pages, beside the book's guides it already copies, so `ci.yml`,
  `pages.yml` and the `site` gate needed no new step (Q2). The site gate
  now also runs on a change under `skills/`.
- **Links to a skill's files point at `blob/main/`,** as the guides'
  do: `site-data` has no commit (Q4).
- **The escape:** Zola 0.21 shows a workflow's `${{ … }}` as written,
  and would show its escape `{{/* … */}}` literally (checked on a build
  of the pack's pages), so only a `{{` or `{%` opening a shortcode's call
  (a name, then `(`) is escaped. The test checks `${{ x }}` comes out
  as written, and `{{ youtube(id="x") }}` escaped.
- **The agent block's install line:** `site/llms-header.md` may not name
  the site's host, so it gives the line by `install_line`, and
  `check-readme` compares after writing it out as `llms.txt` shows it
  (Q3). The README's copy is in `check-install`'s `DOCS` already (the
  README), so no new entry there.
- **No `design.ron` sentence:** 3488 isn't done; its ticket now says to
  add it to both copies.
- **No cookbook pages:** 2786 isn't done. The generator doesn't pick up
  recipes by itself, so 2786 now says to add them to `how_to.rs`.
- **No `docs/architecture.md` link:** 2844 isn't done; its ticket now
  says where to add it.
- **The ticket was 26 days old** (Q1): 19 skills, not 18; `quick_start.rs`
  had no anchor, so `readme` is new, with `main` moved up beside `game`.
- **`llms-full.txt` warns near its budget** (390,216 bytes of 400,000,
  under its 20,000 margin) on this branch; this change adds about 700
  bytes (the book's and Learn's new paragraphs, the full file's intro).
- **Hand-overs to open tickets** whose README sections moved: 2016 (the
  map's rows go in `docs/repository.md`), 2889 (its section goes above
  *Working on the engine*, the README kept near its size), 3073 and 3338
  (no *Targets* paragraph in the README now), 2880 (the short table).

Follow-ups: 2893

Book: the book's front page (`site/content/learn/book/_index.md`) says
what this release is for; no public item changed.

Skills: none, no skill changed; the pack's README gains one line saying
each skill is also a page of the site.

No break.

Coordinated: 4236 (#1072 adds the `xtask-tests` job and an `xtask` gate row; 2843 adds no gate row, only a step of "tickets' checks"; whichever lands second merges main and runs `cargo xtask check-context --write`)
Coordinated: 3529 (#1075 makes the README's *The name* the name's home; 2843 keeps that section; whichever lands second takes 2843's Out line on `SECURITY.md` as #1075 wrote it)
Coordinated: 3512 (#1080 dropped its docs/README.md row, which would have passed the file's context cap beside 2843's, and reaches its runbook through docs/releasing.md; in 2005 the two touch different lines)
Coordinated: 4239 (its PR adds two steps to "tickets' checks" and the `tickets` job, as 2843 adds check-readme; whichever lands second keeps both sets of lines and runs `cargo xtask check-context --write`; check-readme needs no class in its reuse rule, as `tickets` runs on every push)
Told: `local_8e88937a-1b04-46b6-8c4a-06698f6f980c` (4236), `local_6a3d4c1e-8cbb-438f-8513-c3c90d580529` (4049), `local_3c49ae4e-3c5d-49a2-a5eb-899a8e00e94c` (3529), `local_f384ac5b-da6e-42f3-94c1-6477de4ca10f` (3761), `local_9b3e7c89-878f-412c-a1a6-16222a327adf` (2288), `local_e68daca1-cd73-4ec0-8ad6-6c8d116c3afe` (3512), `local_d0fb53c2-31c1-46f5-a82c-47d03044968c` (3591), `local_0e42053d-fa25-419c-b7f8-b3e580569d67` (3289).

**For Nick:** the sign-off. Open the README on GitHub, read its first
screen, and say whether a stranger would know what the engine is and how
to start.
