---
id: "4193"
title: "check refuses a broken plural or select in a new game's en.ron, with its line"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4193 — A broken message in a new game's `en.ron` fails check

## Context

Found by the audit of 2026-12-22, read in the code.

A game made with `shuyi new` reads its text through `read_english`
(`crates/ui/src/basic.rs:143`). That loads `en.ron` as a plain map and
calls only `check_key_placeholders` (`crates/ui/src/text.rs:77`), which
looks for unknown key names such as `{Confirms}`. It never asks whether a
text is a message. So all of these load, and `shuyi check` passes:

| Text in `en.ron` | What the player sees |
| --- | --- |
| `{n, plural, one {# key}}` (no `other`) | the raw braces |
| `at most {n profiles` | the raw braces |
| `{device, select, playdat {A} other {B}}` | `B` on a Playdate too |

A text that doesn't parse is kept as it is (`Form::NotAMessage`,
`crates/assets/src/lang/forms.rs`), and the misspelled device value
parses.

**The same fault was fixed before, on another path.** Ticket 2261 (done)
checks messages when languages load, but only in
`english_and_places_from_source` (`crates/assets/src/lang.rs:576`), which
the short path never calls. Ticket 2576 (done) added the check of key
names to the short path, and nothing else.

`examples/hello-grid` reads its text the same way
(`examples/hello-grid/src/loading.rs`). A test of its own parses each text
(`every_english_text_is_a_message` in `examples/hello-grid/src/lib.rs`),
but it doesn't look at the device names and `check` doesn't run it.

Plurals are easy to get wrong, and every new game starts on this path.

## Nick input

None.

## Scope

**In:**
- `shuyi_assets::lang` gives the check to other crates: a public function
  that takes a text and returns what is wrong with it as a message. Its
  body is `messages::source_problems`, private to the module today, and
  the words of the problems don't change.
- `check_key_placeholders` calls it for each key, so every reader that
  checks key names checks messages too: `BasicData::load`, its reload
  under `--watch`, and hello-grid. A problem names the file, the key and
  the key's line (`line_of_key`), as an unknown key name does.
- `check_key_placeholders`'s doc says both checks.
- hello-grid's own test goes, since its loader now refuses such a text.
- **From 4163 (done):** a short-path game's reader
  (`shuyi_assets::lang::from_bundle`) already checks its English as
  messages, each problem at its key's line, and calls
  `check_key_placeholders` only on English that passed: keep one check
  there, and don't report a problem twice.

**Out (do not do):**
- The shape of a key (lowercase letters, digits, `_` and `.`), which only
  a language folder's reader and, from 4163 (done), a short-path game's
  ask for today. Asking it here would refuse games that load now.
- Placeholders nothing fills, and plurals given no number (4073 does it).

## Implementation steps

1. Add the public function in `crates/assets/src/lang/messages.rs`,
   re-exported from `lang`, with a doc example.
2. Call it in `check_key_placeholders`. Its existing test
   (`crates/ui/src/text.rs`, about line 642) says that `"{} {"` passes:
   change it to expect the new error.
3. Add the tests below, and delete hello-grid's.
4. Run every template's and example's `check`. A text that fails is fixed
   in the same PR.

## Acceptance criteria

- [ ] Each text of the table above fails `BasicData::load` with the file,
      the key and the line, all three in one answer.
- [ ] `shuyi check` on a new game with one of them exits 1 and names it.
- [ ] Under `--watch`, saving one of them keeps the old text on screen and
      gives the error. Mending it reloads.
- [ ] **Guard:** a test reads a broken plural through each reader that
      takes a game's English: `BasicData::load`, `BasicData::reload` and
      hello-grid's loader.
- [ ] The template's and every example's `en.ron` pass.
- [ ] The completion notes have a `Behaviour:` line: a game whose `en.ron`
      holds a broken message no longer starts.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new function on a good text and on each bad one;
  `check_key_placeholders` gives a key's bad name and its bad message in
  one list.
- Integration: load and reload of a toy bundle, as the criteria say.

## Completion notes
