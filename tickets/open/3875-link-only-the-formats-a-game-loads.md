---
id: "3875"
title: "A game links only the formats of the asset kinds it loads, if a measurement shows it is worth it"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/format.rs"]
---

# 3875 — A game links only the formats of the asset kinds it loads

## Context

Found by the audit of 2026-12-22. The mechanism is read from the code; the
gain is not measured, so step 1 measures it and may end the ticket.

`Formats::standard()` calls `register_standard`
(`crates/assets/src/format.rs:819-886`), which boxes every format of the
engine: credits, bitmap and proportional fonts, one-bit pictures, pattern
maps, lights, names, dialogue, target profiles, atlases, animation sets
and more. A boxed format keeps its decoder and that type's RON reader in
the program, and LTO can't drop them.

Every short-path game builds that registry (`BasicData::formats`,
`crates/ui/src/basic.rs:166`), and so do the renderer
(`crates/app/src/render.rs:175`) and the loading card (`backend.rs:480`),
which want a picture's pixels alone. `BasicData::load` reads six kinds:
the English, the keymap, the palette, the font atlas, the audio manifest
with its sounds, and the pictures' sizes. More than ten kinds go unused.

**What is known of the cost:** a Wasm library that decodes every kind
through `Formats::standard()`, with no feature on, is 674,911 bytes
(`docs/formats.md:986`). That holds `std`, `ron` and the kinds every game
loads too. The auditor's guess for the unused part is 150 to 350 KB of
Hello, Grid's 4.93 MB, 3 to 7 %. Each new standard format adds to it for
every game, whether it is used or not.

Everything a game asks of the registry is generic over the kind: `load`,
`decode`, `ids`, `extensions` and `claims` go through `list::<K>()`
(`format.rs:889`). So a kind can bring its formats when it is asked for,
and the compiler then links those of the kinds some code names.

ADR-0007 §3 (standard formats always load) stays true for every kind a
game loads. ADR-0019 (the registry) gets an amendment.

## Nick input

None.

## Scope

**In:**
- **`AssetKind` gains** `fn standard() -> Vec<Box<dyn Format<Asset =
  Self>>>`, empty by default, so a game's own kinds don't change. Each
  engine kind returns the formats `register_standard` gives it today, in
  that order, with the same `cfg`s. `DialogueFile<D>` gives its format for
  `NoDirective` alone, as today: a game with its own directives registers
  its own `Dlg::<D>`, which must not clash with one made for it.
- **`Formats::standard()`** becomes an empty registry with a flag: for a
  kind it holds no list of, `list::<K>()` gives `K::standard()`. The list
  is then an owned value, so `list` returns a small type that derefs to a
  slice (held or made). `register` and `replace` put the kind's standard
  formats in first, so conflicts, order and errors stay as they are.
- **`Formats::new()`** stays a registry with no format at all, without the
  flag (its documentation and tests say so).
- **`Formats::full()`**, new: every standard format held, what
  `register_standard` makes. The code that lists or walks kinds uses it:
  `kind_ids`, `walk`, the fuzz registry, the golden tests, the JSON
  format's check (`json.rs:221`) and `Importers::standard()`.
- **The import settings' section** `onebit` stays registered in both.
- `docs/formats.md`'s *Writing a format plugin* and the ADR.

**Out (do not do):**
- Dropping a format, or a feature for each.
- `shuyi-app`'s sound decoders (4602 does it).
- A game's hook for its own picture formats (3808 does it): its default
  stays `Formats::standard()`.
- The macro for a format's ceremony (3832).

**Estimated size:** about 700 lines (code 300, tests 250, docs 150).

## Implementation steps

1. **Measure, before any design.** On a scratch branch, cut
   `register_standard` to the formats of the six kinds above and the
   pictures' pixels. Build a new grid game for the web in release with
   `wasm-opt`, with and without the cut. Compare raw and gzip bytes. **If
   the cut saves under 100 KB raw, stop:** close the ticket with the
   numbers in its notes and in `docs/formats.md`'s size section. Use the
   new game, not Hello, Grid, which loads dialogue and a pattern map.
2. Read ADR-0007, ADR-0019 and `format/tests.rs`.
3. `AssetKind::standard` for each kind, with `register_standard` built
   from it, one line a kind. Every test passes with nothing else changed.
4. The flag, `list`'s new answer, `register` and `replace`.
5. `full()`, and its callers. Look at each `Formats::standard()` in
   `crates/` (about 40 files, most of them tests): one that walks or
   prints kinds takes `full()`, one that loads a kind keeps `standard()`.
6. Measure again; the ADR; the docs.

## Acceptance criteria

- [ ] Step 1's four numbers are in the completion notes.
- [ ] The new game's `.wasm` is smaller by at least 80 % of what step 1's
      cut saved.
- [ ] **Guard:** a test asks each kind of `Formats::full()` for its
      `standard()` ids and finds the ids and the order `full()` holds, so
      a format added to one place alone fails.
- [ ] **Guard:** a CI check builds a small program that loads one palette
      through `Formats::standard()` for `wasm32-unknown-unknown` and finds
      a string of the proportional font's reader absent from it.
- [ ] For every kind, `standard()` and `full()` decode the golden fixtures
      to the same values, and refuse a bad file with the same error text.
- [ ] A registered format that clashes with a standard one of its kind is
      refused as today, and `replace` gives back the same ids.
- [ ] `cargo xtask api` finds no break, or each has its `Breaking:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `standard()`, `new()` and `full()` for a kind held, not held and
  unknown; `register` and `replace` on each.
- Integration: the golden table over both registries; the Wasm check.

## Completion notes

*(Filled in by the session that completes the ticket.)*
