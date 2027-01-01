---
id: "3428"
title: "The skill pack catches up: sound formats, the audio manifest, the log file, pop-up menus, screen transitions, masks and the ship check"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3428 — The skill pack catches up: sound formats, the audio manifest, the log file, pop-up menus, screen transitions, masks and the ship check

## Context

Found by the docs audit of 2026-11-25. The skill pack (`skills/`) is
what an agent making a game is taught, and the docs map's row says it
changes with "an operation, a field, a problem code, a template, a
format, a rule a game keeps". Most skills kept up with the last 60 PRs
(`shuyi-new-game`, `shuyi-stage-grid`'s *Luck*, `shuyi-animate`,
`shuyi-input`). These didn't:

- **`shuyi-import-art`'s table of kinds** (`skills/shuyi-import-art/SKILL.md`,
  the row *sounds and music*) lists sounds and music as `.wav` and
  `.ogg`. 2234 added FLAC and MP3 sounds and tracks, each behind a
  `shuyi-assets` feature (its picture row is right now); 2225 added `.sfx.ron` sound effects (the `sfx`
  feature, which the template turns on). Its step 3 (about line 69) says
  a short-path game reads "its text, keys, palette and font itself";
  since 2225 `BasicData::load` reads `files/audio.ron` too.
- **The audio manifest's newer fields** (`docs/formats.md`): cue rules
  (2345: `pick`, `volume_min`, `min_gap_ms`), music's intro and loop
  regions (2397: `loop_start_ms`, `loop_end_ms`), and the plays the cue
  rules dropped in `run`'s answer and `Harness::dropped_sounds` (3419).
  No skill names them; they are in `formats.md` and the book only.
  Since then (found by the retro of PRs #489–#680): 2378 (#627) added
  the cue rules `max_copies`, `when_full` (`Skip`, `StopOldest`) and
  `priority`, and the manifest's `max_voices` (`docs/formats.md`, about
  lines 255–281; `CueRules::with_max_copies`, `with_priority`), and
  waived the skill pack because it "names no cue rule"; 3248 (#617)
  added the manifest's `volume_curve` (`Decibels` or `Linear`,
  ADR-0158; `AudioManifest::volume_curve`, `crates/assets/src/audio.rs`,
  about line 134). `grep -rlE 'max_copies|max_voices|when_full|volume_curve' skills`
  finds nothing.
- **The log file**: 3041 made shipped builds write a log file (the last
  three runs kept, the panic's message in it), and 3324 the `SHUYI_LOG`
  filter on a desktop. `shuyi-debug-replay` (about lines 120–136)
  teaches crash reports and "the log's last lines", but not where the
  log file is nor how to ask a player for it, nor `SHUYI_LOG`.
- **A target's scale** (2333): `shuyi-ship` (about line 178) says a
  target has "its scale (`integer` or `fit`)", but not that the window
  draws the game's `GameSettings::DEFAULT_SCALE` and the target's scale
  should match it, as the template's `shuyi.ron` says.
- **`shuyi-balance-bots`** (2133): its personas paragraph
  names only `UnknownFeature`, though the settings
  (`RolloutSettings`, `PlanSettings`, so a persona's `settings`) now
  refuse unknown fields.
- **What later PRs added and no skill names** (found by the audit of
  2026-12-21; `grep -rE 'PopupMenu|transition_look|MaskId' skills` finds
  nothing): pop-up menus (`PopupMenu`, opened with `open_at_hit`,
  `open_at` or `open_at_pointer`, 4133), screen transitions
  (`ctx.transition_look`: a fade, a wipe or a dissolve) and masks, which
  the book teaches in *Light and masks*
  (`site/content/learn/book/frame-and-skins.md`).
- **`shuyi-ship`** doesn't name `cargo shuyi verify --complete`, the check
  that a game has all a finished game needs.

## Nick input

None.

## Scope

**In:**

- `shuyi-import-art`: the sound row names every format, and
  which feature of `shuyi-assets` each needs (one link to
  `docs/formats.md`'s table, not a copy of the sizes); a `.sfx.ron` row
  or line; step 3 names `audio.ron`.
- The audio manifest: a short section in the skill that teaches adding a
  sound (`shuyi-import-art`, unless the session finds a better home in
  the pack, said in the notes): a cue, its rules (`pick`, `volume_min`,
  `min_gap_ms`, and 2378's `max_copies` with `when_full`, and
  `priority`), the manifest's `max_voices` and `volume_curve`, a
  track's loop region, and how a test sees a dropped play
  (`Harness::dropped_sounds`, `run`'s `dropped`, its reasons `Copies`
  and `Voices`). Its worked example (`example.ron`) gets a step if the
  skill's example can show one; `cargo xtask check-skills` runs it.
  **Either order with 3557:** if 3557 is done, `docs/formats.md`'s
  audio manifest section names `volume_curve`, and the skill's line
  links to it; if not, teach `volume_curve` from
  `AudioManifest::volume_curve`'s rustdoc and ADR-0158, and 3557 adds
  it to `docs/formats.md` (it leaves this teaching here either way).
- `shuyi-debug-replay`: where a shipped build's log file is (one link
  to the doc that says it per OS: `docs/crash-reports.md` or
  `docs/platform-backends.md`), that it keeps the last three runs, and
  `SHUYI_LOG` to filter it while debugging on a desktop.
- **From 3242 (done):** `shuyi-ship` says the target's scale is the one
  the game draws, and `check --target` holds it: nothing left here.
- `shuyi-balance-bots`: the unknown-field error.
- `shuyi-screen`: a row for `PopupMenu` among its widgets, a line on
  `ctx.transition_look` with its three looks, and one link to the book's
  *Light and masks*.
- `shuyi-ship`, its first step: `cargo shuyi verify --complete`. The book's
  `box-pusher/10-ship.md` names it too once the box pusher has its play
  guide. **Either order with 2881:** if 2881 is done, add that line to
  `10-ship.md`; if not, 2881 adds it with the guide.

**Out (do not do):**

- the `shuyi-new-game` skill's sound section and the template's `sfx`
  row (2277);
- `shuyi-ship`'s line on the web's music formats (3352);
- the progress card (`Progress::Of`, `Progress::Wait`) and range tints,
  which no skill covered before: a ticket if the session thinks one
  should.

## Implementation steps

1. Read `skills/README.md` and each skill above, `docs/formats.md`'s
   audio sections, `docs/crash-reports.md`, and the rustdoc of
   `BasicData::load`, `PopupMenu` and `Harness::dropped_sounds`.
2. Edit each skill.
3. `cargo xtask check-skills` (the worked examples on a new game).
4. Run the gates.

## Acceptance criteria

- [ ] `shuyi-import-art` names every sound format the engine
      reads, with its feature, and `.sfx.ron`.
- [ ] A skill teaches the audio manifest's cue rules (`max_copies`,
      `when_full` and `priority` among them), `max_voices`,
      `volume_curve`, loop regions and dropped plays.
- [ ] `shuyi-debug-replay` names the log file and `SHUYI_LOG`.
- [ ] `shuyi-ship` and `shuyi-balance-bots` say the facts above.
- [ ] `shuyi-screen` names `PopupMenu` and `ctx.transition_look`, and links
      *Light and masks*; `shuyi-ship` names `verify --complete`.
- [ ] `cargo xtask check-skills` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- `cargo xtask check-skills`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
