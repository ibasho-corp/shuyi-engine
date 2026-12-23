---
id: "2218"
title: "shuyi import --print of a file already in our text gives that file's text, comments and all"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["1129"]
nick_input: none
completed:
---

# 2218 — shuyi import --print of a file already in our text gives that file's text

## Context

`shuyi import <file> --print` (ticket 1129,
[ADR-0022](../../docs/adr/0022-the-tool-contract-answers-with-limits-schemas-by-version-and-a-session-over-the-harness.md)
§6) reads a file through the format registry and prints the asset. ADR-0005
§1 says it gives "the result as our text format". For a kind with no
writer it prints the asset in Rust's debug form and says so in the
answer's limits (`KindOf::read` and `import` in
`crates/cli/src/contract/import.rs`).

The kinds without one there are the palette, names, lighting, audio
manifest, credits, font atlas and dialogue, and in Hello, Grid the keymap
and the map. Each has one text format in the registry, our own, so
`--print` can only give back what the file already says. A writer for them
would print the file less its comments, and would have to follow every
field those formats gain. So the file's own text is the answer.

A kind that another tool's file becomes still needs a writer
(`Importers::kind_with_text`). Its own ticket adds it, as the animation
clips, the sound effects, the proportional font and the save bundle have
today.

What this gives up: a normalised text. That is a formatter, which nobody
has asked for.

Amended 2026-12-22 (audit): the five planned `Encode` writers are dropped, since each could only print back the file it was given.

## Nick input

None.

## Scope

**In:**
- **`import --print`** answers the file's own text, with no "no writer"
  limit, when the kind has no writer and the format that decoded the file
  is one of our own text formats.
- **The format says so, not the extension:** `Format` gains a method,
  `false` unless a format says otherwise, for "a file of mine is our own
  text of its kind". `TextFormat`'s blanket impl answers `true`, which a
  text format of another tool's files turns off. A `.sfx.ron` read as a
  `Sound` stays `false`: `SfxRon` renders it, and its text isn't the
  sound's.
- **The registry says which format decoded** the file, as an addition
  beside `Formats::decode` (`crates/assets/src/format.rs`).
- A kind with a writer prints through it, as today.
- A `Behaviour:` line: what `--print` answers for these kinds.
- **Either order with 2363:** if 2363 is done, `--print` gives its
  `falloff` as the audio manifest writes it, with no writer to add; if
  not, nothing to do.
- **Either order with 2365:** if 2365 is done, `--print` gives a music
  cue's `tempo` as the audio manifest writes it, with no writer to add; if
  not, nothing to do.
- **Either order with 2366:** if 2366 is done, `--print` gives a cue's
  `caption` as the audio manifest writes it, with no writer to add; if
  not, nothing to do.
- **Either order with 2379:** if 2379 is done, `--print` gives `pitch_min`
  and `pitch_max` as the audio manifest writes them, with no writer to
  add; if not, nothing to do.
- **Either order with 2741:** if 2741 is done, its `crawl-ron` format is
  one of our own text formats, so `--print` gives the file's text and this
  ticket adds no writer for it; if not, nothing to do.

**Out (do not do):**
- An `Encode` for any format, and normalising a file's text.
- `patch --print`, which prints what it wrote.
- Tiled, LDtk and Aseprite (1123 and 1124 write their own kinds' text).
- Bringing a game's files up to a newer form of a format (2517).

## Implementation steps

1. `crates/assets/src/format.rs`: the method on `Format` and
   `TextFormat`, and the registry's answer of which format decoded.
2. `crates/cli/src/contract/import.rs`: `KindOf::read` answers the file's
   text; the docs of `Imported::text` say it.
3. Update the tests that expect the debug form
   (`crates/cli/src/contract/import/tests.rs`, near line 237, and
   `examples/hello-grid/tests/it/contract.rs`, near line 478), and the
   checked-in schema (`crates/cli/schemas/import.output.json`, whose
   description quotes the field's docs).
4. `docs/contract.md` (`import`'s `--print`).

## Acceptance criteria

- [ ] `shuyi import files/palette.ron --print` in `examples/hello-grid`
      prints text equal to the file, byte for byte, with no "no writer"
      limit.
- [ ] Hello, Grid's keymap and its `stage.map` print the same way, their
      comments kept, and so does a `.dlg` fixture.
- [ ] A file that doesn't decode prints nothing and gives its errors.
- [ ] A `.sfx.ron` read as a sound, and a picture, still print the debug
      form with the limit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a kind with a writer, one without, and a file two kinds read, one
  of them not as its own text.
- Integration: `import --print` on Hello, Grid's palette, keymap and map.

## Completion notes
