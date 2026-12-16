---
id: "4019"
title: "check-keys flags a key name after a press verb in any wrapping or chord, held by a generated-sentence property, fixing four live ways round rule 8"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4019 — check-keys flags a key name after a press verb in any wrapping or chord

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

`shuyi lint`'s check-keys holds `AGENTS.md` rule 8 in every game: text
names keys through the keymap, never by hand. 2570 made it find every
key and button the keymap names after press, hit, tap or hold, with
example sentences. Its reader, `press_instruction`
(`crates/cli/src/check_keys.rs:271-296`), still misses four forms, read
in the code:

1. It compares the verb word untrimmed, so `(press Tab)` misses.
2. It reads only the next word, so `press the Tab key` misses.
3. It trims only trailing punctuation from the key, so `press [Tab]`
   misses.
4. It accepts a chord only as `Shift+`, and `is_keymap_name`
   (lines 258-263) rejects `+`, so `press Ctrl+S` misses.

The verbs are `PRESS_VERBS` (line 233). 2570's examples covered the
sentences it was written for; a new wrapping went round it.

## Nick input

None.

## Scope

**In:**
- A positive property: a generated sentence with a key after a press
  verb gives exactly one hit in each of the three scanners
  (`scan_ron`, `scan_dlg`, `scan_rust`).
- A negative property: no verb within two words gives no hit, except
  the words in `KEY_WORDS`.
- The four fixes.

**Out (do not do):**
- The Rust lexer under `scan_rust` (4022 proves it).
- New verbs or key words.

## Implementation steps

1. In `crates/cli/src/check_keys.rs`'s tests, write a proptest.
   Generator: a name from `Key::ALL` and `Button::ALL`; a verb from
   `PRESS_VERBS` in random case; an optional chord from `Ctrl+`, `Alt+`,
   `Shift+` (0..2 of them); a wrapping from `[..]`, `(..)`, backticks,
   straight quotes, curly quotes, `the .. key`, `.. down`; and 0..8
   words of prose before and after. Each sentence is put in a `.ron`
   string, a `.dlg` line and a Rust string literal.
2. Property: `scan_ron`, `scan_dlg` and `scan_rust` each report exactly
   one hit, naming the key.
3. Negative property: the same names with no verb within two words
   before them give no hit, except a word in `KEY_WORDS`.
4. Fix `press_instruction`: trim leading punctuation from the verb and
   the key, read any chord of modifiers joined by `+`, and skip `the`
   before the key and `down` after it.
5. Keep as fixed cases: 2570's sentences; `hold a brace` (no hit);
   `(press Tab)`, `press the Tab key`, `press [Tab]` and `press Ctrl+S`.

## Acceptance criteria

- [ ] The four sentences above each give one hit in each scanner.
- [ ] Both properties hold over 512 cases.
- [ ] 2570's sentences and `hold a brace` keep their results.
- [ ] Guard (AGENTS.md rule 14): the two proptests in `shuyi-cli`.
- [ ] The completion notes have a `Behaviour:` line: the game's text may
      get new check-keys hits at its next pin bump.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the positive and negative sentence properties.
- Unit: the fixed cases in step 5.

## Completion notes

*(Filled in by the session that completes the ticket.)*
