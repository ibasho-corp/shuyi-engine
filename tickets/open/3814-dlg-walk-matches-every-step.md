---
id: "3814"
title: "A new kind of .dlg block fails to compile until every walk over a scene's steps handles it"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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

Why the fix doesn't hold: the walker that everything now goes through
decides what a block is with a wildcard. `walk_steps` tests
`matches!(step, Step::Choice { .. } | Step::If { .. } | Step::IfTest { .. })`
(`walk.rs:126`), and its recursion ends in `_ => {}` (`walk.rs:171`). A
fourth kind of block compiles, and the walker silently skips its steps
and shifts every later block's lines. `Step` is `#[non_exhaustive]`, but
that doesn't force a wildcard inside `shuyi-assets`, the crate that
defines it. The private `texts_in_mut` in the same file names every
variant, so the compiler would catch it there. The one walker games are
told to use is the least safe.

Other matches on `Step` in `shuyi-assets` recurse into blocks, take
`lines.blocks` entries or read a block's condition behind a catch-all
arm, either `_` or a bare binding (`rg -n "^\s+[a-z_][a-z0-9_]* =>"`
over `crates/assets/src/dialogue*` and `crates/assets/src/lang`, outside
the tests):

- `present.rs:239`, `_ => continue` in the private `text_boxes`;
- `present.rs:299`, `other => out.push(other.clone())` in `resolved`
  (it resolves the `@if` blocks inside `If`, `IfTest` and `Choice`, and
  copies any other step as it is, so a new block's `@if`s would stay
  unresolved);
- `present.rs:83`, `_ => Vec::new()` in `conditions` (the characters a
  block's condition asks about);
- `check.rs:179`, `texts` (`_ => usize::from(step.text().is_some())`);
- `check.rs:475`, `Checker::steps` (`_ => self.step(step, line, state)`);
- `dialogue.rs:498`, `Step::has_text` (`_ => self.text().is_some()`).

`resolved` is the only bare-binding catch-all over `Step` there today;
the other catch-all arms the search finds are on other enums or strings
(`parse.rs`, `lang/matching.rs`, `lang/messages.rs`).

Two partial readers pick some kinds and skip the rest without any arm,
which no wildcard lint sees (`rg -U "if let (Some\()?Step::|matches!\(\s*[^,]+,\s*&?\s*Step::"`
over `crates/assets/src` and `crates/cli/src/check_leaks.rs`, outside
the tests and doc examples):

- `present.rs:107`, `tests` (behind the public `Scene::tests`) takes a
  block's `Test` with `if let Step::IfTest { test, .. }`, so a new
  block that carries a `Test` would be left out of `Scene::tests`;
- `walk.rs:126`, `walk_steps`'s `is_block` (`matches!`, above).

The sweep finds no other in `shuyi-assets`. The `Step` readers in other
crates (`shuyi-cli`'s `check_leaks.rs:225`, `shuyi-ui`'s
`dialogue/player.rs:583` `matches!(s, Step::IfTest { .. })`) are under
**Out**.

Three passes still copy the recursion (exhaustively):

- `collect` (`crates/assets/src/dialogue/line_id.rs:112`, recursing at
  `:137`);
- `Lang::translate` (`crates/assets/src/lang/lines.rs:392`, recursing
  at `:406`);
- `add_captions` (`crates/assets/src/lang/source.rs:89`, recursing at
  `:106`).

No open ticket plans a new block kind today (`rg -o "Step::[A-Z]\w+"
tickets/open`). This ticket makes sure the next one can't be missed.

The game: game#1408 (open,
`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1408-dlg-walker-and-ascii-policy-from-the-engine.md`)
moves the game's own copies onto `walk` and `texts_mut`
(`gh search code --repo ibasho-corp/visions-of-shuyi texts_mut` finds
`crates/content/src/dialogue/stand_in.rs` and that ticket; the game pins
`81ff016feb4c4c5dc6edb73a4df526f7b4c24128`). No public signature changes
here, so the game changes nothing.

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
  recurse through `parts` and `parts_mut`. `walk.rs:126` and `walk.rs:171`
  lose their wildcards.
- **Every other match in `shuyi-assets` that recurses into a block or
  takes a `lines.blocks` entry** names every variant, or goes through
  `parts`: `present.rs:239`, `present.rs:299` (`resolved` drops its
  `other` arm and names every variant), `present.rs:83` (`conditions`),
  `present.rs:107` (`tests`: its `if let Step::IfTest` becomes a
  `match` that names every variant), `check.rs:179`, `check.rs:475` and
  `dialogue.rs:498`. No catch-all arm stays in them, neither `_` nor a
  bare binding, and no `if let` or `matches!` that picks some kinds of
  `Step` in a block reader.
  `check.rs`'s `Checker::steps` keeps its own
  recursion (2289's deviation: it clones the screen state per part). It
  loses only its wildcard.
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
- **The guard:** `#![deny(clippy::wildcard_enum_match_arm)]` on
  `dialogue::walk` (with `parts` and `parts_mut` in it), and
  `#[deny(clippy::wildcard_enum_match_arm)]` on each other block reader
  that keeps its own match on `Step`: `present.rs`'s `text_boxes`,
  `resolved`, `conditions` and `tests`, `check.rs`'s `texts` and
  `Checker::steps`, `Step::has_text`, and any of the three copies that
  stays. So a catch-all over `Step` fails clippy in every one of them,
  and CI's clippy job keeps it failing. Where the lint also flags a
  catch-all over another enum in one of those functions, that match
  names its variants too.
- **A bare binding is covered too.** Check by hand that the lint
  flags a bare-binding arm (`other => …`) as it flags `_`: put one in a
  guarded function and run clippy on `shuyi-assets`. If it does, the
  notes say so. If it doesn't, the source-reading test below also fails
  on a catch-all arm, `_` or a bare binding, inside each guarded
  function.
- **A partial `if let` or `matches!` is covered too.** The lint can't
  see one. A unit test in `shuyi-assets` reads each guarded file with
  `include_str!` and fails on an `if let Step::` or a
  `matches!(…, Step::…)` inside a guarded function or in
  `dialogue::walk`, naming the function and the line, so `tests` and
  `is_block` can't go back to picking some kinds. The `Guard:` line
  names the lint and this test.
- The completion notes also record a check by hand: a dummy block
  variant added to `Step` stops the build at `parts`, `parts_mut` and
  every other match above, and nowhere passes silently.

**Out (do not do):**
- Matches on `Step` in other crates (`shuyi-ui`'s `dialogue/player.rs`
  and `dialogue/preview.rs`, `shuyi-cli`'s `check_leaks.rs`). `Step` is
  `#[non_exhaustive]` there, so they need a `_`. 2097 checks those with the nightly
  `non_exhaustive_omitted_patterns` lint.
- `print_step` in `dialogue.rs`, which builds a step's text: it already
  names every variant, with no catch-all.
- The `.dlg` format, `StepAt`'s fields, `TextChars`: unchanged.
- The game's copies (game#1408).

## Implementation steps

1. `walk.rs`: `parts` and `parts_mut`, exhaustive; `walk_steps` and
   `texts_in_mut` on them; the module's `deny`.
2. `present.rs`, `check.rs` and `dialogue.rs`: drop the catch-all arms
   listed above (`resolved`'s `other` arm included), and add the
   function-level `deny`s.
3. `line_id.rs`, `lang/lines.rs` and `lang/source.rs`: move onto the
   walker.
4. `present.rs`'s `tests`: a `match` naming every variant in place of
   its `if let`.
5. The source-reading test the Scope names. Check that clippy flags a
   bare-binding arm in a guarded function; if it doesn't, the test
   fails on one too.
6. Add a dummy block variant locally, build, note where it fails, and
   remove it.

## Acceptance criteria

- [ ] No match on `Step` in `shuyi-assets` that recurses into a block,
      takes a `lines.blocks` entry or reads a block's condition has a
      catch-all arm (`_` or a bare binding such as `other`), or an
      `if let` or `matches!` that picks only some kinds; `resolved` and
      `tests` name every variant (`rg -n "^\s+[a-z_][a-z0-9_]* =>"` and
      `rg -U "if let (Some\()?Step::|matches!\(\s*[^,]+,\s*&?\s*Step::"`
      over `crates/assets/src/dialogue*` show none in a block reader).
- [ ] `collect`, `Lang::translate` and `add_captions` no longer recurse
      on their own, or each goes through `parts` and the notes say why;
      each gives its lines in the same order as before (their existing
      tests).
- [ ] Guard: `clippy::wildcard_enum_match_arm` is denied in
      `dialogue::walk` and on every other block reader named in the
      Scope's guard; the source-reading test fails on an `if let Step::`
      or a partial `matches!` in them (and on a bare-binding arm, if
      clippy doesn't flag one); and the notes record that a dummy block
      variant fails to compile at `Step::parts` and at each match above.
- [ ] Every existing dialogue and translation test passes unchanged,
      `walk`'s property test included.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `parts` of each kind of step; `walk` and `texts_mut` over a
  scene with a reply inside an `@if <test>` inside a `@choice` visit the
  same steps and texts as before (the existing tests).
- Property: `walk`'s existing test, unchanged.

## Completion notes
