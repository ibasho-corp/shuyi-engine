+++
title = "Glossary"
description = "Every word the book uses, in one place, with a link to where it was explained."
weight = 220
aliases = ["learn/tutorial/glossary/"]

[extra]
part = "appendices"
appendix = "C"
+++

Every word the book teaches, with the pages that explain it: the project's step that
first uses it, and the chapter that says more. If a word in the engine's
[API docs](@/learn/_index.md) stops you, look here. *New to* says which newcomer
needs the word: a reader new to programming, to making games, to Rust or to Shuyi,
as the notes in the pages say.

## Making games

| Word | New to | What it means | Where |
| ---- | ------ | ------------- | ----- |
| Frame | Making games | One trip round the game's loop: read the input, update, draw. About 60 a second | [Before you start](@/learn/book/before-you-start.md#what-a-game-is-to-a-computer), [chapter 2](@/learn/book/frame-and-skins.md#the-frame) |
| Game engine | Making games | The code most games need, written once, so a game holds only what is its own | [Before you start](@/learn/book/before-you-start.md#what-an-engine-is) |
| Update, draw | Making games | The game loop's two jobs: what changes, and what it looks like now | [Step 1](@/learn/book/box-pusher/01-new.md#the-screen-s-jobs), [chapter 6](@/learn/book/games-and-screens.md#a-screen) |
| Tile | Making games | One square of a level | [Step 2](@/learn/book/box-pusher/02-board.md#the-level-s-file) |
| State | Making games | Everything that's true right now and could change | [Step 2](@/learn/book/box-pusher/02-board.md#what-can-change-rules-rs), [chapter 5](@/learn/book/rules-as-commands.md#the-state-and-its-commands) |
| Command | Making games | Plain data saying what a player asks for. The one way the state changes | [Step 3](@/learn/book/box-pusher/03-walk.md#the-big-idea-commands), [chapter 5](@/learn/book/rules-as-commands.md#the-state-and-its-commands) |
| Determinism, deterministic | Making games | The same state and command always give the same result, on every computer | [Step 5](@/learn/book/box-pusher/05-undo.md#history), [chapter 5](@/learn/book/rules-as-commands.md#determinism-and-the-hash) |
| Seed | Making games | The number a game's luck starts from: the same seed gives the same luck | [Chapter 5](@/learn/book/rules-as-commands.md#turnrules) |
| Stream | Making games | One named run of the seed's luck, one per purpose, so a draw for one never changes another | [Chapter 5](@/learn/book/rules-as-commands.md#luck) |
| Story variable | Making games | A value a dialogue scene declares, sets and tests (`@var`, `@set`, `@if`), kept in the game's save so later scenes remember | [Chapter 6](@/learn/book/games-and-screens.md#a-preview-for-your-writer) |
| HUD | Making games | What a game shows over its play: health, coins, what a key does (a heads-up display) | [Chapter 6](@/learn/book/games-and-screens.md#the-engine-s-own-screens-and-widgets) |
| Event sequence | Making games | Steps the rules run one at a time, where a step may wait (for an actor to arrive, a scene to end, some turns), kept in the state so it saves and replays | [Chapter 5](@/learn/book/rules-as-commands.md#scenes-that-wait) |
| Quest | Making games | Objectives whose state comes from the story's variables: it starts, is done or fails as tests over them say, and the quest log reports each change once | [Chapter 5](@/learn/book/rules-as-commands.md#quests-over-the-story) |
| Outcome | Making games | How a game ends: a question asked of the state | [Step 4](@/learn/book/box-pusher/04-push.md#winning), [chapter 5](@/learn/book/rules-as-commands.md#turnrules) |
| Tween, ease curve | Making games | A value moving from one place to another over time; how fast it goes on the way | [Chapter 2](@/learn/book/frame-and-skins.md#things-that-move) |
| Pixel | Making games | One dot of a picture | [Chapter 2](@/learn/book/frame-and-skins.md#a-picture-the-skin-paints) |
| Sort key, band | Making games | Where a picture is drawn among the others of its layer: its band (`GROUND`, `UNITS`, `EFFECTS`, `UI`, or one of the game's own between them), then the row of its foot, then a tie-break; lower is behind | [Chapter 2](@/learn/book/frame-and-skins.md#what-is-drawn-in-front) |
| Sprite atlas | Making games | Many small pictures packed onto a few big ones, its pages, so the graphics card holds one picture for many sprites | [Chapter 2](@/learn/book/frame-and-skins.md#a-picture-the-skin-paints) |
| Text run, proportional font | Making games | A string drawn anywhere in pixels, its letters each their own width (a proportional font's), with an outline or a shadow if wanted | [Chapter 2](@/learn/book/frame-and-skins.md#text-off-the-grid), [chapter 3](@/learn/book/assets-and-formats.md) |
| Nine slices | Making games | A picture cut into its four corners, four edges and middle, so it frames a rectangle of any size: the corners kept, the edges and middle stretched or repeated | [Chapter 2](@/learn/book/frame-and-skins.md#the-frame) |
| Sound effect | Making games | A sound written as a few numbers in a `.sfx.ron` file: a wave, a pitch, how loud | [Step 8](@/learn/book/box-pusher/08-polish.md#sounds), [chapter 3](@/learn/book/assets-and-formats.md) |
| Dither | Making games | Turn colors into patterns of black and white dots | [Chapter 3](@/learn/book/assets-and-formats.md#a-target-s-own-files) |
| Bot | Making games | A player made of code | [Step 9](@/learn/book/box-pusher/09-test.md#a-bot), [chapter 8](@/learn/book/testing.md#bots) |
| Pilot | Making games | A bot for a game that steps in time: it gives one player's input every step | [Chapter 8](@/learn/book/testing.md#bots) |
| Dead end | Making games | A place the game hasn't ended from which the level can no longer be won, like a box pushed into a corner | [Chapter 8](@/learn/book/testing.md#proving-a-level-has-no-dead-end) |
| Test | Programming | A small program that plays part of your game and checks what happened | [Step 1](@/learn/book/box-pusher/01-new.md#run-it), [chapter 8](@/learn/book/testing.md) |
| Record, replay | Making games | A level and its commands, and playing it again | [Step 9](@/learn/book/box-pusher/09-test.md#a-replay), [chapter 8](@/learn/book/testing.md#records-and-replays) |
| Fixed point, fixed-point | Programming | A number with a fraction kept as a whole number underneath (an `Fx` counts in steps of 1/256 of a pixel), so every computer adds and multiplies it the same | [Chapter 5](@/learn/book/rules-as-commands.md#positions-and-angles) |
| Hash | Programming | A short number worked out from a whole value, which changes if any of it does | [Step 9](@/learn/book/box-pusher/09-test.md#a-replay), [chapter 5](@/learn/book/rules-as-commands.md#determinism-and-the-hash) |
| Property test, property | Programming | Something that should hold for any input, tried on hundreds of random ones | [Chapter 8](@/learn/book/testing.md#the-rules) |
| Flake | Programming | A test that passes one run and fails the next | [Chapter 8](@/learn/book/testing.md#the-rules) |
| Golden table | Programming | A record's hash at every step, kept beside the tests: the answers known to be right | [Chapter 8](@/learn/book/testing.md#golden-values) |
| Headless | Programming | Run with no window, as a test or a server does | [Chapter 1](@/learn/book/quick-start.md#try-it-with-nothing-installed) |
| Target | Making games | A kind of machine or place a game runs: desktop, web, a handheld | [Step 10](@/learn/book/box-pusher/10-ship.md), [chapter 9](@/learn/book/targets-and-export.md#the-targets-a-game-ships-on) |
| Export, exporting | Making games | Making the package a player downloads, for each of the game's targets | [Chapter 9](@/learn/book/targets-and-export.md#export) |
| Debug, release | Programming | A build made quickly, which checks a lot as it runs; one made slowly to run fast, for players | [Step 10](@/learn/book/box-pusher/10-ship.md#build-it), [appendix B](@/learn/book/fast-compiles.md) |
| Static site | Programming | Files that need nothing but a place to be served from, as a web build is | [Step 10](@/learn/book/box-pusher/10-ship.md#put-it-on-pages) |
| Draft | Making games | A release no player sees until you publish it | [Chapter 9](@/learn/book/targets-and-export.md#releasing) |
| Digest | Programming | A file's fingerprint, which changes if one byte of it does | [Chapter 9](@/learn/book/targets-and-export.md#before-the-reveal) |
| Closed build | Making games | A copy of the game given to one person before its release, marked as theirs | [Chapter 9](@/learn/book/targets-and-export.md#closed-builds) |
| Gate | Programming | A check that must pass before a change goes in | [Step 10](@/learn/book/box-pusher/10-ship.md#check-it), [chapter 1](@/learn/book/quick-start.md#run-it) |
| CI | Programming | A service that runs the gates on each change you push to GitHub | [Chapter 1](@/learn/book/quick-start.md#run-it) |

## Shuyi

| Word | New to | What it means | Where |
| ---- | ------ | ------------- | ----- |
| Screen | Shuyi | One thing the game shows: a title, a level, a menu. Implements `Screen` | [Step 1](@/learn/book/box-pusher/01-new.md#a-screen-title-rs), [chapter 6](@/learn/book/games-and-screens.md#a-screen) |
| Stack, push, pop | Shuyi | The screens, one on another. Only the top hears input; putting a screen on top; taking it off | [Step 1](@/learn/book/box-pusher/01-new.md#a-screen-title-rs), [chapter 6](@/learn/book/games-and-screens.md#the-stack) |
| `Transition` | Shuyi | What `update` answers: stay, push, pop, quit | [Step 1](@/learn/book/box-pusher/01-new.md#the-screen-s-jobs), [chapter 6](@/learn/book/games-and-screens.md#the-stack) |
| Result, `uncovered` | Shuyi | The value a screen hands the one below when it pops | [Step 6](@/learn/book/box-pusher/06-levels.md#a-result), [chapter 6](@/learn/book/games-and-screens.md#asking-the-screen-below) |
| `Ctx`, context | Shuyi | What a screen is given to reach everything: text, colors, saves, data | [Step 1](@/learn/book/box-pusher/01-new.md#what-it-shows), [chapter 6](@/learn/book/games-and-screens.md#the-context) |
| Stage | Shuyi | What the game is really about, which the title starts | [Step 2](@/learn/book/box-pusher/02-board.md#joining-it-up) |
| `BasicData`, `BasicGame`, short path | Shuyi | The short path: what the engine reads from your files, and your game | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) |
| Template | Shuyi | What `shuyi new` starts a game from: `blank` or `grid` | [Chapter 1](@/learn/book/quick-start.md#make-a-game) |
| Tool program | Shuyi | The game's `examples/tools.rs`, which the engine's tools run | [Step 1](@/learn/book/box-pusher/01-new.md#the-rest-of-the-files), [chapter 10](@/learn/book/tools-for-agents.md) |
| `Own` | Shuyi | The game's own part of its data | [Step 2](@/learn/book/box-pusher/02-board.md#joining-it-up), [chapter 6](@/learn/book/games-and-screens.md#when-a-game-outgrows-the-short-path) |
| View | Shuyi | What's on a screen, as plain data | [Step 1](@/learn/book/box-pusher/01-new.md#what-it-shows), [chapter 2](@/learn/book/frame-and-skins.md#the-view) |
| Skin | Shuyi | What decides how a view or scene looks | [Step 2](@/learn/book/box-pusher/02-board.md#the-skin), [chapter 2](@/learn/book/frame-and-skins.md#the-skin) |
| Console, glyph, cell, `GlyphBuffer`, glyph buffer | Shuyi | The frame's grid of characters; a character; one place in the grid; the whole grid, 48 by 24 | [Step 1](@/learn/book/box-pusher/01-new.md#the-screen-s-jobs), [chapter 2](@/learn/book/frame-and-skins.md#the-frame) |
| Panel, `PanelLook` | Shuyi | A box of cells with a title in its top border; how it looks: lines or a picture frame, and its colours | [Chapter 2](@/learn/book/frame-and-skins.md#the-frame) |
| Text key | Shuyi | A name for a line of words in `en.ron` | [Step 1](@/learn/book/box-pusher/01-new.md#the-words-en-ron), [chapter 6](@/learn/book/games-and-screens.md#text-by-key) |
| Palette | Shuyi | The game's colors, by name | [Step 1](@/learn/book/box-pusher/01-new.md#the-colors-palette-ron) |
| Debug view, channel, gizmo, role | Shuyi | What your logic works with, drawn over the running game; one thing it can show; a shape it draws; what a gizmo shows, which picks its color | [Chapter 2](@/learn/book/frame-and-skins.md#seeing-what-the-game-sees) |
| Picture set | Shuyi | A file of named pictures for one id: a person's faces, a card's front and back | [Chapter 2](@/learn/book/frame-and-skins.md#the-skin) |
| Parts, part set, key, kind | Shuyi | Pictures made of pieces drawn once in grey; the file of them; a grey that stands for something (skin, hair) and is painted in a colour rolled from a seed; a people or species, which says what its pictures roll | [Chapter 2](@/learn/book/frame-and-skins.md#a-picture-the-skin-paints) |
| Readout | Shuyi | A few lines about the top screen's state, drawn in a corner by the debug view | [Chapter 2](@/learn/book/frame-and-skins.md#stopping-on-the-frame-that-goes-wrong) |
| Widget | Shuyi | A piece of a screen the engine gives you, such as a menu | [Step 6](@/learn/book/box-pusher/06-levels.md#the-menu), [chapter 6](@/learn/book/games-and-screens.md#the-engine-s-own-screens-and-widgets) |
| Action | Shuyi | Something a player can ask for, like Confirm | [Step 1](@/learn/book/box-pusher/01-new.md#the-keys-keymap-ron), [chapter 4](@/learn/book/actions.md#reacting-to-an-action) |
| Keymap | Shuyi | The file saying which keys give which actions | [Step 1](@/learn/book/box-pusher/01-new.md#the-keys-keymap-ron), [chapter 4](@/learn/book/actions.md#the-keymap-file) |
| Chord, layout | Shuyi | A key with any keys held with it, such as `Shift+a`; one complete set of keys for a player to pick | [Chapter 4](@/learn/book/actions.md#the-keymap-file) |
| Button chord | Shuyi | Two controller buttons pressed together, with an action of their own, such as `East+West` | [Chapter 4](@/learn/book/actions.md#the-keymap-file) |
| Layer button | Shuyi | A controller button that, held, gives the buttons it is in a chord with the chord's action, and tapped alone does its own | [Chapter 4](@/learn/book/actions.md#the-keymap-file) |
| `UiAction`, `ActionSet` | Shuyi | The engine's six moves; the trait for a game's own actions | [Step 5](@/learn/book/box-pusher/05-undo.md#the-game-s-own-actions), [chapter 4](@/learn/book/actions.md#actions-of-a-game-s-own) |
| Pointer | Shuyi | The mouse or the finger that points at a screen, clicks and scrolls | [Chapter 4](@/learn/book/actions.md#the-mouse-and-taps) |
| Asset, bundle, embedded | Shuyi | A file the game reads; the game's files; built into its program | [Step 2](@/learn/book/box-pusher/02-board.md#reading-it-level-rs), [chapter 3](@/learn/book/assets-and-formats.md) |
| Kind, format, registry | Shuyi | What you want from a file; what reads it; what finds the format | [Step 2](@/learn/book/box-pusher/02-board.md#reading-it-level-rs), [chapter 3](@/learn/book/assets-and-formats.md#reading-it-through-the-registry) |
| Plugin | Shuyi | A format added to the registry, the engine's or your own | [Chapter 3](@/learn/book/assets-and-formats.md#a-format-of-your-own) |
| Message | Shuyi | A text that chooses its words by a number or a value | [Chapter 3](@/learn/book/assets-and-formats.md#when-a-file-is-wrong) |
| Layers, mod | Shuyi | A bundle read in order, each file from the first layer that has it; a change a player makes to a game, laid over it as a layer | [Chapter 3](@/learn/book/assets-and-formats.md#layers) |
| Pack, baked | Shuyi | The game's files in one indexed file, for fast loading; put there by `cargo shuyi bake` | [Chapter 3](@/learn/book/assets-and-formats.md#the-pack) |
| Folder | Shuyi | A group of the pack's assets, which a game can name to load first | [Chapter 3](@/learn/book/assets-and-formats.md#the-pack) |
| Grid kit, scene, camera | Shuyi | The engine's map painter; the plain data it paints; which part is in view | [Step 2](@/learn/book/box-pusher/02-board.md#the-skin), [chapter 2](@/learn/book/frame-and-skins.md#the-skin) |
| `TurnRules` | Shuyi | The trait of a turn game's rules: `check`, `apply`, `legal_commands`, `outcome` | [Step 3](@/learn/book/box-pusher/03-walk.md#the-rules), [chapter 5](@/learn/book/rules-as-commands.md#turnrules) |
| Arena | Shuyi | Where a real-time game keeps its things, each named by an id that never names another thing once it is removed | [Chapter 5](@/learn/book/rules-as-commands.md#many-things-at-once) |
| `History` | Shuyi | The first state and every command since | [Step 5](@/learn/book/box-pusher/05-undo.md#history), [chapter 5](@/learn/book/rules-as-commands.md#history-and-undo) |
| `Menu` | Shuyi | The engine's menu widget | [Step 6](@/learn/book/box-pusher/06-levels.md#the-menu), [chapter 6](@/learn/book/games-and-screens.md#the-engine-s-own-screens-and-widgets) |
| Storage | Shuyi | Where saves go, whatever the machine | [Step 7](@/learn/book/box-pusher/07-save.md#where-saves-go), [chapter 7](@/learn/book/saves-and-settings.md#storage) |
| Graphics tier | Shuyi | How much moving decoration a target can draw, `Full`, `Reduced` or `Minimal`, so a skin knows where to show a still instead | [Chapter 9](@/learn/book/targets-and-export.md#where-the-game-runs) |
| Profile | Shuyi | One player's saves and settings, kept apart from another's | [Chapter 7](@/learn/book/saves-and-settings.md#profiles) |
| `SaveFormat`, `SaveHeader` | Shuyi | A save's name and version; reading only that version | [Step 7](@/learn/book/box-pusher/07-save.md#what-is-kept), [chapter 7](@/learn/book/saves-and-settings.md#a-save) |
| `KeptSave` | Shuyi | One save of the game's own type, read and written in one call each, never written over when it couldn't be read | [Chapter 7](@/learn/book/saves-and-settings.md#a-save) |
| Save bundle | Shuyi | Several entries of the storage packed into one text file | [Chapter 7](@/learn/book/saves-and-settings.md#bundles) |
| Harness | Shuyi | Plays your game with no window, for tests | [Step 1](@/learn/book/box-pusher/01-new.md#a-test), [chapter 8](@/learn/book/testing.md#the-harness) |
| Cue | Shuyi | A sound's name in `files/audio.ron`, which says its file and how loud; the game plays a sound by it | [Step 8](@/learn/book/box-pusher/08-polish.md#sounds), [chapter 3](@/learn/book/assets-and-formats.md) |
| `GameTools` | Shuyi | What connects a game to the engine's tools | [Step 9](@/learn/book/box-pusher/09-test.md#the-game-s-own-tools), [chapter 10](@/learn/book/tools-for-agents.md#one-value-of-the-game) |
| Snapshot | Shuyi | A frame as text | [Step 9](@/learn/book/box-pusher/09-test.md#a-frame), [chapter 8](@/learn/book/testing.md#a-look) |
| Session | Shuyi | A game the tools start and play, a step at a time | [Chapter 10](@/learn/book/tools-for-agents.md#the-mcp-server) |
| Session record | Shuyi | Everything the platform gave the whole game, frame by frame, to play it again | [Chapter 8](@/learn/book/testing.md#recording-a-session) |
| Play guide | Shuyi | A game's `play.ron`: what it is, how it is won and lost, and its scenarios; `cargo shuyi verify --guide` prints it with the controls | [Chapter 8](@/learn/book/testing.md#the-game-s-scenarios) |
| Scenario, scenarios | Shuyi | A name, the steps a script plays and what must hold after them, which `cargo shuyi verify` plays in a fresh game and judges | [Chapter 8](@/learn/book/testing.md#the-game-s-scenarios) |
| Ship bar | Shuyi | What a finished game has (a title, pause, settings, a win and a loss, music, credits…), `play.ron`'s `ship:`, which `cargo shuyi verify --complete` checks part by part | [Chapter 8](@/learn/book/testing.md#when-is-it-finished) |
| Id | Shuyi | What says which game this is; its saves are kept under it | [Step 10](@/learn/book/box-pusher/10-ship.md#who-it-is), [chapter 9](@/learn/book/targets-and-export.md#who-the-game-is) |
| Platform backend | Shuyi | The part of the engine that talks to a machine's window, files and sound | [Chapter 9](@/learn/book/targets-and-export.md) |
| Reveal kit | Shuyi | What shows which art and clips are yours and when they existed, made before a game is first shown | [Chapter 9](@/learn/book/targets-and-export.md#before-the-reveal) |
| Tool contract, contract | Shuyi | The operations the engine's tools offer, the same from the command line and to an agent | [Chapter 10](@/learn/book/tools-for-agents.md#the-tool-contract) |
| Agent | Programming | An AI that writes code by reading your files and running commands | [Chapter 10](@/learn/book/tools-for-agents.md) |
| Resource | Programming | A document an MCP server lets an agent list and read by its address, such as a page of this book | [Chapter 10](@/learn/book/tools-for-agents.md#the-mcp-server) |
| Exit code | Programming | The number a program ends with, saying how it went | [Chapter 10](@/learn/book/tools-for-agents.md#the-tool-contract) |
| JSON Schema, JSON Pointer | Programming | A description of every key a JSON document may have; a path of keys to one value in it | [Chapter 10](@/learn/book/tools-for-agents.md#the-tool-contract) |
| JSON Patch | Programming | A list of edits to a document, each at a JSON Pointer: replace, add, remove or move a value | [Chapter 10](@/learn/book/tools-for-agents.md#changing-a-data-file) |
| MCP | Shuyi | The way an agent calls the tools of the contract | [Chapter 10](@/learn/book/tools-for-agents.md#the-mcp-server) |
| Skill pack | Shuyi | The engine's instructions for a coding agent, shipped with each game | [Chapter 10](@/learn/book/tools-for-agents.md#the-skills) |
| Problem code | Shuyi | A stable code on every error the tools give, such as `SH0001`, with a page saying how to fix it | [Chapter 3](@/learn/book/assets-and-formats.md#when-a-file-is-wrong), [chapter 10](@/learn/book/tools-for-agents.md#problem-codes) |

## Rust

| Word | New to | What it means | Where |
| ---- | ------ | ------------- | ----- |
| Program, source code | Programming | Instructions a computer follows; the text they're written in, which you edit | [Before you start](@/learn/book/before-you-start.md#what-you-are-about-to-do) |
| Rust | Programming | The language Shuyi and its games are written in | [Before you start](@/learn/book/before-you-start.md#what-you-are-about-to-do), [chapter 1](@/learn/book/quick-start.md#install-rust) |
| Terminal | Programming | A window where you type commands | [Before you start](@/learn/book/before-you-start.md#what-a-terminal-is) |
| rust-analyzer | Rust | What shows Rust's complaints in your editor as you type | [Before you start](@/learn/book/before-you-start.md#a-text-editor) |
| Compiler, compiling, Cargo | Programming, Rust | What turns code into a program; doing it; the tool that runs it for you | [Before you start](@/learn/book/before-you-start.md#what-you-are-about-to-do), [chapter 1](@/learn/book/quick-start.md#install-rust) |
| Container | Programming | A computer of its own inside another, such as the one a Codespace gives you | [Chapter 1](@/learn/book/quick-start.md#try-it-with-nothing-installed) |
| Commit, repository | Programming | One saved version of a project's code; its folder with the history of every change | [Chapter 1](@/learn/book/quick-start.md#make-a-game), [chapter 9](@/learn/book/targets-and-export.md#on-github) |
| Data, code | Programming | What a program reads and keeps, such as a level or the game's text; the instructions that work on it | [Step 2](@/learn/book/box-pusher/02-board.md#the-level-s-file) |
| Crate, workspace, dependency | Rust | A package of code; crates built together; code yours is built on | [Step 1](@/learn/book/box-pusher/01-new.md#the-folder-from-the-outside-in) |
| RON | Rust | A simple text format for data, which the game's files are written in | [Step 1](@/learn/book/box-pusher/01-new.md#the-game-s-data-three-files-to-play-with) |
| Reverse-DNS | Programming | A web address backwards, `com.example.moon-garden`: a name no one else has | [Step 1](@/learn/book/box-pusher/01-new.md#the-rest-of-the-files), [chapter 9](@/learn/book/targets-and-export.md#who-the-game-is) |
| Comment | Programming | A note for people in the code, after `//`, which the computer ignores | [Step 1](@/learn/book/box-pusher/01-new.md#the-game-s-data-three-files-to-play-with) |
| Function, `fn`, call, return | Rust | A named list of instructions; running it; what it gives back. The last value with no `;` | [Step 1](@/learn/book/box-pusher/01-new.md#your-first-rust-main-rs) |
| `use`, `::` | Rust | A shortcut to a name; walking down modules | [Step 1](@/learn/book/box-pusher/01-new.md#your-first-rust-main-rs) |
| Module, `mod`, `pub`, public | Rust | A file that is part of the program; making it so; letting others use it | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs), [chapter 6](@/learn/book/games-and-screens.md#modules) |
| Type | Rust | What kind of thing a value is | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) |
| Variable, `let`, `let mut` | Rust | A name for a value; one that may change | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) |
| Macro | Rust | Code ending in `!`, that writes code while compiling | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) |
| Generics | Rust | The `<...>` blanks in a type, to fill in | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) |
| Closure | Rust | A small nameless function, `\|x\| { ... }` | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs) |
| `Box`, `dyn` | Rust | A value in a box; "some type with this trait" | [Step 2](@/learn/book/box-pusher/02-board.md#joining-it-up) |
| `struct`, `derive` | Rust | Named values grouped in one; standard abilities written for you | [Step 1](@/learn/book/box-pusher/01-new.md#what-it-shows) |
| `Option`, `Some`, `None` | Rust | Maybe a value | [Step 1](@/learn/book/box-pusher/01-new.md#what-it-shows) |
| Borrowed, `&`, `&mut` | Rust | Lent for a while, not owned; to look at; to change | [Step 1](@/learn/book/box-pusher/01-new.md#what-it-shows) |
| `impl` | Rust | Adding functions to a type | [Step 1](@/learn/book/box-pusher/01-new.md#what-it-shows) |
| Trait | Rust | A list of functions a type promises to have | [Step 1](@/learn/book/box-pusher/01-new.md#the-screen-s-jobs), [chapter 6](@/learn/book/games-and-screens.md#a-screen) |
| `enum` | Rust | One of a fixed list of possibilities | [Step 1](@/learn/book/box-pusher/01-new.md#the-screen-s-jobs), [chapter 6](@/learn/book/games-and-screens.md#the-stack) |
| `if let` | Rust | Open an `Option` or an enum, if it matches | [Step 1](@/learn/book/box-pusher/01-new.md#the-screen-s-jobs) |
| `const`, tuple struct, array | Rust | A fixed value; a struct with unnamed fields; a list of fixed length | [Step 2](@/learn/book/box-pusher/02-board.md#reading-it-level-rs) |
| `?` | Rust | If this is a `None` or an `Err`, return it now | [Step 2](@/learn/book/box-pusher/02-board.md#reading-it-level-rs) |
| `Result`, `Ok`, `Err` | Rust | A value, or what went wrong | [Step 2](@/learn/book/box-pusher/02-board.md#reading-it-level-rs) |
| `match`, `for`, loop, `Self` | Rust | Handle every possibility; a loop; code run once for each item; the type this `impl` is for | [Step 2](@/learn/book/box-pusher/02-board.md#what-can-change-rules-rs) |
| Set, `BTreeSet` | Rust | Values with none twice; a set that always keeps the same order | [Step 2](@/learn/book/box-pusher/02-board.md#what-can-change-rules-rs) |
| serde | Rust | The library that turns a value into text, such as RON or JSON, and back | [Step 2](@/learn/book/box-pusher/02-board.md#getting-ready-serde) |
| Float | Programming | A number with a fractional part. Never in rules | [Step 2](@/learn/book/box-pusher/02-board.md#the-skin), [chapter 5](@/learn/book/rules-as-commands.md#turnrules) |
| Lifetime | Rust | The `'a`: how long a borrow lasts | [Step 2](@/learn/book/box-pusher/02-board.md#the-pieces) |
| Panic | Rust | Stop the program: for what can't happen | [Step 2](@/learn/book/box-pusher/02-board.md#the-screen), [chapter 6](@/learn/book/games-and-screens.md#when-it-goes-wrong) |
| Global | Programming | A value anyone can reach from anywhere. A Shuyi screen is handed its context instead | [Chapter 6](@/learn/book/games-and-screens.md#the-context) |
| Iterator chain, chaining | Rust | Calling one thing after another with `.`, as in `.map(...).filter(...).collect()` | [Step 1](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs), [step 3](@/learn/book/box-pusher/03-walk.md#the-rules) |
| `*`, `_` | Rust | The value a reference points to; "anything else" | [Step 3](@/learn/book/box-pusher/03-walk.md#the-rules) |
| Ownership, `clone` | Rust | Each value has one owner; a copy | [Step 5](@/learn/book/box-pusher/05-undo.md#history) |
| Range, `Vec`, vector, indexing | Rust | `0..n`; a list that can grow; `list[2]` | [Step 6](@/learn/book/box-pusher/06-levels.md#the-list), [chapter 2](@/learn/book/frame-and-skins.md#the-skin) |
| Match guard, guard | Rust | An arm with `if` | [Step 6](@/learn/book/box-pusher/06-levels.md#a-result), [chapter 6](@/learn/book/games-and-screens.md#asking-the-screen-below) |
| `let ... else`, let-else | Rust | This must match, or else do this | [Step 8](@/learn/book/box-pusher/08-polish.md#sounds), [chapter 7](@/learn/book/saves-and-settings.md#files-the-player-keeps) |
| Tuple | Rust | Values side by side, `("n", 1)` | [Step 8](@/learn/book/box-pusher/08-polish.md#a-moves-counter), [chapter 2](@/learn/book/frame-and-skins.md#the-skin) |
| JSON | Programming | The most common format for programs to exchange data | [Step 9](@/learn/book/box-pusher/09-test.md#the-scene-what-a-program-can-read), [chapter 10](@/learn/book/tools-for-agents.md#one-value-of-the-game) |
| Feature, `#[cfg]` | Rust | An optional part of a crate; including code only if it's on | [Step 9](@/learn/book/box-pusher/09-test.md#the-game-s-own-tools), [chapter 6](@/learn/book/games-and-screens.md#modules) |
| Build script | Rust | A program Cargo runs before it builds a crate | [Chapter 9](@/learn/book/targets-and-export.md#the-web-build) |
| Semver | Programming | A version's three numbers, like `1.4.2`, that say how big a change was | [Chapter 9](@/learn/book/targets-and-export.md#who-the-game-is) |
| Linker, linking, clean build, rebuild | Programming | What joins compiled code into a program; joining it; building from nothing; building again after a change | [Chapter 1](@/learn/book/quick-start.md#when-it-goes-wrong), [appendix B](@/learn/book/fast-compiles.md) |
| Debug info | Rust | What a build keeps so a debugger can name your code's lines | [Appendix B](@/learn/book/fast-compiles.md#the-setup) |
| Nightly | Rust | The Rust built each night, with features not yet finished | [Appendix B](@/learn/book/fast-compiles.md#on-a-nightly-toolchain) |
