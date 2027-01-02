---
id: "4574"
title: "`shuyi changes` sets apart the lines that can't reach this game, searches the strings a line gives, and lists the workarounds a move ends"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4084", "3728"]
nick_input: none
completed:
touches: ["crates/cli/src/contract/changes.rs", "crates/xtask/src/changes.rs", "crates/xtask/src/changelog.rs"]
---

# 4574 — `shuyi changes` says what reaches this game

## Context

Found by the audit of 2026-12-22, from the first game's ledger of its pin
moves (`docs/engine/pins.md` in `github.com/ibasho-corp/visions-of-shuyi`).

Its last 8 moves (2026-12-01 to 2026-12-19) passed 328 engine PRs and wrote
170 rows. 123 of those are about a `Breaking:` or `Behaviour:` line, and 104
of the 123 (85 %) end in "nothing to change", after the agent searched the
game. 19 needed an edit. (Counted twice, by two readers.)

`Line` (`crates/cli/src/contract/changes.rs:119`) is a ticket, crates and a
text. `holds_anything` (`:1081`) counts every line as something for the game.
What a tool could say already:

- **16 of the 123 rows can't reach the game**: 7 are about `shuyi-net` or
  `shuyi-ecs`, which it doesn't build, and 9 change only what `shuyi new`
  writes. The crates before the second `:` don't tell: those lines also name
  `shuyi` or `shuyi-app`, and done tickets write `template`, `templates` and
  `xtask` there.
- **Most others are "the game never names X"**, and the engine PR's author
  often ran that search already. How many a `find` list would settle depends
  on authors writing one: no number is claimed.

**What a move ends.** A game marks a workaround with `engine#NNNN` in its
code and tickets. When NNNN is done nothing tells it. The first game's own
watcher does this; one move ended 17 markers with about 355 lines of
workaround under them (its ledger's estimate). Wurmvor Idle writes the same
markers and has no watcher. The feed's commits already carry the ticket a PR
**finished**: `ticket` is read from a title that starts with `[NNNN]`
(`subject_ticket`), which CI allows only when NNNN is in `tickets/done/`. A
PR that only files a ticket is titled `Ticket NNNN: …` and has none.

**A trap for the feed.** The CLI reads the feed's lines, API entries and
changed items with the answer's own types, which are
`#[serde(deny_unknown_fields)]` (`Line`, `CrateApi`, `Changed`). `Feed`'s doc
says "Fields it gains are skipped", and that is false one level down: the
day a line gains a field, every `shuyi` already installed refuses the whole
feed. So this ticket writes the reach into the line's text, and mends the
reader for later.

## Nick input

None.

## Scope

**In:**
- **A tag at the start of a line's text**, optional, from a closed list:

  ```text
  Behaviour: shuyi-cli: [new games] the CI workflow retries a download
  Behaviour: shuyi, shuyi-app: [only shuyi-net] a lost link says why
  Behaviour: shuyi-cli: [tool text] `doctor` lists a `blender` check
  Behaviour: shuyi-ui: [find "GlyphBuffer::redraw", "Outline"] …
  ```

  `[only <crate>]` names an engine package. `tickets/README.md`'s *Breaking
  changes* says the four forms. `cargo xtask changelog` refuses an unknown
  tag, an `[only …]` that is no engine package, and an empty `find`, in the
  tickets the PR adds to `done/`.
- **`shuyi changes` reads them** (`changes/reach.rs`, new). Each line of the
  answer gains `reach`, additive:
  - *can't reach*: `[new games]`; `[only X]` when the game's `Cargo.lock`
    holds no package X. With the reason;
  - *searched*: `[find …]`, with each place found, or none, by 3728's word
    rule in the files `walk.rs` lists;
  - *unknown*: everything else, `[tool text]` in a group of its own.
- **The words are exact.** No hit reads "searched for `X` in your code,
  data, scripts and workflows: no hit", never "can't reach this game":
  two breaks in the ledger were in a shell script.
- **Nothing is dropped.** The text lists the lines that may reach the game
  first, in 4084's order, then one line for each reason with its tickets'
  ids. `ok` ignores only the lines that can't reach.
- **What the move ends**, after the behaviour lines: each `engine#NNNN` in the
  game whose ticket a commit of the range finished, with its file and line.
  It searches `*.rs`, `Cargo.toml`, `*.md` and `*.yml` outside `target/`.
- **The reader takes a grown feed**: the feed's lines, crates and changed
  items get reading types of their own without `deny_unknown_fields`.
- ADR-0171 is amended: which files are searched and what a tag means. So are
  `docs/change-feed.md`, `docs/contract.md` and the skill that names the
  command.
- **Either order with 4571** (an index of the names the game's code uses):
  if 4571 is done, `[find …]` searches its index for the `*.rs` files and
  3728's walk for every other file that `walk.rs` lists, and both amend one paragraph of ADR-0171 §5; if not, nothing to do (4571
  shares the walk this ticket uses).
- The template's `AGENTS.md`, where it says to write `engine-notes.md`: when
  an engine ticket exists, write `engine#NNNN` beside the workaround.

**Out (do not do):**
- Tagging lines already in the feed.
- Lines about default features (3798 does them, in a form of its own; such a
  line takes no tag).
- Which API lines name something the game uses (4571 does it). `reach` is
  about `Breaking:` and `Behaviour:` lines, which 4571 leaves whole.
- Guessing the reach of a line with no tag.

**Estimated size:** about 900 lines (code 380, tests 400, docs 120).

## Implementation steps

1. The tolerant reading types, first, with the test below: they matter to
   every `shuyi` installed before a feed grows. If the rest can't land before
   the first release, land this alone.
2. The tag's grammar, once in `xtask` and once in the CLI (they share no
   crate), both tested on the same example lines.
3. `reach.rs`, the lock's package names (`changes/lock.rs`), the answer's
   fields, the schemas and their `versions.json` line.
4. The text, on 4084's order.
5. `ended`, over the commits past the pin.
6. The docs, the ADR and the `work-ticket` skill's step on `Behaviour:`
   lines.

## Acceptance criteria

- [ ] A feed whose line, crate and changed item each hold an unknown field
      reads, and the answer is the same as without them.
- [ ] A fixture feed of the ledger's 16 unreachable rows, tagged, and its 19
      rows that needed an edit: a game without net and ecs has the 16 under
      their reasons, with their ids, and all 19 above.
- [ ] A game whose lock has `shuyi-net` has the `[only shuyi-net]` lines
      among those that may reach it.
- [ ] A `find` with a hit shows the place; one with none shows the sentence
      above and doesn't count as unreachable.
- [ ] `cargo xtask changelog` fails on `[newgames]` and on `[only shuyi-nte]`.
- [ ] A range with a commit titled `[NNNN] …` lists that ticket's
      `engine#NNNN` in a `.rs` file and in a game ticket's `blocked_by`; one
      titled `Ticket NNNN: …` lists nothing.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the grammar on both sides; each reach; the partial range (a ticket
  finished before the pin ends nothing).
- Snapshot: the text answer with every group.

## Completion notes

*(Filled in by the session that completes the ticket.)*
