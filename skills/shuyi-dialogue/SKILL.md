---
name: shuyi-dialogue
description: Use when adding or changing a scene of dialogue, a choice the player answers, the screen that plays a talk, or the checks a game's scenes keep to. Covers `.dlg` files (speakers, narration, replies, `@if`, story variables, music) and the text box. Not for timed shots with no reading (shuyi-cinematic) or a screen with no talk (shuyi-screen).
license: MIT OR Apache-2.0
metadata:
  version: "1.2"
---

# Dialogue

A game's talk is text in its files, never in its code. A `.dlg` file
holds scenes: who stands on the left and right, what each says, the
narration, and the replies the player picks from. The engine reads the
file and checks it. A `DialoguePlayer` walks a scene one text box at a
time, and a screen paints that in the engine's text box.

## When to use it

- Writing or changing a scene: a talk before a stage, a shopkeeper, a
  sign post, a choice with its reactions.
- A game that has no screen to play a scene yet.
- A program for a writer to check their scenes in (a preview).
- A rule the game's scenes must keep (the box's size, who may speak,
  the expressions each character has).

## When not to

- Shots timed to the music, with nothing to read on: `shuyi-cinematic`.
- A menu, a title or a screen with no scene in it: `shuyi-screen`.
- The keys that read on and pick a reply: `shuyi-input`.

## The format

```text
# A comment.
@scene gate_talk
@caption The east gate, dusk
@left mentor neutral
@right scout happy
mentor: Is the road clear?
scout[sad]: Not since noon.
  Riders came over the hill.
> Rain begins to fall.
@music storm
@choice
* earnest: Then we wait.
  mentor: Agreed.
* wry: Then we get wet.
@endchoice
@if scout
scout: I'll keep watch.
@else
> Nobody keeps watch.
@endif
@end
```

- `@scene <id>` … `@end`: one scene. Its id is unique across every file
  of the game. Ids (scenes, characters, expressions) are lowercase
  letters, digits and `_`.
- `@left <id> <expression>` and `@right …` stand a character on that
  side, in place of whoever was there; `@left clear` empties the side.
- `<id>: text` is said by a character on screen; `<id>[sad]: text`
  changes its expression first. An indented line goes on with the line
  above.
- `> text` is narration: nobody says it. Narration that opens with `(`
  and holds `):` would read as a direction (below): write it after an
  empty one, `> (): (aside): text`.
- `<id> (whispering, frightened): text` and `> (slowly): text` say how a
  line is spoken, for a voice tool or an actor. `@delivery <direction>`
  does it for the lines after it, until `@delivery clear`, the next
  `@delivery` or the end of the scene, or of the `@if` part or reaction
  it is in; a line's own direction wins. A direction is never shown, and
  changing it keeps the line's id.
- `@caption <text>` names the place or the time until the next one.
- `@music <cue>` changes the music when the scene reaches it, and
  `@music stop` fades it out. It stays after the scene.
- `@choice` … `@endchoice`: the replies, each `* <tone>: <text>` with
  its reaction indented under it. The tone is for writers and isn't
  shown. Every reply rejoins the scene after the block.
- `@if <id>` … `@else` … `@endif`: lines that play only while that
  character is there (`Present`), and the lines played instead.
- `@var $name <default>`, `@set $name = <value>` and `@if <test>`: the
  story's variables (below).
- Text holds any character but a control character. `check` names a
  character the font atlas can't draw, with its file and key; `font-atlas`
  adds it if the font has it. A game whose text keeps to plain ASCII says
  so in its limits, `.with_text_chars(TextChars::Ascii)`: each other
  character of a line, a reply, a caption or a direction is then an error
  at its column, with its ASCII spelling (`’` is `'`, `…` is `...`).
  Comments are not checked.

Every speech, narration and reply line has a line id,
`<scene id>_<8 hex>`, a hash of who says it and its English. Translations
and voice clips attach to it, so rewording a line gives it a new id, and
moving it doesn't.

A game adds lines of its own (a place drawn behind the talk, a cut to a
map) with a type that implements `Directive`: the parser hands it every
`@name` it doesn't know, and the scene keeps the steps it makes in order.

## Steps

1. **Write the file** in `crates/game/files/` and read it:

   ```bash
   cargo shuyi import crates/game/files/talk.dlg
   ```

   `import` reads it through the engine's `.dlg` format: every syntax
   and structure error (an unknown line, a bad id, a block left open, a
   missing `@end`, a control character in text), each with its line. A
   game that keeps its text ASCII registers the format so:
   `formats.replace(Dlg::<Cue>::new().with_text_chars(TextChars::Ascii))`.

2. **Read it into the game's data.** On the short path the game's own
   part of its data is a stage's `Own`, which its `own` function reads
   from the files. Load the file through the registry, then check it:

   ```rust
   pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {
       let file = Formats::standard().load::<DialogueFile>(bundle, TALK)?;
       let scripts = scripts_from_parsed([file], &Rules)?;
       Ok(Own { scenes: scripts.table, story: scripts.story })
   }
   ```

   `scripts_from_parsed` runs `check_scene_in` on each scene (against
   every file's story variables), then the
   game's own `SceneRules::scene_problems`, then `check_duplicates`
   across files. `scripts.story` is the files' story variables (below).
   `scripts.table` is a `DialogueTable`: `get(id)` gives a
   scene. Every problem reaches `cargo shuyi check`.

3. **Give the game's rules** with a type that implements `SceneRules`.
   Two methods are needed, and the rest have defaults:

   - `limits`: a `DialogueLimits`, the cells per line of the box
     (`box_width`), its lines per page (`box_lines`), the longest line
     (`max_text`) and reply (`max_option`), how many replies a choice
     offers (`min_options`, `max_options`), the most lines in one
     reaction (`max_reaction_texts`), and the characters text may hold
     (`text_chars`: `TextChars::Any`, or `TextChars::Ascii`). Build it in a `const` with
     `DialogueLimits::new(box_width, box_lines)`, which takes the rest
     from the box (a line fills one page, a reply 30 cells, 2 to 4
     replies, 3 lines a reaction), and change any with its `with_<field>`
     (`.with_max_text(200)`);
   - `tokens`: the game's own `{tokens}` in text (`NoTokens` for none);
   - and if it wants: `can_speak`, `expression_problem`,
     `speech_problem`, `music_problem` and `scene_problems`.

   The checks then find who speaks while not on screen, characters and
   expressions the game doesn't know, text too long for the box, replies
   too many or too few, an `@if` that leaves the screen different either
   way, music cues the game lacks, and two lines whose ids would clash.

   A check of the game's own (in `scene_problems`) walks the scene with
   `parsed.walk(|at| …)`: every step once, in file order, inside replies
   and both parts of each `@if` block, with its line (`at.line`), its
   `depth`, whether it is `in_reply` or `in_if`, and which `part` of the
   block around it it is in (a reply's place, or 0 for an `@if`'s first
   part and 1 for its `@else`); a block's `parts` give each reply's line.
   `scene.texts_mut(|text| …)` changes every text a player reads
   (captions, lines, replies) in place; `scene.texts_with_ids_mut(|id,
   text| …)` does too, with each line's id (`None` for a caption), for a
   pass that keeps something per line.

4. **Play it** in a screen ([`example/talk.rs`](example/talk.rs) is a
   whole one):

   - `DialoguePlayer::new(&scene, Plain, &Present::Everyone)` starts a
     scene at its first text box. `Plain` is the hooks of a game with no
     lines or tokens of its own, not even names; `Named::new(names)` is
     those of a game whose only tokens are `{n:<id>}` names. A game with
     tokens or lines of its own implements `DialogueHooks` (`fill` its
     tokens, and its name tokens with `Names::substitute`; `direct` its
     lines).
   - `current()` is a `View`: the `left` and `right` portraits, which side
     is the `speaker`, `text`, `caption`, `narration`, and open `choices`.
   - `advance()` moves to the next text box; at a choice it waits for
     `choose(n)`. `is_choosing()` and `is_finished()` say where it is.
   - `DialoguePlayer::from_text_box(&scene, hooks, &present, n,
     &replies)` starts at text box `n` (0 is the first), everything
     before it applied as if read and its last `@music` pending; at each
     choice on the way it takes the next of `replies`, else the first.
     `direction()` is how the line on screen is said (its `( … )`, or the
     `@delivery` in force), for a preview or a voice tool, not the player.
   - For a preview: `scene.conditions()` lists who the `@if` blocks
     test, a switch each; `parsed.text_boxes(&present, &replies)` lists
     each text box's source line and step, and `parsed.text_box_at(line,
     &present, &replies)` which one a typed line falls in. A preview
     program reads its folder with `shuyi::app::read_watched_folder`, so
     an optimized build plays each file the writer saves.
   - `TextBox::new(&text, width, lines, ctx.widths())` pages and types
     a line out, wrapped in cells (a wide character is two; Japanese
     breaks between characters, never before `。` or after `「`):
     `type_on(input.dt(), ctx.settings().text_speed.chars_per_s())` each
     frame, `hold` while the key that goes on is held, and `confirm()`,
     which answers `Revealed`, `NextPage` or `Done`. On `Done`, advance
     the player.
   - A player who wants looser lines picks a setting that your
     `GameData::line_spacing` answers with. The screen then calls
     `set_line_spacing(ctx.line_spacing())` on its box each update (the
     pages are worked out again, keeping the place) and puts
     `line_spacing()` in the view's `spacing`.
   - The screen's view is a `TextView` (the page, how much is shown,
     `narration`, the replies as a `MenuView`, and a `WaitView` while a
     page waits), and `dialogue::text_box::glyph::paint` paints it in a
     `BoxPlace`. Tests of what is said read the view, not the cells.
   - Never by hand: a log to jump back in (`dialogue::backlog::Backlog`),
     an auto mode that waits for the voice (`dialogue::auto::AutoAdvance`),
     the lines to preload (`player.coming_lines(3)`).
   - The text the screen adds is the game's, by key: the speaker's name
     (`character.<id>` in `files/en.ron`) and the hint that goes on
     (`"talk.next": "{Confirm} next"`, which names the player's key).

5. **Look at it** headless: `cargo shuyi run --script "Enter Enter"
   --frames 1` answers with the frame as text (`/result/frame`), and
   `frame-png` draws it, as the MCP session's `step` and `frame_png` do.

## Story variables

What the story remembers (the player paid the toll, has 3 keys, saw the
festival) is a variable: `$`, then a lowercase id. Declare each at a
file's top, before its first scene, with its default, whose type is the
variable's: `true`/`false`, a whole number, or `"text"` (ASCII; no
fractions).

```text
@var $festival_done false
@var $visits 0

@scene shop
@left keeper calm
@set $visits = $visits + 1
keeper: Seeds, tools, a bite to eat?
@choice
* earnest: How was the festival?
  @set $festival_done = true
  keeper: Loud. Lanterns everywhere.
* wry: Just looking.
@endchoice
@if $festival_done and $visits > 0
keeper: Come back for the harvest.
@else
keeper: Mind the step.
@endif
@end
```

- `@set $name = <value>` sets one when the scene reaches the line, read
  or skipped. A value is a literal, a variable, `+` and `-` on numbers
  (they stop at the `i64` bounds), or a test.
- `@if <test>` is tested when the scene reaches it, after the `@set`
  lines before it: `not`, `and`, `or`, parentheses, `== != < <= > >=`,
  at most 16 levels. A bare id in a test is "this character is there"
  (`@if scout and $trust > 2`). `@if scout` alone is settled when the
  scene starts, as always: any one word that reads as an id names a
  character, `@if true` too, so a test of one word goes in parentheses
  (`@if (true)`).
- One name declared in two files with two defaults is an error naming
  both. `check` names a variable set or read but never declared, and a
  value of the wrong type (`$gold == true`), each with its line.

The game keeps the story in its own save, as plain data:

- `StoryDecls` (`shuyi::core::prelude`) is every declaration:
  `scripts.story` from `scripts_from_parsed`, or built in code with
  `StoryDecls::new().bool("$met", false).int("$keys", 0)`. A new game's
  story is `decls.start()`.
- `StoryState` goes in the save type (`story: StoryState`). After loading,
  call `story.reconcile(&decls)` and log what it returns (`Reconciled`,
  which prints as `added $met; reset $keys; dropped $door`): it adds the
  variables declared since the save was written at their defaults,
  resets a value whose type the `@var` line changed (`$keys` was
  `false`, now `0`) to its default, and drops a variable no longer
  declared. A new, retyped or cut variable needs no new save version.
  Carrying a value across a type change, or a rename, is the game's own
  code under a new `SaveFormat::VERSION`. (`complete` only adds, and
  leaves a retyped value that every test then reads as false.)
- Play a scene over it with `DialoguePlayer::with_story(&scene, hooks,
  &present, &story)` (`new` plays over no variables). When the scene
  ends, `player.story_changes()` is what it set: a turn game sends them
  as one command, whose rules call `story.apply(&changes)`.
- `from_text_box_with`, `text_boxes_with` and `text_box_at_with` take the
  story too; a preview has a switch for each true-or-false variable a
  scene's tests read.
- In a game's own code, `Test::parse("$keys >= 3")` and
  `test.holds(&story, &|who| here(who))` (`shuyi::core::story`) test the
  same way.

## A scene inside a sequence

A scene that is one step of more ("the mayor walks to the square, gives
his speech, and the stalls open from then on") is an event sequence
(`shuyi::core::sequence`): steps the rules run one at a time, which may
wait. A sequence that runs a scene and sets a variable after it:

```rust
use shuyi::core::sequence::{EventSequence, EventStep};
use shuyi::core::story::{Expr, VarName};

/// The game's own steps: what a cue asks the game to do.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
enum Act {
    WalkTo(String),
}

fn festival() -> Option<EventSequence<Act>> {
    Some(EventSequence::new(
        "festival",
        vec![
            EventStep::Await(Act::WalkTo("square".to_owned())),
            EventStep::Dialogue("festival_speech".to_owned()),
            EventStep::set(VarName::new("$stalls_open")?, Expr::Bool(true)),
        ],
    ))
}
```

- The rules keep a `SequenceRunner` (`shuyi::core::prelude`) beside the
  `StoryState`, and call `runner.run(&sequences, &mut story, &mut cues)`:
  it runs until a step waits, setting the story's variables, and pushes a
  `Cue` for each step the game does. On `Cue::Dialogue(scene)`, play that
  scene (`DialoguePlayer::with_story`). When it ends, check that the
  runner still waits on that scene (`runner.waiting() ==
  Some(&Waiting::Dialogue(scene))`, `shuyi::core::sequence::Waiting`):
  only then apply `player.story_changes()` and call `runner.finish()`,
  then `run` again. A scene that outlived its wait (the runner was
  loaded or replaced meanwhile) changes nothing.
- `Await` waits on `finish()` too (an actor arrived). `Wait(n)` waits on
  `runner.advance(k)`, `k` the turns or steps that passed: call
  `advance(1)` once a turn or a step, never `advance(n)` once. In a turn
  game each of these is a command.
- After loading a save, `runner.pending(&sequences)` is the cue it still
  waits on, if any: start that scene or walk again, since the save holds
  the runner but not the game's work on it.
- A sequence's tests (`EventStep::If`) read story variables only, never
  who is there.

A game writes its sequences in files, one a file, its id the file's name
(`sequences/festival.ron` is `festival`): the format
`shuyi::assets::sequence::SequenceRon::<Act>`, registered at start-up,
reads each as written, and `sequence::check` checks them all at load
and builds the sequences `run` takes. `Act` derives `Deserialize` (it
owns its text), and `Clone` for the check.

```ron
(
    steps: [
        Await(WalkTo("square")),
        Dialogue("festival_speech"),
        Set(var: "$stalls_open", value: "true"),
        If(when: "$gold >= 3", then: [Run("stalls_open")]),
    ],
)
```

```rust
use shuyi::assets::format::AssetPath;
use shuyi::assets::sequence::{self, SequenceFile, SequenceSource};

let files = formats.load_under::<SequenceFile<Act>>(&bundle, "sequences")?;
let paths: Vec<AssetPath> = files.keys().map(|p| AssetPath::in_bundle(&bundle, p)).collect();
let sources: Vec<_> = paths
    .iter()
    .zip(files.values())
    .map(|(path, file)| SequenceSource::new(path.shown(), path.stem(), file))
    .collect();
let sequences = sequence::check(&sources, &scene_ids, &decls)?;
```

`check` gets the ids of the game's scenes and its story declarations,
and names each problem's file and step's line: a `Run` of an id no file
has, a cycle of `Run`s, a chain of `Run`s or `If`s more than 16 deep,
`Wait(0)`, a scene the game lacks, a test or a value that doesn't read
or whose type is wrong, a variable never declared, and a character's id
in a test or a value. A `Set`'s value and an `If`'s test are text in the
story language; `otherwise` may be left out.

## Quests a scene starts

A quest ("bring the mayor's letter to the smith") is objectives over the
story's variables: a scene sets one with `@set`, and a quest that tests
it starts, or an objective is done. The quest counts nothing itself.
The rules keep a `QuestLog` (`shuyi::core::prelude`) beside the
`StoryState`, and call `log.update(&quests, &story)` when a game
starts or loads (after `story.reconcile(&decls)`), and after anything
that changes the story (a scene's changes applied, a sequence's `run`):
it gives back each `QuestEvent` once. A worked quest, and what to do
with its events, is in [references/quests.md](references/quests.md).

The quests are built in code, or written in files
(`quests/farm.ron`, a list `(quests: [...])` a file): the format
`shuyi::assets::quest::QuestRon`, registered at start-up, reads each,
and `quest::check(&files, &english, &sequence_ids, &decls)` checks them
all at load and gives the `Vec<QuestDef>` `update` takes. A quest's
fields are `id`, `title`, `summary` (text keys), `starts_when`,
`objectives`, and optionally `fails_when` and `sequence`; an
objective's are `id`, `text`, `done_when`, and optionally `optional:
true`, `shown_when` and `progress: (var: "$wolves", target: 5)`. Tests
are text, as an `@if`'s; an optional field is its value, never
`Some(…)`. Each problem names its file and line.

## A preview for your writer

A writer with no source checks their scenes in a **dialogue preview**: a
program built from the game's code that lists the scenes of the `.dlg`
files in a folder, plays the one picked in the game's own dialogue
screen, and plays it again from the same text box a second after the
file is saved. Its tabs: the scenes (a file with problems marked); a
switch per character an `@if` block tests, the game's own switches and
a strip with the file, line and direction; the text boxes, and a box to
type a line number; and the problems, with file, line and fix. A file
that no longer parses keeps its last good scenes playing.

1. Implement `shuyi::ui::dialogue::preview::PreviewGame` on a type of
   the game's: its `Directive` type, its `Rules` (the `SceneRules` the
   checks use), and `play`, which builds its dialogue screen from
   `play.player(hooks)`. Optional: `problems` (checks over every scene)
   and `switches` (named switches, read back with `play.switch(i)`).
2. Implement `PreviewScreen` on that screen: `showing()` is
   `Showing::of(&self.player)`.
3. The program: a second binary of the game, `src/bin/preview.rs`,
   whose `main` is one call,
   `shuyi::app::run_dialogue_preview(game(), Path::new(&folder),
   YourPreview)`. It runs the game's window, files and settings with
   `DialoguePreview` as the first screen, the game's modules, a
   `DialogueFolder` over the folder (read with `read_watched_folder`,
   watched in an optimized build too) and no debug screens; a folder that
   can't be read shows why in the window. A `.dlg` file dropped on the
   window joins the folder. On the web, which has no folders, the
   preview starts with none: the writer opens its page and drops their
   `.dlg` files on it, and drops one again after changing it. A game on
   the long path builds
   it itself: `BasicGame::preview_start(folder, preview)`, or
   `DialoguePreview::new(&ctx, YourPreview)` as the root screen,
   `.with_debug_screens(false)`,
   `.with_module(DialogueFolder::new(layer))` and a system hook that
   hands a drop's files to `shuyi::ui::dialogue::preview::drop_scenes`.
4. Give the `preview.*` text keys words in the language file (the book's
   chapter 6 lists them). `preview.note.no_scenes_drop` is the empty
   Scenes tab's note where files can be dropped; without it the tab
   shows `preview.note.no_scenes` there too.
5. Test it through the Harness: `game().preview_harness(layer,
   YourPreview)`, `h.watch_files(true)`, then
   `h.change_file(layer, "scene.dlg", bytes)` and one frame, or drop a
   file with `h.drop_file("scene.dlg", bytes)` (an input script's
   `drop` step); read
   `h.screen::<DialoguePreview<_, _>>()?.view(h.ctx())`.

Its controls are the six `UiAction` moves (Cancel brings the tabs back
over the scene), so the game's keymap needs nothing new.

## Keys and languages

- A line never tells the player a key. `check-keys` reads `.dlg` files
  and fails an instruction to press one; the screen names keys through
  the keymap (`{Confirm}` in its text).
- On the short path, a folder `files/lang/<tag>/` translates the screen
  text (`shuyi-screen`, step 3); the lines of `.dlg` files stay as
  written. The line ids are what a language pack's `dialogue/*.ron` and
  voice clips attach to, in a game with its own `GameData`.
- Voice clips from Qwen3-TTS, an outside program: `shuyi voice setup`
  once, the tools' `voices`, then `voice make`
  ([references/voices.md](references/voices.md)).
- `@music` lines play only in a game with music (its own `GameData` and
  audio manifest): the player keeps the last one reached for
  `take_music()`.

## When it fails

- `import` or `check` answers `ok: false` with each problem in
  `result.errors`: its `file`, its `line` and its `message`. A `.dlg`
  problem carries no `code` of its own: fix the line it names.
- `SH2003`: the file isn't where `own` loads it from: the path is from
  the files folder (`talk.dlg`, not `files/talk.dlg`).
- `SH3005`: the game's tool program didn't build: the answer ends with
  the compiler's output.
- A debug build panics on a text key its English lacks: add the key to
  `files/en.ron`.

## Worked example

[`example.ron`](example.ron) runs on a new `blank` game. It writes a
scene ([`example/talk.dlg`](example/talk.dlg)), a stage that reads and
checks it and a screen that plays it ([`example/stages.rs`](example/stages.rs),
[`example/talk.rs`](example/talk.rs)), and the screen's text. `import`
reads the file as dialogue, and `check` passes. `run` reads the first
line, the narration, both replies, the first reply's reaction, and the
title again after the second. It drops the `@endchoice`, and `import`
names line 9. It makes a line too long for the box, and `check` names
line 11. Fixed, every gate passes.

[`example-story.ron`](example-story.ron) plays a farming game's
shopkeeper ([`example/shop.dlg`](example/shop.dlg)) in the same screen:
asked about the festival, the reply's `@set` makes the `@if` after the
choice play its first part, and just looking plays the `@else`. It reads
a variable never declared, and `check` names line 18; it sets the
true-or-false to `1`, and `check` names line 14. Its test
[`example/old_save.rs`](example/old_save.rs) loads the RON text of an
older save, with `$visits` saved as a true-or-false, a cut `$lantern`
and no `$festival_done`, and reconciles it with the shop's declarations.
