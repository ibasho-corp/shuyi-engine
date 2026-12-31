---
id: "2891"
title: "Chapter 2 keeps the view, the frame and the skin, and pictures, text and motion get a chapter of their own"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2890"]
nick_input: none
completed:
---

# 2891 — Chapter 2 keeps the view, the frame and the skin, and pictures, text and motion get a chapter of their own

## Context

The outside review of 2026-12-16 found a chapter that covers "about nine
topics" on one page. Chapter 2, `site/content/learn/book/frame-and-skins.md`,
is the second chapter a reader meets and the one that names "the frame" and
"a skin". It is 5,354 words, about 4,350 outside its newcomer notes and
checks, in exactly nine topical sections:

| Section | Words |
| --- | --- |
| The view | 179 |
| The frame (with *What is drawn in front* and *A picture that moves*) | 1,064 |
| The skin | 1,185 |
| A picture the skin paints | 596 |
| Text off the grid | 312 |
| Why tests read the view | 214 |
| Things that move | 392 |
| Seeing what the game sees | 592 |
| On a target's screen | 65 |

The chapter's idea is in its description: a screen says what it shows as
plain data, and a skin paints it; tests read the data. The view, the frame,
the skin, why tests read the view, and seeing the frame with no window carry
that idea. Sprites, text in pixels and tweens are what a game paints with
once it has the idea. They take about 1,300 words, and no step of the book's
project needs them: no step links their anchors, and step 2 names a sprite
skin in one sentence.

**From 2890 (done):** the word budget is
`tools/book-budget.ron`, held by `cargo xtask check-book`; chapter 2's row,
`frame-and-skins.md`, has a cap of 4,400, which this ticket lowers to the
number the check names. A new
chapter at the end, chapter 11, renumbers nothing. Moving it anywhere
earlier would change about 72 "chapter N" references across `site/`.

## Nick input

None.

## Scope

**In:**
- A new chapter, `site/content/learn/book/pictures-text-and-motion.md`
  (`[extra] part = "chapters"`, `chapter = 11`, `weight = 110`), titled
  "Pictures, text and motion". Its description: sprites from pictures and
  atlases, text anywhere in pixels, and motion drawn from the time alone.
- Moved into it whole, with their newcomer notes, snippets and figures: *A
  picture the skin paints*, *Text off the grid*, *Things that move*, and
  *A picture that moves* (the `###` under *The frame*). A short opening
  says the chapter builds on chapter 2's view and skin.
- Chapter 2 keeps *The view*, *The frame*, *The skin*, *Why tests read the
  view*, *Seeing what the game sees*, *When it goes wrong*, *On a target's
  screen* and *Check yourself*. Its *Things that move* becomes one
  paragraph: a tween is drawn from the time, never stored in the state, as
  chapter 11 shows. The rule stays in chapter 2 because tests rely on it.
- Each chapter ends with `## Check yourself` holding two or more checks
  (`check-book`). The checks about moved sections move with them, and new
  ones are written where a page would hold fewer than two.
- Links repointed: `glossary.md`'s rows for Tween, Pixel, Sprite atlas and
  Text run (and any other row pointing at a moved anchor),
  `site/data/engine-terms.toml:189` (the `Tween` row),
  `site/data/how-do-i.toml:73`, the assertion in
  `crates/xtask/src/api_text/tests.rs:123`, and the `llms` twin snapshot
  `crates/xtask/src/llms/snapshots/xtask__llms__tests__twin-engine-terms.snap`.
- **Either order with 4157** (a picture from a file): if 4157 is done, its
  section *A picture from your files* moves into the new chapter too,
  before the painted picture, and its how-do-I rows are repointed. If
  not, 4157 writes it in the new chapter.
- **From 4413 (done):** `site/data/doc-parts.toml` cuts chapter 2 at *A
  picture the skin paints* and *Things that move* for the topic `pictures`.
  In `pictures`, those two become the new chapter's entry and
  `book/frame-and-skins.md#writing-a-widget`, which keeps *Writing a widget*
  and *Rows and columns* in that topic. In `frame`, the entry at *Seeing what
  the game sees* goes. `cargo xtask llms` fails until the list is right.
- `tools/book-budget.ron`: chapter 2's cap lowered to its new count
  (at most 3,300 words, from about 4,350), and a row for chapter 11.

**Out (do not do):**
- Renumbering or reordering chapters 1 to 10, or the project's steps.
- New material about sprites, text or tweens beyond the checks a page
  needs.
- Chapter 1 (2890).

## Implementation steps

1. Read `site/README.md` (*The rules*) and ADR-0090 §2 (the book's order).
2. Create the chapter file and move the sections, keeping their headings
   so their anchors read the same under the new path. The snippets stay in
   `site/snippets/src/frame.rs`. Their anchors don't move.
3. Write chapter 2's paragraph on tweens and its *Next* line to chapter
   3. Add a line linking chapter 11 at the end of *The skin*.
4. Split the checks, and write any that are missing.
5. Repoint every link: `grep -rn "frame-and-skins.md#" site crates skills
   templates docs` for the moved anchors.
6. Lower chapter 2's cap and add chapter 11's row in
   `tools/book-budget.ron`.
7. Run `cargo xtask check-book`, `check-links`, `cargo test -p xtask
   api_text llms` (and `cargo insta review` for the twin), and build the
   site (`cargo xtask site` or the `site` gate) to see chapter 11 in the
   book's contents.

## Acceptance criteria

- [ ] `frame-and-skins.md` is at most 3,300 words as `check-book` counts
      them, and its cap in `tools/book-budget.ron` is its new count.
- [ ] `pictures-text-and-motion.md` is chapter 11 and holds every moved
      section, under its own heading.
- [ ] The book's contents list chapter 11 after chapter 10, and chapters 1
      to 10 keep their numbers.
- [ ] Both chapters end with two or more checks, and `check-book` passes.
- [ ] `check-links` passes. No link points at a moved section's old
      address.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- `cargo xtask check-book` and `check-links` on the real book.
- `cargo test -p xtask` with the repointed `api_text` assertion and the
  updated twin snapshot.
- The `book-snippets` crate builds, as the `test` job builds it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to 2891)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
