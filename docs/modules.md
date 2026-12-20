# The modules

The default engine is small: `shuyi-core`, `shuyi-assets`, `shuyi-ui`,
`shuyi-platform`, `shuyi-app`, `shuyi-cli` and `shuyi-alloc-count`, the
heap counter under both backends. Everything else is a
module, a crate a game turns on only when it needs it
([ADR-0009](adr/0009-modules-a-small-default-engine-and-opt-in-crates.md)).

A game depends on the `shuyi` crate, which re-exports the default engine
and has one cargo feature per module, all off by default. `shuyi add
<module>` turns one on, and `shuyi modules` lists this catalog with the
modules a game has on. A module turned on joins the game through
`shuyi::enabled_modules`, which the templates already install.

The default crates hold a few **kits** that some kinds of game don't
use: the grid map (`grid`, in `shuyi-ui`), dialogue (`dialogue`, in
`shuyi-ui`, with `shuyi-platform`'s dialogue preview), cinematics
(`cinematic`, in `shuyi-ui`) and the bots with their threat areas
(`bots`, in `shuyi-core`). They are no modules: each is a cargo feature
of its crate and of `shuyi`, **on** by default, with no crate and no
row here
([ADR-0173](adr/0173-the-default-engines-kits-behind-default-on-features.md)).
A game that keeps `shuyi`'s defaults has them all. One that turns the
defaults off names the kits it uses, `features = ["std", "app",
"grid"]` say, and its build compiles none of the others. A new such
part of a default crate gets its feature when it arrives.

## How to read it

- A **concern** is a question every game answers one way or another. A
  **direction** is the answers a stage picks, one per concern. The
  concerns and their answers are data, in [`modules.ron`](modules.ron).
  `shuyi new` asks each concern but *Time* with its `question`, taking
  one answer or many (its `pick`), and offers only its ready answers
  ([`templates.md`](templates.md#the-wizards-questions)).
- Two modules that answer the same concern are **alternatives**: they
  never drive the same thing in one stage. They can still share a game,
  in different stages, or on different things when their READMEs say
  how. *Kind of game* is the exception: its answers can share a stage.
- **Status:** *ready* (built, with an example passing CI), *building*
  (its crate is begun and usable, its example not yet passing), *planned*
  (ticketed, not built yet), or *parked* (not started until the plan
  says, [`ROADMAP.md`](ROADMAP.md)).
- Each module has a README in a fixed order: what it is for, what it is
  not for, what it costs, how to start, and how it sits beside its
  alternatives.

A row's name is its crate. A module's crate also says what it answers in
its `Cargo.toml`, under `[package.metadata.shuyi]`. `cargo xtask
check-modules` checks the two against each other: every crate outside
the default engine has a row here, a README and its metadata; every
answer it names is in `modules.ron`; alternatives name each other;
every feature of `shuyi` names a row; and every concern but *Time* has
its `pick` and its `question`.

## Bodies and motion

The default engine's movers, or one of these.

| Module | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-physics` | rigid-body physics: side view, top-down free | parked | 1128 |
| `shuyi-procanim` | procedural animation: side view, top-down free | parked | 2701–2704 |

## Online play

None by default, or this.

| Module | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-net` | rooms on a server (planned); lockstep between peers, turn games (ready); rollback and a referee (parked) | planned | 2613–2617, 1140–1150 |

## Perspective and world drawing

The default kits draw a flat 2D world from a top-down grid, and later
top-down free, isometric, side view and hex grids. These draw it in 3D.

| Module | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-3d` | first person, third person, top-down 3D; full 3D drawing | parked | 3101–3109 |
| `shuyi-app-3d` | the GPU painter of `shuyi-3d`'s frames, over miniquad | parked | 3104 |
| `shuyi-diorama` | diorama (HD-2D): a top-down or isometric stage drawn in 3D | parked | 3107 |

## Kind of game

Kits built for one kind of game. The default engine's is tactics. These
answers can share a stage: a strategy game can tell its story as a
visual novel.

An idle or management game played on panels, with no stage, is planned
as a kit of the default engine and a template part, not a module
(tickets 2794 and 3614; [its guide](guides/idle.md)).

| Module | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-rts` | real-time strategy: top-down free, isometric | parked | 2705–2720, 2733–2734 |
| `shuyi-vn` | visual novels | parked | 2721–2726 |
| `shuyi-mystery` | mysteries: clues, people, places and the case file | parked | 2727–2732 |
| `shuyi-crawl` | dungeon crawlers: a first-person grid | parked | 2741–2744, 2753–2755 |
| `shuyi-rpg` | party RPGs: a party, rows, stats and levels | parked | 2745–2752, 2758, 2759 |
| `shuyi-action` | action RPGs: hits, hurts and loot in real time | parked | 2756, 2757, 2760–2762, 2764 |
| `shuyi-procgen` | roguelikes: noise (built) and generated levels; its field of view is in `shuyi-core` (2120) | building | 2118, 2119, 2735 |

## Scripted rules

None by default: a game's rules are Rust. This lets modders write rules
as text the game runs.

| Module | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-script` | rules from Rhai scripts in the bundle, deterministic and sandboxed: turns, fixed ticks | planned | 2101, 2102 |

## Game state

Plain structs by default: a turn game's state is a struct, and a tick
stage keeps its things in `shuyi_core::Arena<T>`. This keeps them in an
ECS instead, for a stage of many things with mixed parts. A stage uses
one store; a game may pick another per stage
([ADR-0189](adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)).

| Module | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-ecs` | many things with mixed parts, as in Bevy: turns, fixed ticks | building | 2107, 2108, 2179 |

## Format plugins

Formats are cargo features of `shuyi-assets` (ADR-0007), not modules:
a game turns them on in its own `Cargo.toml`.

| Format | Serves | Status | Tickets |
| ------ | ------ | ------ | ------- |
| `shuyi-assets` dialogue formats | Yarn Spinner and Ink, beside `.dlg` | planned | 2202 |
| `shuyi-assets` image and audio formats | JPEG, WebP, QOI, JPEG XL, FLAC, MP3, each behind a feature: read by the registry, drawn by `shuyi-app` and `frame-png`, played (a FLAC or MP3 sound as a WAV in memory); streamed as a track by the in-house backend | ready | 2203, 2234, 2275 |
| `shuyi-assets` pack | `.shuyipak`, one indexed file of baked assets (always in) | ready | 2204 |
| `shuyi-assets` `sfx` | `.sfx.ron` sound effects from a few numbers, rendered in integers as the game loads them, ten presets; the templates turn it on for their menu sounds | ready | 2225 |

## Platform backends

Backends are crates of their own (ADR-0008): a game's binary runs on one.

| Backend | Serves | Status | Tickets |
| ------- | ------ | ------ | ------- |
| `shuyi-app` | desktop, the web and the Steam Deck, over macroquad (default) | ready | — |
| `shuyi-playdate` | the Playdate | ready | 3010 |
| `shuyi-server` | a game's rooms on a server, headless (tokio) | ready | 2616 |
| `shuyi-gba` | the Game Boy Advance | parked | 3021 |
| `shuyi-nds` | the Nintendo DS | parked | 3024 |

## Modules from outside the engine

A crate outside this repository can be a module too: it depends on
`shuyi`, with its default features off, and a game installs it with
`Game::with_module`. What it can use today, which
[`tools/outside-module/`](../tools/outside-module/README.md) builds
against each commit in CI's `modules` job:

- `impl<G: GameData> Module<G>`, a module of any game, with `Install`'s
  `hook`, `state` (read by screens with `Ctx::module_state`) and
  `debug_entry` (ADR-0040), whose maker is a closure that may carry
  what the module was made with;
- an `AssetKind` read by a `Format` or `TextFormat`, with its
  `ImportSettings`, added to a game's `Formats` with `register` and
  `register_import_settings` by a function its
  `[package.metadata.shuyi]` names as `formats` (ADR-0041 §2).

A game on the short path installs a module made from its loaded data
through `BasicGame::modules`, whose function is given the game's context:
`.modules(|ctx| vec![Box::new(Probe::new(ctx.game.own.clone()))])`. It
can't yet show a module's debug entries (3285) or add its formats
(3811): until then a game that needs them builds its `Game` with
`Game::new` and `with_module`, as `probe-game` does.

**Which engine versions it names**
([ADR-0192](adr/0192-extension-traits-share-the-engines-one-version.md)):
every engine crate shares one version, the extension traits included,
so each 0.x minor may break an outside module. A module states the
versions it builds with in its `shuyi` dependency's requirement (`shuyi
= { version = "0.3", default-features = false }`), names no other engine
crate where `shuyi` re-exports it, and repeats the versions in a table
under *Engine versions* in its README. Before the first release it names
the engine by its git URL, and the table names revisions.
