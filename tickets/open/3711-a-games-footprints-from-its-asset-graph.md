---
id: "3711"
title: "shuyi footprint --json maps a game's work, by its words, paths or a diff, to asset kinds, registries and the goldens that read them, so a planner can keep two changes to one image atlas apart"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3711 — A game's footprints from its asset graph

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*),
as amended on 2026-12-02 (*the studio's layers serve the engine too,
and sessions talk while they work*), shape this ticket, and where its
text below says otherwise they win:

- **The studio is for games first, and its layers serve the engine
  too** (amended 2026-12-02). It is for every game made with Shuyi, and
  Nick tries it first on Visions of Shuyi's work; where a game's need and
  the engine's pull apart, the game's wins. The decision lists which
  layers serve the engine's own tickets.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (crew#3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (crew#3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

Nick's example: two tickets that mention sprites almost certainly
conflict. In the engine's history the word "sprite" carried 4.8 times
the base conflict rate (13 pairs: a small sample). A game's shared files
are its strings table (`crates/game/files/en.ron` in the template), its
keymap (`keymap.ron`), its palette (`palette.ron`), its sound list
(`audio.ron`), its image atlases and tilesets (binary: no text merge
exists) and its rules crate (a rules change moves every golden replay).
No asset kind is called a sprite sheet: the image-like kinds are
`atlas`, `tileset`, `picture_set` and `image` (`crates/assets/src/`),
with flipbooks planned (2248). The engine knows each as a typed asset.
A coding tool outside an engine lacks this; Roblox's and Unity's
assistants read their own engines' data models, and none of the
products found uses it to schedule work. That use is Shuyi's to build,
not an advantage it has today.

A game's text words are matched as 3568 does (the lift words); the
asset graph then names the atlas, so the reason is concrete.

**After 3758:** this ticket planned `shuyi work footprint`, a
subcommand of the studio's `shuyi work` over a game's work items
(`work/W-NNNN.md`, crew#3709). The studio moved to Shuyi Crew (ADR-0210),
with it, and this ticket stays the engine's: a command of
`shuyi` with a schema the engine owns, `shuyi footprint --json`, that
any planner can read, Shuyi Crew's through its `shuyi-crew.ron` among
them. It takes a piece of work as its words and its paths, never as a
Shuyi Crew item, so it waits on nothing of Shuyi Crew's, and it says
what each piece writes, not which pairs may run together: a planner
decides that.

## Nick input

None.

## Scope

**In:**
- A vocabulary shipped with the engine (`crates/cli/src/footprint/vocabulary.ron`):
  words and extensions to resources ("sprite", "sprite sheet",
  "animation", "tile", `.aseprite`, `.png` → the image kinds the format
  registry lists and the atlas or tileset that packs them; "keymap",
  "rebind", "controls" → `registry:keymap`; "balance", "damage", "spawn
  rate" → `rules`), extended by the game's optional `footprint.ron` at
  its root. A game never hand-writes its asset resources: the asset
  graph is the one source (ADR-0187 §3). A word the game has no asset
  for yet (no atlas exists) still names a `kind:` resource
  (`kind:image`), with the reason "adds images; the atlas they will
  share does not exist yet".
- `shuyi footprint [--text <file>|-] [--path <path>]... [--diff <rev>]
  --json`, run in a game's folder: the work's words (a ticket's or an
  item's text, from a file or stdin), the paths it names, or a diff's
  paths, each mapped: path → asset
  kind through the format registry of `shuyi-assets`, registry keys
  (strings ids, keymap actions), dependents (goldens and replays that
  read them, as `golden:` resources such as `golden:replays`). Binary
  assets (`binary:<path>`) and the atlases that pack them, the palette,
  the keymap (`registry:keymap`) and the rules crate (`rules`) are
  `Exclusive`; the strings table (`registry:strings`) `Append`
  (ADR-0187 §3). A new image of its own in its own file is a `binary:`
  resource no other item writes, so it shares nothing until an atlas
  packs it.
- **The answer**, with an engine-owned schema
  (`crates/cli/schemas/footprint.output.json`): each resource with its
  mode (`Exclusive`, `Append`, `Semantic`, `Ordinary`, ADR-0187 §3's
  names) and one reason line naming the word, path or asset that put it
  there. The same input gives the same bytes.
- A keymap change also runs the duplicate-binding check.

**Out (do not do):**
- Scoring pairs or planning: a planner's (the engine's own tickets have
  `cargo xtask tickets conflicts`; Shuyi Crew has its planner,
  crew#3701). Nothing here reads or runs Shuyi Crew.
- Splitting a game's registries into one file per entry: a breaking
  change for the game, its own ticket after this one proves which split
  matters.

**Estimated size:** about 1,200 lines (code 550, tests 450, docs 200).

**Split:** past 1,000 lines, split off `--diff` into a new ticket.

## Implementation steps

1. The vocabulary and its loader.
2. Path to asset kind and dependents, from the asset graph the CLI loads.
3. Exclusive kinds; the keymap check.
4. The `--json` schema, the book's page on the `shuyi` commands, and
   the skill pack where a skill lists the commands.

## Acceptance criteria

- [ ] In a game with one atlas, the footprints of "hero animation" and
      of "new enemy sprite" both hold that atlas as `Exclusive`, each
      reason naming it.
- [ ] In a game with no atlas, both hold `kind:image`, the reason
      saying they add images.
- [ ] Two pieces touching different strings screens hold
      `registry:strings` as `Append` only.
- [ ] Any piece writing the rules crate holds `rules` as `Exclusive`.
- [ ] The answer validates against its schema, and one input answered
      twice is byte-identical.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the vocabulary; each acceptance case on a template game.
- Snapshot: the `--json` answer of each acceptance case.

## Completion notes
