# AGENTS.md

How to work on {{name}}, for people and coding agents alike. Claude
Code reads it through `CLAUDE.md`.

{{name}} is a game on [Shuyi Engine](https://github.com/ibasho-corp/shuyi-engine),
made with `shuyi new`. This file holds the rules a game on it keeps; the
skills in `.claude/skills/` hold how to do each task. For the engine
this game builds with, read:

{{engine.docs}}

## The layers

- **The rules are pure.** Keep the game's rules in `crates/rules`
  (beside `crates/game`): no I/O, no clock, no floats, no randomness but
  a seeded `SimRng` in the state, and the state changes only through
  commands (`shuyi::core::TurnRules`), so the same seed and commands
  always replay the same game. `shuyi add rules` adds the crate; its
  `crates/rules/AGENTS.md` has the fence, `shuyi-gates` each fix.
- Time a rule in turns or steps with `shuyi_core::timer` (`Countdown`,
  `Every`), never with `input.dt()`, which is for what only looks.
- `crates/game` is everything else: the game's data (`files/`), its
  screens, its look, its tools. Only the engine's `shuyi-app` touches
  the window, the files, the audio device and the clock.
- **Graphics are a skin.** A screen builds plain data (a view) and a
  skin paints it. Tests of what happened read the view or the state;
  only tests of a look read cells and colors.
- **Never hard-code a key.** Code reacts to actions (`stages::Action`);
  the keys are the player's, in `files/keymap.ron`, and text names a key
  as `{Confirm}`, which shows the player's own key (`shuyi-input`).
- **Ask `ctx.platform`, never `cfg!`:** offer Quit only where
  `ctx.platform.can_quit()`. Screens read the facts; the rules crate
  never does.

## Saves

Saved types: raise `VERSION` with the form, `upgrade` old saves, test
with `check_saved_forms` (`shuyi-test`).

## The gates

Tests are the review, and a change is done when its scenarios pass.
Read `cargo shuyi verify --guide` first: the game, its controls, how it
is won and lost, and its scenarios, from `play.ron`. Add a
scenario for each thing the game must do. The game is finished
when `cargo shuyi verify --complete` passes: it checks `play.ron`'s
`ship:` bar, each part missing with a code `cargo shuyi explain` reads.

Before a push, run the fast checks, and the clippy and tests of the
crates you touched:

```
cargo fmt --all --check
cargo shuyi lint
cargo clippy -p <crate> --all-targets -- -D warnings
cargo test -p <crate>
cargo shuyi verify
```

`lint` covers the keys in code and in text, and the rules crate's fence
where `shuyi.ron` names it (`rules`, as a grid game's does; else it says
so in its `limits`).
CI (`.github/workflows/ci.yml`) runs the full list on every pull
request: the workspace's clippy and tests, `verify`, `check`, `check
--target all` (read its warnings too), `check-keys` and `lint`. Never
weaken a gate to pass it: fix the code (`shuyi-gates`).
A branch rule requires `ci-result`, which stands for every job of that
workflow. `security.yml`'s checks (cargo-deny, typos, zizmor) are apart.

## Looking things up

- `cargo shuyi docs <query>` searches the engine's book, skills,
  examples and problem codes at this game's pin (`docs play a sound`,
  `docs Sprite`): run it before guessing a type's or a function's name.
- A command that fails with a problem code (`error[SH1002]`): `cargo shuyi
  explain <code>` says what it means and how to fix it. The exit code
  says what to do: 2, change the command; 3, fix the setup (`shuyi.ron`,
  or the toolchain: `cargo shuyi doctor`), then run it again; 1, it ran
  and found something wrong.
- `cargo shuyi` alone lists the tools. The contract's commands (`check`,
  `run`, `verify`, `lint`…) take `--json`, whose `limits` say what it
  couldn't determine; a few others (`check-keys`) don't. `cargo shuyi mcp install`
  gives coding agents the same tools over MCP, with `start`, `step`,
  `scene` and `frame_png` to play the game and look at it.

## Which skill for what

Before a task, read its skill's `SKILL.md` in `.claude/skills/`:

- the short path, the stages, Linux setup, leaving the short path:
  `shuyi-new-game`;
- the checks and their findings: `shuyi-gates`; tests: `shuyi-test`;
- a screen: `shuyi-screen`; keys, actions, controllers: `shuyi-input`;
- a grid stage: `shuyi-stage-grid`; a real-time one: `shuyi-stage-field`;
- a bug found by playing, a replay: `shuyi-debug-replay`;
- bots and balance: `shuyi-balance-bots`; speed: `shuyi-perf`;
- art: `shuyi-import-art`; text and dialogue: `shuyi-dialogue`;
- git's hooks, worktrees and their disk: `shuyi-worktrees`;
- export, release, stores: `shuyi-ship`.

`cargo shuyi add <module>` adds a module's skill. `cargo shuyi
check-skills .claude/skills` checks a skill the game writes for itself.
After the engine moves, run `cargo shuyi skills` to update these.

## The backlog and the decisions

One file each in `work/` and `decisions/`; each folder's `README.md`
says the format.

## When the engine is wrong

When the engine, a skill or a tool is wrong or missing something (a
skill names a command that doesn't exist, `docs` contradicts the code, a
tool crashes, or fails and says nothing of why), try one fix, then
stop. Add a note to `engine-notes.md` at the game's root: the command,
its answer, what you expected, and the engine's revision (the commit
after the `#` of `shuyi`'s `source` in `Cargo.lock`; for a game built
from an engine folder, `git rev-parse HEAD` in that folder). Tell the developer: they decide whether
to report it. Never work around it silently, and never file a report
yourself.

## Ask the developer first

- Before pushing a tag `vX.Y.Z`: it can publish the game (itch.io,
  `PUBLISH_ON_GITHUB`). Where a release publishes is the owner's choice,
  and nowhere by default.
- Never publish the draft `vX.Y.Z-debug`, nor attach a debug file
  anywhere a player sees.
- `shuyi new`'s `github` question and its `agent` answer, and `cargo
  shuyi repos`: they act on the developer's GitHub account. Only they
  answer.
