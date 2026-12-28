---
id: "4161"
title: "The engine saves its own settings, and a game saves only the settings it adds"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4161 — The engine saves its own settings

## Context

Found by the audit of 2026-12-21. `GameSettings::to_ron` and `from_ron`
(`crates/ui/src/settings.rs:322` and `:327`) hand the game the whole
settings record. A game with one setting of its own must save every
engine setting by hand, and it silently loses each one it leaves out.

It has happened in our own example.
`examples/hello-grid/src/settings.rs` copies nine engine fields to add
one setting, `look`. It leaves out `voices` and `layout`, which the
engine's own form for `()` saves (`EngineOnly`, `settings.rs:337`).
hello-grid plays no voices and has one layout, so nobody loses anything
there. A game made from that example with voices or a second layout
forgets the player's choice at every start, and nothing says so. Ticket
2340, which added the motion, shake and flashing settings, had to edit
three forms by hand.

**A second fault in the same code.** The Options screen keeps a copy of
the settings as it opens, for Discard. `take_opened`
(`crates/ui/src/screens/options.rs:1269`) never takes a new one. If the
player opens the profiles from Options, switches, comes back and picks
Discard, `Ctx::restore_settings` saves the first player's settings into
the second player's profile. Found by reading. No game is known to open
profiles from its options.

**Better early than late:** the saved form is a file players keep.
Every game made before the change has its own copy of the engine's fields.

## Nick input

None.

## Scope

**In:**
- `GameSettings` asks a game only for what it adds: its own settings and
  its theme. The engine writes and reads its own fields for every game.
  The saved text is still one readable RON file under `SETTINGS_KEY`.
- A game with nothing of its own still uses `()`.
- **Files written today still read:** the `()` form, hello-grid's, and one
  shaped like the form of Visions of Shuyi, which has a version number and
  reads five versions of its own. A game can still read its own older
  forms.
- hello-grid's own code keeps only `look`. The toy game in
  `crates/ui/src/toy.rs` gets the same change.
- The Options screen takes a fresh copy when the profile changed under it.
- A `Breaking:` line with a `migration` block. Visions of Shuyi implements
  `GameSettings` (`crates/ui/src/settings.rs` in its repository), so its
  pull request that moves the pin follows.
- **From 3240 (done):** `Settings::scale` (`Option<ScaleMode>`, `None`
  until the player picks) is one of the engine's fields here. Today the
  toy's, hello-grid's and the `()` form each save it.
- **Either order with 2110:** if 2110 is done, the settings' form is
  checked like its other saved forms. If not, 2110 adds the check.
- **Either order with 3043:** if 3043 is done, its setting moves in with
  the others. If not, 3043 adds it in one place.
- **Either order with 4168:** if 4168 is done, the Options screen keeps no
  copy of the settings, so the bullet on a fresh copy and step 3 are done:
  keep only the test of two profiles; if not, do them (4168 removes the
  copy).

**Out (do not do):**
- New settings.
- A warning at run time about a field a game left out: with this ticket a
  game writes none.
- The key bindings and the profiles, which are saved apart.

**Estimated size:** about 550 lines (code 200, tests 250, docs 100).

## Open questions

- Q1 (technical): how does one file hold both parts, with the engine's
  readable without the game's type? settled by agent: ADR-0268. The
  engine's fields stay at the top of the record, the game's own go in one
  field, `game`, and its theme in `theme`.
- Q2 (technical): how is a file from before told apart, and who reads it?
  settled by agent: ADR-0268. It has no `game` field. The engine reads its
  own fields, and `GameSettings::from_old_ron` reads the game's from the
  same text; a game overrides it to read its own older versions.
- Q3 (fact): is there code to find for 2110, 3043 or 4168? settled by
  doc: all three are in `tickets/open/`, so this ticket does its own part
  of each clause, step 3 included.

## Progress

- **For 4167 and 2323: the saved form after this ticket.** The key doesn't
  change: `SETTINGS_KEY` is `settings`, in the first profile `p1-settings`.
  The engine's fields stay at the top level, so `frame_cap:Fps(30)` stays
  where it was, and a missing field reads as its default. Hello, Grid's
  record gains `voices`, `layout` and `theme`, and its `look` moves into
  `game`: `(text_speed:Normal,fullscreen:false,volumes:{},voices:true,frame_cap:Fps(30),scale:None,layout:None,language:None,motion:Full,shake_strength:100,flashing:true,theme:(),game:(look:Glyphs))`.
  A record with only `(frame_cap:Fps(30))` reads too. A new engine setting
  is saved in one place, the record in `crates/ui/src/settings/saved.rs`:
  no game's code changes.

## Implementation steps

1. Pick the saved form: old files must read, and the engine's fields must
   be readable without the game's type. Write down why in the ADR on
   settings, or a new one (`write-adr`).
2. The trait, the engine's reader and writer, `()`, the toy, hello-grid.
3. The Options screen's copy after a profile switch.
4. The migration block, the book's chapter and the skill that shows
   `GameSettings`.

## Acceptance criteria

- [ ] **Guard:** a test sets every engine setting to a value that isn't its
      default, saves, and reads the same settings back, for `()` and for a
      game with settings of its own. It takes `Settings` apart field by
      field with no `..`, so a new field doesn't compile until the test
      covers it.
- [ ] In hello-grid's saved form `voices` and the layout read back as they
      were set, and its settings code names no engine field.
- [ ] Fixture files of the three forms read with every value kept, old
      linear volumes included.
- [ ] A test opens Options, switches profile over it, goes back and picks
      Discard. Both profiles keep their own settings.
- [ ] The completion notes have the `Breaking:` line with its `migration`
      block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard, the fixtures, an unreadable game part (the engine's
  settings still read, and the log says so).
- Integration: hello-grid over two starts on one storage, and the profile
  switch.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
