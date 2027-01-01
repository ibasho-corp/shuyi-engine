---
id: "2851"
title: "Chapter 9 says what scales the window, and the glossary has pointer and graphics tier"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2851 — Chapter 9 says what scales the window, and the glossary has pointer and graphics tier

## Context

Found by the docs audit of 2026-11-25.

- **Scale.** Chapter 9 (`site/content/learn/book/targets-and-export.md`,
  about lines 33–36) says each target in `shuyi.ron` has "how it scales
  (`integer`, whole multiples so pixels stay crisp, or `fit`, as big as
  the window allows)". Since 2333 the window draws the game's
  `GameSettings::DEFAULT_SCALE`, and a target's `scale` is read only by
  `check --target` (the template's `shuyi.ron`, about lines 57–59, says
  the target's scale "matches the game's `GameSettings::DEFAULT_SCALE`").
  So a reader who writes `scale: fit` in `shuyi.ron` gets a window that
  doesn't fit. Chapter 7 (`saves-and-settings.md`, about line 202) says
  it right since 3240 (done): `settings.scale`, `DEFAULT_SCALE` and
  `BasicGame::scale`. Chapter 9 is as it was.
- **The glossary** (`site/content/learn/book/glossary.md`) has no row for
  **pointer** (mouse and touch, `actions.md`) and **graphics tier**
  (`targets-and-export.md`). The other words the audit named (stream,
  sound effect, template and cue) have theirs.

The audit of 2026-12-22 proposes to close this ticket: what is left is one
passage of chapter 9 and two glossary terms, about 30 lines, and 3242
changes the same passage when it makes `check --target` compare the two
scales.

**From 3242 (done):** chapter 9's passage and both glossary rows are
written. Nothing of the scope below is left; only the closing is.

Amended 2026-12-22 (audit): the parts already done (chapter 7's paragraph,
four glossary rows) are out, and the rest is proposed for 3242.

## Nick input

None.

## Scope

**In:**

- Chapter 9's targets passage: a target's `scale` is what the game
  promises on that target and what `check --target` reads; the window
  draws `GameSettings::DEFAULT_SCALE`, or a short-path game's
  `BasicGame::scale`, until the player picks, with a link to chapter 7's
  paragraph; and the two should match.
  `check --target` compares the two, which the passage says.
- The glossary: a row for **pointer** and for **graphics tier**, if the
  book uses them as terms (check each against the glossary's rule in
  `docs/README.md`: each word links the step that first uses it and the
  chapter that says more), in the glossary's order and voice. A word the
  book uses only in passing gets no row; say which in the completion
  notes. In the book bold marks a term (`site/README.md`, *The rules*),
  and `cargo xtask check-book` fails a bolded word with no row: bold each
  where its chapter explains it.

**Out (do not do):**

- the player's pick of scale in the options (3240, done) and its words;
- the box pusher's steps (2850);
- chapter 10 (3426 and 3427).

## Implementation steps

1. Read `docs/README.md`'s rows for the book, `site/README.md` and the
   glossary's head.
2. Read `crates/ui`'s `GameSettings::DEFAULT_SCALE` and `ScaleMode`
   rustdoc, and 2333's ticket (`tickets/done/2333-*`), so the chapter
   says what the code does.
3. Write chapter 9's passage.
4. Write the glossary's rows.
5. Run `cargo xtask check-book`, `check-links` and the gates.

## Acceptance criteria

- [ ] Chapter 9 no longer says a target's `scale` scales the window, and
      names `DEFAULT_SCALE` and where a game sets it.
- [ ] The glossary has a row for each of the two words the book uses as
      a term, linking where it is first used and where it is explained.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- `cargo xtask check-book` and `check-links`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
