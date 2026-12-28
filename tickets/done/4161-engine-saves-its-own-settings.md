---
id: "4161"
title: "The engine saves its own settings, and a game saves only the settings it adds"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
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
- **Either order with 4630** (the player's frame-rate line): if 4630 is
  done, its setting moves in with the others. If not, 4630 adds it in one
  place.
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

- Q1 [technical] How does one file hold both parts, the engine's readable without the game's type? | default: the engine's fields stay at the top, the game's go in one field, `game`, its theme in `theme` | settled by agent: ADR-0268 §1
- Q2 [technical] How is a file from before told apart, and who reads it? | default: it has no `game` field; the engine reads its own fields, and `GameSettings::from_old_ron` the game's | settled by agent: ADR-0268 §4
- Q3 [fact] Did 2110, 3043 or 4168 already do a part of this? | default: no | settled by doc: all three are in `tickets/open/`

## Progress

Delete this section in the last commit before the pull request.

- **Done:** the code, tests, ADR-0268, the book, the skill, the completion
  notes and the clauses of 2110, 3043, 3519, 4168 and 4630. `main` is merged
  at 67b3c9180. At 27993a0a3 the fast gates, clippy over the workspace and
  the tests of `shuyi-ui`, `hello-grid`, `shuyi-platform` and
  `book-snippets` passed. The report is filed (E1782).
- **Pushed:** 27993a0a3 is on origin, by plain git, since `shuyi-crew land`
  queued this behind 4727's lock (E1787). No pull request is open yet.
- **Next:** delete this section, commit, push to
  `HEAD:refs/heads/t4161-engine-saves-its-own-settings`, and open the pull
  request with the body in
  `D:/shuyi-engine/.git/shuyi-crew/reports/t4161-pr-body.md` (`pr-body` and
  `pr-title` passed; its gates block names 27993a0a3). Then the auto-fix
  switch, one CodeRabbit request after the last push (it adds an ADR), and
  green checks.
- **3230 (pull request 1177) lands first:** it shares `ctx.rs`,
  `skills/shuyi-screen/SKILL.md` and `tools/imports.ron`. A trial merge with
  its branch had no conflict. Merge `main` after it.
- **4316** owns the save sections of `saves-and-settings.md`, this ticket
  *Settings*. Whichever lands second keeps both.
- **Learned:** a merge commit holds only the resolution of its conflicts
  (`check-merges`), so any other edit is its own commit.

## Implementation steps

1. Pick the saved form: old files must read, and the engine's fields must
   be readable without the game's type. Write down why in the ADR on
   settings, or a new one (`write-adr`).
2. The trait, the engine's reader and writer, `()`, the toy, hello-grid.
3. The Options screen's copy after a profile switch.
4. The migration block, the book's chapter and the skill that shows
   `GameSettings`.

## Acceptance criteria

- [x] **Guard:** a test sets every engine setting to a value that isn't its
      default, saves, and reads the same settings back, for `()` and for a
      game with settings of its own. It takes `Settings` apart field by
      field with no `..`, so a new field doesn't compile until the test
      covers it.
- [x] In hello-grid's saved form `voices` and the layout read back as they
      were set, and its settings code names no engine field.
- [x] Fixture files of the three forms read with every value kept, old
      linear volumes included.
- [x] A test opens Options, switches profile over it, goes back and picks
      Discard. Both profiles keep their own settings.
- [x] The completion notes have the `Breaking:` line with its `migration`
      block.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard, the fixtures, an unreadable game part (the engine's
  settings still read, and the log says so).
- Integration: hello-grid over two starts on one storage, and the profile
  switch.

## Completion notes

- **The record.** `crates/ui/src/settings/saved.rs` writes and reads every
  engine setting for every game, with the theme in `theme` and the game's
  own settings in `game` (ADR-0268). The storage key and the names of the
  engine's fields didn't change. Hello, Grid's is now
  `(text_speed:Normal,fullscreen:false,volumes:{},voices:true,frame_cap:Fps(60),scale:None,layout:None,language:None,motion:Full,shake_strength:100,flashing:true,theme:(),game:(look:Glyphs))`,
  and a field left out reads as its default.
- **A new engine setting** is one field of `Settings` and one of the record,
  and nothing in a game. Neither the writer nor the reader compiles without
  it. An old save reads it at the default of `Settings`.
- **Old records** have no `game` field. The engine reads its fields, and
  `GameSettings::from_old_ron` the game's. Its default reads the game's type
  from the same record, which is all hello-grid needs.
- **Found by the fixture shaped like Visions of Shuyi's form:** that form
  writes an engine field only when it is off its default
  (`voices: Some(false)`), and the first reader refused the whole record.
  The engine's fields now read bare, as `Some`, or as `None`.
- **The Options screen** keeps the profile its copy was taken in, and takes
  a new one when another is in use. The copy of the rows that aren't
  settings is taken again with it.
- The two hello-grid fixtures and the two of `()` are what the code before
  this ticket wrote (the newer of each printed by it, the older with the
  linear volumes the old reader took).
- 2110, 3043 and 4168 were all open, so this ticket did its own part of
  each clause, and those three now say what holds. The record has no
  version yet: 2110 gives it one.
- Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi`)
  for `GameSettings` and `Settings::from_ron`: one implementation, and
  calls whose signature stays. Its pull request that moves the pin follows
  the migration below.
- Guides: none, this adds no direction, module or move.

Guard: `write` and `read` in `crates/ui/src/settings/saved.rs` take `Settings` apart and build it with no `..`, so a setting that isn't saved doesn't compile; `every_setting_is_saved_and_reads_back` checks each one off its default, for `()` and the toy. `discard_after_a_profile_switch_leaves_each_profile_its_own_settings` guards the second fault.

Follow-ups: none

Breaking: shuyi-ui: `GameSettings::to_ron` and `GameSettings::from_ron` are gone, and a game's settings and its `Theme` implement `Serialize` and `Deserialize`: a game deletes its saved form of the engine's settings, and derives its own. A game whose old form had versions, or named its fields otherwise than its type does, reads it in `GameSettings::from_old_ron`.

```migration
since: 0.1.1
what: The engine saves its own settings, and a game's settings type is saved as it is.
old: "GameSettings::to_ron(&Settings<Self>) -> String, GameSettings::from_ron(&str) -> Result<Settings<Self>, String>"
new: "GameSettings: Serialize + DeserializeOwned, GameSettings::from_old_ron(&str, Settings<Self>) -> Result<Settings<Self>, String>"
before: |
  #[derive(Debug, Clone, Default, PartialEq, Eq)]
  pub struct Prefs {
      pub look: MapLook,
  }

  impl GameSettings for Prefs {
      type Theme = ();

      fn to_ron(settings: &Settings<Self>) -> String {
          ron::to_string(&File::of(settings)).unwrap_or_default()
      }

      fn from_ron(text: &str) -> Result<Settings<Self>, String> {
          let file: File = ron::from_str(text).map_err(|e| format!("unreadable: {e}"))?;
          Ok(file.into_settings())
      }
  }
after: |
  #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(default)]
  pub struct Prefs {
      pub look: MapLook,
  }

  impl GameSettings for Prefs {
      type Theme = ();

      // Only for a game whose old form had versions or other names. The
      // engine's settings are read already.
      fn from_old_ron(text: &str, settings: Settings<Self>) -> Result<Settings<Self>, String> {
          let old: OldFile = ron::from_str(text).map_err(|e| format!("unreadable: {e}"))?;
          Ok(Settings { game: old.into_prefs(), ..settings })
      }
  }
find: ["fn to_ron(settings: &Settings<Self>) -> String", "fn from_ron(text: &str) -> Result<Settings<Self>, String>"]
```

Behaviour: shuyi-ui: the settings' saved text has the game's own settings in `game`, and `theme` and `game` in every record (`theme:(),game:()` for a game with neither). Every record written before still reads.
Behaviour: shuyi-ui: a game's own settings or theme that can't be read are at their defaults with a warning that names the part (`settings: the game's settings: …, using the defaults`), and the engine's settings are kept. Before, every setting was at its default.
Behaviour: shuyi-ui: the Options screen's Discard, after a profile switched over it, puts back the settings of the profile in use.
