---
id: "4540"
title: "An answer's frame text leaves out the color layer and the padding unless asked, and a failed scenario shows the frame once"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/frame/snapshot.rs", "crates/cli/src/contract/run.rs", "crates/cli/src/contract/verify.rs", "crates/cli/src/expect.rs", "crates/cli/src/mcp/host.rs", "crates/cli/src/mcp/attached.rs"]
---

# 4540 — A frame's text without its colors

## Context

Found by the audit of 2026-12-22.

**Every `run` and `step` answers the frame's whole snapshot.**
`run::run_output` puts `session.snapshot()` in `frame`
(`crates/cli/src/contract/run.rs`): the glyph rows with trailing spaces, a
color key for every cell, the legend, then the overlays
(`crates/ui/src/frame/snapshot.rs`). An auditor measured 44 real `step` and
`run` answers in this repository's own session logs: 180,832 characters, of
which `frame` is 129,565. The color rows are 51,333 of those, the legend
8,947 and trailing blanks 26,101. Without the three, the answers are about
49 % shorter in characters. The saving in tokens is smaller, since runs of
one letter are cheap: measure it. The sample is mostly glyph frames; a game
of sprites has long overlays, which stay.

The engine treats the colors as noise elsewhere: `run`'s text for people
leaves them out, `verify` cuts them (`characters`), and so does the preview
(`still_part` and `visible_text`, `crates/cli/src/preview/worker.rs`). That
is four parsers of one format.

**A failed `Holds("/frame", …)` answers the frame three times.**
`expect::holds` prints the whole value in its message, `verify::play` copies
the same value into `found`, and adds `frame`, the glyph rows. For a
100 × 32 console that is 2 × 6.5 KB + 3.2 KB, about 16 KB for each failed
scenario (arithmetic from the format). And `frame` drops the overlays, so a
word drawn with `GlyphBuffer::add_text` is on screen and not in it.

## Nick input

None.

## Scope

**In:**
- **One reader of the format**, in `shuyi_ui::frame::snapshot`, tested
  beside the writer:
  - `glyph_rows(snapshot: &str) -> &str`: the rows before the color header,
    found by counting lines as `verify::characters` does, so a row of the
    game that reads `--- colours ---` isn't taken for it;
  - `without_colors(snapshot: &str) -> String`: a first line
    `--- frame 48x24 ---` (the size in cells), the glyph rows with trailing
    spaces cut and empty rows at the end dropped, then every section after
    the legend as it is. A backdrop's nested snapshot is treated the same.
- **`frame` is `without_colors`** in the answers of `run`, `step`, the
  attached session's `step` and `attach`. `RunInput`, `StepInput` and
  `AttachInput` gain `colors: bool` (`--colors`), which answers today's
  text. `scene`, which shares `RunInput` and answers no frame, refuses it
  with `SH0001`, as `run` refuses `path`.
- **Cut late.** `run_output` keeps the whole snapshot, so `verify`'s
  expectations and the ship bar read what they read today. `run_at`,
  `host::step` and `attach` cut it last. `news::take_frame` compares whole
  snapshots: when only colors changed, the answer has the frame and the
  limit "only the frame's colors changed: `colors: true` shows them".
- **`verify`'s failure shows the frame once:** `found` is left out when the
  pointer is `/frame`, `frame` is `without_colors`, and a `found` over 4 KB
  is replaced by its first 4 KB as text, saying it was cut and which `run`
  or `scene --path` reads it whole.
- **`expect::holds`** cuts a value over 200 characters in its message:
  `/frame doesn't hold Your move: it is a string of 7,412 characters`. Short
  values read as today (`expect/tests.rs`).
- `characters`, the `split_once("--- ")` in `run::text` and the row scans of
  `still_part` and `visible_text` use the shared reader.
- `responds` in `crates/xtask/src/script.rs` compares `/result/frame` of two
  runs: it passes `--colors`, so a change of color still counts.
- `docs/contract.md` (the frame, `verify`'s `found`), the `shuyi-test`
  skill, the schemas and `versions.json`; a `Behaviour:` line. The worker
  searches the game for tests that read colors from `run --json` first.
- **Either order with 3788:** if 3788 is done, its changed rows are taken
  from this text; if not, nothing to do (3788 reads it).

**Out (do not do):**
- `Harness::snapshot`, `GlyphBuffer::to_snapshot` and every golden.
- The live link's wire: the client cuts what the build sends.
- Answering only the rows that changed (3788 does it).
- A shorter form of the overlays.

## Implementation steps

1. Measure the bytes of `step` on Hello, Grid's title and stage today.
2. Write the two functions and their tests, then move the four parsers onto
   them with no change of output.
3. Add `colors` to the inputs, flags and usages, and cut in the answers.
4. Change `verify` and `expect`.
5. Docs, skills, schemas; `cargo xtask skill-examples` for the skills that
   read `/result/frame` (`shuyi-cinematic`, `shuyi-dialogue`, `shuyi-input`,
   `shuyi-new-game`, `shuyi-private-files`, `shuyi-screen`).

## Acceptance criteria

- [ ] `step` on Hello, Grid's stage has no color rows and no legend, starts
      with the frame's size, and still has its overlays; with `colors: true`
      it equals `Harness::snapshot`. The notes have the bytes before and
      after.
- [ ] A step that changes only a color answers `frame_unchanged: false` and
      the limit.
- [ ] A failing `Holds("/frame", …)` on a 100 × 32 frame answers under 5 KB,
      and a word drawn as a text run is in `failure.frame`.
- [ ] An expectation of `play.ron` on `/frame` passes and fails as before.
- [ ] `grep -rn "colours ---" crates/cli/src` finds only tests.
- [ ] `cargo xtask contract` finds no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `without_colors` of an empty buffer, a wide character's row, a row
  that reads as a header, see-through cells, every section after the legend,
  and a backdrop inside a backdrop.
- Property: for generated buffers, each glyph row with its trailing spaces
  cut is in the short text, in order.
- Host: `take_frame` with a change of color alone.

## Completion notes
