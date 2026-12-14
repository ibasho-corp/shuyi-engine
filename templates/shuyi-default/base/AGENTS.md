# AGENTS.md

How to work on {{name}}, for people and coding agents alike. Claude
Code reads it through `CLAUDE.md`.

{{name}} is a game on [Shuyi Engine](https://github.com/ibasho-corp/shuyi-engine),
made with `shuyi new`. This file holds the rules a game on it keeps. For
the engine this game builds with, read:

{{engine.docs}}

## The layers

- Keep the game's rules in a crate of their own (`crates/rules`, beside
  `crates/game`), pure and deterministic: no I/O, no clock, no floats,
  no randomness but a seeded `SimRng` kept in the state. The state
  changes only through commands (`shuyi::core::TurnRules`). The same seed
  and the same commands always give the same game. A game made with
  `shuyi new --template grid` has one, and its grid stage's rules crate
  comes with its fence: `crates/rules/clippy.toml` and
  `crates/rules/tests/layers.rs` turn these rules into errors, each
  saying what to use instead (`cargo shuyi lint` reports them). Fix a
  failure in the code, never by loosening `clippy.toml` or the test. A
  folder with an `AGENTS.md` of its own (`crates/rules/AGENTS.md`) has
  more rules for its files.
- Time a rule in turns or steps with `shuyi_core::timer` (`Countdown`,
  `Every`): advance it by one each turn in `apply`, or once per step of
  `input.ticks()`. Never time a rule with `input.dt()`, which is for
  what only looks.
- `crates/game` is everything else: the game's data (`files/`, embedded;
  a release export ships them baked into a pack beside the program),
  its screens, its look, its tools. Only the engine's `shuyi-app`
  touches the window, the files, the audio device and the clock.
- **Graphics are a skin.** A screen builds plain data (a view) and a
  skin paints it. Tests of what happened read the view or the state;
  only tests of a look read cells and colors.
- **Never hard-code a key.** Code reacts to actions (`stages::Action`:
  the six moves of `UiAction`, and `Travel` in a game with a door between
  two stages); the keys are the player's, in `files/keymap.ron`, and text
  names a key as `{Confirm}`, which shows the player's own key.
- **Ask `ctx.platform`, never `cfg!`:** offer Quit only where
  `ctx.platform.can_quit()`. Screens read the facts; the rules crate never
  does.

## On Linux and in a cloud agent's container

- Run `bash scripts/setup-linux.sh` once before the first build; it is
  safe to run again. It installs the C linker, `pkg-config`, the system
  libraries the engine links and opens, and the pinned Rust.
- `cargo shuyi doctor` builds the game first, so it can't report a
  missing library; the script installs everything doctor checks.
- A cloud agent's container starts bare: run the script first, or name
  it in the agent's setup step.
- `.devcontainer/devcontainer.json` runs it in a dev container or a
  GitHub Codespace.

## Git's hooks and worktrees

Set git's hooks once per clone, from the game's root: `git config
core.hooksPath scripts/git-hooks` (`cargo shuyi repos` does it when it
makes the repository). Its `post-checkout` hook, on Windows, compresses a
new worktree's `target/` with NTFS: about half the disk, no slower. An
agent working in many worktrees makes many `target/` folders.
`cargo shuyi doctor` reports, as optional checks, hooks that aren't set
and a `target/` without the compression, each with the line that fixes it.
The `shuyi-worktrees` skill seeds a new worktree's first build from the
main checkout (`cargo shuyi seed-target`) and trims the idle ones'
caches (`cargo shuyi trim-targets`); neither ever removes a worktree.

## The tools

Read `cargo shuyi verify --guide` first: what the game is, its controls,
how it is won and lost, and its scenarios, from `play.ron`. Add a
scenario there for each thing the game must do, and `cargo shuyi verify`
must pass: it plays each in a fresh game and judges it, and CI runs it.

`cargo shuyi <command>` runs the engine's tools on this game, in its own
tool program (`crates/game/examples/tools.rs`, with the game's tools,
`game::stages::tools()`). Each takes `--json` for an
answer a program can read, which also says what it couldn't determine
(its `limits`).

A command that fails names a problem code (`error[SH1002]`), with a help
line. The exit code says what to do: 2, change the command; 3, fix the
setup (`shuyi.ron`, or the toolchain: `cargo shuyi doctor`), then run the
same command again; 1, it ran and found something wrong.

| Command | What it tells you |
| ------- | ----------------- |
| `cargo shuyi verify` | plays each scenario of `play.ron` in a fresh game and judges its expectations; `--guide` prints the guide, `--scenario <name>` plays one |
| `cargo shuyi check` | every error in `files/`, with file and line, and every character of the text the font atlas lacks, with its file and key |
| `cargo shuyi font-atlas files-src/ter-u16n.bdf crates/game/files/font` | remakes the font atlas from the font, with every character the text uses that the font has: run it when `check` names one |
| `cargo shuyi run --act Confirm --frames 30` | the screens, what happened and the sounds, after pressing the game's `Confirm` action by its key (an action the game lacks is refused, with the list of the game's); `--keys`, `--pad` and `--wait` are the other steps |
| `cargo shuyi run --watch` | the game in its window, its files on disk laid over the embedded ones: a saved `en.ron`, `palette.ron` or `keymap.ron` shows on the next frame, and a saved file the stages' own part reads (`stage.map`) starts the game over at its title with its settings and keys kept; a broken file keeps the old value and shows its error over the frame. A new picture or font atlas needs a restart, and a module of the game's reloads what else it keeps as a `Hot` value |
| `cargo shuyi frame-png title.png` | a picture of a frame, with no window |
| `cargo shuyi import crates/game/files/palette.ron` | what a file reads as, or its errors |
| `cargo shuyi modules` | the engine's modules by concern (perspective, bodies and motion, online play, kind of game), each with its status, and the ones this game has on |
| `cargo shuyi add <module>` | turns a module on (its feature of `shuyi` in `Cargo.toml`), says what it is for, and warns of an alternative already on; the game already installs every module it turns on (`shuyi::enabled_modules`) |
| `cargo shuyi doctor` | what your toolchain lacks and how to install it |
| `cargo shuyi sfx coin --out crates/game/files/sfx/coin.sfx.ron` | a sound effect started from a preset (`blip`, `coin`, `jump`, `hit`, `explosion`…; `sfx nope` lists them), written for `files/audio.ron` to name as a cue's file; `--seed N` varies it, `--wav coin.wav` renders it to listen to, and `sfx <file.sfx.ron>` checks a file and says how long and loud it is |
| `cargo shuyi seed-target --into <worktree>` | run in the main checkout: starts a new worktree's `target/` from its build, so the new one's first build compiles the game's own crates, not every dependency (the `shuyi-worktrees` skill) |
| `cargo shuyi trim-targets` | deletes the incremental caches of the game's idle worktrees' `target/` (no build in 3 days), never a worktree; `--dry-run` says what it would delete |
| `cargo shuyi explain SH2003` | what an error's code means and how to fix it; `explain` alone lists every code |
| `cargo shuyi changes` | what changed in the engine since this game's pin, and where the game's code uses what a migration renames: run it before moving the pin |
| `cargo shuyi docs <query>` | searches the engine's book, skills, examples and problem codes, as the engine this game pins has them (`docs play a sound`, `docs Sprite`): run it before guessing a type's or a function's name |
| `cargo shuyi mcp install` | registers the engine's MCP server with your coding agents (Claude Code's `.mcp.json` and others it finds): each command is a tool, and `start`, `step`, `scene` and `frame_png` play the game and look at it. The entry builds the server from the game's engine, and follows it: a worktree's calls go to a server built from that worktree, and a server whose engine moved under it hands its calls to a fresh one. The dev container runs it for you when it is created |

Each Monday, `.github/workflows/engine-changes.yml` runs `cargo shuyi
changes` and keeps one open issue labelled `engine-changes` with its
answer, closed once the pin is current. When the engine's change feed
ends before the pin (`SH3022`), it closes the issue and its run fails
until the engine's site publishes past the pin.

`scene` and `replay` need a stage and rules: `BasicTools`' builder
gives them, with the stage's scene (`with_scene`), its events
(`with_events`), a `--seed` (`with_seed`), the replay of its
`TickRecord` (`with_replay`) and its one-bit look (`with_one_bit`).
`playtest` needs a bot: a stage's own `GameTools` gives it (a game made
with `shuyi new --template grid` has one).

## The skills

`.claude/skills/` holds the engine's skills, a folder each: how to do a
kind of task on this game (start, test, add a screen or a stage, replay
a bug, balance it, ship it), what to run, and what each problem code
means. Before a task, read the skill it needs (`SKILL.md`); its worked
example (`example.ron`) is the same steps as commands, which the engine's
CI runs on a new game. `cargo shuyi add <module>` adds a module's skill
when it turns the module on. `cargo shuyi check-skills .claude/skills`
checks a skill the game writes for itself.

## The short path

The game is on the engine's short path: `crates/game/src/lib.rs` names
its files, its data type (`BasicData<stages::Action, stages::Own>`: the text,
the keys, the palette and the font from `files/`, and its stages' own
part), its first screen (the title) and every screen it can show in a
`BasicGame`, which installs the engine's modules its `Cargo.toml` turns
on (`shuyi::enabled_modules`); `src/main.rs` runs it with the prelude's
`run_game`; `examples/tools.rs` gives its tools, `game::stages::tools()`
(the engine's `BasicTools`, or a stage's own on top of them). A screen
names what it needs from `shuyi::prelude` and its domains
(`shuyi::prelude::grid`, `text`, `audio`, and `test` for the tests); the
rules crate names `shuyi_core::prelude`, the tools `shuyi_cli::prelude`.

Who the game is, its name, id and version, is `shuyi.ron`'s `app`.
`cargo shuyi app-info` writes it into `crates/game/src/app_info.rs`,
which the game reads (`app_info::APP`): run it after each change there,
never edit the file. `cargo shuyi check --target all` fails while the
file is out of date, and warns while the id is the placeholder
`com.example.…`: set your own before you hand out a build, since the
folder the player's saves are kept in follows it. Its icon is `app.icon`,
one square PNG of 512 pixels or more: `app-info` downscales it into the
window's icons (`crates/game/icon`), which `APP` carries.

## The stages

`crates/game/src/stages.rs` lists the game's stages, in order: `shuyi
new` wrote it from the parts it was made with. The title's Confirm
starts the first (`stages::start`). `stages::Own` holds each stage's own
part as the field of its module's name. With more than one stage, the
flow (`crates/game/src/stages/flow.rs`) holds the stage on screen and
moves from each to the next and from the last back to the first: by a
move a part declares (`stages/moves/`), or by a door, which the action
`Travel` takes. What crosses between stages is the flow's (`Carry`); grow
it there. The README's "Stages and moves" lists them, and
`crates/game/tests/moves.rs` crosses each. Each stage is a module,
`crates/game/src/stages/`, that gives:

- `Own`, its part of the game's data, and `own`, which reads it from the
  files (a map, a table of rules), or `()` and `Ok(())`;
- `first`, the screen the title starts, and `screens`, every screen it
  can show;
- `crash_record`, its record of play (the record its `replay` reads) for
  a crash report, or `None` while it isn't open;
- `Tools`, made with `Tools::new(game())`: its `GameTools`, which adds
  what the stage has (a scene, records, a bot run) and calls `BasicTools` for
  the rest.

`stages.rs` names them: change it by hand to add or take out a stage.

## When the game outgrows the short path

Grow it by adding a part, not by rewriting the start:

- **Its own actions:** an enum of its own that implements `ActionSet`
  (a debug key, a map's actions), in place of `UiAction`, with its
  names in `files/keymap.ron`.
- **A part of its own:** a stage's `Own`, read by its `own` function
  from the files (a stage, a table of rules): it is `BasicData::own`.
- **Its own tools:** a scene, events, a seed, a tick record's replay and
  a one-bit look are `BasicTools`' builder's (`with_scene` and the rest);
  bots and importers are a stage's `GameTools`, which calls `BasicTools`'
  methods for the rest. `shuyi new --template grid` shows one.
- **The long form:** its own `GameData` (sounds, voices, themes,
  settings of its own, `GameHooks`), and a plain `main` calling
  `shuyi::app::run_app` with its `AppConfig` and its `Start`.

## Releasing

A pushed tag `vX.Y.Z` releases the game (`.github/workflows/release.yml`,
README.md's "Releasing"): every package CI builds, on its own system, in
a **draft** GitHub Release with `SHA256SUMS`, which only people who can
change the game see; the repository variable `PUBLISH_ON_GITHUB` set to
`true` publishes it for anyone. `cargo shuyi export --plan --tag vX.Y.Z`
lists the packages and fails unless the tag names the version
(`app.version` in `shuyi.ron`, else `Cargo.toml`'s; run `cargo shuyi
app-info` after changing it). The tag's message (`git tag -a`) is the
notes. The debug files go in the draft `vX.Y.Z-debug`, which nothing
publishes: never publish it, nor attach a debug file anywhere a player
sees. Where a release publishes is the owner's choice, and nowhere by
default: pushing a tag can publish the game (itch.io,
`PUBLISH_ON_GITHUB`), so ask its owner first. The Release workflow run
from the Actions tab is a dry run. itch.io is on when the repository has
the variable `ITCH_GAME` and the secret `BUTLER_API_KEY`. The macOS app
has no Developer ID signature, so players open it from System Settings,
Privacy & Security.

## The gates

Tests are the review. Before every commit, run what CI runs
(`.github/workflows/ci.yml`), and never weaken one to pass it:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo shuyi verify
cargo shuyi check
cargo shuyi check --target all
cargo shuyi check-keys
cargo shuyi lint
```

then `cargo shuyi trim-targets`, which frees the disk of the game's
other, idle worktrees.
