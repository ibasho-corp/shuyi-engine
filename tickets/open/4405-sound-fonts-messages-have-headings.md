---
id: "4405"
title: "Sound, fonts and text that chooses its words have headings of their own in the book, so a reader or `docs` lands on them"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4405 — Sound, fonts and messages have headings in the book

## Context

From the audit of 2026-12-22. The page's contents list, the `docs` search
and the MCP answers all go by a page's `##` and `###` headings
(`sections`, `crates/cli/src/contract/docs/corpus.rs:499`). The search
counts a heading's words twice (ADR-0154 §4). Three subjects have none:

- **Fonts, and text that chooses its words.** In chapter 3
  (`site/content/learn/book/assets-and-formats.md`), *When a file is wrong*
  runs from line 134 to 312. From line 191 it is about making a cell font
  from a TTF, proportional fonts, Japanese and Chinese, and from 288 about
  plural and select messages.
- **Sound.** No chapter has a sound heading. Music, loops, sounds made at
  run time and voices are in chapter 6's *The context*
  (`games-and-screens.md:227-284`). Groups, ducking, variants, copies and
  priorities are in chapter 7's *Settings*
  (`saves-and-settings.md:109-167`). The book's one *Sounds* heading is in
  the project's step 8.
- So chapter 6 sends the reader to "chapter 3" for messages with no anchor
  (line 308), the glossary's *Message* row points at
  `#when-a-file-is-wrong` (`glossary.md:98`), and the how-do-I row "play a
  sound" points at `#the-context` (`site/data/how-do-i.toml:13`), whose
  first screen of text is about globals.

No open ticket covers it: 2891 splits chapter 2 only, and 4071 works on the
ranking and on new how-do-I rows, which can point only at anchors that
exist.

## Nick input

None.

## Scope

**In:**
- **Chapter 3:** *When a file is wrong* ends after the glyph the atlas
  lacks and the command that remakes it (line 189). Then `## Fonts`, with
  `### Japanese and Chinese` inside it, and `## Text that chooses its
  words`.
- **Chapter 6:** `## Sound and music` after the context's list, with `###
  Voices`. It opens with the line the chapter lacks:
  `ctx.audio.play_sound("push")` plays a cue of `audio.ron`, with a link to
  step 8's *Sounds*. The context's `ctx.audio` bullet links it.
- **Chapter 7:** the text on reading, changing and previewing the settings
  comes first under *Settings*. Then `### Sound groups` and `### How a
  sound plays`.
- **What points at them:** chapter 6's link to messages, `glossary.md:98`,
  and new how-do-I rows for plurals and for a sound group's volume.
- **From 4071 (done):** the row "play a sound" now goes to
  `skill/shuyi-new-game#sounds`: leave it. Move to the new headings the
  rows "play music" (`games-and-screens.md#the-context`) and "font from a
  ttf" (`assets-and-formats.md#when-a-file-is-wrong`), with the questions
  of `evals/discovery.ron` that name an old anchor.

**Out (do not do):**
- Moving text from one page to another, or rewriting it past what a new
  heading needs.
- The search's ranking, and the other how-do-I rows: 4071.
- Splitting chapter 2: 2891.
- A limit on a section's length: `tools/book-budget.ron` caps the pages.

## Implementation steps

1. Add the headings. Read each new section alone, as a search hit gives it:
   its first sentence must say what it is about.
2. Grep the repository for `#the-context`, `#settings` and
   `#when-a-file-is-wrong`. Repoint the links that mean sound, fonts or
   messages, and leave the rest. `check-links` finds a broken anchor and
   not a wrong one.
3. The rows and the pinned test.
4. Run `docs` on the queries below before and after, and put both in the
   notes.

## Acceptance criteria

- [ ] `shuyi docs` answers each of these with the new section in its first
      three hits or as its how-do-I row: `play a sound`, `change the font`,
      `japanese font`, `plural`, `sound volume` (a test over the five; if
      `evals/discovery.ron` exists by then, five cases there).
- [ ] No heading that was there changed its anchor.
- [ ] No page's cap in `tools/book-budget.ron` is raised.
- [ ] `cargo xtask check-links` and `check-book` pass.
- [ ] The book's chapter is updated (2802): this ticket is that change.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the five queries, and the test that each how-do-I row's place is in
  the corpus, as today.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
