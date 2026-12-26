---
id: "3495"
title: "A CC0 art picker: a checked-in list of CC0 packs with their hashes, cargo shuyi art-pick serving a local page where a person picks sprites and sounds, the files copied into the game with their credits, and the pick as JSON"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 3495 — A CC0 art picker

## Context

An agent can't choose art by taste, and a person doesn't want to edit
files. Competitor:

- **Arcane**'s `arcane catalog` opens a local web page of about 50 CC0 Kenney packs with a cart. It blocks until the person clicks "Copy & Close", then prints the pick as JSON. Its `/sprite` and `/sound` skills copy the pack in and write the loading code (`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.1, §1.3). Its weakness: it scrapes kenney.nl pages, and its `assets` command was removed once for stale URLs.

What Shuyi has:

- credits (`crates/assets/src/credits.rs`; 2223 makes every file covered);
- `shuyi preview` and `shuyi web` serve local pages;
- `shuyi import` reads a file as every kind;
- rule 7 allows CC0 and CC-BY art (2223's `ART_LICENSES`).

Nothing finds art for a game.

Amended 2026-12-22 (audit): the list is built into `shuyi-cli`, and the
search by file name is 3854's.

## Nick input

**Decision** (the `ask-nick` skill, at the start; record it in `docs/decisions.md`):

1. May the engine's tool name and download other people's free art packs, by a list we keep (Kenney's CC0 packs first)? **Recommended: yes, CC0 only**, from the authors' own download links, each pinned by its SHA-256, never scraped.
2. Should the list take CC-BY packs too? Those need a credit line in the game, which the tool would write. **Recommended: not at first.**

A no to 1 ends this ticket: it becomes the picker over packs the person has already downloaded (the `--from <folder>` path only).

## Scope

**In:**
- `tools/art-packs.ron`: one entry per pack, with `id`, `title`, `author`, `url` (the author's page), `download` (a direct zip link), `sha256`, `license` (`CC0-1.0`), `kinds` (sprites, tiles, sounds, music, fonts) and `tile_size`. It starts with about 15 Kenney packs, each checked by hand on the day. `cargo xtask check-art-packs` checks the file's form and that every `license` is in 2223's art list. CI never fetches. The list is built into `shuyi-cli`, so an installed CLI has it without this repository.
- **`cargo shuyi art-pick [--pack <id>…] [--from <folder>] [--sounds]`** (`crates/cli/src/art_pick.rs`):
  - it downloads a pack only with the person's yes at the prompt, naming the file, the source and its size. It checks the SHA-256, then unpacks into the user's cache, never into the game;
  - it serves a local page (on the `preview` server's code path, bound to 127.0.0.1) of the pack's pictures at 2× and its sounds with play buttons. The person picks and presses *Done*;
  - it prints the pick as JSON: for each file, its pack, its path in the pack, its size and, for a sheet, its tile size;
  - with `--into <game>`, it copies the picked files to `crates/game/files/picked/<pack>/` and adds or extends a credit per pack in the credits file (`FileCredit` with `files`). **Either order with 2223:** if 2223 is done, the credit carries `files` and `Origin::Drawn`; if not, it carries the fields `FileCredit` has, and 2223's `uncovered` covers the files later.
- The MCP op `art_pick` only *lists* the packs and returns the last pick's JSON. It never opens a page itself, because a person picks.
- `skills/shuyi-import-art/SKILL.md` *Pick free art*: run `art-pick`, read its JSON, then `import`, `palette fit` (3801, if done) and `art-sheet` (3494, if done).

**Out (do not do):**
- Scraping any website, or a hosted catalog.
- Bought, non-commercial or share-alike packs (rule 7). A person's own
  bought packs copied into a game's private files are 4053's, which waits
  for this ticket.
- Any pack's files in this repository.
- Searching the packs by their files' names, and the index of those names:
  3854 does it.
- Writing a game's loading code (the skill shows it).

**Estimated size:** about 1,100 lines (code 550, tests 300, docs and data 250).

**Split:** past 1,000 lines, split off the sound column and the `--into` copy into a new ticket.

## Implementation steps

1. Read `crates/cli/src/preview.rs` and `web.rs` (the local server), `sha256.rs`, `credits.rs`, `project.rs`, and how `doctor` asks before acting.
2. `art-packs.ron` and its xtask check.
3. Download with the prompt, the hash and the cache; unpacking (check that a zip crate is already in the lock file and permissive; if none is, name it with its license and how it was checked).
4. The page and the pick; the JSON.
5. `--into`, the credits, the op, the skill and the book.

## Acceptance criteria

- [ ] A pack whose download doesn't match its `sha256` is refused and nothing is unpacked.
- [ ] With no yes at the prompt, nothing is downloaded.
- [ ] A fixture pack in `--from` mode gives a pick JSON listing exactly the files clicked (a headless test drives the page's form posts).
- [ ] `--into` copies the files and writes a credit that `cargo shuyi check` accepts.
- [ ] `check-art-packs` fails an entry with a license outside the art list.
- [ ] Nick's answer is in `docs/decisions.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the list's check; the hash check; the pick's JSON.
- Snapshot / integration: `--from` with a fixture pack end to end; `--into` with `check`.

## Completion notes
