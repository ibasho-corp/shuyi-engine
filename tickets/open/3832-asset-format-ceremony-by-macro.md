---
id: "3832"
title: "shuyi-assets' format ceremony comes from macros: binary formats through one macro (PNG into codec_formats!), one-line TextFormats, shared impls for phantom-typed formats"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3832 — The asset format ceremony from macros

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/assets/src` has 50 `impl Format for` / `impl TextFormat for`
blocks in 11 or more files, most of them ceremony:

- `audio/formats.rs:120-148`, `Wav`, is 29 lines. Only the id, the
  extension, the sniff, the size limit and the decode call differ from
  `OggVorbis`, `Flac` and `Mp3`.
- `names.rs:47-61`, `NamesRon`, is 16 lines that name the id and
  forward to `from_source(file.shown(), text)`. About 12 TextFormats are
  this shape.
- `image/codecs.rs:83`'s `codec_formats!` already generates JPEG,
  WebP, QOI and JXL's info and pixel formats. PNG is still by hand.
- `SequenceRon`, `CinematicRon`, `KeymapRon` and `Packed` write the same
  `Default` and `Debug` for a phantom type parameter, and `Ron<T>` and
  `Json<T>` are two copies.

The game writes three formats by hand (`gh search code`, 2026-12-21, its
`main`: one in `crates/content/src/formats.rs`, two in
`crates/tools/src/game_tools/importers.rs`). They implement the public
traits, which don't change here.

ADR-0007: formats are plugins; this changes how the built-in ones are
written, not what they are.

## Nick input

None.

## Scope

**In:**
- PNG gets a codec module, and `codec_formats!` generates `PngInfo` and
  `Png` (with its own `cfg` for the pixel half).
- `binary_format!` for `Wav`, `OggVorbis`, `Flac`, `Mp3`, `OneBitInfo`,
  `OneBitFile`, `Dithered` and `SfxRon`.
- `text_format!` for the forward-only TextFormats.
- `phantom_format!` for `SequenceRon`, `CinematicRon`, `KeymapRon` and
  `Packed`; `Ron<T>` and `Json<T>` from one arm.
- **Either order with 3557:** if 3557 is done, teach its docs-rules
  source scan the macro names (`binary_format!`, `text_format!`,
  `phantom_format!`, `codec_formats!`) so a format written through one
  still fires its rule; if not, nothing to do here (3557's scan matches
  the macro names too).
- **Behaviour:** none. Same ids, extensions, limits and decoded values.

**Out (do not do):**
- New formats, or changing any format's limits or sniffing.

### Before and after

Before (`audio/formats.rs:120-148`, 29 lines):

```rust
impl Format for Wav {
    type Asset = Sound;
    fn id(&self) -> &'static str { "wav" }
    fn extensions(&self) -> &'static [&'static str] { &["wav"] }
    fn sniff(&self, bytes: &[u8]) -> bool { ... }
    fn max_bytes(&self) -> usize { MAX_SOUND_BYTES }
    fn decode(&self, file, bytes, _cx) -> Result<Sound, Vec<ContentError>> { ... }
}
```

After (about 6 lines):

```rust
binary_format! {
    Wav: Sound, "wav", ["wav"], MAX_SOUND_BYTES,
    sniff: |b| b.get(..4) == Some(b"RIFF") && b.get(8..12) == Some(b"WAVE"),
    decode: |file, bytes| sound(file, wav_format(bytes), wav_length_ms(bytes), "not a PCM WAV file"),
}
```

About 400 production lines go.

## Implementation steps

1. Write the guard test first (below), against today's formats.
2. PNG into `codec_formats!`.
3. `binary_format!` and its eight users.
4. `text_format!` and its users.
5. `phantom_format!`, and `Ron<T>`/`Json<T>` from one arm.

## Acceptance criteria

- [ ] CI's `api` job's listing is unchanged: no `Breaking:` line.
- [ ] Guard (AGENTS.md rule 14): a test walks `Formats::full()` if the
      code has it, else `Formats::standard()`, with all features against
      a literal table of ids, so a format dropped from a macro arm
      fails.
- [ ] `format/builtin_tests.rs`' `named(format, id, extensions,
      max_bytes)` for every built-in, the golden and codec tests, and
      the fuzz replay pass unchanged.
- [ ] The completion notes count the lines removed (about 400 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally, with all features and with none.

## Tests required

- Unit: the id-table guard.
- The existing built-in, golden, codec and fuzz-replay tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
