# Shuyi Engine

An open-source 2D game engine in Rust, built so that you **and your coding agent** can
make, run, see, test and replay a game without a window and without guessing.

> **Status: early, not yet released.** The crates on crates.io hold the names until the first
> release ([roadmap](docs/ROADMAP.md)). What 0.1 promises a game: a minor release (0.1 to 0.2) may
> break it, and `shuyi changes` lists a migration entry for each break. The sound and window
> backends change inside the engine, without a change to your game's code. The engine builds on
> Rust 1.98 or later. Fixes go to the latest release only. The rules are in the
> [version policy](docs/adr/0254-version-policy.md).

![Hello, Grid, the first example: a piece walks a 12 by 10 grid to its goal while a foe steps toward it](examples/hello-grid/preview.png)

A whole game, as `shuyi new` makes one:

<!-- snippet: src/quick_start.rs#readme -->
```rust
/// The game: who it is, its files, how its own part is read from them,
/// its first screen, every screen it can show, and the engine's modules
/// its features turn on.
pub fn game() -> BasicGame<UiAction, Plan> {
    // check-text: not player text, a folder
    let files = Layer::dir("files", FILES);
    BasicGame::with_own(APP, files, read_plan, |_| Box::new(Title))
        .screens(every_screen)
        .modules(|_| shuyi::enabled_modules())
}

/// The game's binary: the engine's macroquad backend runs it in a window.
pub fn main() {
    run_game(game());
}
```

Install the tools, the program `shuyi`, then Rust and a C linker; make a game; run it:

```bash
curl -fsSL https://shuyi.dev/install.sh | sh
shuyi setup --yes
shuyi new moon-garden --template blank
cd moon-garden && cargo run
```

On Windows, the first line is PowerShell's:

```powershell
irm https://shuyi.dev/install.ps1 | iex
```

For best results, use Shuyi Crew and Shuyi Studio beside the engine. Shuyi Crew runs many coding agents on
one game at once, and Shuyi Studio makes Claude Code one pane for that work. Each is its own install, and no
game needs them:

```bash
cargo install shuyi-crew --locked
claude plugin install shuyi-studio --marketplace ibasho-corp/shuyi-crew
```

Both live in [their own repository](https://github.com/ibasho-corp/shuyi-crew).

**For a coding agent.** Install, then make the game and check it:

```bash
curl -fsSL https://shuyi.dev/install.sh | sh
```

1. `shuyi setup --yes`, then `shuyi new <folder> --template blank` (one screen), or `--template grid` (a turn-based grid game).
2. Read the new game's `AGENTS.md` and `.claude/skills/shuyi-new-game/SKILL.md` before writing code.
3. `cargo shuyi docs <words>` before guessing a type's or a function's name.
4. `cargo shuyi check`, `cargo test` and `cargo shuyi run --act Confirm --frames 30` to see it work.

**Learn more:** [the quick start](https://shuyi.dev/learn/book/quick-start/), [the book](https://shuyi.dev/learn/book/),
[the how-to pages](https://shuyi.dev/learn/how-to/), [the API docs](https://shuyi.dev/api/shuyi/),
[the examples](https://shuyi.dev/examples/) and [the playground](https://shuyi.dev/learn/playground/),
playing in the browser, and, for an agent, [`llms.txt`](https://shuyi.dev/llms.txt).

## What it is for

This release is for **turn-based and grid games drawn as pixel art**. Real time (free movement,
collision, cameras and scrolling) and smooth, non-pixel 2D come in later releases ([the roadmap](docs/ROADMAP.md)).

- **Deterministic.** The same seed and the same inputs give the same game
  on every platform: replays, bug reports, bots and online play rest on it.
- **Everything is text.** Data, maps, dialogue and test snapshots are
  plain text that people, agents and git can read and diff.
- **Headless first.** A test harness plays the game with no window, reads
  the screen as data, and renders any frame to a PNG.
- **Graphics are a skin,** and **players rebind everything**: screens say
  *what* to show, and react to actions, never to keys.
- **AI-native.** One set of operations is a CLI, an MCP server and Agent Skills.

It was carved out of the game it was built for, [Visions of Shuyi](https://github.com/ibasho-corp/visions-of-shuyi),
which still runs on it and stays a separate, paid product.

## The crates

A game depends on `shuyi` alone, which names the others. Everything else
is a module, turned on as a feature of `shuyi`
([`docs/modules.md`](docs/modules.md)).

| Crate | Folder | Owns |
| ----- | ------ | ---- |
| `shuyi` | `crates/shuyi` | The front door: the crates below under short names, the `prelude`, and one feature per module |
| `shuyi-core` | `crates/core` | The seeded RNG, timers, tweens, the simulation traits, and the grid, paths and turns. No I/O |
| `shuyi-assets` | `crates/assets` | Images, fonts, palettes, audio cues, languages, keymaps, tilesets and their importers |
| `shuyi-ui` | `crates/ui` | The frame, screens, input actions, widgets, skins, cinematics and the grid map |
| `shuyi-platform` | `crates/platform` | The platform boundary, `App`, the headless backend and the test Harness. No devices |
| `shuyi-app` | `crates/app` | The macroquad backend, for desktop and the web |
| `shuyi-playdate` | `crates/playdate` | The Playdate backend |
| `shuyi-alloc-count` | `crates/alloc-count` | The heap counter of every debug build |
| `shuyi-sound` | `crates/sound` | Decoded sound and an integer mixer |
| `shuyi-sound-out` | `crates/sound-out` | Hands a mix to the system's sound output |
| `shuyi-embed` | `crates/embed` | A folder's files embedded as a table, for `shuyi::files!` |
| `shuyi-script` | `crates/script` | A module: rules written as Rhai scripts |
| `shuyi-net` | `crates/net` | A module: the `Transport` online play talks through |
| `shuyi-cli` | `crates/cli` | The tools, binary `shuyi`: the tool contract as a CLI and an MCP server (`new`, `check`, `lint`, `modules`, `add`, `run`, `scene`, `replay`, `clip`, `compare`, `crash`, `verify`, `playtest`, `autobalance`, `import`, `patch`, `bake`, `export`, `doctor`, `blender`, `sfx`, `voice`, `explain`, `docs`, `changes`, `attach`) |
| `shuyi-guard` | `crates/guard` | Not a game's: the command guard of this repository's agents. Never published |

## The first example

[Hello, Grid](examples/hello-grid/README.md), in the picture above, is a turn-based grid stage with
the screens most games need: a title, options, key rebinding, a short scene, and a bot test
(`cargo run -p hello-grid`). Its README says which part of the engine does what.
[Snake](examples/snake/README.md) and [Trails](examples/trails/README.md) run in real time on a grid.

## Working on the engine

[`CONTRIBUTING.md`](CONTRIBUTING.md) says what is welcome while the engine is early,
[`AGENTS.md`](AGENTS.md) how to work here, and [`docs/repository.md`](docs/repository.md) where everything is.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms
or conditions.

### Who owns it

Shuyi Engine belongs to Nick Wentz personally. Its repository is hosted
in the GitHub organization of Ibasho Corp., the company that makes
Visions of Shuyi, for convenience only. That doesn't transfer the
engine's ownership, and gives Ibasho Corp. no rights in it beyond those
the licenses above give everyone.

### The name

"Shuyi" is a person's name, and the engine's name is not covered by the
licenses above. You're welcome to say your game is "made with Shuyi
Engine". Please give a fork its own name, and don't present a fork or a
product as official.

The game **Visions of Shuyi** isn't part of this repository and isn't
under these licenses. That covers its rules, story, characters, art and
music.
