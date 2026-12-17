# Shuyi Engine

An open-source 2D game engine in Rust, built so that you **and your coding
agent** can make, run, see, test and replay a game without a window and
without guessing.

> **Status: early, not yet released.** The engine's code was carved out of
> the game it was built for, [Visions of Shuyi](https://github.com/ibasho-corp/visions-of-shuyi),
> a Fire Emblem-like tactics game drawn with colored glyphs and sprites,
> and moved here with its history on 2026-10-19. The game runs on it,
> pinned to a revision of this repository, and so do two examples. Its
> crates on crates.io are empty 0.0.0 placeholders that hold the names
> until the first release, and its API still moves. See
> [`docs/ROADMAP.md`](docs/ROADMAP.md).

To learn it, read [the book](https://shuyi.dev/learn/book/)
on the website, where the examples also play in the browser.

[Open in GitHub Codespaces](https://codespaces.new/ibasho-corp/shuyi-engine?quickstart=1):
the C linker, the system libraries and the pinned Rust set up, and the
MCP server registered with your coding agents. Codespaces bills whoever
opens it.

## What it is for

1. **Make Visions of Shuyi easy to build.** The game is the engine's first
   user and stays a separate, paid product.
2. **Make other people's 2D games easy to build.** This isn't only for
   tactics games.

## What it will be like

These come from the code that already runs the game.

- **Deterministic.** A game state changes only through commands (turn
  games) or inputs per fixed step (real-time games). The same seed and
  the same inputs give the same game, on every platform. Replays, bug
  reports, bots and online play all rest on that.
- **Everything is text.** Data, maps, dialogue, cinematics and test
  snapshots are plain text that people, agents and git can read and diff.
  Standard formats (PNG, Tiled, LDtk, Aseprite) load directly. Formats
  are plugins, so a faster or smaller format can be added later without
  touching the code that uses the assets ([ADR-0007](docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)).
- **Headless first.** A test harness plays the game with key scripts and
  no window, reads what is on screen as data, and renders any frame to a
  PNG.
- **Graphics are a skin.** Screens say *what* to show and a skin says *how*
  it looks, so glyph art, pixel art and bought sprite packs swap without
  touching the rules.
- **Players rebind everything.** Game code reacts to actions, never to
  keys or buttons.
- **AI-native.** One set of operations is offered three ways: a CLI, an
  MCP server, and Agent Skills
  ([ADR-0005](docs/adr/0005-ai-native-tooling-one-contract-three-surfaces-and-visual-scripting-as-a-view-over-text.md)).

**Game styles.** The game's top-down grid comes first, in turns, and a
grid in real time steps the same kit 60 times a second:
[Snake](examples/snake/README.md) is one
([ADR-0148](docs/adr/0148-a-grid-stage-may-run-in-real-time.md)). Top-down
free movement, isometric, side-scrolling, and moving between them come
after Visions of Shuyi launches, unless the game needs them sooner. The
engine is built for one game first, and happens to handle many
([ADR-0003](docs/adr/0003-game-styles-stages-two-kinds-of-simulation-cameras-and-projections.md)).

**3D, later.** First person, third person, top-down 3D, and HD-2D (2D
pixel-art characters in a lit 3D diorama) are planned as modules, still
deterministic and still testable without a window. HD-2D is a skin, so
a 2D game's rules run under it unchanged. All of it is parked until the
engine reaches parity with the game
([ADR-0011](docs/adr/0011-3d-fixed-point-space-a-3d-view-in-the-frame-and-hd-2d-as-a-skin.md)).

**More kinds of game, later.** Real-time strategy with a thousand units
or more, with the pathfinding, steering and computer opponents to run
them
([ADR-0015](docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)),
visual novels, and detective games with a check that every case can be
solved
([ADR-0016](docs/adr/0016-visual-novels-and-detective-games-a-story-stage-a-case-file-and-a-fair-play-check.md)),
roguelikes, hex grids, and a gallery of small games in common genres.
Each is a module or an example, parked until after Visions of Shuyi
launches.

**Modules.** The default engine stays small. You pick a direction for
each part of your game (its perspective, how bodies move and animate,
online play) and add only the modules that fit it, such as rigid-body
physics or procedural animation. Each module says which kinds of game
it is built for, and guides show how to move a game between
perspectives
([ADR-0009](docs/adr/0009-modules-a-small-default-engine-and-opt-in-crates.md)).

**Starting a game.** `shuyi new` asks what you want: one perspective or
several with moves between them, how bodies move, the music, the export
targets, online play. Every answer is also a flag, so agents and CI make
games the same way. Templates are data, and anyone can write one
([ADR-0013](docs/adr/0013-starting-a-game-a-wizard-over-the-catalog-and-templates-made-of-parts.md)).

**Networking.** It is planned in layers, from LAN play to sessions,
hosted servers, matchmaking and chat
([ADR-0006](docs/adr/0006-networking-in-layers-transports-sessions-sync-models-services.md)).
It is parked until the engine reaches parity with the game.

**Targets.** Windows, Linux, macOS and the web come first, then the
Steam Deck and the Playdate. The GBA, the DS, the Switch, mobile and
other consoles are parked. Each target's profile, in `targets/`, says
what its hardware can do, and a game that needs more doesn't export there
([ADR-0008](docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md),
[ADR-0012](docs/adr/0012-gba-and-ds-targets-capabilities-indexed-colour-two-screens-and-homebrew.md)).

## Map of the repository

| Path | What |
| ---- | ---- |
| `AGENTS.md` | How to work here (people and agents). `CLAUDE.md` points to it |
| `CONTRIBUTING.md` | Issues, discussions and pull requests: what is welcome while the engine is early |
| `docs/ROADMAP.md` | Phases: what comes first, what is parked |
| `docs/decisions.md` | The owner's product decisions: name, license, scope, what is parked |
| `docs/adr/` | Technical decisions |
| `tickets/` | The backlog, one ticket per pull request |
| `docs/README.md` | The docs map: where each kind of fact is written, and who reads it |
| `docs/contract.md` | The tool contract: every operation, its JSON answer and its schema |
| `docs/formats.md` | Asset kinds and file formats: the built-in formats, and how to write a format plugin |
| `.claude/skills/`, `.agents/skills/` | Skills for developing the engine, with Codex's loaders (see `AGENTS.md`) |
| `crates/` | The engine's crates ([below](#the-crates)) |
| `examples/` | Games made from the engine's crates alone ([below](#the-examples)) |
| `templates/` | The engine's template, made of parts that `shuyi new`'s answers pick; `--template grid` (a turn-based grid stage) and `--template blank` (one screen, on the short path) name two sets of answers ([`docs/templates.md`](docs/templates.md)) |
| `skills/` | The skill pack: Agent Skills for making games on the engine, each with a worked example CI runs. `shuyi new` copies them into every game, and `.claude-plugin/` makes them a Claude Code plugin ([`skills/README.md`](skills/README.md)) |
| `evals/` | The agent eval: tasks an agent makes a game for, graded through the contract ([`evals/README.md`](evals/README.md)) |
| `site/` | The website on GitHub Pages: the book, the API docs and the examples in the browser ([`site/README.md`](site/README.md)) |
| `scripts/setup-linux.sh`, `.devcontainer/` | Linux set up in one command, as `shuyi doctor` checks it; the dev containers and CI run it |
| `.github/`, `sonar-project.properties`, `tools/sonar-triage/` | CI, Dependabot, the weekly advisory check, CodeQL, Scorecard, and SonarCloud with its findings filed as `sonar` issues (ADR-0017, ADR-0037) |
| `THIRD_PARTY_ASSETS.md` | Every file here that isn't the engine's own, with its license |

## The crates

The core is pure and deterministic, only platform backends touch
devices, time is an argument, and there's no `unsafe` outside the
backends, the sound output and the heap counter. `cargo xtask check-layers` holds the
crates to their layers ([`tools/layers.ron`](tools/layers.ron)).

| Crate | Folder | Owns |
| ----- | ------ | ---- |
| `shuyi-core` | `crates/core` | The seeded RNG, timers in steps or turns, ease curves and tweens, the simulation traits, and the tactics kit: grid (four- or eight-way), paths, turns. No I/O. |
| `shuyi-assets` | `crates/assets` | Bundle layers, images, fonts, palette, audio cues, languages, keymaps, tilesets, importers, error reports. |
| `shuyi-ui` | `crates/ui` | The frame, screens, input actions, widgets, skins, cinematics and the grid map. |
| `shuyi-platform` | `crates/platform` | The platform boundary: the `Platform` trait every backend implements, `App`, which runs one frame of a game for the backend's loop (the loading card, fixed steps, suspend and resume), the headless backend and the test Harness; a game on the short path (`BasicGame`) and the `prelude` it names. No devices ([`docs/platform-backends.md`](docs/platform-backends.md)). |
| `shuyi-playdate` | `crates/playdate` | The Playdate backend: the update callback, the d-pad, A, B and the crank, the 1-bit display with changed rows, storage on the SDK's files and sound on its sample and file players, behind `Platform`; built by `shuyi export playdate` |
| `shuyi-app` | `crates/app` | The macroquad backend, for desktop and the web: the window, blitting, input devices, the audio player and storage, and the loop that drives `App`; `run_game` runs a game on the short path from a plain `main`. |
| `shuyi-alloc-count` | `crates/alloc-count` | The heap counter: `CountingAlloc`, a global allocator that counts the bytes live, their peak and the allocations, by memory tag too, in every debug build of a game on `shuyi-app`; each frame's perf record carries its counts, and `--cfg shuyi_no_heap_count` opts out. Builds without `std`. |
| `shuyi-sound` | `crates/sound` | Decoded sound apart from the rest of the engine: `Pcm`, a bounded `Source` of it, optional WAV and Ogg Vorbis adapters, and an integer mixer. Builds without `std`; only the backend of `shuyi-app`'s `in-house-sound` feature plays through it yet. |
| `shuyi-sound-out` | `crates/sound-out` | Hands a mix to the system: CPAL on Windows, a Web Audio worklet in the browser, and an output that discards it. |
| `shuyi-embed` | `crates/embed` | A folder's files as a sorted table of paths and `include_bytes!`: a build script writes it (`Table`), and `shuyi-embed-macros`' `table!` writes it at compile time for `shuyi::files!`. Refuses names that aren't UTF-8 and paths that differ only by case. |
| `shuyi-script` | `crates/script` | A module: rules written as Rhai scripts, compiled once and run on a read-only view the game hands them, integer only, with no clock, no luck and no files, inside an operation and size limit ([`crates/script/README.md`](crates/script/README.md)). Needs `std`. |
| `shuyi-net` | `crates/net` | A module: the `Transport` trait a game's online play talks through, and `MemoryNetwork`, an in-memory network for tests. Pure: no sockets, no clock ([`crates/net/README.md`](crates/net/README.md)). |
| `shuyi-cli` | `crates/cli` | Tools, binary `shuyi` (`cargo shuyi <command>`): the tool contract (`new`, `check`, `lint`, `modules`, `add`, `run`, `scene`, `replay`, `clip`, `compare`, `crash`, `verify`, `playtest`, `autobalance`, `import`, `patch`, `bake`, `export`, `doctor`, `blender`, `sfx`, `voice`, `explain`, `docs`, `changes`, `attach`, each with `--json`), the same contract as an MCP server with a session (`mcp`, `mcp install`), and the tool programs a game's `shuyi.ron` names: frames to PNG, font atlases and glyph tiles, the web build (`web`), benchmarks, text and key checks, and the hosted preview, where visitors play the game as pictures from this machine. |
| `shuyi-guard` | `crates/guard` | Not a game's: the floor's command guard. A harness's pre-tool hook (`scripts/guard-hook.sh`) hands it each shell command an agent runs; it reads the command's parts and refuses a forced push, a bare pop of the shared stash, a rename of an open PR's branch, `--no-verify`, a change to `core.hooksPath`, and a hard reset or a forced clean outside a scratch folder (its crate doc; the `run-gates` skill's `reference/hooks.md`). Never published. |
| `shuyi` | `crates/shuyi` | The front door a game depends on: the crates above under short names (`shuyi::core` to `shuyi::app`), the `prelude` with `run_game`, and one cargo feature per module, all off by default, with `enabled_modules`, the modules turned on, for the game to install. |

`shuyi-core`, `shuyi-assets` and `shuyi-ui` also build without `std` (for
the Playdate): turn off their default `std` feature.

A game depends on `shuyi`, by git revision until the first release:

```toml
[dependencies]
shuyi = { git = "https://github.com/ibasho-corp/shuyi-engine", rev = "<commit>" }
```

The engine builds on Rust 1.98 or later, its crates' `rust-version`.
That is older than the Rust the repository pins for its own work, and
moves only when the engine needs a newer one
([ADR-0238](docs/adr/0238-the-published-minimum-rust-trails-the-pin.md)).

Each merged PR says what it did to the public API in one label, `api:
none`, `api: added` or `api: breaking`, which anyone can read without a
token (`gh pr view <N> --json labels -R ibasho-corp/shuyi-engine`). A game
pinned by revision moves its pin when a PR past it isn't `api: none`,
and reads the ticket's `Breaking:` lines when it is `api: breaking`
([ADR-0038](docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md)).

Or be told: a push to `main` starts each workflow listed in the
repository variable `DEPENDENT_WORKFLOWS` with the new commit as its
`engine_sha` input. Give yours a `workflow_dispatch` trigger with that
input and open an issue here naming the repository and the file; keep a
slow scheduled poll as a backstop
([ADR-0045](docs/adr/0045-a-push-to-main-starts-dependents-watchers-workflow-dispatch-with-an-actions-only-token-kept-in-an-environment-for-main.md)).

Everything else is a module, turned on as a feature of `shuyi`: the
catalog, [`docs/modules.md`](docs/modules.md), lists them by concern
(perspective, bodies and motion, online play, kind of game), each with
its status. `cargo shuyi modules` lists the same catalog for a game, and
`cargo shuyi add <module>` turns one on.

## Starting a game, and the tools on it

Install the engine's tools, the program `shuyi`, with one line, then let
it install Rust and the C linker (on Linux, the system's libraries too):

```bash
curl -fsSL https://shuyi.dev/install.sh | sh
```

```powershell
irm https://shuyi.dev/install.ps1 | iex
```

```
shuyi setup --yes
```

The scripts download the prebuilt `shuyi` of the latest release and
check it against the release's `SHA256SUMS`; `cargo install --locked
--git https://github.com/ibasho-corp/shuyi-engine shuyi-cli` builds it from
source ([the quick start](site/content/learn/book/quick-start.md)).

`shuyi new` makes a game that builds and passes its own gates as it is,
from the engine's template, made of parts that its answers pick
([`docs/templates.md`](docs/templates.md)): `--template grid` (a title
and a turn-based grid stage, with its rules in a crate of their own, a
bot and records) or `--template blank` (one screen). In a clone of
this repository on Linux, `bash scripts/setup-linux.sh` installs the C
linker, `pkg-config`, the system libraries and the pinned Rust, and the
new game has its own copy. From this repository:

```
cargo shuyi new ../moon-garden --template grid --engine-rev <commit>
```

In the new game's folder, `cargo shuyi` runs the engine's tools on it.
Each answers for people, or with `--json` for a program, and says what
it couldn't determine ([`docs/contract.md`](docs/contract.md)):

```
cargo shuyi check                                # every error in the game's files
cargo shuyi run --script "Right Down" --frames 30   # screens, scene, events, sounds
cargo shuyi playtest --tries 20                  # how 20 bot tries ended
cargo shuyi doctor                               # what the toolchain lacks
```

## Fast compiles

A game made with `shuyi new` rebuilds in about a second after a
one-line change, on the stable Rust it pins. The book's [Fast
compiles](https://shuyi.dev/learn/book/fast-compiles/)
has the numbers and the setup behind them, and the nightly-only options.
CI measures it on Linux and Windows with `cargo xtask compile-times`,
and fails a rebuild slower, or a dependency count higher, than
`tools/compile-budget.ron` allows.

## The examples

Two small games made from the engine's crates alone, each with a README
that says how it is laid out. CI builds them natively and for the web
and runs their tests, and the website plays them.

- [Hello, Grid](examples/hello-grid/README.md): a turn-based grid stage,
  with the screens most games need. Its art is the Terminus font
  (OFL-1.1) and a tileset `glyph-tiles` draws from it; its sounds are a
  few numbers each (`.sfx.ron`).
- [Snake](examples/snake/README.md): a grid in real time, on the short
  path (`BasicGame` and `run_game`).
- [Trails](examples/trails/README.md): a light-trail arena in real time,
  you against seven bots, its rules in two speeds (a round a move a step,
  and rounds on one machine at 60 steps a second).

Run one from the repository's root, or build it for the web from its
folder (the page goes to `dist/web/`; serve that folder over HTTP):

```
cargo run -p hello-grid
cd examples/hello-grid && cargo shuyi web --release
```

What Hello, Grid shows, and the engine's part in each:

| In the game | The engine's |
| ----------- | ------------ |
| A title menu, an end screen | `shuyi_ui::widgets::Menu`; the screen stack (`Screen`, `Transition`, `Game`) |
| "Leave the stage?", asked on a screen of its own | a screen that pops with its answer (`Transition::pop_with`) and the stage that reads it (`Screen::uncovered`) |
| Options with two settings (text speed, the map's look), saved | `shuyi_ui::screens::options` with the game's rows; `settings` (`GameSettings`); `storage` |
| Key rebinding, from the options | `shuyi_ui::screens::key_bindings`; the keymap file (`shuyi_assets::keymap`) over the game's `ActionSet` |
| A short scene before the stage | the `.dlg` format (`shuyi_assets::dialogue`), `shuyi_ui::dialogue`'s player and text box |
| A 12 × 10 stage: walk your piece to the goal while a foe steps toward it | the `.map` format (`shuyi_assets::grid_map`); `shuyi_core`'s `TurnRules`, `Sides`, `reachable`, `flow_field`, `SimRng`; `shuyi_ui::grid`'s scene, cursor, path steering and walks |
| Two looks of the map | the glyph skin and the sprite skin (`GridSkin`), with the game's `UnitPainter`s |
| The foe's mind, and the bot test | `shuyi_core::bots`: `Bot`, `RandomBot`, `play` |
| Its tests | the `Harness` (`shuyi_platform::harness`); the raster (`shuyi_ui::frame::raster`, through `frame-png`'s `Painter`), as binary snapshots |
| Its tools | `shuyi.ron` with `font-atlas`, `glyph-tiles`, `frame-png`, `lang-status` and `web` |

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms
or conditions. See [`CONTRIBUTING.md`](CONTRIBUTING.md) for what is
accepted today.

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
