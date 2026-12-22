---
id: "3834"
title: "One decoder conformance matrix in shuyi-sound: every Source contract check runs on WAV, Ogg, FLAC and MP3"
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

# 3834 — One decoder conformance matrix in `shuyi-sound`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

The decoders' contract tests are written once per codec, and some
codecs miss some checks.

`crates/sound/tests/coded.rs` (399 lines) have per-codec copies:

| Check | FLAC | MP3 |
| ----- | ---- | --- |
| a read without room for a frame says so | :170 | :300 |
| held to the limits | :107 | :312 |
| exactly at the limit | :135 | :275 |
| broken bytes | :182 | :329 |
| cut anywhere | :200 | :340 |
| nothing more after an error | :214 | none |

`crates/sound/tests/adapters.rs` has the WAV and Ogg copies: `a_wav_outside_the_limits`
(:127), `an_ogg_file_over_the_limit` (:225), the Ogg-only stays-stopped
test (:245), exactly at the limit (:270), and the random-bytes and cut
proptests (:511, :538).

## Nick input

None.

## Scope

**In:**
- A `Codec { name, open, sample, frames, channels, exact_limit }` table
  of the four decoders.
- Each contract check written once over a `&Codec`: no room for a
  frame; any chunking equals the whole read; over the limit; exactly at
  the limit; stays stopped; nothing after an error; a cut gives an error
  or fewer frames; random bytes give an error.
- The codec-specific tests (a format's own header quirks) stay.
- A codec that fails a check it never had: fix it in this PR if the fix
  is under about 30 lines, else write a bug ticket (`write-ticket`) and
  mark the row's check skipped with that ticket's id.
- **Behaviour:** none, unless a decoder is fixed (then a `Behaviour:`
  line).

**Out (do not do):**
- The platform backends' tests: 3519.
- A new decoder.

### Before and after

Before: `a_flac_read_without_room_for_a_frame_says_so` (:170) and
`an_mp3_read_without_room_for_a_frame_says_so` (:300), the same 12
lines with a different opener.

After:

```rust
const CODECS: &[Codec] = &[WAV, OGG, FLAC, MP3];

#[test]
fn a_read_without_room_for_a_frame_says_so() {
    for codec in CODECS { /* one body */ }
}
```

About 300 test lines go, and about 8 missing codec-and-check cases come
in.

## Implementation steps

1. Write `Codec` and `CODECS` in `crates/sound/tests/` (a shared module).
2. Write each check once over `CODECS`, naming the codec in each
   failure.
3. Delete the per-codec copies in `coded.rs` and `adapters.rs`.
4. Settle each newly failing pair (above).

## Acceptance criteria

- [ ] Each of the eight checks runs on all four codecs.
- [ ] Guard (AGENTS.md rule 14): a test compares `CODECS`' names with
      the decoder modules in `crates/sound/src`, so a fifth decoder
      without a row fails.
- [ ] The completion notes count the lines removed (about 300 expected)
      and list each newly covered pair and its result.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The matrix itself.
- Property: random bytes and cuts per codec (generator: random byte
  vectors and cut points over each codec's fixture; property: an error
  or fewer frames, never a panic; fixed inputs: the current proptests'
  regression files).

## Completion notes

*(Filled in by the session that completes the ticket.)*
