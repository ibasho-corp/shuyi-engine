---
id: "4589"
title: "A game's tools fail with a typed ToolError: a broken file keeps its code and line, and \"not offered\" is no text prefix"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3876"]
nick_input: none
completed:
touches: ["crates/cli/src/game.rs", "crates/cli/src/contract/session.rs", "crates/cli/src/basic.rs", "crates/platform/src/basic.rs"]
---

# 4589 — A game's tools fail with a typed error

## Context

From the audit of 2026-12-22.

`GameTools` (`crates/cli/src/game.rs:519`) is the trait each game with its
own tools implements. Its methods, and `Session`'s `play`, `scene` and
`picture` (`contract/session.rs:448`, `:511`, `:577`), fail with a `String`.
ADR-0002 §9 says that libraries return typed errors. The `String` costs two
things:

1. **"Not offered" is read from the text.** `is_unsupported` is
   `error.starts_with("the game's tools don't offer ")` (`game.rs:763-775`),
   and `code_of` picks the problem code from it (`:780`). A game that adds
   words in front (`format!("stage 2: {e}")`) turns `SH3001` into `SH3002`.
   About 23 places call `code_of`, and three branch on `is_unsupported`
   (`bench.rs:1126`, `contract/bake.rs:476`, `contract/verify.rs:489`).
2. **A broken file loses its code.** `BasicGame::ctx`
   (`crates/platform/src/basic.rs:381-388`) joins the files' problems into
   one text, so `run`, `scene`, `frame-png` and MCP `start` answer `SH3002`
   with no file or line as data.

4075 gives the reader what the second one hides, by asking the game's
`check` when a session doesn't start. It leaves the error types alone, since
changing them breaks games. So what is left here is the cause, not a new
answer: the type carries the problem, and no second load of the files is
needed. It is a wide break of a trait games implement. Before 0.1.0 it costs
one migration block; later, a minor release (ADR-0254).

## Nick input

None.

## Scope

**In:**
- **`shuyi_cli::game::ToolError`**, `#[non_exhaustive]`:
  - `NotOffered { op, method }`, what `unsupported` builds;
  - `Content(ContentErrors)` (3876);
  - `Message(String)`;
  - `Context { what, source }`, a boxed `ToolError` under some words.

  With `code()`, which looks through `Context`; `context(self, what)`;
  `Display` (the same texts as today, `what: ` in front of a source);
  `Error`; and `From` for `String`, `&str`, `ContentErrors` and
  `ModuleError`, so `?` works on what a game's tools call.
- **Who returns it:** the methods of `GameTools` and `Session`, `BasicTools`
  and its hooks, `PlayTry`, `StagePlay`, `StageWrite`, `TunableStage` and
  `Evaluate`.
- **`BasicGame::ctx`** returns a typed error of `shuyi-platform`'s: the
  files' `ContentErrors`, or the palette's missing colours. `Start`'s `Load`
  keeps its `String` (`crates/platform/src/app.rs:243`): it goes to a
  player's error screen, and `BasicGame::start` converts.
- `UNSUPPORTED`, `is_unsupported` and `code_of` go. A failed answer takes a
  `Content` error's first code, file and line, as `check` words them.
- **Either order with 4075:** if 4075 is done, its start path reads
  `ToolError::Content` in place of running `check` again, its *Starting a
  game* guard stays green, and `check` is still asked when the error is a
  `Message`; if not, 4075 reads the typed error from the start.
- `Breaking:` lines with their blocks: a signature's `String` becomes
  `ToolError`; most bodies stay as they are, through `From<String>`.
- **Either order with 4901:** if 4901 is done, the function of a `GameCommand`
  returns `ToolError` too; if not, 4901 takes the type from the start.

**Out (do not do):**
- `format!("stage 2: {e}")` still gives a `Message` and loses the code. The
  docs of `ToolError` and of `GameTools` say to write
  `.map_err(|e| e.context("stage 2"))`.
- `BasicTools::seed` in an error's text (3762 fixes it).
- Turn games on the builder (3762 does it): whichever game code still
  implements `GameTools` follows the new signatures.
- New problem codes.

**Estimated size:** about 1,000 lines (code 550, tests 300, docs 150).

**Split:** past 1,000 lines, split off the playtest and autobalance closures
(`PlayTry`, `StagePlay`, `StageWrite`, `TunableStage`, `Evaluate`) into a new
ticket.

## Implementation steps

1. `ToolError` with its tests. `unsupported` returns it.
2. `BasicGame::ctx`'s error, and its callers in `shuyi-app` and `shuyi-cli`.
3. The two traits, then the callers of `code_of`, one operation at a time.
   One helper turns a `ToolError` into a failed answer.
4. `BasicTools`, the examples, the grid template, the book's steps 09 and
   10, the evals' reference and the skills' examples. Bless `plans.golden`.
5. The docs and the `Breaking:` lines.

## Acceptance criteria

- [ ] **Guard:** a `NotOffered` and a `Content` error, each under two
      `context`s, keep their code (`SH3001`, and the file's).
- [ ] A game with one broken file gives that file's code, name and line from
      `run`, `scene`, `clip` and MCP `start`, and a counting `Bundle` shows
      its files were loaded once.
- [ ] The text of every error a test or a snapshot holds is unchanged.
- [ ] `git grep "don't offer" crates` finds the one `Display`.
- [ ] A game's method that ends in `Err(format!(…).into())` or `?` on a
      `Result<_, String>` compiles (a doc test on `GameTools`).
- [ ] The `Breaking:` lines have their migration blocks, and the notes say
      what the game's `impl GameTools` needs (`gh search code --repo
      ibasho-corp/visions-of-shuyi 'impl GameTools'`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Display`, `code()` and each `From` of `ToolError`.
- Integration: the broken file over the fake game of `contract/fake.rs` and
  over the toy; a game without `playtest_plan` still answers `SH3001`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
