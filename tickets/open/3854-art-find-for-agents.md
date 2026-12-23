---
id: "3854"
title: "art-pick --find: an agent searches the CC0 list by words and kind, gets a contact sheet of the matches as one picture, and copies its pick with credits in one call"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3495"]
nick_input: none
completed:
touches: ["docs/contract.md", "skills/shuyi-import-art/SKILL.md"]
---

# 3854 — art-pick --find: agents search the CC0 list

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 7) found that Talos Engine's agent searches about 7,300 free assets
and imports one in a single call with a licence check (`library.search`,
`library.import`; `https://docs.talosengine.ai/latest/api/tools/index.html`).

3495 builds Shuyi's CC0 art picker: a checked-in list of CC0 packs with
their hashes, a local page where a **person** picks sprites and sounds,
the files copied in with credits, and the pick as JSON. Its MCP op
`art_pick` only lists packs and returns the last pick, because, as 3495
says, an agent can't choose art by taste. That leaves an agent working
alone, or asked for "a knight and a slime", with no way to find
anything. This ticket adds a search the agent can run and look at,
without taking the person's page away. 4053 (a person's own bought
packs) is a different source and isn't touched.

**What there is to search.** 3495's entry for a pack has its title,
author, links, the zip's SHA-256, its license, its `kinds` and its
`tile_size`. It has no list of the pack's files, and a pack is downloaded
only after a person says yes at the prompt. So on a fresh machine an agent
working alone would search nothing. This ticket adds an index of each
pack's file names to the repository. It holds facts about the files and
none of the art (`AGENTS.md`, rule 7).

If Nick's decision in 3495 is no, there is no list to search: propose
closing this ticket.

Amended 2026-12-22 (audit): the search reads a checked-in index of the
packs' files, so it answers before anything is downloaded, and the
per-file hash check, which nothing could compare with, is gone.

## Nick input

None.

## Scope

**In:**
- **The index:** `tools/art-index/<pack id>.txt`, one line a file: its
  path in the pack, its size in bytes and its kind (a picture bigger than
  one tile of the pack's `tile_size` is a sheet). `cargo xtask
  check-art-packs --index <zip>` writes it, after checking the zip
  against the entry's `sha256`. CI checks that every pack has one and its
  form, and never fetches. All of them together stay under 300 KB, which
  the check holds. About 15 packs of hundreds to thousands of files is an
  estimate, not a measure: if they don't fit, leave out the sizes first.
- The published `shuyi-cli` finds the index the way it finds 3495's list:
  neither can be read from `tools/` in an installed CLI.
- `shuyi art-pick --find "<words>" [--kind sprite|sheet|sound|font] [--max N]`:
  searches the index by the files' names and folders and the pack's title,
  ranks matches by how many words they hold, and answers each match's
  pack, path, size, kind and whether its pack is fetched.
- **The contact sheet:** one PNG of up to 32 pictures among the matches,
  numbered, from fetched packs only.
- **`needs_fetch`:** for each pack with a match that isn't fetched, the
  answer names the pack, its source, its files' size (the index's sum)
  and the command a person runs to approve it (3495's `art-pick --pack
  <id>`). `--find` downloads
  nothing.
- `shuyi art-pick --take <pack>:<path>...`: copies those files into the
  game and writes their credits exactly as a pick from 3495's page does
  (the same code path). A pack that isn't fetched is refused with the same
  command. A fetched pack was checked against its zip's SHA-256 when it
  was unpacked, so no file has a hash of its own.
- The MCP op `art_pick` gains `find` and `take`, and returns the
  contact sheet as an image.
- The `shuyi-import-art` skill: with a person present, the page; alone,
  `find`, ask the person once for the packs in `needs_fetch`, look at the
  sheet, `take`.

**Out (do not do):**
- Any asset not on 3495's CC0 list; downloading a pack without the
  person's yes.
- Tags, written by a model or by hand: the packs' own words only.

## Implementation steps

1. Read 3495's code: the list's format, how the published CLI reads it,
   its fetch and the copy-with-credits path.
2. The index: `--index`, its check and its size cap, then the listed
   packs' files.
3. The ranking, the contact sheet (integer layout, labels drawn with
   the engine's font), the answer type with `needs_fetch`.
4. `--take` through the pick's copy path.
5. MCP, docs, the skill.

## Acceptance criteria

- [ ] On a fixture list, `--find "slime"` answers the files with
  `slime` in their path first and a contact sheet with their numbers.
- [ ] With an empty cache, the same search answers the same paths and
  `needs_fetch`, with no contact sheet, and downloads nothing.
- [ ] `--take` of two of them copies them and writes the same credits
  file a page pick of the same two writes (byte for byte).
- [ ] `--take` of a path not in the index is refused, and so is one from
  a pack that isn't fetched, with the command that fetches it.
- [ ] `check-art-packs` fails a listed pack with no index, and an index
  past the size cap.
- [ ] A `shuyi-cli` built from its own package finds the list and the
  index.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the ranking; the contact sheet's layout; the index's check.
- Integration: `--find` and `--take` on a fixture list, with the pack
  fetched and with an empty cache.

## Completion notes
