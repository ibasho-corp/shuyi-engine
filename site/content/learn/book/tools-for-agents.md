+++
title = "Tools for agents"
description = "One tool contract, offered as a CLI, an MCP server and Agent Skills, with a stable code on every error."
weight = 100

[extra]
part = "chapters"
chapter = 10
+++

A coding **agent** is an AI that writes code by reading your files and running commands: it
can't look at your window, and it can't watch a game play. A person often can't either, on a
build server, or at the moment a test fails. So Shuyi Engine is built so that you and your
agent can make, run, see, test and replay a game without a window and without guessing.

You have been using this all along. Every `cargo shuyi` command in this book is one set of
operations, the **tool contract**, offered three ways: the `shuyi` command line, an MCP server,
and Agent Skills that teach an agent to use them.

{% newcomer(to="programming", topic="a contract") %}
A **contract** here means a promise of what
goes in and what comes out, which a program can rely on.
{% end %}

## The tool contract

Each operation takes a typed input and gives a typed answer, the same shape for every one:

- `ok`, the verdict: nothing wrong found, a game made, two runs that agree;
- `result`, what it found or made;
- `error`, `code` and `help` when it couldn't run;
- `limits`, what it couldn't determine (a scene on a screen that has none, a play that ran on one
  machine only). An answer never guesses.

You saw a `limits` in [chapter 1](@/learn/book/quick-start.md#run-it) if you read to the end of
what `run` printed:

```text
limits:
  - no scene: the game's tools give no scene (the top screen is `title`)
```

That isn't an error. It's the tool being plain that there was something it couldn't tell you.

`cargo shuyi <op>` prints the answer for people, and with `--json` as one JSON document, for a
program, whose **exit code** says its class: 0 when `ok`, 1 when it ran and found something, 2 for
a wrong command, 3 for a setup to fix. `cargo shuyi --help` lists every command.

{% newcomer(to="programming", topic="JSON and an exit code") %}
JSON is a common text format for data. A program's exit code is the number it hands back when it
stops.
{% end %}

The operations are `new`, `check`, `lint`, `modules`, `add`, `run`,
`scene`, `replay`, `clip`, `compare`, `verify`, `playtest`, `autobalance`, `import`, `patch`, `bake`, `doctor`, `sfx`, `voice`, `explain`, `docs`,
`changes` and `attach`. Each is also a function of `shuyi_cli::contract`, which a game's own tests call:

{{ snippet(file="src/tools.rs", anchor="contract") }}

{% newcomer(to="rust", topic="`default()`, debug printing and `matches!`") %}
`CheckInput::default()` makes the input with every setting at its default, and `let mut`
lets the next line change one. `"{answer:?}"` prints the whole answer in its debug form, if the
test fails, as `Debug` was derived for it. `answer.result.as_ref().unwrap()` looks inside the
`Option` without taking it out of `answer`. `.iter().any(|e| matches!(e, Event::Quit { .. }))` asks
whether any event is a quit, whatever else it holds, which is what `..` means.
{% end %}

The [contract's page](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/contract.md) says what
each operation answers, and every input and answer has a **JSON schema**, a description of a
document's shape that a program can read: `cargo shuyi schema run.output` prints one.

Every answer also says `contract`, the contract's version. It goes up only when an answer loses
something or an input asks for something new. While it stays the same, a newer engine's answers keep
every field your script reads, and may add more. So a script that reads `--json` checks that number,
and skips any field or value it doesn't know instead of stopping on it.

`cargo shuyi docs <words>` searches this book, the direction guides, the modules, the skills, the
examples and the problem codes' pages, as the engine your game pins has them, offline: `cargo shuyi
docs play a sound` answers the section that says how first, and `cargo shuyi docs add_sprite` the
places that use that name. Each hit names its file, its section and this page's Markdown copy on the
site, and ends with the command that opens it, an example's code whole: `cargo shuyi docs --read
examples/snake/src/rules.rs` (the MCP tool's `read`). It finds the words the pages use, so `Sprite` beats "a picture that moves", and a table of
tasks in other words ("save the game") points at the page for each.

`cargo shuyi changes` says what changed in the engine since your game's pin, the engine's commit in
`Cargo.lock`. It reads the engine's change feed on its website, the one operation that uses the
network, and answers each change past the pin, oldest first: the API's signatures before and after,
each `Breaking:` and `Behaviour:` line, and each migration's code before and after, with every place
your code holds what it renames, by file, line and column. Run it before moving the pin: its answer is
the plan, and the compiler finds the rest once the pin moves. `--feed <file>` reads a feed saved
before, with no network. A pin the feed doesn't hold is placed by asking GitHub, with `GITHUB_TOKEN`
if you set it: past the feed's end it is `SH3022` (nothing newer is known until the site publishes),
and when GitHub can't answer it is `SH3023`, never a guess. A new game runs it each Monday in
`.github/workflows/engine-changes.yml`, with its own `GITHUB_TOKEN`, and keeps one open issue
labelled `engine-changes` with the answer, closed once the pin is current or past the feed's end
(the run fails until the site publishes). Off the default branch it only logs the answer. Delete
the file to turn it off.

A game gives the tools what they need of it in its tool program
([A new game](@/learn/book/box-pusher/01-new.md#the-rest-of-the-files)). On the short path that is `BasicTools`:
its frame, its text, its files' errors and its controls. A stage adds what it has to it, each a
function of the game's own types: its scene (`with_scene`), its events (`with_events`), a `--seed`
(`with_seed`), the replay of a `TickRecord` (`with_replay`), the playtest of its pilots
(`with_playtest`) and its look on a one-bit screen (`with_one_bit`). The engine's
`examples/snake/src/tools.rs` uses all six. `shuyi import` and `shuyi patch` already read the keymap,
the English and the palette as the game loads them, and `with_importers` adds the game's own formats
and kinds. A game with turn bots writes its own `GameTools`, adds those, and calls `BasicTools` for
the rest; a `grid` game's stage has one to read.

`shuyi.ron`'s `game` part names the tool program: its `package`, its `example` or `bin`, the
`features` it is built with and the `args` before each command's. `shuyi` builds and runs it with
`cargo run -p <package>`, which turns on only the features that package needs, so the crates it
shares with the rest of a workspace are compiled again with other features. A game whose
`cargo test --workspace` already built them adds `workspace`, the folder of its cargo workspace from
the project's: `shuyi` then builds the program from that workspace's `Cargo.toml` with no `-p`, as
`cargo test` there does, and compiles nothing again. The engine's examples set
`workspace: "../.."`. It needs the program named by `example` or `bin`, a name no other member's
program has, and a workspace whose plain `cargo build` builds every member: no package of its own
in the workspace's root `Cargo.toml`, and no `default-members`. Without a name `shuyi` builds the
package alone. A game made by `shuyi new` needs none of this: its game crate's tests depend on the
crate with `tools` on, so `cargo test --workspace` builds the tools' crates with their features, and
the first `cargo shuyi` compiles nothing again.

## One value of the game

A stage's scene carries its *data*: the stage's whole state, written by serde, the same derive that
writes its state hash, so your game writes no code to show it. `scene --path` reads one value of it by a
**JSON Pointer**, a path of keys from the top, and `scene --shape` answers its **JSON Schema**, every key
it may hold:

```bash
cargo shuyi scene --script "Enter Right" --path /hero/x
cargo shuyi scene --script "Enter" --shape
```

The first answers your piece's column. A pointer that names nothing fails with `SH0005`, and its message
lists the keys there are. An enum is written as serde writes it, its variant a key:
`/outcome/Won/turn` is the turn a won stage ended on.

The stage's tools name the value with `Scene::with_data`. To show what lives on the screen and not in the
state, such as the number of commands taken, a `grid` game's stage names a small struct of its own,
`StageData` in its `tools.rs`: the stage's state, then its `seed` and its `commands`.

{% newcomer(to="rust", topic="`#[serde(flatten)]`") %}
`#[serde(flatten)]` on `StageData`'s `stage` field writes the state's own keys at the top,
beside `seed` and `commands`, instead of under a `stage` key.
{% end %}

The rules' types derive `JsonSchema`, which describes their shape, under a `schema` feature that the
game's `tools` feature turns on, so the game you ship builds no schema. A type of your own that the
stage holds needs the same line, `#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]`.

## A clip, and two values side by side

A picture of one frame shows a look; a feel needs the game moving. `cargo shuyi clip` plays the game
the way `run` does, with no window, and writes the frames of a stretch of the run as a GIF:

```bash
cargo shuyi clip jump.gif --script "Enter Space" --frames 60 --stride 2 --scale 2
```

That plays the keys, then 60 frames more, and keeps every second frame. `--from` and `--to` pick the
stretch by frame number, as `run` counts frames. A run with no window plays the same way each time, so
the same command writes the same bytes, and its answer says them as a `digest` you can compare. It paints
at most 120 frames unless `--max-frames` says otherwise (600 at most), and refuses a GIF bigger than
`--max-bytes`.

`cargo shuyi compare` answers the question a tuning change asks: which feels better? It plays the same
run twice, one value in one of your data files set two ways, and puts the two clips side by side:

```bash
cargo shuyi compare --file tuning.ron --field first_period --a 8 --b 6 --script "Enter" --frames 120
```

The file keeps its comments and layout; only that value changes, and only for the comparison, never on
disk. The answer lists the numbers of the scene's data at the end of each run, those that differ first,
so you can see the change in numbers as well as in pictures. The same value on both sides gives two
identical halves. A game on the short path has it through `BasicTools`; a game with its own
`GameTools` writes `session_edited` for it.

## Changing a data file

Once a value is chosen, `cargo shuyi patch` writes it, the way every tool changes a game's data
files: an agent, the editor, an upgrade. Its edits are **JSON Patch** ops (RFC 6902): `replace`, `add`,
`remove` and `move`, each at a JSON Pointer into the RON file, its value RON text. First ask for the
file's hash, its `base`, with no ops; nothing is written:

```bash
cargo shuyi patch tuning.ron --json
cargo shuyi patch tuning.ron --base 9b2e3c4d5f6a7b8c --ops '[{"op": "replace", "path": "/first_period", "value": "6"}]'
```

The file keeps its comments and layout. The patch is refused, with nothing written, if the file
changed since its hash was read (`SH3021`: read it again and redo the edit), and if the new text no
longer reads as a kind that read the old one: a palette whose color became `"blue"` answers the
palette's error and its line. The answer's `inverse` is the undo, a patch of its own: send it with
`base` set to the answer's `hash`, and the file is back.

```bash
cargo shuyi patch tuning.ron --base <the answer's hash> --ops '[{"op": "replace", "path": "/first_period", "value": "8"}]'
```

`--dry-run` writes nothing and prints the new text.

A map or a dialogue file isn't RON, so its ops edit the value the game reads from it, printed as
RON: `--print` answers that value as `value`. A map's piece is at its tile written as a struct, and
moving it rewrites only the map's `features` line, its comments kept:

```bash
cargo shuyi patch files/stage.map --print --ops '[{"op": "move", "from": "/features/(x:1,y:8)", "path": "/features/(x:2,y:8)"}]'
```

A game's maps are edited so once its tools add their kind with `Importers::map_kind`, as the
templates do.

## The MCP server

**MCP**, the Model Context Protocol, is a common way for an agent to call tools. `shuyi mcp` serves the
contract over MCP: each operation is a tool. Set it up once in the game's folder, and commit what it
writes:

```bash
cargo shuyi mcp install
cargo shuyi mcp --ready
```

`install` shows what it would write for each agent it finds (Claude Code's `.mcp.json` always;
Cursor's, VS Code's and Gemini CLI's when found) and asks first; `--dry-run` writes nothing.
`--ready` builds the server and the game's tool program, so the first call waits for no build.
The server speaks both MCP generations: 2026-07-28 to a client that asks for it (Claude Code v2),
and the older one, started by `initialize`, to others (Codex, older Claude Code).
On 2026-07-28, to a client with MCP tasks, the long tools (`start`, `playtest`, `autobalance`,
`bake`, `export`) answer a task the agent polls and can stop, so a cold build doesn't outlast the
client's timeout; without tasks, the call waits. A stopped task ends the game's tool program and
what it started, but what it wrote may stay: `check` or the files say. A working task's status says
its step and time (`building: 212 units done, 3m10s`), and a call with a `progressToken` hears each
step, with or without tasks. A fresh worktree's first `start` builds for minutes, later ones in
seconds: `build_seconds` and `cold_build` say which, and `server_seconds` how long another
worktree's server, still starting, took. `playtest` and `autobalance` take `time`, a limit in
seconds, and report their wall time and seconds per try.

The server keeps one game running headless between calls, a **session**, so an agent can press a key,
look, and press another, as you would:

| Tool | Does |
| ---- | ---- |
| `start` | builds the game's tool program and starts the game, with its start options |
| `step` | plays a script of keys, buttons, actions by name and waits, then idle frames, and answers as `run` does |
| `scene` | the scene on screen now, and the log; with `path`, one value of its data, with `shape`, its data's shape |
| `frame_png` | a picture of the frame now |
| `events` | what happened since the start, the sounds, and the sounds the game made at run time |
| `perf` | the frames' times and memory |
| `reset` | starts the game again as `start` did |
| `stop` | stops it |

Call `start` again after changing the game's code. With `link`, `start` attaches to a debug build in
its window instead, and `frame_png` gives that window's picture.

An agent pays for every word it reads, so it steps with `answer: "new"`: each answer then holds
only what happened since the last one: the events, sounds and log lines after it, and the scene and
the frame only when they changed (`scene_unchanged` and `frame_unchanged` say when they didn't).
A scene changed on its screen comes as `scene_patch` (RFC 6902), applied in order to the data held.
Every answer says `run`, which goes up at each `start` and `reset`, `frames`, and `unframed`, which
goes up at each `step` that turned debug channels on (no frame passes) or stopped at a step that
can't play; a `step` with `expect: { "run": 2, "frame": 14, "unframed": 0 }` from the answer the
agent planned on plays nothing if the game has moved since, and answers `SH0009`. A `step` that
stopped part way answers `SH0001` with what the steps before it played. To wait for the game, not guess a `wait`, a `step` runs
`until` a value of the scene: `"until": { "path": "/hero/landed", "equals": true }, "max_frames":
600` runs whole frames after the script until the scene's data there equals the value, and its
answer's `until` says whether it was `met` and on which `frame`; the same call stops on the same
frame each time. Every answer counts `new_problems`, the log's new warnings
and errors since the last answer that read it, naming the first in its limits.

The server tells the agent to call `docs` before it guesses a name.

It also serves what `docs` finds, to read whole, at the engine version the game builds with. Each
skill of the pack is served as a skill to a client that speaks MCP's skills extension: Claude Code
lists `shuyi-input` as `shuyi:shuyi-input`, and loads it when the work needs it. Each page of this
book is a **resource**, read by its URI: `shuyi://learn/book/actions.md` is the chapter on actions,
as its Markdown twin reads, and with `#<anchor>` one section of it. A direction guide (`shuyi://guides/isometric.md`) and a skill's files
are resources too (`skill://shuyi-input/SKILL.md`), and so is each schema of the answers
(`shuyi://schema/run.output`).

The tool list costs the agent too: its client reads every tool's description and schemas before the
first call. So each tool says what it does to the world, in MCP's
`annotations`: `readOnlyHint` for the tools that only read (`docs`, `check`, `scene`, ...),
`destructiveHint` for those that may lose something (`export` replaces its folder, `start`, `reset`
and `stop` end the running game, `autobalance` writes over a stage, `clip`, `bake` and `sfx` write
over a file of the same name), and a `title`; a client uses them to know which calls to ask you
about. A path a tool writes stays inside its folder: through the server, `out: "../x.gif"` or an
absolute path is refused, and nothing is written. The answers' schemas leave out each field's words: `cargo shuyi schema session.step.output` prints them. A test holds the list
under a budget that only falls. And when an agent needs only some tools, list only
those groups:

```bash
cargo shuyi mcp install --tools play,look
```

The groups are `play` (the session's tools and `attach`), `look` (`docs`, `explain`, `modules`,
`check`, `lint`, `changes`), `make` (`new`, `add`, `import`, `patch`, `sfx`, `voice`, `bake`), `test` (`run`, `replay`,
`clip`, `compare`, `crash`, `verify`, `playtest`, `autobalance`) and `ship` (`export`, `doctor`); all of them
without the flag, or those `SHUYI_MCP_TOOLS` names. A tool left out is refused, naming its group.

Before it makes a game, an agent asks its person what the game is. `cargo shuyi new <dir> --questions
--json`, or the `new` tool with `questions`, makes nothing and lists the wizard's questions for the
answers given so far: each with its `id`, who asks it, its answers with their status (`ready`,
`planned`, `parked`) and tickets, its `default`, its `flag`, and why it is `skipped` if it isn't asked.
The agent asks each one, lists again as the answers change what is asked, then calls `new` with them.

Without `--template`, the flags pick the parts: `--perspective top-down-grid`, `--targets
desktop,web`, `--id io.github.<you>.moon-garden`, the game's unique id, and `--storage`, the name
of the folder your players' saves are kept in (the id without). An answer that isn't built yet is
refused, with the tickets that build it, and in a terminal it is shown greyed under its list.
`--examples` keeps the engine skills' worked examples (`bots.rs`, `playtest.ron`…) for you and your
agent to read, and `--no-examples` leaves only the skills; the game runs the same either way. At
the end, `shuyi new` prints the one command that makes the same game again with nothing asked, and
keeps the answers in `shuyi.ron` under `created_with`.

## Which prelude to import

A name an agent guesses is likeliest found through a prelude, one per domain:

| Code | Import |
| --- | --- |
| A screen, a game's start | `use shuyi::prelude::*;` (the short path's names and `run_game`) |
| A screen that shows a map | `use shuyi::prelude::grid::*;` (the camera, cursor, skins and scene, `GridMap`) |
| A screen that writes words | `use shuyi::prelude::text::*;` (styled text, the font, the languages) |
| Sound | `use shuyi::prelude::audio::*;` (the audio manifest and its cues) |
| A game's tests | `use shuyi::prelude::test::*;` (the `Harness`, the playtest's checks) |
| The rules crate | `use shuyi_core::prelude::*;` (the RNG, `TurnRules`, `TickSim`, `Pos`, the bots), or `shuyi::core::prelude` from the game's crate |
| The tool program and its tests | `use shuyi_cli::prelude::*;` (`GameTools`, `BasicTools`, the contract's operations) |

The template, the examples, the book's snippets and the skills' worked examples import through these
alone, but for a few modules named by their path for one job: dialogue (`shuyi::ui::dialogue`),
cinematics, menus, settings, storage and the debug menu. `tools/imports.ron` in the engine's repository
lists each with why, and `cargo xtask check-imports` holds that code to it. The rules' `Grid` (the
board) and the grid kit's (the screen's layout) share a name: a file that globs both preludes names
one by its path.

## The API as text

Beside each crate's API docs is its API as plain text, a file an agent reads or searches whole:
`api/shuyi_ui.txt` beside `api/shuyi_ui/`, and so for every crate, each linked from `llms.txt`. Each
line is one public item, its signature, then its first doc sentence and the names other engines use
for it:

```text
pub fn shuyi_ui::frame::glyph_buffer::GlyphBuffer::add_sprite(&mut self, shuyi_ui::frame::glyph_buffer::Sprite) // Draws a sprite, part of an image, at a pixel rectangle: … // aliases: draw_sprite, draw_texture, draw_image, spr
```

Those names are the items' doc aliases, so the API docs' search finds them too: search for
`draw_sprite`, `is_key_down`, `just_pressed`, `TileMap`, `Vec2` or `Timer`, and it shows the item Shuyi
has for it. Appendix A, [*Coming from another engine*](@/learn/book/from-another-engine.md), is the same
words as a table.

## The skills

An agent that knows the tools still has to know what to do with them. The engine's **skill pack** teaches
an agent each kind of task on a game: starting one, a screen, input, a grid stage, dialogue, tests,
replays, bots, performance, shipping. Each skill says when to use it, its steps, the tools it calls, and
what to do on each problem code, and each has a worked example that the engine's CI runs on a new game, so
a skill that has gone wrong fails there first.

- `shuyi new` copies the skills into the game's `.claude/skills/`, `shuyi add <module>` a module's, and
  `cargo shuyi skills` brings them up to a newer engine (CI checks them).
- As a Claude Code plugin: the engine's repository is a plugin marketplace
  (`.claude-plugin/marketplace.json`), whose plugin is its `skills/` folder:

  ```text
  /plugin marketplace add ibasho-corp/shuyi-engine
  /plugin install shuyi@shuyi-engine
  ```

- With another agent: each skill is a folder with its `SKILL.md`, in the repository's
  [`skills/`](https://github.com/ibasho-corp/shuyi-engine/tree/main/skills), the layout the common skill
  installers read. Copy the folders into your agent's skills folder.

A game's own `AGENTS.md` holds the rules a game on the engine keeps (this book's chapters 2, 4 and 5, in
short), for any agent that reads it, and stays short, as an agent loads it whole every session: the checks
to run before a push (the game's CI runs the full list on every pull request), which skill holds each task,
and the questions only you answer, such as whether to push a release's tag. When the engine itself seems
wrong (a skill naming a command that doesn't exist, a tool failing with no problem code), the agent stops
after one try, writes what it ran and saw in `engine-notes.md`, and tells you: reporting it to the engine
is your call. It also links the engine's rules and docs, those of the engine the game
builds with: for a game on a release, that version's `llms-full.txt`; for a game on `main`, the site's `llms.txt` and `llms-full.txt`; for a game on a commit
(`--engine-rev`), this book's Markdown at that commit; for a game on a checkout (`--engine-path`), the same
files in that folder.

## Problem codes

Every error the tools give has a stable code: `SH` and four digits, whose first says its class. An agent
branches on the code, never on the message, as a message's words may improve over time and the code won't
change. It's handy for you too: `cargo shuyi explain` lists every code, and `cargo shuyi explain SH2003`
prints one code's page, what it means and how to fix it. The same pages are on this site, in [the problem
codes](@/learn/errors/_index.md).

```text
check: error[SH1002]: shuyi.ron names no game tool program (`game`), and check runs the game
  help: fix shuyi.ron as the message says, then run the same command again
  see: shuyi explain SH1002
```

## When it goes wrong

**A command the tools don't know.** It says so with a code, then lists every command, so this is also
the way to find one:

```text
cargo shuyi: error[SH0001]: unknown command: walk
  see: shuyi explain SH0001
```

**A setup to fix.** The `SH1002` above is what you get from a folder whose project can't run the game.
Its exit code is 3: nothing is wrong with your game, and the tools couldn't get as far as looking at it.
Check that you are in the game's folder, then run `cargo shuyi doctor`, which lists what your machine has
and how to get what it lacks:

```text
doctor: host x86_64-pc-windows-gnu
  ok   rust: rustc 1.99.1 (58cf8f9c3 2026-10-13)
  ok   cargo: cargo 1.99.1 (5f94df478 2026-08-27)
```

**A session showing old code.** The server runs the game as it was at `start`, so after changing code the
answers are of the old game. Call `start` again.

**An `ok` that didn't look at everything.** Read `limits`. `lint` on a game with no rules crate says so:

```text
lint: OK
limits:
  - the rules crate's fence wasn't checked: shuyi.ron names no rules package (`rules`)
```

## Check yourself

{% check() %}
A command run with `--json` exits with code 3. What does that say?

- [x] There is a setup to fix: the tools couldn't get as far as looking at the game. — Check that you are in the game's folder, then run `cargo shuyi doctor` ([when it goes wrong](#when-it-goes-wrong)).
- [ ] It ran and found something wrong in the game. — That is exit code 1, and code 0 is `ok` ([the tool contract](#the-tool-contract)).
- [ ] The command was written wrong. — A wrong command is exit code 2 ([the tool contract](#the-tool-contract)).
{% end %}

{% check() %}
An agent's call gives an error. What should the agent branch on?

- [ ] The words of the message. — A message's words may improve over time, so a program that matches them would break ([problem codes](#problem-codes)).
- [x] The problem code, such as `SH1002`. — Every error has a stable code, and the code won't change ([problem codes](#problem-codes)).
- [ ] Whether `limits` is empty. — `limits` says what an answer couldn't determine, not what went wrong, and an `ok` answer can have them too ([the tool contract](#the-tool-contract)).
{% end %}

{% check() %}
An agent changed the game's code, but the MCP session still plays the old game. What brings in the new code?

- [ ] Calling `reset`. — `reset` starts the game again as `start` did, from the same build ([the MCP server](#the-mcp-server)).
- [ ] Calling `step` with no keys, so that frames run. — `step` plays the game the session already has ([the MCP server](#the-mcp-server)).
- [x] Calling `start` again. — `start` builds the game's tool program, and the session runs the game as it was at `start` ([when it goes wrong](#when-it-goes-wrong)).
{% end %}
