---
id: "4413"
title: "An agent starts from an llms.txt of 10,000 bytes and fetches one topic's docs, each topic a file under a cap of its own"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/xtask/src/llms.rs", "crates/xtask/src/llms/**", "crates/xtask/src/main.rs", "crates/xtask/src/usage.txt", "site/data", "site/llms-header.md", "site/README.md", "docs/README.md", ".github/workflows/ci.yml", ".claude/skills/run-gates/reference/tickets.md"]
---

# 4413 — An agent starts from a small llms.txt and fetches one topic's docs

## Context

Nick, 2026-12-31, on a plan to keep `llms-full.txt` under its cap: "this is
overall good but I think still 100,000 pre-fill is too much, we should be
partitioning and having search strategies better than this".

Read on the live site that day (commit `e659e9a`):

- **`llms-full.txt` is 399,852 bytes**, about 100,000 tokens, and capped at
  400,000 (`FULL_BUDGET_BYTES`, `crates/xtask/src/llms.rs`). Any chapter's
  growth fails every PR.
- **`llms.txt` is 35,291 bytes**, a line for each page: the how-to pages
  8,213, the problem codes 7,953, the API 6,398, the guides 3,463, the book
  2,799, its hand-written header 2,746.
- The project's pages and the how-to pages are already out of
  `llms-full.txt` (`for_agents`, by their section's kind; ADR-0090 §5),
  so linking the tutorial frees nothing. What fills the file is the ten chapters, 355 KB.
- Three chapters are over 40,000 bytes alone: *The frame and skins* 52,950,
  *Targets and export* 49,694, *A game and its screens* 45,934. So a topic
  can't always be whole pages.

This is the first of two tickets. It adds the small index and the topics.
4414 then sends new games to them and to `shuyi docs`, once the search is
good enough (4071, 4072). ADR-0197 set the cap and its margin.

## Nick input

None.

## Scope

**In:**
- **The parts, as data:** `site/data/doc-parts.toml`, a `[[part]]` each with
  `id`, `title`, `answers` (one line: the questions it answers, in a game
  maker's words) and `pages`. `cap` at the top is 40,000 bytes.
- **An entry of `pages`**, its path from `site/content/learn/`, is a page
  (`book/actions.md`), or a page from one
  `##` heading on (`book/rules-as-commands.md#scenes-that-wait`), which runs
  to the page's next entry in any part, or to its end. A page with such an
  entry has a plain one too, for its start. A part may take a page's sections
  in turns with another part (`pictures` and `frame` do). Only `##` cuts.
- **Each part is one file**, `/llms/<id>.md`: its title, a line per page
  linking its twin, then the text `llms-full.txt` holds for them (the
  newcomers' passages left out), in the TOML's order, split by `---`. A link
  to an anchor of the same page goes to its twin's, as the heading may be in
  another part.
- **The check**, in `cargo xtask llms` (CI's `site` job). It fails, naming
  the page or the part, on: a page `llms-full.txt` holds that is in no part;
  a page or a section in two; an entry whose page or heading isn't there, or
  whose page `llms-full.txt` doesn't hold; a cut page with no plain entry; a
  part over the cap. A part within 2,000 bytes of it warns.
- **The first parts**, with the bytes measured on 2026-12-31. The worker
  follows the headings as they are then:

  | Part | Holds | Bytes |
  | ---- | ----- | ----- |
  | `start` | Learn, the playground, the book's page, *Quick start*, *Fast compiles* | 24,000 |
  | `words` | *Coming from another engine*, *Glossary* | 19,500 |
  | `frame` | *The frame and skins*, less the next row | 30,500 |
  | `pictures` | its pictures, text off the grid, widgets, rows and columns, motion | 22,400 |
  | `screens` | *A game and its screens*, less the writer's preview | 36,300 |
  | `story` | the writer's preview; from *Rules as commands*, *Scenes that wait* and *Quests over the story* | 20,700 |
  | `rules` | the rest of *Rules as commands* | 28,200 |
  | `input` | *Actions, never keys* | 25,500 |
  | `assets` | *Assets and formats* | 33,400 |
  | `saves` | *Saves and settings* | 33,400 |
  | `testing` | *Testing* | 33,700 |
  | `tools` | *Tools for agents* | 26,900 |
  | `export` | *Targets and export* up to *On GitHub* | 29,000 |
  | `release` | the rest of *Targets and export* | 20,700 |

  Sound and online play have no page of their own today: the `answers` of
  `screens`, `saves` and `assets` name sound, and online play is the how-to
  list's (`shuyi-net`).
- **Pages read one at a time stay out of the parts:** the project, the
  guides, the how-to pages and the problem codes. The twin of each of these
  four sections' own page ends with the list of its pages, their
  descriptions with them, and `llms.txt` has one line for the section. The
  list `llms-full.txt` holds (`lookup_list`) stays as it is.
- **`llms.txt` is at most 10,000 bytes** (`INDEX_BUDGET_BYTES`, an error
  above it): the header (its "start with *Quick start*, under *The book*"
  names the part instead), a sentence saying that in a game `cargo shuyi docs
  <words>` comes first, a line per part with `answers` and its size, a line
  per list, the contract, the changes, the API, the released versions and
  the optional reading. The API's list of crates moves whole to
  `/llms/api.md`, behind one line.
- **`check_links`** reads the parts, the lists and `/llms/api.md` too, every
  link in them, and names the file: the links it checks today move there.
- **`llms-full.txt` stays, with no cap.** `FULL_BUDGET_BYTES` and
  `FULL_MARGIN_BYTES` go. It stays because each release attaches and attests
  it (`release.yml`, `site/fetch-released-docs.sh`), and 2829 may
  link that copy to show an old text. `llms.txt` names `main`'s once, under *Optional*, as a
  download with its size, not a file to read whole. Released copies don't
  change.
- **A new ADR** supersedes ADR-0197 §2 and §3 and the part of §1 that
  keeps a line in `llms.txt` for each page read by name.
- **Either order with 4408:** if 4408 is done, use its list on the codes'
  page for the other three, and drop `extra.by_name` and the section's weight,
  which nothing reads any more; its examples' lines stay. If not, this
  ticket gives the codes their one line and their list, and 4408 adds the
  examples' lines alone.
- **Either order with 3989:** if 3989 is done, its rule holds each part's
  cap and the index's, in place of `llms-full.txt`'s: a cut page's bytes are
  counted by section, so a PR in one topic never fails for another's. If
  not, a part over its cap fails every PR, as `llms-full.txt` does today,
  and 3989 takes the parts when it lands.
- **Either order with 3439:** if 3439 is done, its words on the API's files
  and their sizes move to `/llms/api.md`; if not, 3439 writes them there.
- **Either order with 2888:** if 2888 is done, a planned guide's `Planned: `
  shows in the guides' list; if not, nothing to do (the list prints each
  description, and 2888 changes it).
- **Either order with 3763:** if 3763 is done, its count of docs use in the
  `release-smoke-test` skill also names a file under `/llms/` and a page a
  list links; if not, 3763 writes it so.

**Out (do not do):**
- What a new game's `AGENTS.md` and the book say to read: 4414.
- The search and its ranking: 4071. Opening a page: 4072.
- Splitting or moving the book's chapters: 2891 splits chapter 2, and the
  check then asks for its new page's part.
- Parts for a released version: its `shuyi docs` answers from its own
  embedded docs.

**Estimated size:** about 950 lines (code 380, tests 320, docs and data 250).

**Split:** past 1,000 lines, split off `/llms/api.md` into a new ticket.

## Implementation steps

1. `crates/xtask/src/llms/parts.rs`: read the TOML, cut a twin at its `##`
   headings outside fenced code, and answer the parts' texts or the errors.
   The anchor follows the corpus's `slug`
   (`crates/cli/src/contract/docs/corpus.rs`), which `llms` can't call: xtask
   also builds without `shuyi-cli`. Copy the rule, with a test behind the
   `engine` feature that holds the two equal on every heading of Learn.
2. In `run`: `full_twins` gives each page's text. Pass it to the parts, then
   write the files in `write_site`. `--full-only` reads no parts.
3. `llms_txt` writes the lines above. The four sections' twins end with their lists.
   The xtask test that holds the corpus to the twins compares headings and
   snippets, so a list doesn't change it: check that.
4. Take the full file's budget out of `Env`, `main.rs`, the usage text,
   `ci.yml`'s comment and `run-gates`' `reference/tickets.md`.
5. The ADR (`write-adr`), *The docs for agents* in `site/README.md`, and the
   docs map's row for the docs as agents read them.

## Acceptance criteria

- [x] On the built site `llms.txt` is at most 10,000 bytes and every
      `/llms/<id>.md` at most 40,000. The notes give each one's bytes.
- [x] Every page `llms-full.txt` holds, but the lists' own pages, is in
      exactly one part, and the parts together hold every section of them.
- [x] A new Learn page in no part fails the `site` job with the file to edit.
- [x] Every page `llms.txt` listed before is linked from `llms.txt`, a part
      or a list, and each of those links is checked.
- [x] `cargo xtask llms` passes on a fixture whose `llms-full.txt` is over
      400,000 bytes.
- [x] `--full-only` writes the same file as before but for its first
      paragraph.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cut (a heading in a code block, two entries of one page in one
  part and in two, a page with no plain entry), and each error of the check.
- Unit: the index over its budget; a part at, near and over its cap.
- Snapshot: the fixture site's `llms.txt`, one part and one list.

## Completion notes

`cargo xtask llms` writes the topics (`crates/xtask/src/llms/parts.rs`) from
`site/data/doc-parts.toml`, the lists at the end of the four sections' twins,
`/llms/api.md` and a small `llms.txt`. `llms-full.txt` has no cap. ADR-0292.

**The caps are held by 3989's rule** (ADR-0291), which was merged first:
`crates/xtask/src/llms/growth.rs` cuts the base's Learn by the base's list, so
over a cap only the branch that grew that topic, or `llms.txt`, fails, and the
error names the pages and sections it grew. `llms-full.txt`'s budget and margin
are gone, with their tests moved to a topic.

**Bytes**, with `main` of 2026-12-31 (`2472c27`) merged: `llms.txt` 8,313
(35,062 before), `api` 6,430. Each topic, and the same with the docs of 13
waiting PRs merged over it (#1225 #1237 #1238 #1206 #1263 #1246 #1247 #1249
#1260 #1270 #1271 #1275 #1277, both sides of a conflict kept):

| Topic | Now | With the 13 PRs | Room then, of 40,000 |
| --- | --- | --- | --- |
| `start` | 24,096 | 24,096 | 15,904 |
| `words` | 19,682 | 19,682 | 20,318 |
| `frame` | 29,583 | 29,645 | 10,355 |
| `pictures` | 22,338 | 22,338 | 17,662 |
| `screens` | 31,102 | 30,181 | 9,819 |
| `text` | 10,049 | 14,251 | 25,749 |
| `story` | 20,957 | 20,574 | 19,426 |
| `rules` | 27,845 | 27,845 | 12,155 |
| `input` | 24,762 | 24,762 | 15,238 |
| `assets` | 30,537 | 30,802 | 9,198 |
| `saves` | 13,699 | 14,776 | 25,224 |
| `settings` | 20,935 | 20,697 | 19,303 |
| `testing` | 32,841 | 32,841 | 7,159 |
| `tools` | 26,302 | 26,302 | 13,698 |
| `export` | 28,268 | 28,268 | 11,732 |
| `release` | 20,964 | 20,989 | 19,011 |

`screens` would have been 41,240 with those PRs, so `text` was split from it,
and `settings` from `saves`.

Checked by a script on that build: each of the 187 links `llms.txt` had is in
the new one, a part, a list or `api.md`, and each `#` and `##` heading of
`llms-full.txt` but the guides' and the codes' own pages is in a part.

**Deviations**
- *Before you start*, written whole for a newcomer to programming, is in no
  part and no list, so it keeps a line in `llms.txt`, as any such page does.
- The ticket gave no words for `llms-full.txt`'s first paragraph. It sends a
  game to `cargo shuyi docs`, and says that `llms.txt` is `main`'s: a released
  copy is read too.
- Past the split point (`/llms/api.md`), nothing was split: it is about 30
  finished and tested lines.
- No topic warns close under its cap. The first form of this change did, and
  ADR-0291 found that nobody acts on a warning every PR shows.

**For Nick:** `testing` has the least room, about 7,000 bytes. When a topic is
full, move a section to another part in the list.

Size: 1,810 counted lines, the new files, their check and the growth rule on them are one: without the rule, each topic's cap would fail every PR as the old one did, and about 400 lines are its tests
Book: none, *Tools for agents* and the other pages that name the files are 4414's
Skills: none, no schema, template, format or problem code changed
Follow-ups: none

The game's code names neither file but in its record of engine pins
(`gh search code`, `llms.txt` and `llms-full.txt`): nothing there changes.
