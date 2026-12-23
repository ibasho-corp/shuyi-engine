---
id: "4521"
title: "frame-png --count and --preview start and play the game once, not once per picture"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4521 — frame-png --count and --preview start and play the game once, not once per picture

## Context

Found by the audit of 2026-12-22 (six auditors, each on their own).

`frame-png --every --count` writes frames over time: a sheet, an APNG
(`--preview` too) or a GIF. The default `GameTools::frames`
(`crates/cli/src/game.rs:543-553`) gets each picture by calling
`self.frame` with the script and `i × every` more frames
(`then_frames`). So each picture loads the game's files, starts a
Harness, plays the whole script again and then idles from the script's
end. For N pictures `k` frames apart that is N loads, N plays of the
script and `k × N × (N − 1) / 2` idle frames, where 1, 1 and
`k × (N − 1)` would do.

Counted from the checked-in `preview` parts of `shuyi.ron`:

| Game | Pictures | Idle frames today | Needed | Loads today |
| --- | --- | --- | --- | --- |
| Hello, Grid | 40, every 3 | 2,340 | 117 (20x fewer) | 40 |
| Snake | 40, every 3 | 2,340 | 117 (20x fewer) | 40 |
| Trails | 60, every 6 | 10,620 | 354 (30x fewer) | 60 |

Each example's test `the_preview_is_what_frame_png_makes_of_its_part`
goes through `preview::check`, which calls `frames`
(`crates/cli/src/frame_png/preview.rs:81`). Read in CI logs of
2026-12-22: 5.5, 7.6 and 21.7 s on one Ubuntu job, 3.2, 3.6 and 12.2 s on
another. The `shuyi-ship` skill tells every game to add this test.

2514 (done) chose this default on purpose, so that a game that writes only
`frame` works, and its doc says a slow game gives its own `frames`. A
search for `fn frames(` finds one override, the toy's
(`crates/cli/src/toy.rs:275`), a test fixture. `BasicTools`, the grid
template's `Tools` and Hello, Grid's `HelloTools` take the default.

The toy's hand-written loop has a small fault of its own. Its `frame`
names a transition that is playing (`Shot::of_game`: `options, fade
542/1000`), but its `frames` uses `Shot::new` with the top screen
(`toy.rs:292`), so a sheet taken during a fade doesn't say so.
`the_toys_frames_are_the_defaults`
(`crates/cli/src/frame_png/tests/capture.rs:405`) plays no transition and
misses it.

Who gains: the command line's `frame-png` and the preview tests. The MCP
session's `frame_png` and `clip` play once already.

**Either order with 4017:** if 4017 is done, `frames` paints through one
`PainterCache` for all its pictures; if not, it paints each picture as
`frame` does today (4017 then hands `frames` its cache).

**Either order with 3762:** if 3762 is done, the grid template's tools are
`BasicTools` and need nothing here; if not, override `frames` in the
template's `Tools` (3762 removes it with the rest of that `impl`).

**Either order with 4523:** if 4523 is done, Hello, Grid's Harness for
`frame-png` has idle motion on, so `frames` has too, through the shared
start of step 2; if not, keep it off (4523 turns it on there).

## Nick input

None.

## Scope

**In:**
- `frame_png::play_once`, public: plays the script once on a Harness it is
  given, then paints, runs `every` frames, paints again, `count` times.
- `frames` overridden with it in `BasicTools`, the grid template's `Tools`
  and `HelloTools`, and the toy's own loop replaced by it.
- The toy's sheet names a transition, as its single frame does.

**Out (do not do):**
- The default of `GameTools::frames`: it stays, so a game's own tools
  compile and work as before. A default over `session` was considered and
  left out: a session starts with idle motion off and carries no
  `Shot::warning`, so its pictures could differ from `frame`'s.
- `frame-png --count --target <one-bit>` (`frame_png.rs:603-608`): only
  the toy and Hello, Grid implement `frame_one_bit`, and no preview or skill
  uses it over time.
- The tutorial's steps 09 and 10 and the tic-tac-toe reference: they keep
  the default, which works (3762 moves the steps onto `BasicTools`).
- Decoding the pictures once (4017), the encoders (4016), the limit of 64
  frames (3446).

## Implementation steps

1. Time the three preview tests, each alone, in a debug build, median of 3
   (`cargo test -p trails --test it the_preview`, and the other two).
   Write the numbers down first.
2. In `crates/cli/src/frame_png.rs` add

   ```rust
   pub fn play_once<G: GameData>(
       h: &mut Harness<G>,
       script: &Script,
       capture: Capture,
       paint: impl FnMut(&Harness<G>) -> Result<Shot, String>,
   ) -> Result<Vec<Shot>, String>
   ```

   It calls `script.try_play(h)`, paints, and before each later picture
   runs `h.frame(&[], FRAME_DT)` `capture.every` times. That equals
   `then_frames`' waits: `Harness::wait(FRAME_DT)` is one such frame. The
   closure makes the `Shot`, as the games label theirs differently.
3. In each of the four tools, move what `frame` does before it plays (the
   options, the Harness, idle motion) into one private function that
   `frame` and `frames` both call, and the painting into another. Keep each
   game's choices: `BasicTools`, the template and the toy turn idle motion
   on and use `Shot::of_game`; Hello, Grid leaves it off and uses
   `Shot::new`.
4. Override `frames` in `BasicTools` (`crates/cli/src/basic.rs:368`), the
   template (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:218`)
   and Hello, Grid (`examples/hello-grid/src/tools.rs:220`), and replace
   the toy's loop. The template edit changes shuyi-cli's `plans.golden`:
   bless it, and format the template file by hand.
5. Extend the equality test (below) and correct the doc of
   `GameTools::frames`: it names `play_once` as the way to write one.
6. Time the three tests again.

## Acceptance criteria

- [ ] `BasicTools`', Hello, Grid's and the toy's `frames` give the shots
      the default gives, picture and `shows` alike, on a script that opens
      a screen. The toy's case starts from `--lobby` and ends inside its
      fade, so its shots name the fade.
- [ ] **Guard:** a game on `BasicTools` whose own loader counts its calls
      loads once for a capture of 8. Its Harness has run the script's frames
      and `7 × every` more at the end.
- [ ] The three checked-in `preview.png` files pass their tests unchanged.
- [ ] Trails' preview test takes at most half its time from step 1. The
      three times, before and after, are in the completion notes.
- [ ] A game's tools that implement only `frame` still make a sheet (the
      existing `Snapshot` tests).
- [ ] `shuyi new --template grid` builds, and `frame-png --count 8` in that
      game writes a sheet.
- [ ] The completion notes have a `Behaviour:` line: a sheet of the toy
      names the transition playing.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `ByDefault` in `frame_png/tests/capture.rs` made generic over the
  tools it wraps, and the equality test run on the toy and on a small
  `BasicTools` game (`crates/cli/src/basic/tests.rs` has one).
- Integration: the same equality in Hello, Grid's `tests/it/files.rs`, on
  its preview's own arguments with `--count 4`.
- The counting loader, as the guard says.

## Completion notes

*(Filled in by the session that completes the ticket.)*
