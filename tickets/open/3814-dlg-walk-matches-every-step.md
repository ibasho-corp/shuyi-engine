---
id: "3814"
title: "A new kind of .dlg block fails to compile until every walk over a scene's steps handles it"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3814 — A new kind of `.dlg` block fails to compile until every walk handles it

## Context

The retro of PRs #720–#830 (2026-12-04) found that the same bug has now
come back once, and the code that should stop it a third time can't.

A `.dlg` scene's steps are a tree. A block step (`Step::Choice`,
`Step::If`, `Step::IfTest`) holds lists of steps, and each block takes
one entry of the parsed scene's `lines.blocks`, in order. A pass that
doesn't treat a step as a block when it is one skips the steps inside it.
It also falls out of step with `lines.blocks`, so every later block gets
the wrong lines.

- **First fix, 2140 (#763):** it added `Step::IfTest` beside `Step::If`
  and taught each walk over the steps by hand (its completion notes list
  the passes it touched).
- **Second time, 2289 (#782, #783):** 2289's plan for one shared walker
  skipped `IfTest`, and #782 had to amend the ticket before #783 landed
  ("a walker that skips one falls out of step with the lines"). #783
  wrote `ParsedScene::walk`, `Scene::texts_mut` and the private
  `each_step` and `texts_in_mut` in `crates/assets/src/dialogue/walk.rs`,
  and moved three copies onto them.

Nothing is wrong today: the damage comes with a fourth kind of block, and
no open ticket plans one (`rg -o "Step::[A-Z]\w+" tickets/open`). This
ticket makes sure the next one can't be missed.

Why the fix doesn't hold: the walker that everything now goes through
decides what a block is with a wildcard. `walk_steps` tests
`matches!(step, Step::Choice { .. } | Step::If { .. } | Step::IfTest { .. })`,
and its recursion ends in `_ => {}`. A fourth kind of block compiles, and
the walker silently skips its steps and shifts every later block's lines.
`Step` is `#[non_exhaustive]`, but that doesn't force a wildcard inside
`shuyi-assets`, the crate that defines it. The private `texts_in_mut` in
the same file names every variant, so the compiler would catch it there.

**The other block readers in `shuyi-assets` with a catch-all**, `_` or a
bare binding:

- `present.rs`: `conditions` (`_ => Vec::new()`), `text_boxes`
  (`_ => continue`) and `resolved` (`other => out.push(other.clone())`, so
  a new block's `@if`s would stay unresolved);
- `check.rs`: `texts` and `Checker::steps`;
- `dialogue.rs`: `Step::has_text`;
- `write.rs`, which 3822 added after this ticket's first sweep:
  - `Writer::list` takes `lines.blocks` entries by `is_block`, a
    `matches!` of the three kinds;
  - `clear_ids` ends in `_ => {}`: the ids inside a new block would stay,
    so equal steps would compare unequal and be written again;
  - `write_step` ends in `_ => print_step(…)`: a new block would print,
    without the handling of `@delivery` inside it;
  - `Writer::span` ends in `_ => start`: a new block would count as one
    line, and removing it would leave its body in the author's file.

**Two pick some kinds without any arm**, which no wildcard lint sees:
`tests` in `present.rs` (`if let Step::IfTest`, behind the public
`Scene::tests`), and the `matches!` in `walk_steps` and `is_block`.

`Writer::change` ends in `_ => self.fresh(…)` over a pair of steps. That
is right for any pair: the block is written whole.

**One format has two recursive printers:** `print_step` and `print_if`
(`dialogue.rs`, about lines 964 and 1083) and `write_step` and `write_if`
(`write.rs`, about lines 472 and 530). With no `@delivery` in force,
`write_step` gives `print_step`'s text case by case. The `@choice` arms
differ only in indent, and a `@choice` is never indented. One printer is 60
to 75 lines fewer (counted by the audit), with no change in output.

Three passes still copy the recursion (exhaustively): `collect` in
`line_id.rs`, `Lang::translate` in `lang/lines.rs` and `add_captions` in
`lang/source.rs`.

The game: game#1408 (open,
`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1408-dlg-walker-and-ascii-policy-from-the-engine.md`)
moves the game's own copies onto `walk` and `texts_mut`
(`gh search code --repo ibasho-corp/visions-of-shuyi texts_mut` finds
`crates/content/src/dialogue/stand_in.rs` and that ticket; the game pins
`81ff016feb4c4c5dc6edb73a4df526f7b4c24128`). No public signature changes
here, so the game changes nothing.

Amended 2026-12-22 (audit): `dialogue/write.rs` joined the scope, its
printer of a step becomes the only one, and the guard covers all of
`src/dialogue/` instead of a list of its functions.

## Nick input

None.

## Scope

**In:**
- **One exhaustive place that says what is inside a step.** In
  `crates/assets/src/dialogue/walk.rs`, add private `Step::parts(&self)`
  and `Step::parts_mut(&mut self)`. Each returns `None` for a step with
  no steps inside, or the step's inner lists in file order (a
  `@choice`'s replies' reactions in menu order; an `@if` block's part,
  then its `@else`'s). Each matches `Step` naming every variant, with no
  `_` arm. Then a new variant fails to compile there first.
- **The walker on it:** `walk_steps` and `texts_in_mut` find blocks and
  recurse through `parts` and `parts_mut`.
- **`write.rs` on it:** `is_block(step)` is `step.parts().is_some()`,
  shared with `walk_steps`. `clear_ids` is one call of `texts_in_mut` (over
  `core::slice::from_mut(step)`) that sets each `id` to the default.
  `write_step` and `Writer::span` name every variant. `Writer::change`
  keeps its fallback, with a comment saying why.
- **One printer of a step.** One `write_step(out, step, indent, delivery)`,
  exhaustive over `Step`, over one function that prints a single-line step
  with the direction it is passed. That function tests the passed direction,
  not the step's own, so `> (): text` (`dialogue.rs`, about line 1006)
  still comes out. `print_scene` calls `write_step(…, "", None)`.
  `print_step`'s block arms and its `@delivery` prologue, `print_if` and
  `undirected` go.
- **Either order with 4335:** if 4335 is done, `present.rs`'s
  `Walk::text_boxes` is gone and `crates/assets/src/dialogue/cursor.rs`
  holds the rules: put the lint and `Step::parts` there. If not, mend
  `text_boxes` as written, and 4335's cursor takes over the lint.
- **Every other block reader listed in *Context*** names every variant, or
  goes through `parts`. No catch-all arm stays in them, neither `_` nor a
  bare binding, and no `if let` or `matches!` that picks some kinds of
  `Step`. `Checker::steps` keeps its own recursion (2289's deviation: it
  clones the screen state per part). It loses only its wildcard.
- **The three copies move onto the walker, keeping their order:**
  - `Lang::translate` onto `texts_in_mut`, whose `TextMut` already
    carries the speaker, the caption marker and the line id;
  - `collect` (each reply's label before its reaction's lines, a line's
    direction included) onto `texts_in_mut` too, with `TextMut` gaining
    the direction, or onto a read-only twin of it in `walk.rs`;
  - `add_captions` onto `each_step`.

  If one can't move without changing the order of what it gives, it
  goes through `parts` instead, and the completion notes say why it
  keeps its own loop.
- **The guard, in two halves:**
  - `#![deny(clippy::wildcard_enum_match_arm)]` in `walk.rs`,
    `present.rs`, `check.rs`, `line_id.rs` and `write.rs`, and the same as
    `#[deny(…)]` on `Step::has_text` and on `Lang::translate` and
    `add_captions` where they keep a match on `Step`. Where it flags a
    catch-all over another enum, that match names its variants too.
  - A unit test in `shuyi-assets` reads every file of `src/dialogue/` but
    its tests, `src/dialogue.rs`, `src/lang/lines.rs` and
    `src/lang/source.rs`. It lists the folder, so a new file is read with
    no edit here. It fails on an `if let Step::` or a `matches!(…,
    Step::…)`, naming the file and the line, and on a file of
    `src/dialogue/` that matches on `Step` without the `deny`. It skips
    comments (the example of `ParsedScene::walk` has an `if let Step::`).
    A short list of exceptions gives each one's reason: `parse.rs` has no
    `deny`, as it builds steps, and `writes_inline` in `dialogue.rs` asks
    only whether a step is a spoken line.
- **A bare binding is covered too.** Check by hand that the lint flags a
  bare-binding arm (`other => …`) as it flags `_`. If it doesn't, the
  source-reading test fails on one too.
- The completion notes also record a check by hand: a dummy block
  variant added to `Step` stops the build at `parts`, `parts_mut` and
  every other match above, and nowhere passes silently.

**Out (do not do):**
- Matches on `Step` in other crates (`shuyi-ui`'s `dialogue/player.rs`
  and `dialogue/preview.rs`, `shuyi-cli`'s `check_leaks.rs`). `Step` is
  `#[non_exhaustive]` there, so they need a `_`. 2097 checks those with the nightly
  `non_exhaustive_omitted_patterns` lint.
- The two readers of a source's words in `write.rs`, `deliveries` and
  `Writer::endif`: they match text, not `Step`, and a new block's words
  are added there by whoever adds the block.
- The `.dlg` format, `StepAt`'s fields, `TextChars`: unchanged.
- The game's copies (game#1408).

## Implementation steps

1. `walk.rs`: `parts` and `parts_mut`, exhaustive; `walk_steps` and
   `texts_in_mut` on them.
2. `write.rs`: `is_block`, `clear_ids`, `write_step` and `span`. Make
   `write_step` the one printer: first a temporary property test that shows
   it and `print_scene` agree, then delete the old printer and the test.
3. `present.rs`, `check.rs` and `dialogue.rs`: drop the catch-all arms
   listed above, and `tests`' `if let`.
4. `line_id.rs`, `lang/lines.rs` and `lang/source.rs`: move onto the
   walker.
5. The `deny`s and the source-reading test. Check that clippy flags a
   bare-binding arm; if it doesn't, the test fails on one too.
6. Add a dummy block variant locally, build, note where it fails, and
   remove it.

## Acceptance criteria

- [ ] No match on `Step` in `shuyi-assets` that recurses into a block,
      takes a `lines.blocks` entry or reads a block's condition has a
      catch-all arm (`_` or a bare binding such as `other`), or an
      `if let` or `matches!` that picks only some kinds.
- [ ] `collect`, `Lang::translate` and `add_captions` no longer recurse
      on their own, or each goes through `parts` and the notes say why;
      each gives its lines in the same order as before (their existing
      tests).
- [ ] Guard: the lint is denied in the places the Scope names; the
      source-reading test fails on an `if let Step::` or a partial
      `matches!` put in `write.rs`, and on a new file in `src/dialogue/`
      that matches on `Step` without the `deny`; and the notes record that
      a dummy block variant fails to compile at `Step::parts` and at each
      match above.
- [ ] One recursive printer of a step is left: `print_if` and `undirected`
      are gone. `print_scene`'s and the writer's round-trip properties pass
      unchanged.
- [ ] Every existing dialogue, write-back and translation test passes
      unchanged, `walk`'s property test included.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `parts` of each kind of step; `walk` and `texts_mut` over a
  scene with a reply inside an `@if <test>` inside a `@choice` visit the
  same steps and texts as before (the existing tests); the source-reading
  test, on a good text and on each bad one.
- Property: `walk`'s existing test, unchanged.

## Completion notes
