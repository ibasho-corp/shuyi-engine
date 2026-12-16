# ADR-0236: The repository's process commands run a light build of xtask, `cargo xtask-process`, and a command that needs the engine says so in `usage.txt`

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related tickets:** 3963
- **Amends:** ADR-0200 (its *Consequences*: the bot builds the light xtask, once)
- **Governs:** `crates/xtask/Cargo.toml`, `crates/xtask/src/main.rs`, `crates/xtask/src/usage.rs`, `crates/xtask/src/usage.txt`, `.cargo/config.toml`, `.github/workflows/adr-index.yml`, `.github/workflows/pr-body.yml`, `scripts/git-hooks/post-commit`, `scripts/git-hooks/pre-push`, `.claude/settings.json`, `shuyi-crew.ron`

## Context

`crates/xtask` is the repository's tooling: about 96,000 lines and 80
commands. Its manifest depended on `shuyi-cli` (and through it
`shuyi-core`, `shuyi-assets`, `shuyi-ui`, `shuyi-platform`), on
`shuyi-sound` and on `shuyi-embed`, though only a few commands use them.
So the commands that read tickets, ADRs and diffs (the ticket lint, the
roadmap, `adrs`, `pr-size`, `pr-title`, the merges' checks, `next-id`,
the ticket commands) built the engine first, wherever they ran:

- **The adr-index bot**, which nearly every merge starts: its run
  49216320100 (2026-12-14) spent 1 min 27 s on `cargo build -p xtask`,
  then about 80 s more in the next step, which ran `cargo xtask`. Ticket
  3963 measured why on a cold target: `cargo build --bin xtask` is 142
  units and 135 s; `cargo build -p xtask` is 138 units, and the `cargo
  run --bin xtask` after it builds 56 again, as `-p` and `--bin` unify
  the dependencies' features differently (the `xtask` alias's own note,
  ticket 2079).
- **CI's `tickets` job**, required on every pull request.
- **Every fresh worktree**: the hooks (`mend-merges`, `check-merges`,
  `pr-title --note`) and Claude Code's hooks (`pr-size --hook`,
  `pr-title --hook`).
- **Shuyi Crew's calls** through `shuyi-crew.ron`.

## Decision

1. **A feature.** xtask's `engine` feature, on by default, turns on
   `shuyi-cli`, `shuyi-sound` and `shuyi-embed`, each `optional`. With
   it, xtask is what it was. Without it (`--no-default-features`, *the
   light build*) it builds every command but the engine's, and none of
   the engine's crates: `cargo tree -p xtask --no-default-features -e
   normal` names no path package of the workspace but xtask and those of
   `layers::TOOLS` (a test, `the_light_build_depends_on_no_engine_crate`).
2. **The mark.** A command that needs the engine's crates says so in
   its entry of `crates/xtask/src/usage.txt`: `== template-lines | ci |
   engine`. `cargo xtask help` marks it `(engine)`. The light build
   refuses a marked command before it runs, with exit 2 and one line:
   ``this command needs the engine: run `cargo xtask <command>` ``. A
   test reads every entry and holds the dispatch to the marks in both
   builds: the light build refuses exactly the marked ones and has an
   arm for every other, the full build refuses none. A new command that
   uses the engine is marked in the same PR, or the light build doesn't
   compile.
3. **Where the code is cut.** `main.rs`'s dispatch is a table,
   `command(name)`: the commands every build runs, then
   `engine_command`, compiled with the feature alone. A module is gated
   (`#[cfg(feature = "engine")]`) when it uses the engine's crates or
   only serves engine commands. `gates` is marked but built in both, as
   its table (`GATES`) is read by light commands (`pr-body`,
   `check-context`); only its trim is gated. `sound-parity`'s light
   build is `sound_parity/light.rs`, `give-up` alone. `check-context` is
   light, but a new game's rows are made by `shuyi new`'s plan: the
   light build prints a row saying `cargo xtask check-context` counts
   them.
4. **The alias.** `cargo xtask-process` is `run -q --bin xtask
   --no-default-features --target-dir target/process --`. Its own folder:
   in `target/` the two builds took turns at `target/debug/xtask.exe`,
   which Windows can't replace while the other runs, and the
   post-checkout hook's seed runs the main checkout's copy, which must
   be the full one. Switching between the aliases builds nothing again.
5. **Who runs it.** The adr-index bot (building with the alias's exact
   command, so its next step builds nothing), every xtask step of CI's
   `tickets` job and `pr-body.yml` (their cache is `target/process`), the
   post-commit hook's `mend-merges`, the pre-push hook's `check-merges`
   and `pr-title --note` (not its `gates --fast`, which runs the engine's
   lint anyway), Claude Code's `pr-size --hook` and `pr-title --hook`,
   and `shuyi-crew.ron`'s ticket commands, `new_id` and `decisions`. The
   commands the `tickets` job ran that need the engine moved to `checks`,
   which builds the engine and runs on every change of a code path:
   `template-lines --check`, `tutorial-steps --check`, `sound-parity
   budget` and the full `check-context`. Each reads only code paths
   (`scripts/ci-changes.sh` counts anything outside `*.md`, `docs/`,
   `tickets/`, `.claude/` and the site as code), so a docs-only change
   loses no check. `gates.rs`'s table follows CI: `tutorial steps` and
   `sound budget` are `checks`' gates.
6. **The rest stays `cargo xtask`.** A person, the skills and the slow
   gates keep `cargo xtask`, which runs every command.

## Consequences

- The bot builds xtask once, light (67 units cold, against 142 for the
  full build and the second build's 56): ADR-0200's "each run builds
  `xtask`: a few runner minutes a merge" now reads as this ADR's build.
- CI's `tickets` job builds no engine crate, and fails to build when a
  light command starts to need one: that job is the guard, with the
  test of §1.
- A worktree may hold two builds of xtask: `target/debug` and
  `target/process`. The seed (`seed-target`) fills only the first, so the
  light build's first run in a fresh worktree compiles its third-party
  crates (about 105 s cold on Nick's machine).
- The light build's compile time is mostly xtask itself (96,000 lines):
  105 s against 135 s cold. Cutting it further means moving commands
  into crates of their own (3448, 3449, 4203, 4208).
- A command marked `| engine` and run light fails with exit 2, which a
  script tells from a failed check's 1.

## Alternatives considered

- **A second package for the process commands now.** It is 3448's and
  3449's work, command by command; a feature lets every light command
  leave the engine at once, with no move.
- **The light build in `target/`, beside the full one.** Neither build
  compiles again on a switch, but each switch replaces
  `target/debug/xtask.exe`: refused by Windows while the other runs, and
  the post-checkout hook's seed would run a light donor and refuse.
- **A second `[[bin]]` for the light build.** Two binaries from one
  `main.rs` warn on every cargo command, and `cargo build --workspace`
  would build xtask twice.
- **Light builds that run a marked command anyway, by starting `cargo
  xtask`.** It hides an engine build behind a command a caller chose for
  being light; the refusal says what to run instead.
- **Moving `check-context` whole to `checks`.** Its other rows read
  `AGENTS.md` and `.claude/skills/`, docs paths that `checks` skips on a
  docs-only change: a check lost.
