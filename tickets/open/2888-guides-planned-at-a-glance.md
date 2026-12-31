---
id: "2888"
title: "The book's contents, each guide's top line and its description mark a planned guide"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2888 — The book's contents, each guide's top line and its description mark a planned guide

## Context

An outside review of the engine (2026-12-16) read the book and said its
guides' table of contents "suggests more range than the code has".
Checked here, it holds:

- `docs/guides/` holds 17 guides. One is ready (`top-down-grid.md`,
  `- **Status:** ready`). The other 16 are planned: top-down free,
  isometric, side view, hex grid, dungeon crawler, first person, third
  person, top-down 3D, HD-2D, real-time strategy, visual novel, mystery,
  roguelike, party RPG, action RPG, and the move from top-down free to
  top-down grid.
- The source is honest. `docs/guides/README.md` lists them under
  *Built:* and *Planned, …*, and each page says its status under its
  title. `crates/xtask/src/guides.rs` rule 1 makes every guide carry the
  `Status` line, and rule 5 makes a planned one name an open ticket.
- The site drops the status. `guides::site_pages`
  (`crates/xtask/src/guides.rs`, about line 542) writes each guide's
  front matter with only `title`, `description` and `weight`. So:
  - the book's contents beside every page (`contents` in
    `site/templates/book-macros.html`) lists all 17 titles in the
    *guides* section, as it lists chapters, with nothing saying which
    work;
  - the line at the top of a guide (`where` in the same file) says only
    "The book";
  - each guide's `description` is its first sentence
    (`guides::description`). It is the page's meta description
    (`site/templates/base.html`) and its line in `llms.txt` (`cargo
    xtask llms`, a list per Learn section). First person's reads "A 3D
    world seen from the player's eyes, walked and looked around
    freely." An agent reading `llms.txt` before making a game can't
    tell it from a ready guide.
- The home page already marks Ready, In progress and Planned with the
  classes `status`, `status-ready`, `status-in-progress` and
  `status-planned` (`site/static/style.css`, about line 351;
  `site/templates/index.html`), so the look exists.

Each direction keeps its guide (D-2026-10-17.2, ADR-0009 §5). This
ticket only shows the status the guides already carry.

## Nick input

None.

## Scope

**In:**
- `guides::site_pages` reads each guide's facts (`guides::facts`) and
  writes `[extra]` with `status = "ready"` or `status = "planned"` into
  its front matter. It returns `Result<Vec<(String, String)>, String>`
  and fails, naming the file, on a guide whose facts don't read.
  `write_site` passes the error up.
- A planned guide's `description` starts with `Planned: ` (`Planned: A
  3D world seen from the player's eyes, …`). A ready guide's is
  unchanged. `guides::description` itself stays as it is: the prefix is
  added in `site_pages`.
- Order: ready guides first, then planned ones, each group in the
  README's order. The README already lists the built guide first; this
  keeps it true when a planned guide turns ready and nobody moves its
  link.
- Contents (`contents` in `site/templates/book-macros.html`): a page
  whose `extra.status` is `planned` shows `<span class="status
  status-planned">Planned</span>` after its title. Before the first
  planned guide, the list closes and a part line `<p
  class="book-side-part">Guides still to come</p>` starts a new list,
  as a part with a `title` does today.
- The top line (`where` in the same file): a page with `extra.status`
  adds ` · <span class="status status-planned">Planned</span>` or ` ·
  <span class="status status-ready">Ready</span>`.
- `site/check-build.sh`, after the build: for each `docs/guides/*.md`
  whose `Status` is `planned`, its page
  `public/learn/book/guides/<name>/index.html` contains
  `status-planned`. The book's landing page
  (`public/learn/book/index.html`) holds as many `status-planned` marks
  in its contents as there are planned guides. Each failure is an
  `::error::` line naming the guide.
- Docs: the module doc of `crates/xtask/src/guides.rs` (the
  `write_site` paragraph) and the `site-data` entry of
  `crates/xtask/src/usage.txt` (about line 712) say that the status is
  copied and how it shows.
- **Either order with 4402:** if 4402 is done, `guides::write_site`'s
  caller is `site_data::write_all`, which `site-data` and `book-pad` both
  run: return the new error through it; if not, the caller is `main.rs`'
  `site_data`, and 4402 moves it.
- **Either order with 4413** (an `llms.txt` of 10,000 bytes): if 4413 is
  done, the guides' lines are in the list on `/learn/book/guides/index.md`,
  so `Planned: ` is looked for there; if not, in `llms.txt`, and 4413 moves
  the lines.

**Out (do not do):**
- Changing which guides exist, their text or their statuses.
- The home page's cards and the README (2887).
- The pager: it still walks every guide, since a planned guide is still
  a page to read.
- `docs/modules.ron`'s statuses (3797).

## Implementation steps

1. Read `crates/xtask/src/guides.rs` (`facts`, `Status`, `description`,
   `site_pages`, `write_site`) and its tests
   (`crates/xtask/src/guides/tests.rs`, `links_on_the_site`).
2. In `site_pages`: parse the facts, sort ready before planned (README
   order within each), write `[extra]` with `status`, and prefix a
   planned guide's description. Make it return a `Result`, and update
   `write_site` and every caller.
3. In `site/templates/book-macros.html`: the mark and the part line in
   `contents`, and the status in `where`.
4. The check in `site/check-build.sh`.
5. The docs in *Scope*.
6. Run `cargo xtask site-data`, `site/check-build.sh` and `cargo xtask
   llms` on the built site. Read the First person line of `llms.txt`
   and the contents on two book pages, one a chapter and one a guide.

## Acceptance criteria

- [ ] Every guide page `cargo xtask site-data` writes has `status` in
      `[extra]` equal to its source's `Status` line.
- [ ] A planned guide's `description` starts `Planned: `, and the ready
      guide's is its first sentence, as before.
- [ ] In the built site, the book's contents on any book page marks each
      planned guide Planned and no ready one, and the planned guides
      come after a "Guides still to come" line.
- [ ] The top line of `learn/book/guides/first-person/` says Planned,
      and that of `learn/book/guides/top-down-grid/` says Ready.
- [ ] The line for First person in `llms.txt` (in the guides' list, once
      4413 is done) starts its description with
      `Planned: `.
- [ ] `site/check-build.sh` fails when a planned guide's page lacks the
      mark. Try it once by hand (drop the mark from the template, run,
      restore) and say so in the PR.
- [ ] A guide with no `Status` line makes `cargo xtask site-data` fail,
      naming it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/xtask/src/guides/tests.rs`): `site_pages` on a fixture
  README that links a planned guide before a ready one. The ready page
  comes first. Each page's front matter has its `status`. The planned
  page's description starts `Planned: `, and the ready one's doesn't.
  A guide with no `Status` line is an error naming it.
- Integration: `site/check-build.sh`'s new check, run by CI's site job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to 2888)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
