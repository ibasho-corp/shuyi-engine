+++
title = "Saves and settings"
description = "Saves and settings go through the player's storage, in the profile in use; a save names its format's version."
weight = 70

[extra]
part = "chapters"
chapter = 7
+++

{% newcomer(to="games", topic="keeping a game after it closes") %}
A player closes the game and comes back: their garden should be as they left it, and
the music as quiet as they set it. That means keeping something after the program
stops.
{% end %}

On a computer, you'd write a file. But a browser has no files for you to write, a
console has its own system, and a test shouldn't touch your disk at all. So a game never
opens a file. Its saves and the player's settings go through **storage**, which the
platform hands it: files on desktop, the browser's `localStorage` on the web, a
console's own save files, and memory in tests. The same code saves on every target,
and a test needs no disk.

## Storage

`Storage` keeps small named texts: `read`, `write`, `delete` and `list`, under keys of
lowercase letters, digits, `_` and `-`, at most 64 long. A screen reaches it through
`ctx.storage`.

{% newcomer(to="rust", topic="a trait") %}
`Storage` is a **trait**, a list of functions, and each platform has a type that keeps
that promise in its own way.
{% end %}

## Profiles

`ctx.storage` is the storage of the **profile** in use. A profile holds one player's
settings, keys and saves, so the people who share a computer each keep their own, on the
engine's profiles screen (`shuyi::ui::screens::profiles`). Each key keeps the name it
would have without profiles: the game writes `garden`, and the profile keeps it apart
from another player's.

## A save

{% newcomer(to="games", topic="why a save names its version") %}
A game changes between versions. What should a new build do with a save from an old one,
whose shape has changed? Reading it anyway can give nonsense without any error.
{% end %}

A save names the version of its format. A build reads only saves of its own version, and
tells another's from its own, rather than reading it wrong. Here is a whole one, the
player's best score:

{{ snippet(file="src/saves.rs", anchor="best") }}

`KeptSave` is one save under one key. Make it when the game starts, and keep it for the
writes: it remembers what the last read found.

{% newcomer(to="rust", topic="`dyn Storage` and `&mut`") %}
`storage: &mut dyn Storage` means "lend me some type with the `Storage` trait, which
I may change". So this same function works with whatever the platform has. `kept` is
lent with `&mut` too, even to read, because it notes what the read found.
{% end %}

{% newcomer(to="rust", topic="`map_or`") %}
`into_save()` gives an `Option<Best>`, a best score or nothing.
`.map_or(0, |best| best.seeds_left)` says: 0 for nothing, or else what this small
function takes out of it.
{% end %}

{{ snippet(file="src/saves.rs", anchor="test_save") }}

### When reading fails

`read` answers with a `Kept`, one of six things:

| `Kept` | What it means |
| ------ | ------------- |
| `Nothing` | No save yet, as on a first run |
| `Save(save)` | The save |
| `Recovered(save)` | The save is damaged, and this is the one before it |
| `OtherVersion(why)` | A newer or an older version of the game wrote it |
| `Damaged(why)` | It is damaged, and there is no good copy |
| `Failed(why)` | The storage couldn't be read, so nobody knows what is kept |

`Recovered` comes from the copy a desktop and the Playdate keep of the value before the
last write. The web keeps none.

After any of the last four, a `write` through the same `KeptSave` is refused with
`KeepError::WouldOverwrite`: a later read, or the newer build that wrote the save, may
read it yet. When the player chooses to start over, or to go on from the recovered one,
say so with `allow_overwrite`:

{{ snippet(file="src/saves.rs", anchor="test_kept") }}

A write can fail too: `KeepError::Storage` on a full disk, say, or `KeepError::Save` for a
save whose text your own build couldn't read back, which never replaces a good one.

### A whole game

What a save holds, and when the game writes it, are the game's. A turn game's rules state
is plain data ([chapter 5](@/learn/book/rules-as-commands.md)), so the garden in progress
is a save of the same shape, kept with a `KeptSave<Save>`:

{{ snippet(file="src/saves.rs", anchor="save") }}

{% newcomer(to="rust", topic="`clone`") %}
`garden.clone()` makes a copy, because `garden` is only borrowed (`&Garden`) and the
`Save` needs to own its own.
{% end %}

A garden's text can break its rules: `at: 99` stands the player on no plot at all, and the
next seed planted stops the game. So `Garden` has the line
`#[serde(try_from = "SavedGarden")]`: it is read as a `SavedGarden` first, the same fields
with nothing promised, and becomes a `Garden` only if they fit:

{{ snippet(file="src/rules.rs", anchor="saved_garden") }}

Else the save is `Damaged`, as one that doesn't parse is.

{% newcomer(to="rust", topic="`TryFrom`") %}
`TryFrom` is Rust's trait for making one type from another when that can fail. `try_from`
gives an `Ok` with the garden, or an `Err` that says why not.
{% end %}

### A changed save

Raise `VERSION` whenever a saved type changes shape or meaning. A test remembers it for
you: keep a save of each version in a file named `v<version>_<what>.ron`, and give them
to `check_saved_forms`:

{{ snippet(file="src/saves.rs", anchor="test_forms") }}

The file `v1_first.ron` holds `(version:1,seeds_left:3)`. Rename `seeds_left` to `seeds`,
and leave `VERSION` as it is, and the test fails before any player's save does:

```text
v1_first.ron: the save can't be read: …
The saved form of Best changed, and its version didn't: a player's save of version 1 no
longer reads, or reads wrong. Undo the change, or raise `VERSION` to 2, keep the old files
as they are, and add v2_first.ron:

(version:2,seeds:3)
```

Its last line is the new file, ready to copy. Never change an old file: it stands for the
saves players have.

### The time away

{% newcomer(to="games", topic="time while the game is closed") %}
In some games things go on while the player is gone: herbs grow, a mine digs. The
program isn't running then, so nothing counts. At the next start the game looks at how
long it was closed, and adds what was made in that time.
{% end %}

Rules never read a clock: the same commands must always give the same game. So the time
away reaches them as one command, `Away`, with the seconds in it:

{{ snippet(file="src/away.rs", anchor="away_rules") }}

The seconds come from the save. `ctx.wall_time()` is the system's time now, a `WallTime`,
which the game writes into its save. At the load, `ctx.away_since(written, limit)` gives
the whole seconds since then as an `AwayFor`, never more than the limit your game sets:

{{ snippet(file="src/away.rs", anchor="away") }}

{{ snippet(file="src/away.rs", anchor="test_away") }}

- Apply the command once, then save again with the new time, or the next load counts the
  same hours twice.
- A player may set the computer's clock back: that is 0 seconds, never less.
- A test and the tools have no clock until `h.set_wall_time(...)` gives one, and
  `ctx.wall_time()` is `None` there: the player was away for 0 seconds, so every run is
  the same. A [session record](@/learn/book/testing.md#recording-a-session) holds the time,
  so it plays back the same too.
- Work the gains out from the count where you can, as `Bed` does. Rules that must play the
  hours step by step spend them in slices, a few minutes of the game's time in each frame,
  with a progress bar: eight hours in one frame would stop the picture.
- This is the time while the game was closed. A computer that sleeps with the game open
  isn't a load, so it gives no `AwayFor`.

### What made it

A record or a save may also say what made it, with `shuyi_core::Made`: the engine's
version, the game's word for its build, and a fingerprint of the files it ships.
`made()` in a new game's `lib.rs` makes it.

### How far the player got

A game with levels needn't write that save at all. The engine's level select,
`LevelSelect` in `shuyi::ui::screens::levels`, keeps the furthest level reached as a
`LevelProgress`, a save of the shape above (its `version` and its `furthest`, counted
from 0), under the key `progress` in the player's profile. `.kept_as("bonus")` keeps a
second list of levels under a key of its own.

It writes when a level is won, and only a level further than the one kept. A save of
another version, or one that doesn't parse, reads as no progress: the first level open.
A read that fails writes nothing, as the save it couldn't read may hold a further level.
A write that fails loses only the progress, and the select logs it as a warning in the
`storage` category. To read it yourself, for a title that says how far the player got,
`LevelProgress::furthest(&ctx.storage, "progress")`.

## Settings

The player's settings are the engine's (text speed, full screen, the color theme, a
volume for each sound group, whether voices play, the frame cap, the layout of keys, the
language) and the game's own. The sound groups are `master` over everything, `music`, `sfx` and
`voice` under it, and `ui`, the menus' sounds, under `sfx`; each volume goes from 0 to
100 on a loudness curve, so every step sounds like the same change. `ctx.volume(MUSIC)`
reads one. A game whose players read the number as a share of full volume says
`volume_curve: Linear` in its audio manifest: then 20 plays at 20% of full, 1 at 1%,
and 100 at full, for every group.

A game adds groups of its own in its audio manifest (`audio.ron`), each under a parent
(`master` if it names none) and with the volume a new player starts at; an entry may set
a built-in group's starting volume too. A cue plays in the group its `group` names:

```ron
groups: [
    (id: "ambience", parent: "sfx", volume: 80),
    (id: "music", volume: 90),
],
sounds: [
    (id: "rain", files: ["sfx/rain.ogg"], volume: 60, credit: Own, group: "ambience"),
],
```

A `ducks` list lowers a group while a voice plays, so the words are heard over the
music: down to a position on the loudness curve (80 is 12 dB down, on either volume
curve) over `attack_ms`,
and back over `release_ms` once the voice has ended. Only `voice` can lower another group
for now, and a voice the player turned down to 0 lowers nothing:

```ron
ducks: [
    (when: "voice", lower: "music", to: 80, attack_ms: 100, release_ms: 500),
],
```

A sound of several files plays one of them each time. Its entry can say how: `pick` is
`Random` (the default), `NoRepeat` (never the last one again), `Shuffle` (each once, in a
new order each round) or `InOrder`; `volume_min` makes each play pick a volume from it
up to `volume`; and `min_gap_ms` drops a play that comes sooner than that after the last
one, so a cursor that moves several cells in a frame ticks once. A test sees the drops
with `h.dropped_sounds()`:

```ron
(id: "step", files: ["sfx/step_1.ogg", "sfx/step_2.ogg", "sfx/step_3.ogg"],
 volume: 60, credit: Own, pick: NoRepeat, volume_min: 45, min_gap_ms: 60),
```

`max_copies` caps how many plays of one sound are heard at once, and `max_voices`, at
the top of the file, all sounds. [The formats
page](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/formats.md) says what
gives way, by `when_full` and `priority`.

The game's options screen shows the group's volume with a row of its own, named by its
id: `ctx.volume("ambience")` reads it, and `ctx.preview_volume("ambience", v)` sets it.
`ctx.settings()` reads them, and `ctx.change_settings` changes them and saves them in
the profile:

{{ snippet(file="src/saves.rs", anchor="settings") }}

{% newcomer(to="rust", topic="a closure and `.unwrap()`") %}
`|settings| settings.volumes.set(MUSIC, 40)` is a small nameless function:
`change_settings` hands it the settings to change, and then saves them. So you can't
forget the save. `.unwrap()` stops the test if the save failed.
{% end %}

`ctx.preview_settings` changes them without saving, for an options screen that shows a
change before the player keeps it. The engine's options screen
(`shuyi::ui::screens::options`) takes the game's rows, and the key bindings are saved
apart, by the Key bindings screen.

### Settings of the game's own

A game adds its own settings as a type with `GameSettings`, naming only those:

{{ snippet(file="src/prefs.rs", anchor="prefs") }}

{% newcomer(to="rust", topic="`#[serde(default)]`") %}
`Serialize` and `Deserialize` write the type as text and read it back.
`#[serde(default)]` says a field missing from the text gets its default, so the day you
add a second setting, a player's old file still reads.
{% end %}

They are `ctx.settings().game`, and `ctx.change_settings` changes them too. The engine
saves both in one record, so a game can't forget the player's volume or language:

{{ snippet(file="src/prefs.rs", anchor="test_prefs") }}

If the game's part can't be read, it goes back to its defaults with a warning in the
log, and the engine's settings are kept. A game whose old files have another form reads
them in `GameSettings::from_old_ron`. A game with its own settings also writes a
`GameData` ([chapter 6](@/learn/book/games-and-screens.md#when-a-game-outgrows-the-short-path)).

### The language, motion and the window

The language the player reads is a setting of the profile too: `settings.language`,
which is `None` until they pick one. Until then, each start shows the game's language
that fits the system's, else the language the game is written in. That is the default
answer of `GameData::first_language`, `FirstLanguage::System`; `FirstLanguage::Source`
always starts in the game's own language, and `FirstLanguage::Fixed(tag)` in one
language (a build that ships one). `OptionRow::language()` is its row, each language
shown by its own name ("Português"), and every screen changes at once. Restore defaults
keeps it, so nobody is switched to a language they can't read.

Three settings are for players who need the screen to move or flash less:
`settings.motion` (`Motion::Full` or `Reduced`), `settings.shake_strength` (0 to 100)
and `settings.flashing`. `OptionRow::motion()`, `OptionRow::shake_strength()` and
`OptionRow::flashing()` are their rows. A screen's idle decoration asks
`ctx.shows_idle_motion()`, which is false while the motion is `Reduced`. They rule
[`ctx.shake`](@/learn/book/games-and-screens.md) too.

`OptionRow::scale()` picks how the picture fills the window, "Sharp pixels" or "Fill the
screen" (`settings.scale`). Until the player picks, the game's `DEFAULT_SCALE` holds, or
`.scale(ScaleMode::Fit)` on a `BasicGame`.

What the game does while its window has no focus is the game's choice, not the player's:
a constant of its `GameSettings`. By default it runs on, with sound. A game that
pauses or goes quiet says so in its `impl GameSettings`:
`const BACKGROUND: Background = Background::KEEP_RUNNING.paused().muted();`.
Paused, the game shows its last frame until
the player comes back, and the time away makes no steps. Muted, its music keeps its
place. `Background` is in the prelude. A game on the short path, whose
settings are `()`, says it on its `BasicGame`:
`.background(Background::KEEP_RUNNING.paused())`. To open the engine's pause menu when
the window loses focus during a run, it names its stage: `.pause_on_focus_lost("stage")`
(`Start::pause_on_focus_lost` off the short path). Over any other screen nothing opens.
To do more, `.on_system(hook)` on its `BasicGame` hears `SystemEvent::FocusLost`.

## Files the player keeps

{% newcomer(to="games", topic="why a player wants their save as a file") %}
Storage is the game's: on the web it sits inside the browser, where the player can't see,
copy or move it. A player who wants to back up their garden, move it to another computer
or send it to a friend needs it as a file of their own.
{% end %}

A game hands the player a file with `ctx.offer_file(name, text)`, and asks them for one
with `ctx.ask_for_file(&[".ron"])`. Both happen after the frame. On the web the file is a
download, and the browser's file picker opens; on a desktop the file is written into an
`exports` folder beside the saves, as `garden (2).ron` if a `garden.ron` is there, never
over it:

{{ snippet(file="src/saves.rs", anchor="files") }}

{% newcomer(to="rust", topic="`let ... else`") %}
`let SystemEvent::FileChosen(...) = event else { return None; };` says: this must be a
chosen file, and name the text inside it `text`. Or else, do this.
{% end %}

`write_save` and `read_save` are the text half of a `KeptSave`, with the same checks. A file
the player picked is input to distrust: cut short, from another version, or edited by hand.
So read it with `read_save`, into a type that refuses what its rules can't hold, as `Garden`
does ([above](#a-whole-game)).

The answers come back to the game's system hook (`Start::on_system`) in a later frame:
`SystemEvent::FileOffered` says where the file went (downloaded, written at a path, or
why not), and `SystemEvent::FileChosen` holds the file the player picked, with its name
and text, or says they cancelled, or why it was refused: a file that isn't text, or is
over 256 MB.

A desktop has no picker: there, the player drops the file on the window, and the hook
hears `SystemEvent::FilesDropped` ([chapter 9](@/learn/book/targets-and-export.md)).
`ctx.platform` says which to offer: `can_pick_files()` for "choose a file",
`can_drop_files()` for "drop a file here". It also says where the saves are, to show
the player: `ctx.platform.storage_place` is a folder on a desktop
(`StoragePlace::Folder`), or the browser's storage under the game's prefix on the web
(`StoragePlace::Browser`). `ctx.open_storage_folder(Folder::Exports)` opens the exports
folder in the system's file manager, on a desktop.

A browser opens its picker only just after the player pressed something, so ask in the
frame of the press, as a menu does when its row is chosen.

A test reads what was offered with `Harness::offered`, and picks a file for the next ask
with `Harness::answer_next_ask`:

{{ snippet(file="src/saves.rs", anchor="test_files") }}

## Bundles

{% newcomer(to="games", topic="why a file of saves needs a verdict per save") %}
A player's file may come from an older build of the game, or a newer one, or a friend's
copy of another game. Before it replaces their saves, they should hear which of its saves
this build can read, and which it would write over.
{% end %}

A **save bundle** packs several entries of the storage into one text file, stamped with
what made it (`Made`), and reads one back with a verdict per entry before anything is
written. It is in `shuyi::ui::storage::bundle`:

- `write_bundle(storage, made, keep)` writes the keys `keep` keeps, in key order, so the
  same saves always give the same text;
- `plan_import(text, storage, check, now)` reads it back into an `ImportPlan`: each entry
  with its `Verdict` (`Ready`, `Incompatible { found, wants }`, `Unreadable`, or
  `Unknown` for a key the game doesn't know), whether it `replaces` a key the storage
  holds, and the stamp's `mismatch` with this build. It writes nothing;
- `apply(plan, storage, take)` writes the `Ready` entries `take` takes, all or nothing.

The game's knowledge of its own keys is the check: `FormatCheck::<Save>::new(|key| …)`
reads the keys it picks as saves of one `SaveFormat`, with `SaveHeader`, and `Checks`
puts several together (the first that knows the key decides).

{{ snippet(file="src/saves.rs", anchor="bundle") }}

The text goes to the player and back as any file does, with `ctx.offer_file` and
`ctx.ask_for_file` ([above](#files-the-player-keeps)). A file another build made still
plans: its `mismatch` says what differs, and the verdicts decide what can be written.
What the game tells the player, and whether it asks before replacing a save, are the
game's.

{{ snippet(file="src/saves.rs", anchor="test_bundle") }}

`apply` keeps a journal while it writes, so a power cut in the middle doesn't leave half
the old saves and half the new. Call `bundle::recover(storage)` at start, before reading
saves, and it puts the old ones back after such a cut; `apply` calls it first too. Keys
starting with `_bundle-` are the bundle's own: never use them for a save.

The file is RON a player can read and edit. Each save that is one RON value (as
`ron::to_string` writes one) is written as that value, laid out over lines; anything
else, such as plain words, as a string under `texts`:

```ron
SaveBundle(
    version: 2,
    made: Made(
        engine: "0.1.0",
        game: "farm 1.0",
        content: "1a2b3c4d5e6f7a8b",
    ),
    entries: {
        "save": (
            version: 1,
            garden: (
                rows: 6
            )
        ),
    },
    texts: {
        "motto": "grow slowly",
    },
)
```

Reading it back gives each save as the game wrote it, byte for byte. A save the player
changed by hand, with spaces or `// comments`, comes back as the same value written
compactly, and its `FormatCheck` reads it as any other.

`shuyi import backup.ron` reads a bundle file and says what it holds, or where a broken
one is broken.

## When it goes wrong

**Forgetting the copy.** Write `garden,` in place of `garden: garden.clone(),`, and the
compiler says what's wrong, and how to fix it:

```text
error[E0308]: mismatched types
   |             garden,
   |             ^^^^^^ expected `Garden`, found `&Garden`
help: consider using clone here
   |             garden: garden.clone(),
```

**Forgetting to raise `VERSION`.** An old save then has the right version but doesn't
parse, so a player whose save was fine is told `Damaged`. `check_saved_forms` catches it,
for each saved type with a test of its own ([above](#a-changed-save)).

**A new `KeptSave` for each write.** Its `write` reads first, but it can't know that an
earlier read failed and the game began afresh: then it writes over the save. Keep the one
you read with.

**A bad key.** A storage key takes only lowercase letters, digits, `_` and `-`, at most
64 long. `storage.write` answers with an error for any other. So a player's name is no
key: name your keys in code, and keep the name inside the save.

**Two games with one id.** The player's saves are kept under the game's id
([chapter 9](@/learn/book/targets-and-export.md#who-the-game-is)), so two games left on
the placeholder `com.example.…` id share them. `cargo shuyi check --target` warns of it.

**On the web.** A player who clears their browser's site data loses their saves, as
`localStorage` belongs to the browser. So on the web, as anywhere, a game must handle
`Kept::Nothing`. A browser can also refuse storage: turned off, in some private windows, or
full. Then each call answers `StorageError::Backend` saying which, so warn the player and
play on, as on a full disk.

## Check yourself

{% check() %}
Why does a game save through `ctx.storage` and never open a file itself?

- [x] The platform hands it storage that fits the target, so the same code saves everywhere and a test needs no disk. — Files on desktop, `localStorage` on the web, a console's own saves and memory in tests, all behind one trait ([storage](#storage)).
- [ ] Writing a file is slower than writing to storage. — Speed isn't the reason. Not every target has files a game can write ([storage](#storage)).
- [ ] Storage keeps one save for every player who shares the computer. — `ctx.storage` is the storage of the profile in use, so each player keeps their own ([profiles](#profiles)).
{% end %}

{% check() %}
A field is added to `Garden`, and `VERSION` stays as it was. What does the new build do
with a player's old save?

- [ ] It refuses it as a save of another version. — The old save names the same version, so the refusal can't tell ([a changed save](#a-changed-save)).
- [x] The version matches but the save doesn't parse, so it is `Damaged` to a player whose save was fine. — `check_saved_forms` fails first, if the type has its test ([a changed save](#a-changed-save)).
- [ ] It reads the save and fills the new field with a default. — The old text lacks the new field, so it doesn't parse at all ([when it goes wrong](#when-it-goes-wrong)).
{% end %}

{% check() %}
The storage fails to read the best score as the game starts, and the player then sets one.
What does `write` do?

- [ ] It writes the new score, as nothing was read. — A failed read isn't "no save": a better score may be there ([when reading fails](#when-reading-fails)).
- [x] It answers `WouldOverwrite` and writes nothing, until a read works or the game calls `allow_overwrite`. — The save it couldn't read is still there ([when reading fails](#when-reading-fails)).
- [ ] It stops the game. — It answers with an error, and the game plays on ([when reading fails](#when-reading-fails)).
{% end %}

{% check() %}
What is the difference between `ctx.change_settings` and `ctx.preview_settings`?

- [ ] `preview_settings` only reads the settings, and `change_settings` writes them. — `ctx.settings()` reads them. `preview_settings` changes them too, but doesn't save ([settings](#settings)).
- [ ] `change_settings` saves for every profile, and `preview_settings` for the one in use. — Settings are kept in the profile in use, and only `change_settings` saves them ([settings](#settings)).
- [x] `change_settings` changes the settings and saves them in the profile, and `preview_settings` changes them without saving. — An options screen previews a change before the player keeps it ([settings](#settings)).
{% end %}
