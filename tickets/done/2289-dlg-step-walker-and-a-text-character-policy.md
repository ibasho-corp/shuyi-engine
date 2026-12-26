---
id: "2289"
title: "A walker over a .dlg scene's steps with their source lines, and a character policy for its text (plain ASCII with suggested spellings)"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 2289 — A walker over a scene's steps, and a text character policy

## Context

A request from the game.

1. **The game ticket:** game#1408, the game's `.dlg` checks on these
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1408-dlg-walker-and-ascii-policy-from-the-engine.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** visit every step of a parsed scene with
   the line it came from (inside replies and `@if` branches too), and
   have the parser hold a scene's text to a character set a game
   chooses, such as plain ASCII.
3. **The friction numbers:** the game's third engine-friction sweep
   (game#1397, 2026-11-27). About 210 production lines in
   `crates/content/src/` that the game would mostly drop (it keeps about
   70: what each check does at a step):
   - **The walker, 5 copies:** the same recursion (zip `steps` with
     `lines.steps`, take `blocks.next()`, recurse into each `Choice`
     option and each `If` branch), about 20 lines each, in
     `dialogue/deaths.rs` (108–137), `openings.rs` (51–80),
     `presence.rs` (293–330), `setting.rs` (210–232) and `stand_in.rs`
     (157–178), plus a mutable copy over the text without lines
     (`stand_in.rs` 73–94). The engine writes it by hand too
     (`dialogue/check.rs` around 427, `dialogue/present.rs` around 158)
     and keeps a private `visit_mut` (`dialogue/line_id.rs` 113).
     2026-12-01 (game#952, the game's pin move past 2140): a scene has
     two kinds of `@if` block since 2140, `Step::If` (one character id)
     and `Step::IfTest` (a test of the story's variables), each taking
     one entry of `lines.blocks`; the game's copies take `IfTest` beside
     `If`. The game added a sixth copy, `story_steps` in
     `crates/content/src/dialogue.rs`, which finds `@set` and `@if
     <test>` lines so its `parse_dlg` can refuse them (the game keeps no
     story variables, game ADR-0055, until game#0780 decides).
   - **The character policy, about 90 lines:** the game's ADR-0045
     keeps `.dlg` text plain ASCII. Since 2350 the parser accepts any
     character but a control character, so the game's `parse_dlg`
     removes the parser's errors by their wording
     (`errors.retain(|e| !e.message.starts_with("control character U+"))`)
     and runs its own pass, whose table of suggested spellings copies
     `shuyi_assets::font::ascii_spelling`. Because of that it also has
     its own `scripts_from_sources` (about 15 lines) and an `AsciiDlg`
     format (about 30 lines) in place of `Dlg<D>`.
4. **The generic shape:**
   - **A walker:** `ParsedScene::walk(|at: StepAt| …)`, where `StepAt`
     holds the step, its 1-based line, its depth, and whether it is
     inside a reply or an `@if` branch of either kind (`Step::If` or
     `Step::IfTest`, both parts of each); and `Scene::texts_mut(|text|
     …)` visiting every line of text a player reads, mutably. The
     engine's own three copies move onto it.
   - **A character policy:** a field of `DialogueLimits` (or an option
     of the `Dlg` format), `TextChars::Any` (today's rule: every
     character but a control character) or `TextChars::Ascii` (printable
     ASCII only; each other character an error at its column, with
     `ascii_spelling`'s suggestion when it has one). Comments are not
     checked. The same policy reaches `Dlg<D>` and the scripts loaders,
     so a game needs no format of its own. **From 2096 (done):**
     `DialogueLimits` is `#[non_exhaustive]`, built with
     `DialogueLimits::new(box_width, box_lines)` and its `with_<field>`
     methods, so the policy's field is additive (`TextChars::Any` in
     `new`, and a `const fn with_text_chars`).
5. **Examples from games that aren't tactics:** a visual novel with its
   own `@bgm` and `@cg` directives that checks each against its files
   at its line; a retro adventure whose bitmap font has only ASCII, so
   its writers' curly quotes are caught when they save, with the
   straight spelling suggested.

## Nick input

None.

## Scope

**In:**
- `walk` and `texts_mut` in `crates/assets/src/dialogue/` with docs and
  a doc example; `check.rs`, `present.rs` and `line_id.rs` on them.
- `TextChars` and its use in the parser, with `Any` the default, so
  no game's results change unless it chooses `Ascii`.
- New public types are `#[non_exhaustive]` (ADR-0039); the walker's
  `StepAt` may grow.
- The game consequence: its ADR-0045 rule is what `Ascii` gives, so the
  game drops its pass (game#1408). Nothing breaks for a game that keeps
  `Any`.

**Out (do not do):**
- Problem codes on `.dlg` errors: 2237. Whichever lands second gives
  the policy's errors their code.
- Any character set but these two (a game's own font coverage is
  2350's `shuyi check`).
- The game's own directives and checks (game#1408).

## Implementation steps

1. **Read** `crates/assets/src/dialogue/parse.rs` (`ParsedScene`,
   `Lines`, `PartLines`, `char_problem`), `dialogue/check.rs`,
   `present.rs`, `line_id.rs` (`visit_mut`), `font.rs`
   (`ascii_spelling`) and 2350 in `tickets/done/`.
2. `walk` and `texts_mut`, with tests on a scene with a reply inside an
   `@if` inside a reply, and an `@if <test>` block with an `@else`
   holding a `@set`.
3. Move the engine's three hand-written recursions onto them; their
   tests pass unchanged.
4. `TextChars` in `DialogueLimits`, the parser's check by it, the
   suggested spelling in the message.
5. Docs, and the `shuyi-dialogue` skill's line on characters.

## Acceptance criteria

- [x] `walk` visits every step once, in file order, with its line, its
      depth and its reply and `@if` flags (unit test on a nested scene),
      inside both parts of a `Step::If` and of a `Step::IfTest` block, a
      `@set` among them.
- [x] `texts_mut` changes every line of text and reply label, inside
      both kinds of `@if` block too, and nothing else (unit test).
- [x] With `TextChars::Ascii`, a line with `’` and `…` gives two
      errors at their columns, suggesting `'` and `...`; a comment with
      them gives none; with `Any`, results are as today.
- [x] The engine's dialogue tests pass unchanged after the three copies
      move onto `walk` (`check.rs`'s stays: see the deviations).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass (locally `gates --fast`
      and the touched crates' clippy and tests; CI runs the rest).

## Tests required

- Unit: `walk`, `texts_mut`, both policies.
- Property: for any scene, `walk` visits as many steps as the scene has
  (counted by a plain recursion in the test), its scenes made with both
  kinds of `@if` block.
- Snapshot / integration: none.

## Completion notes

- **The walker** is a new module, `crates/assets/src/dialogue/walk.rs`:
  `ParsedScene::walk(|at: StepAt| …)` visits every step once, in file
  order (a block step before the steps inside it), with its 1-based line
  (0 for a step the scene doesn't record, as in a scene built in code),
  its `depth`, `in_reply` and `in_if` (both parts of `Step::If` and
  `Step::IfTest`). `StepAt` also carries `parts`, the `PartLines` of a
  block step, so a check finds each reply's own line, as the game's
  copies and the CLI's leak check do. `StepAt` is `#[non_exhaustive]`.
  `Scene::texts_mut(|text| …)` visits every text a player reads, in
  script order (a reply's label before its reaction): captions too,
  since a player reads them and the game's stand-in copy rewrites what
  is shown. Line ids are kept; `assign_line_ids` makes new ones.
- **Moved onto them:** `line_id.rs`'s private `visit_mut` is gone
  (`assign_line_ids` runs on the private mutable walker under
  `texts_mut`); `present.rs`'s `conditions` and `tests` recursions run on
  the walker, and its private `NO_LINES` moved to `walk.rs`; the CLI's
  `said_in` (`crates/cli/src/check_leaks.rs`), a copy the ticket didn't
  list, runs on `walk` too, sorting by line so a reply comes before its
  reaction as before. Every existing dialogue test passes unchanged.
- **The character policy:** `TextChars::{Any, Ascii}`
  (`#[non_exhaustive]`, `Any` the default) with `TextChars::problem(c)`;
  a field `DialogueLimits::text_chars` with `const fn with_text_chars`
  (`Any` in `new`); `parse_dlg_file_with(file, source, text_chars)`
  (`parse_dlg_file` is it with `Any`); `scripts_from_sources` and
  `scripts_from_files` parse with the rules' `limits().text_chars`; and
  `Dlg::new().with_text_chars(..)` for the format, a `const fn`.
  `Ascii` refuses each character outside `' '`..=`'~'` in speech,
  narration, continuation lines, replies, captions and directions, each
  at its column, with `ascii_spelling`'s suggestion: "'’' (U+2019) in
  dialogue text isn't plain ASCII; write ' instead". A control
  character keeps today's message under both policies, so the game's
  `retain` on "control character U+" still works until it drops it.
  Comments are never read.

Deviations:
- `check.rs`'s recursion (`Checker::steps`) stays as it is: it clones
  the screen state at each block and compares what each part leaves, so
  a flat visit can't carry it. No ticket: it is not a copy of the walk
  but a different traversal; nothing is duplicated that `walk` would
  remove. `present.rs`'s `Walk` (the text boxes as a scene plays) stays
  for the same reason: it follows one path of playback, not every step.
  `Scene::lines` (`line_id.rs`'s `collect`) keeps its own short
  recursion: it is read-only, and `walk` visits steps, not a reply's
  label in its place before its reaction.
- The ticket's age (4 days) was checked against `main`: 2140's
  `Step::IfTest` was already in it, and nothing done since built a walker.

Searches in the game: `gh search code --repo ibasho-corp/visions-of-shuyi
'char_problem'`, `'DialogueLimits {'` and `'Dlg('`: the game calls
`char_problem` (unchanged), destructures `DialogueLimits` with `..`
(a new field is fine, it is `#[non_exhaustive]` since 2096) and keeps
its own `AsciiDlg` format, which it can now drop (game#1408).

No break: `DialogueLimits` and the new types are `#[non_exhaustive]`;
`Dlg`'s field was already private.
Behaviour: shuyi-assets: a control character in a line's direction or
a `@delivery` is now reported at its column, as one in text always was
(the message is the same). With `TextChars::Any`, the default, nothing
else changes.
Book: the dialogue section of `site/content/learn/book/games-and-screens.md`
names `walk` and `TextChars::Ascii`.
Skills: `skills/shuyi-dialogue/SKILL.md`'s line on characters names the
policy, its step 1 no longer says the format refuses non-ASCII (stale
since 2350), and step 3 names `walk`, `texts_mut` and `text_chars`.
Guides: none, this adds no direction, module of the guides or move.
Game: game#1408 adopts it (drops its five walker copies, its ASCII pass,
`AsciiDlg` and its own `scripts_from_sources`).
Follow-ups: none
