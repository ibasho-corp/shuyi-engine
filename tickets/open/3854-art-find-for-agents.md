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

## Nick input

None.

## Scope

**In:**
- `shuyi art-pick --find "<words>" [--kind sprite|sheet|sound|font] [--max N]`:
  searches the list's packs by their files' names, folders and the
  pack's tags, ranks matches by how many words they hold, and answers
  each match's pack, path, size and kind, and for pictures one contact
  sheet PNG of up to 32 matches, numbered.
- `shuyi art-pick --take <pack>:<path>...`: copies those files into the
  game and writes their credits exactly as a pick from 3495's page does
  (the same code path), checking each file's hash against the list.
- The MCP op `art_pick` gains `find` and `take`, and returns the
  contact sheet as an image.
- The `shuyi-import-art` skill: with a person present, the page;
  alone, `find`, look at the sheet, `take`.

**Out (do not do):**
- Any asset not on 3495's CC0 list; downloading packs not already
  fetched by 3495's step.
- Tags written by a model: the list's own words only.

## Implementation steps

1. Read 3495's code once done: the list's format, its fetch and the
   copy-with-credits path.
2. The index over the list's files (built on demand, cached under
   `target/`).
3. The ranking, the contact sheet (integer layout, labels drawn with
   the engine's font), the answer type.
4. `--take` through the pick's copy path.
5. MCP, docs, the skill.

## Acceptance criteria

- [ ] On a fixture list, `--find "slime"` answers the files with
  `slime` in their path first and a contact sheet with their numbers.
- [ ] `--take` of two of them copies them and writes the same credits
  file a page pick of the same two writes (byte for byte).
- [ ] A path not on the list, or a file whose hash differs, is refused.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the ranking; the contact sheet's layout.
- Integration: `--find` and `--take` on a fixture list.

## Completion notes
