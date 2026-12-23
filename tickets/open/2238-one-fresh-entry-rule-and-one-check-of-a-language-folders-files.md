---
id: "2238"
title: "One fresh-entry rule for the language packs, and one check of a language folder's files for both readers"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2238 — One fresh-entry rule, and one check of a language folder's files

## Context

Found by an analysis of the engine for areas that do the same job twice
(2026-10-28). Two small copies in the language packs
(`crates/assets/src/lang.rs` and its submodules):

- **The fresh-entry rule is written eight times.** A pack's entry is
  shown only when its `source` is today's English; otherwise English
  shows. Each lookup tests that itself:
  - `Lang::text_in`, which `Lang::text` goes through, and
    `Lang::status`'s stale check, the same test turned round (`lang.rs`);
  - the `name` closure in `pack_from_files_in` (`lang.rs`), which fills
    the names a pack's dialogue lines are checked with;
  - `Lang::form_in` and `Lang::data_form_in` (`lang/forms.rs`);
  - `Lang::data_text_in`, which `Lang::name` and `Lang::names` go
    through, and `Lang::found` (`lang/source.rs`);
  - `Lang::line` (`lang/lines.rs`), which `Lang::scene` goes through.

  The closure in `pack_from_files_in` is `Lang::names` again, for one
  pack. 2226 made every lookup walk a fallback chain (`pt-BR`, then
  `pt`, then the source), but not this closure. So the names a pack's
  lines are checked with can differ from the names play fills them with,
  and nothing shows it.
- **Both readers of a languages folder check its files.**
  `lang::from_files_in` and `LangPackRon`'s `read` (`lang/formats.rs`)
  each decide which files a pack's folder may hold, and both write "not
  a file a language has": `formats.rs` as the constant
  `NOT_A_LANGUAGE_FILE`, `lang.rs` as a literal. The check of the
  folder's name is one function already, `pack_code` (2226), called from
  both, with two messages that say how to name the folder: it stays as it
  is.

Amended 2026-12-22 (audit): `pack_code` and its messages are no longer
rewritten, and the lookups listed are today's.

## Nick input

None.

## Scope

**In:**
- **One fresh-entry rule.** In `lang.rs`, a private trait `Sourced`
  (`fn source(&self) -> &str`), implemented by `Entry` and `LineEntry`,
  and a private
  `fn fresh<'e, E: Sourced>(entry: Option<&'e E>, english: &str) -> Option<&'e E>`:
  the entry when it was made from `english`, else `None`. Its doc
  comment states the rule once. Every lookup above calls it, on each
  pack `Lang::packs_along` gives. `Lang::status`'s closure becomes a
  private generic function (`None` is missing, an entry `fresh` drops is
  stale).
- **One way to fill a pack's names.** A private `pack_names` in
  `lang/source.rs`, over the `data` maps of one or more packs in order:
  each name the first fresh `names.<id>` entry, else English.
  `Lang::names` passes the chain's packs (and clones `names` when the
  chain has none, as today), and `pack_from_files_in` its own pack alone,
  in place of its `name` closure.
- **One check of a pack's files.** In `lang.rs`:
  - `NOT_A_LANGUAGE_FILE`, moved from `formats.rs`, used by both files;
  - `fn is_pack_file(name: &str) -> bool`: `name` (a path inside a
    pack's folder) is `lang.ron`, `ui.ron`, `data.ron`, a dialogue file
    (`is_dialogue_file`), a copy of a game's file (`is_copy_file`) or a
    settings file (`is_settings_file`).

  `from_files_in` and `LangPackRon`'s `read` call it. Their results and
  messages don't change. `from_files_in` keeps its early skip of a
  settings file: it covers the languages' root and the source's folder
  too, and keeps a folder that holds only settings from counting as a
  pack. The tests of 2229 (`a_settings_file_in_a_language_pack_is_no_error`,
  `a_settings_file_among_the_languages_is_no_error`) and 2278
  (`a_packs_copies_of_files_are_not_read`,
  `a_language_packs_copies_of_files_are_not_read`) pass unchanged.
- **Either order with 4156** (translations in more languages): if 4156 is
  done, `packs_along`'s walk ends at the source language: keep that, and
  its property test. If not, 4156 changes only the walk's end in the rule
  made here.
- **Either order with 2352:** if 2352 is done, `Lang::text`'s test of
  an engine pack's entry goes through `fresh` too; if not, nothing to
  do (2352 tests the engine's entries with `fresh`).
- **For the game:** no API change. Everything added is private;
  `Lang::names`, `pack_from_files`, `from_files` and `LangPackRon` keep
  their signatures and results.

**Out (do not do):**
- Checking a pack's lines with its parents' names along 2226's chain
  (a `pt-BR` pack's lines with `pt`'s names): `LangPackRon` reads one
  pack without its parents, so it would need them handed in. Not this
  ticket; `pack_from_files` keeps using its own pack's names.
- The source folder's own rule (only `ui.ron`, no `lang.ron`), and the
  `<source>/ui.ron` path in both readers: 2226 made them the source
  language's.
- Merging the two readers into one: they read files differently (a
  list handed in, against `DecodeCx`), and both already parse through
  `pack_from_files`.
- `pack_code`: its result and its two messages stay.
- Changing what any lookup returns, or any message's words.

## Implementation steps

1. Read `crates/assets/src/lang.rs` (`Entry`, `Lang::text_in`,
   `Lang::status`, `pack_from_files_in`, `from_files_in`),
   `lang/source.rs` (`data_text_in`, `name`, `names`, `found`),
   `lang/forms.rs`, `lang/lines.rs` (`LineEntry`, `Lang::line`) and
   `lang/formats.rs` (`LangPackRon`). Settle the clauses above with what
   is done.
2. Add `Sourced`, its two impls and `fresh` to `lang.rs`, with unit
   tests. Move the lookups' tests of `source` onto it.
3. Add `pack_names` to `lang/source.rs`; build `Lang::names` on it and
   replace the closure in `pack_from_files_in`.
4. Move `NOT_A_LANGUAGE_FILE` from `formats.rs` to `lang.rs`, add
   `is_pack_file`, and call both from `from_files_in` and
   `LangPackRon`'s `read`.
5. Run the gates.

## Acceptance criteria

- [ ] `grep -rnE "source(\(\))? *(==|!=)" crates/assets/src/lang.rs crates/assets/src/lang/`
      finds one line, in `fresh`.
- [ ] `pack_from_files_in` has no closure that looks up `names_key`; it
      and `Lang::names` both call `pack_names`.
- [ ] Outside `#[cfg(test)]` code, "not a file a language has" is written
      once, in `lang.rs`'s constant (`grep -rn` over
      `crates/assets/src/lang.rs` and `crates/assets/src/lang/formats.rs`,
      ignoring test modules).
- [ ] `LangPackRon`'s loop over a pack's files and `from_files_in`'s call
      `is_pack_file`. `pack_code` is unchanged.
- [ ] Every existing test of `lang.rs`, `lang/pack_tests.rs` and the
      language cases of `crates/assets/src/format/builtin_tests.rs`
      passes unchanged.
- [ ] `shuyi-assets` builds for `thumbv7em-none-eabihf` (the no-std
      gate).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`lang.rs`): `fresh` keeps an `Entry` made from today's English,
  drops one made from older English, and gives `None` for `None`; the
  same for a `LineEntry`. `is_pack_file` takes `lang.ron`, `ui.ron`,
  `data.ron`, `dialogue/a.ron`, `files/a.png` and `ui.ron.meta`, and
  refuses `notes.txt`, `dialogue/a/b.ron` and `dialogue/.ron`.
- Unit (`lang/pack_tests.rs`): `pack_names` over a pack with a fresh
  name, a stale name and no entry gives the translation, English and
  English. `a_name_token_counts_as_the_packs_longest_name` already
  covers the closure's replacement and passes unchanged.
- The existing tests pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
