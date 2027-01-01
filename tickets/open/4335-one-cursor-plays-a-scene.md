---
id: "4335"
title: "One cursor in shuyi-assets plays a dialogue scene without changing it, for the player on screen and for tools with no screen"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4335 — One cursor plays a dialogue scene

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.7): the visual novel is in this release, beside the match-3 and the card battle.

## Context

Found by the audit of 2026-12-22, read in the code.

**The rules of playing a `.dlg` scene are written twice.** `DialoguePlayer`
(`crates/ui/src/dialogue/player.rs`) handles `@set`, `@choice` and `@if` in
`step_on`, `open_tests` and `take_part`. `Walk::text_boxes`
(`crates/assets/src/dialogue/present.rs:187`) handles them again, to list a
scene's text boxes. The dialogue preview and `from_text_box` trust the two
to agree. The property test that compares them
(`player/tests.rs`, about line 581) makes only `@if <character>` blocks:
never `@if <test>`, and never `@set`.

**The player rewrites its scene as it plays.** `take_part` (line 607) puts
the chosen part of an `@if <test>` in the block's place, through
`Arc::make_mut`. The type's doc says it is "cheap to clone (the scene is
shared), so a copy can be kept as the scene was at a line (a dialogue
log)". That holds up to the next `@if <test>` passed: with a clone alive,
each one copies the whole scene. A log over a scene with 30 such tests
could keep 31 scenes (estimated from reading; tens of KB each at most).
`new` also copies the scene every time (line 261), and `step_on` copies
each step before it looks at it.

**A tool can't play a scene without `shuyi-ui`,** where the player lives.

This is worth doing for one set of rules that is tested, and because the
format can then grow a way to leave a scene. The memory is a small gain,
and no frame gets faster: steps are copied once per advance.

## Nick input

None.

## Scope

**In:**
- **`Cursor` in `shuyi_assets::dialogue`**, plain data with no reference to
  the scene: where playback is (a path of step numbers and the part taken
  at each block), and the replies taken. It is `Clone`, `Eq` and
  serializable, and its fields are private.
- **Its one method** gives the next step to apply, given the scene, who is
  present and the story. It enters `@if` blocks and replies itself, does
  `@set`, passes a choice with no replies, and stops at a choice until it
  is told the reply. It borrows steps and copies none.
- **Both users move onto it.** `ParsedScene::text_boxes_with` reads each
  box's line in the file by the cursor's path into `Lines`.
  `DialoguePlayer` holds the scene as it was given and a cursor;
  `take_part`, `open_tests`, `Reaction` and `Walk`'s own rules go.
- **The constructors that take `&Scene` stay,** and copy the scene once.
  One more takes an `Arc<Scene>` and copies nothing.
- **`DialoguePlayer::scene()` changes meaning:** it gives the scene as
  written, with its `@if` blocks. A `Breaking:` line. The worker first
  searches the game for `.scene()` on a player.
- **The property test is widened** to `@set`, `@if <test>` and both inside
  replies.
- **Either order with 3814:** if 3814 is done, the cursor finds a step's
  inner lists through its `Step::parts`, and carries the lint it puts on
  the block readers. If not, the cursor's `match` names every variant, and
  3814 lists it with the others.
- **From 3252 (done):** `DialoguePlayer::coming_lines` plays a copy of the
  player ahead, which copies the scene at each `@if <test>` it passes.
  Move it onto a copy of the cursor. The players a `backlog::Backlog`
  keeps then share one scene.
- **Either order with 4601:** if 4601 is done, `DialoguePlayer::replies`
  reads the cursor's list. If not, nothing to do (4601 reads it).

**Out (do not do):**
- Leaving a scene for another (3874 does it).
- How a save names a place in a story. The path is for one run over one
  version of a file: a patch can move it. The doc says so.
- The visual novel's rules (2721, parked).

**Estimated size:** about 800 lines (code 350, tests 400, docs 50). About
100 lines of the two old versions go.

## Implementation steps

1. Widen the property test against today's two versions first. If they
   disagree, the notes say how, and the player's answer is the right one.
2. Write the cursor in `crates/assets/src/dialogue/cursor.rs`, with unit
   tests over each kind of block.
3. Move `text_boxes_with` onto it, then `DialoguePlayer`.
4. Delete the old code, and correct the docs of both types and
   `skills/shuyi-dialogue`.

## Acceptance criteria

- [ ] The rules for `@set`, `@choice` and both kinds of `@if` are in one
      function. `rg "Step::IfTest" crates/ui/src` finds tests only.
- [ ] A clone of a player taken before an `@if <test>`, and the player
      after it, share one scene (`Arc::ptr_eq`).
- [ ] The widened property test passes over 1,000 cases: the player's
      boxes are those of `text_boxes_with`, for the same story, people
      and replies.
- [ ] Every existing test of the player, the preview and the scripts
      passes unchanged, but those that read `scene()` after a test.
- [ ] A cursor written to RON and read back goes on from the same step.
- [ ] `shuyi-assets` builds for `thumbv7em-none-eabihf`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a block at the start and at the end of a scene; an `@if` inside a
  reply; a part that starts with another block; an empty part; a choice
  with no replies.
- Property: player against list; a round trip of the cursor at each stop.

## Completion notes
