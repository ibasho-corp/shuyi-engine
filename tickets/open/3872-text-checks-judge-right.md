---
id: "3872"
title: "Cutting or renaming a source text never stops a game's languages from loading, and lang-status and the written-out-name check stop giving wrong answers"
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

# 3872 — A cut text never breaks the languages, and the text checks answer right

## Context

Found by the audit of 2026-12-22, read in the code and not run. Four
checks of a game's text refuse what is right, or pass what they never
looked at.

1. **A cut name breaks every language.** `crates/assets/src/lang/lines.rs`
   says at its top that a pack's entry whose line is gone is an orphan
   that "fails nothing". But `add_lines` (line 291) checks each entry's
   name tokens against the names table before it looks for the line.
   **The case:** a game cuts the character `king` and the line
   `Open it, {n:king}.` together. The French pack still has that line's
   entry. It gives `unknown name id "king"`, `from_files_in`
   (`crates/assets/src/lang.rs:1053-1067`) returns an error for the whole
   `Lang`, and no language loads, English included.
2. **A renamed key does the same.** An entry of a pack's `ui.ron` or
   `data.ron` whose key the source lacks is an error (`entries`,
   `lang.rs:744`). This one is a written rule with tests, not a slip. But
   it means that renaming one screen text in a game with 8 packs takes 8
   more edits before the game starts, while dialogue treats the same event
   as an orphan. No ADR decides it.
3. **`lang-status --file` passes a file it didn't find.** `lang-status ja
   --file ch99`, or `--file story/ch01.dlg` with its folder, matches no
   line and answers `0 missing, 0 stale, 0 orphaned` with exit 0, the same
   as a finished translation (`Scope::listed`,
   `crates/cli/src/lang_status.rs:154`). A test pins it
   (`report("other")`, about line 676).
4. **Accented letters end a word.** The check that a name isn't written
   out in a script knows ASCII letters only
   (`crates/assets/src/names.rs:206`, `223` and `231`). With a name `Ren`,
   `René waits.` is refused as a written-out `Ren`. And `Éowyn`, `Łucja`
   or `Женя`, whose only capital isn't ASCII, is never found when it is
   written out. Ticket 2350 (done) left this for a later ticket.

Who meets 1 and 2 today: a game that loads packs through `from_files` or
`LangPackRon`. A new game loads no pack yet.

## Nick input

None.

## Scope

**In:**
- **Orphans fail nothing.** `add_lines` checks a text's names against the
  names table only when the entry is fresh: the source has the line, and
  the entry's `source` is today's text. An unclosed brace or an unknown
  token of the game's stays an error for every entry.
- **A leftover key is listed, not refused.** `entries` keeps an entry
  whose key the source lacks. It still checks its message, and doesn't
  hand it to the game's `data_problem`. Lookups start from the source's
  keys, so such an entry never shows.
- **`LangStatus` gains `unused`**, worked out in `Lang::status` as the
  orphans are: the pack's `ui` and `data` keys the source lacks, each with
  the nearest missing key (`distance` in `lang/lines.rs`). The struct is
  `#[non_exhaustive]`. **Nothing is added to `LangPack`:** it is written
  into baked packs, and a new field would change that format.
- **The trade-off is covered.** A misspelled key becomes a warning. So
  `shuyi check` gives one warning for each unused key, with its pack's
  file, and `lang-status` prints an `unused:` part.
- **`lang-status --file`** takes a path too, by its file name. When no
  line is in that file it exits 2 and says `no lines from "ch99"`, with
  the files that have lines. In the same function, a font atlas that
  doesn't load is an error with exit 1, as in `contract/check.rs:160`,
  not narrow widths in silence.
- **Names:** a character is part of a word when it is a cased letter or a
  digit (`is_lowercase`, `is_uppercase` or `is_numeric`). Not
  `is_alphanumeric`: that is true of kana, hanzi and hangul, and `Renは`
  must still be found. `literal_form` asks for any uppercase letter.
- **Either order with 4547** (one public `nearest` for every unknown name):
  if 4547 is done, the nearest missing key comes from its `nearest`; if
  not, it comes from `distance`, and 4547 moves it to `nearest`.
- **Either order with 2351:** if 2351 is done, its test that the plain
  readers refuse a pack's entry for an engine key expects the key listed
  as unused instead. If not, nothing to do (2351 writes that test so).
- **Either order with 4598** (a page to translate a game's text): if 4598
  is done, its `--tidy` takes its list from `unused`; if not, nothing to do
  (4598 does it).

**Out (do not do):**
- Loading packs on the short path (4163 does it).
- Plural rules and their warnings (4156 does it).
- Changing a pack's file for the translator.

**Estimated size:** about 500 lines (code 170, tests 280, docs 50).

## Implementation steps

1. `lang/lines.rs`: pass the names table to `token_problems` only for a
   fresh entry.
2. `lang.rs`: `entries` without the key error, and `LangStatus::unused`.
   Change the tests that pin the error: `lang.rs` (about 1232 and 1503),
   `lang/chain_tests.rs:302`, `lang/pack_tests.rs:188` and
   `format/builtin_tests.rs:1363`. Change the docs of `entries`,
   `pack_from_files` and the language pack in `docs/formats.md`.
3. `crates/cli/src/contract/check.rs`: the warnings, beside the atlas
   check, from the same `game.lang()`.
4. `crates/cli/src/lang_status.rs` and `lib.rs`'s `lang_status`: the
   `unused:` part, `--file` and the atlas error, with the exit codes in
   the function's doc.
5. `names.rs`, and its property test's own rule for a whole word
   (`names/tests.rs`, about line 205).

## Acceptance criteria

- [ ] The `king` case loads, with every language, and `lang-status` lists
      the entry as orphaned.
- [ ] Renaming a key of the source's `ui.ron` loads every pack. `check`
      passes with one warning a pack, naming the old key and the new one.
- [ ] `lang-status ja --file ch99` exits 2 and names the files there are.
      `--file story/ch01.dlg` reports `ch01`.
- [ ] `René` is no hit for `Ren`. `Renは待つ`, `Éowyn` and `Женя` are hits.
- [ ] **Guard:** a property test takes a source with packs, removes random
      keys, names and lines from the source, and asks that it loads and
      that each entry left behind is in the pack's status.
- [ ] The completion notes have `Behaviour:` lines for the unused key and
      for the names, since a script can gain an error.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a fresh, a stale and an orphaned entry with an unknown name; an
  unused key in `ui.ron` and in `data.ron`; `--file` with a stem, a path
  and an unknown name; a tools object whose atlas fails.
- Property: the guard above; the names test with accented, Cyrillic and
  Japanese text.

## Completion notes
