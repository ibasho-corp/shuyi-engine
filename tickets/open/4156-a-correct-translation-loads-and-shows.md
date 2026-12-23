---
id: "4156"
title: "A correct translation loads in any left-to-right language, and its plurals show right in each language the plural table has"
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

# 4156 — A correct translation loads in any left-to-right language, and its plurals show right in each language the plural table has

## Context

The audit of 2026-12-21 found three ways a translator does everything
right and the game still refuses the text, or shows the wrong one. The
audit of 2026-12-22 added the fourth, in the source language's own file.

**1. Most languages have no plural rules.** The table
(`crates/assets/src/message/plural.rs`) has 13 rows: de, en, es, fr, it,
ja, ko, pl, pt, pt-PT, ru, uk and zh. Any other language gets the
category `other` alone, and a pack that uses another one is refused:
"nl has no plural category one" (`crates/assets/src/lang/messages.rs:91`).
Dutch does have it. A correct Dutch, Swedish or Czech pack doesn't load,
and the message tells the translator they are wrong.

**2. A close language wins over the source.** `Lang::packs_along`
(`crates/assets/src/lang.rs:422-431`) walks from the player's language to
its parents and leaves out the source language itself, but goes on past
it. With a source of `pt-BR` and a pack for `pt`, a player who picks
`pt-BR` reads the `pt` pack instead of the game's own text.

**3. A French apostrophe hides a value.** In a message, `'` before `{`
opens quoted text (`apostrophe`, `crates/assets/src/message.rs:920`), so
`l'{item}` shows as `l{item}`. The rule is ICU's and stays. But the error
only says "the text and its source must have the same placeholders"
(`lang/messages.rs:71`), and a source text in French gets no error at all.

**4. The source's own plurals are never checked.** `source_problems`
(`lang/messages.rs:45`) isn't told the language, and `Lang::status` gives
an empty answer for the source (`lang.rs:470`). So an English file loads
without a word when it has a `few` branch, which never shows, or
`{n, selectordinal, one {#st} other {#th}}`, which reads "2th" and "3th".
A pack gets an error for the first and a line in `lang-status` for the
second. Most games have only a source file. On the short path even less
is checked: `read_english` (`crates/ui/src/basic.rs:143`) reads `en.ron`
as a plain map and checks its key names alone.

Amended 2026-12-22 (audit): ten more languages get a row, the title no
longer promises right plurals to the rest, and the source's own plurals
are checked.

## Nick input

None.

## Scope

**In:**
- **Rows for more languages,** each from Unicode CLDR's plural and ordinal
  rules for whole numbers (`plurals.xml` and `ordinals.xml` of CLDR 49, the
  release the module names), with its samples in
  `crates/assets/src/message/plural_samples.txt`:
  - nl, sv, da, nb, fi, el, hu, tr, bg, cs, ro, sk, et, ca, hr, sr, bs, sl,
    lt, lv and is. The tag `no` gets `nb`'s rules;
  - id, vi and th, which say `other` alone on purpose.

  Most share a rule. Take each rule from the file, not from memory. Some
  languages use `zero` or `two`, which no row has for counting yet, so
  `categories` learns them.
- **A language with no row is allowed.** Its pack may use any plural
  category. At run time it still picks `other`. `shuyi check` and
  `lang-status` (`crates/cli/src/lang_status.rs`) warn, naming the
  language and saying which text will never show. The source language gets
  the same warning.
- **The source's plurals are checked as a pack's are.**
  - A branch for a category the source language doesn't have is an error,
    in a pack's words. Only for a language with a row.
  - A plural that lacks an expected category (`plural::expected`) is a
    warning in `shuyi check` and a line in `lang-status`, as ADR-0127 §8
    has it for packs: listed, never refused. `Lang::status` gives it for
    the source, and `lang-status` takes the source's tag, which it
    refuses today.
  - A category isn't missing when `=N` branches cover all its numbers:
    `=1` for English counting's `one`, but not for its ranking's `one`,
    which is 1, 21, 31 and on. The same for packs. `Message::args` doesn't
    give the `=N` branches today; the way to read them breaks no game.
  - **Either order with 4163:** if 4163 is done, a short-path game reads
    its text through 4163's function, and the check runs there; if not,
    `read_english` runs it, and 4163 carries it over.
- **The walk stops at the source.** `packs_along` ends when it reaches
  the source language's own tag, so its parents are not read. A property
  test over random tags and packs: no text ever comes from a pack past the
  source on the walk.
- **The apostrophe is named.** A quoted part that looks like a
  placeholder (`'{name}`) is an error in a pack and a warning in the
  source, showing the text and the fix: write `l''{item}`. A quoted part
  that is a brace on purpose (`'{'`) stays valid.
- **The docs.** ADR-0127 §7 and §8, `docs/formats.md:663-697` and the book
  (`site/content/learn/book/assets-and-formats.md:289-310`) list the
  languages with a row, say what happens for the others, and show the
  French case.
- A `Behaviour:` line for each change. One says that a source file with a
  category its language lacks no longer loads. The worker searches the
  game for such a text first.
- **Either order with 2238** (one rule for a fresh entry): it edits the
  same lookups and changes no result. If 2238 is done, `packs_along` keeps
  its place in its shared rule, and only the walk's end changes here. If
  not, 2238 builds on the walk as this ticket leaves it.

**Out (do not do):**
- Right-to-left text and Arabic's rules, and Hindi's, whose script the
  engine can't draw right yet (2908).
- Plural rules for fractions, and dates or number formats.
- A dependency on ICU data. The rows stay code we can read.
- Changing the message syntax.

**Estimated size:** about 600 lines (code 230, tests and samples 300,
docs 70).

**Split:** past 700 lines, split off the walk (step 4) into a new ticket:
it shares no code with the rest.

## Implementation steps

1. Add the samples first, then the rows, one language at a time.
2. Let an unknown language through in `lang/messages.rs`, and add the
   warning to the two commands.
3. Give the source's check its language, through a new function beside
   `english_and_places_from_source`, which stays. Then `Lang::status` for
   the source, and the short path.
4. End `packs_along`'s walk at the source, with the `pt-BR` case in
   `crates/assets/src/lang/chain_tests.rs`.
5. Name the quoted placeholder where the placeholders are compared.

## Acceptance criteria

- [ ] A Dutch pack with `one` and `other` loads and shows "1 dag" and
      "2 dagen". A Czech and a Slovak one each show their three forms.
- [ ] A pack in a language with no row, using `one`, loads, and `shuyi
      check` and `lang-status` each warn with the language's tag.
- [ ] An English source with a `few` branch is an error naming the file
      and the key. `{n, selectordinal, one {#st} other {#th}}` is a
      warning that names `two` and `few`. `{n, plural, =1 {# key} other {#
      keys}}` is neither. All three on the short path too.
- [ ] Every `en.ron` and `ui.ron` of the examples and the templates
      passes with no new warning.
- [ ] With a source of `pt-BR` and a `pt` pack, a `pt-BR` player sees the
      source's screen text, data text and dialogue line. A `pt-PT` player
      sees the `pt` pack's.
- [ ] `l'{item}` in a pack is an error that shows `l''{item}`. In the
      source it is a warning. `'{'` is neither.
- [ ] **Guard:** the property test of the walk, and a test that fails for
      a row with no sample.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each new row against its samples, the source's cases above, and
  the apostrophe's cases.
- Property: `packs_along` over random tags.
- Integration: a small game with each of the packs above, checked and
  shown through the headless harness.

## Completion notes

*(Filled in by the session that completes the ticket.)*
