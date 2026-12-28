---
id: "4081"
title: "The ship bar passes only what a play reached: a pause that pauses, settings and credits a player can open, and a music and a sound cue that played"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/verify/ship.rs", "crates/cli/src/contract/verify.rs", "crates/cli/errors", "docs/contract.md"]
---

# 4081 — The ship bar passes only what a play reached

## Context

Found by the audit of 2026-12-21, by reading the code. `shuyi verify
--complete` (4002, done) says a game is finished. Four of its parts in
`crates/cli/src/contract/verify/ship.rs` pass on things no player ever
meets:

- **`pause()`** passes when the top screen after the pause steps is
  `ship.pause_screen`, or when `ship.pause_at` is `true`. It never
  compares with play before those steps. A guide that says
  `pause_screen: "stage"`, or points `pause_at` at a value that is always
  `true`, passes with a pause key that does nothing.
- **`settings()`** and **`screen()`** (credits) look for the names among
  the screens that the game's controls list. A credits screen that no
  menu opens passes. So does a Key bindings screen with no row (4080).
  SH2204's own page asks for screens "reached from the title and the
  pause menu".
- **`audio()`** checks that the `music` and `sounds` lists of `audio.ron`
  aren't empty. Cues that no code plays pass.

An agent told to "make `verify --complete` pass" can meet all four with
dead ends.

## Nick input

None.

## Scope

**In:**
- **`pause`** fails when the pause screen is already on top in play, or
  `pause_at` is already `true` there. The message says the pause steps
  changed nothing.
- **Routes in `ship:`**: the steps from a fresh game to the settings
  screen, to the Key bindings screen and to the credits. Each part holds
  when that screen is on top after its steps. The Key bindings screen must
  also list at least one action. A route takes the same kinds of step as
  `ship.play`.
- **`audio`** holds when at least one music cue and one sound cue started
  during the scenarios or `ship.play`. The failure names the kind that was
  never heard, and the cues `audio.ron` has for it.
- **A guide with no route** fails with a message that shows the line to
  write. The examples' guides get their routes.
- A `Behaviour:` line: a guide that passed can fail now, and what to add.
- The pages SH2203, SH2204, SH2210 and SH2211, `docs/contract.md`'s table,
  and the `shuyi-test` and `shuyi-ship` skills.

- **Either order with 4051:** if 4051 is done, a part its `not_ours` names
  takes no route, and a waived `rebinding` leaves the settings route
  alone; if not, nothing to do (4051 keeps a waived part from asking for a
  route when it lands).
- **Either order with 4083:** if 4083 is done, the template's `play.ron`
  gets the route to each screen it wired; if not, nothing to do (4083
  writes the routes with the screens).
- **Either order with 3472:** if 3472 is done, a route takes its pointer
  steps as `ship.play` does; if not, nothing to do (3472 widens the steps
  `ship.play` and the routes take).
- **Either order with 2384:** if 2384 is done, a short-path game's music
  cue starts like any other, and `audio` keeps 2384's check that each
  track's file is there and decodes; if not, nothing to do (2384 adds that
  check).

- **Either order with 4594** (`ship.audio_file`): if 4594 is done, `audio`
  reads the cues from the file it names; if not, nothing to do (4594 makes
  the check read that file).

**Out (do not do):**
- Judging whether the HUD's values can be seen or the sound is loud
  enough.
- A row in the pause menu for the options (`PauseMenu`,
  `crates/ui/src/screens/run.rs:135`, has no way to add one): 4159.
  Until then, a route may start from the title.
- A new game's options and credits screens: 4083.

**Estimated size:** about 900 lines (code 330, tests 430, docs 140).

**Split:** past 1,000 lines, split off `audio` (the cues heard) into a
new ticket. The pause and the routes stay.

## Implementation steps

1. `pause()`: compare with the answer of play that `reached` gives.
2. The routes: new fields of `Ship`, each played in a fresh game.
3. The Key bindings rows: read them where a game with a screen of its own
   can give them too, and say in the page how it does.
4. The cues: collect what `run`'s answer has (`contract/run.rs:89`), the
   music too. A cue that `audio.ron` lacks doesn't count.

## Acceptance criteria

- [ ] A fixture with `pause_screen` set to its stage's own screen fails `pause`, and so does one whose `pause_at` is `true` in play.
- [ ] A fixture with a listed credits screen that no menu opens fails `credits`, naming the route that didn't reach it.
- [ ] A fixture whose Key bindings screen has no row fails `settings`.
- [ ] A fixture with a music cue in `audio.ron` that never plays fails `audio`, naming music.
- [ ] A guide with no routes fails with the lines to add, once each.
- [ ] The examples that have a ship bar pass it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the fixtures above, through the contract's fake game.
- **Guard:** one fixture game that has every name the bar asks for and
  nothing behind any of them. Each part that can be faked must fail on it,
  so a new part that only looks for a name is caught.

## Completion notes
