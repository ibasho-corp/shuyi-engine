---
id: "3874"
title: "A .dlg story can branch: @goto plays another scene, and a reply can show only when a test holds"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4335"]
nick_input: none
completed:
---

# 3874 — A `.dlg` story can branch

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.7): the visual novel is in this release, beside the match-3 and the card battle.

## Context

Found by the audit of 2026-12-22, read in the code.

A `.dlg` scene can't lead anywhere but its own end.

- `Step` (`crates/assets/src/dialogue.rs:349`) has no step that leaves the
  scene, and nothing in a file names the next scene. `@choice`'s doc says
  "every option rejoins the scene after the block". So a story with two
  routes needs Rust for each fork, or two routes folded into one scene
  with `@set` and `@if`.
- `ChoiceOption` (line 466) has no condition. A reply for a player who
  paid the ferryman shows to one who didn't.
- A `@choice` inside a reply is refused (`dialogue/parse.rs:409`). That
  stays: with `@goto`, a reply leads to a scene that has its own choice.

Yarn Spinner's nodes and jumps and Ink's knots and diverts do this, and a
dialogue written for either has nothing to map onto here. The planned
story kits assume a story can jump, too.

**Not a genre feature:** a farming game's shopkeeper who offers a
questline, and a platformer's sign that sends the reader back to its menu,
both want it.

## Nick input

None.

## Scope

**In:**
- **`@goto <scene>`** (`Step::Goto`): the scene ends there, and `<scene>`
  plays next. It is the last line of its list: a scene, a reply's reaction
  or an `@if` part. A line after it is an error, "nothing plays after
  @goto". Inside an `@if` part or a reply it ends the whole scene.
- **What carries over:** the story's variables, who is present, the music
  and the replies taken. The portraits and the caption are cleared, since
  each scene is checked as one that starts empty.
- **A tested reply:** `* <tone> if <test>: <text>`, with the test of
  `@if <test>`. A tone is one id today, so this line is an error now and
  no file changes meaning. The first colon outside a quoted text ends the
  test. The test is worked out when the choice opens.
- **Choices count what is shown.** `View::choices`, `choose(n)` and the
  `replies` lists number the replies shown. Without tests nothing changes.
  When none is shown the choice is passed over, as an empty one is.
- **Playing it.** A player started with one scene, as today, is finished
  at a `@goto` and says where it leads (`goes_to() -> Option<&str>`), so
  the game's code opens the next. A new constructor takes the scenes
  (`Arc<DialogueTable>`) and an id, and goes on by itself. The cursor of
  `shuyi-assets` holds the scene's id for both.
- **The checks,** with file and line:
  - a target no file has, with the nearest id;
  - a ring of `@goto`s with no text box or choice on some way round it;
  - at run time a player that passes more `@goto`s in one step than there
    are scenes finishes and logs it, and never spins;
  - a warning for a `@choice` whose every reply has a test.
- **Every walk handles both:** the parser, `print_scene`, `write_scene`,
  the line ids, the language tools, `check-leaks`, the player and the
  dialogue preview. A test has no text, so no line id changes.
- **Baked packs:** `Step` and `ChoiceOption` are in them, so the pack
  version moves, as `tools/resources.ron`'s `registry:pack-version` says.
- **An ADR**, and `docs/formats.md`, the book's dialogue chapter and
  `skills/shuyi-dialogue`.

**Out (do not do):**
- Calling a scene and coming back, and a line of the game's that holds the
  story (2721, parked).
- Yarn Spinner and Ink (2202 does it).
- A graph or a chart of the scenes (2724, parked).
- A `@choice` inside a reply.

**Estimated size:** about 1,300 lines (code 500, tests 600, docs 200).

**Split:** past 1,000 lines, split off the tested reply into a new ticket
blocked by this one.

## Implementation steps

1. Read ADR-0016 §2, ADR-0184 and 2140 (done). Write the ADR.
2. The two forms in `dialogue.rs`, `parse.rs`, `write.rs` and the printer,
   with the fuzz test and the format's golden row.
3. `rg "Step::"` over `crates`, and handle `Goto` in each reader. In other
   crates `Step` needs a `_` arm, so the compiler doesn't name them.
4. The cursor, then `DialoguePlayer` and the preview.
5. The checks in `dialogue/check.rs` and `scripts_from_parsed`, which sees
   every scene.
6. A story in a test, then the docs and the skill's example.

## Acceptance criteria

- [ ] A story of three scenes with two endings, each reached by a reply's
      `@goto`, plays headless to both with no code of its own.
- [ ] The same scenes through today's constructor finish at the `@goto`,
      and `goes_to()` names the next one.
- [ ] A reply with `if $paid` shows only once `$paid` is true, and
      `choose(1)` picks the second reply shown.
- [ ] Each check gives its file and line, and one test case stands for
      each.
- [ ] Printing any scene and reading it back gives the same scene
      (the existing property, with both forms in its generator).
- [ ] The player's boxes are those of `text_boxes_with` up to the `@goto`
      (the property test of the cursor, with both forms in it).
- [ ] Every existing `.dlg` file, line id and dialogue test is unchanged.
- [ ] The completion notes have a `Breaking:` line for each public item CI's
      `api` job lists. The worker first searches the game for a `match` on
      `Step` and for a directive of its own called `goto`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `@goto` at each place it may stand and each it may not; a quoted
  colon in a reply's test; the ring checks; what carries over.
- Property: print and parse; player against list; random stories never
  spin.
- Integration: the three-scene story in the Harness, and in the preview.

## Completion notes
