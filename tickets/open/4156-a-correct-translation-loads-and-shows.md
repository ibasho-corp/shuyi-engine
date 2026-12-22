---
id: "4156"
title: "A correct translation loads and shows in any left-to-right language"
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

# 4156 — A correct translation loads and shows in any left-to-right language

## Context

The audit of 2026-12-21 found three ways a translator does everything
right and the game still refuses the text, or shows the wrong one.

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

## Nick input

None.

## Scope

**In:**
- **Rows for more languages,** each from Unicode CLDR's plural rules for
  whole numbers, with its samples in
  `crates/assets/src/message/plural_samples.txt`: nl, sv, da, nb, fi, el,
  hu, tr, bg, cs and ro. Rows that say `other` alone on purpose: id, vi
  and th.
- **A language with no row is allowed.** Its pack may use any plural
  category. At run time it still picks `other`. `shuyi check` and
  `lang-status` (`crates/cli/src/lang_status.rs`) warn, naming the
  language and saying which text will never show. The source language gets
  the same warning.
- **The walk stops at the source.** `packs_along` ends when it reaches
  the source language's own tag, so its parents are not read. A property
  test over random tags and packs: no text ever comes from a pack past the
  source on the walk.
- **The apostrophe is named.** A quoted part that looks like a
  placeholder (`'{name}`) is an error in a pack and a warning in the
  source, showing the text and the fix: write `l''{item}`. A quoted part
  that is a brace on purpose (`'{'`) stays valid.
- **The docs.** ADR-0127 §7, `docs/formats.md:663-697` and the book
  (`site/content/learn/book/assets-and-formats.md:289-310`) list the
  languages with a row, say what happens for the others, and show the
  French case.
- A `Behaviour:` line.
- **Either order with 2238** (one rule for a fresh entry): it edits the
  same lookups and changes no result. If 2238 is done, `packs_along` keeps
  its place in its shared rule, and only the walk's end changes here. If
  not, 2238 builds on the walk as this ticket leaves it.

**Out (do not do):**
- Right-to-left text and Arabic's rules (2908).
- Plural rules for fractions, ordinals beyond what the table has, and
  dates or number formats.
- A dependency on ICU data. The rows stay code we can read.
- Changing the message syntax.

**Estimated size:** about 450 lines (code 160, tests and samples 230,
docs 60).

## Implementation steps

1. Add the samples first, then the rows, one language at a time. Put the
   CLDR version they come from in the module's docs.
2. Let an unknown language through in `lang/messages.rs`, and add the
   warning to the two commands.
3. End `packs_along`'s walk at the source, with the `pt-BR` case in
   `crates/assets/src/lang/chain_tests.rs`.
4. Name the quoted placeholder where the placeholders are compared.

## Acceptance criteria

- [ ] A Dutch pack with `one` and `other` loads and shows "1 dag" and
      "2 dagen". A Czech one shows its three forms.
- [ ] A pack in a language with no row, using `one`, loads, and `shuyi
      check` and `lang-status` each warn with the language's tag.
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

- Unit: each new row against its samples, and the apostrophe's cases.
- Property: `packs_along` over random tags.
- Integration: a small game with each of the packs above, checked and
  shown through the headless harness.

## Completion notes

*(Filled in by the session that completes the ticket.)*
