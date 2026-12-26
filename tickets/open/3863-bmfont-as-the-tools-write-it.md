---
id: "3863"
title: "A .fnt that Hiero, Littera or AngelCode's tool writes with its usual options loads, as docs/formats.md says"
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

# 3863 — A .fnt loads as the usual tools write it

## Context

Found by the audit of 2026-12-22, by reading
`crates/assets/src/font/bmfont.rs` (2224,
[ADR-0178](../../docs/adr/0178-text-off-the-cell-grid-proportional-fonts-and-text-runs.md)
§3).

The module's docs and `docs/formats.md:548` say the text form is read "as
it is" from AngelCode's Bitmap Font Generator, Hiero and Littera. Three
spellings of those tools are refused, and any one error refuses the whole
font:

| The file says | Who writes it | What happens |
| ------------- | ------------- | ------------ |
| `info … charset="" unicode=0` | Hiero, whose ids are Unicode | `unicode=0: its ids are codes of the charset "", not Unicode; export it with Unicode on` (`:183`) |
| `info … charset="" unicode=""` | Littera | `unicode= is not a whole number` (`:145`) |
| `char id=-1 …` | AngelCode's tool, for the box it draws for a missing character | `id=-1 doesn't fit: it is out of range` (`:160`, `:214`) |

The behaviour is read from the code. **What each tool writes is from
knowledge of the tools, not from a file here**: step 1 checks it.

Hiero has no "Unicode on" option, so its user is sent to look for one.
The kerning arm already lets an id that names no character pass
(`:235-240`); the char arm doesn't. The only whole `.fnt` fixture
(`format/builtin_tests.rs`, `TINY_FNT`) is written by hand with
`unicode=1`, so no test holds a real tool's header.

2224 refused `unicode=0` for ids in another charset, and didn't consider
an empty charset. No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- **`info`:** an empty `unicode` value is read as not said. `unicode=0` is
  refused only when `charset` is given and isn't empty: an empty charset
  is read as not said too, and a file that doesn't say is Unicode, as
  today. The refusal keeps its message.
- **`char`:** a line with `id=-1` is skipped, as a kerning pair naming no
  character is. Any other id that isn't a Unicode scalar value stays an
  error at its line. An empty value of any other number stays an error.
- **Fixtures**, one per tool: its `info`, `common` and `page` lines and its
  first `char` lines, as the tool writes them, with a made-up font name
  and made-up pixels, so no licensed font enters the repository
  (`AGENTS.md` rule 7).
- The module docs (`bmfont.rs:8`) and `docs/formats.md:552`.
- A `Behaviour:` line: such files, refused before, load.

**Out (do not do):**
- Reading a named charset (`ANSI`, `SYMBOL`), even where its ids are all
  under 128: it needs a table per charset.
- The glyph of `id=-1` as the font's own box for a missing character.
- The binary and XML forms, and packed channels.

## Implementation steps

1. Find how each tool writes its header: its documentation, or a file
   exported with it. Say in the completion notes which was seen and which
   wasn't, and don't write a fixture for a spelling nobody can confirm.
2. Change the `info` and `char` arms of `Read::line`.
3. Change the test that pins the refusal of `id=-1`
   (`bmfont/tests.rs:115`). The `ANSI` test (`:163`) stays as it is.
4. Add the fixtures and the docs.

## Acceptance criteria

- [ ] Each fixture decodes through `BmFont` in a bundle, with the glyphs
      its lines give.
- [ ] `charset="ANSI" unicode=0` is refused at its line, with today's
      message.
- [ ] A file whose first `char` line is `id=-1` loads without that glyph;
      `id=-2` and `id=55296` are refused at their line.
- [ ] **Guard:** the fixtures in the tools' own spelling, each a row of one
      test that names its tool.
- [ ] The completion notes have the `Behaviour:` line and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: `unicode` empty, absent, 0 and 1, each with an empty and a named
  charset; `id=-1` first, in the middle, and twice in one file.
- Integration: the fixtures through the registry.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
