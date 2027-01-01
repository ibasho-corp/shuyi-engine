# Shuyi Engine

> An open-source 2D game engine in Rust, built so that a person and their coding agent can make, run, see, test and replay a game without a window and without guessing.

A game's state changes only through commands (turn games) or inputs per fixed step (real-time games), so the same seed and the same inputs give the same game on every platform. Data, maps, dialogue and test snapshots are plain text. The `shuyi` tool contract makes a game, runs it headless, shows its screen and replays it, as JSON on the command line or as tools over MCP. Games depend on the `shuyi` crate alone. The engine is early, at 0.1, and its API still moves; it is under MIT or Apache-2.0.

Install the tools, the program `shuyi`, then Rust and a C linker. On Linux or macOS:

{{ install_line(shell="sh") }}

On Windows, in PowerShell:

{{ install_line(shell="powershell") }}

Then, on either, install Rust and the linker (`shuyi setup` without `--yes` lists each step and changes nothing; `shuyi doctor` checks again):

```bash
shuyi setup --yes
```

Then start with the topic *Start here*, under *The docs by topic*. Each code block in the book is built and tested with the engine at the same commit.

An agent moving a game to a newer engine starts at *The change feed*, under *Changes*: it lists each signature and behaviour that changed since the game's `Cargo.lock` commit, and how the code moves over each break.

**For a coding agent.** Install, then make the game and check it:

{{ install_line(shell="sh") }}

1. `shuyi setup --yes`, then `shuyi new <folder> --template blank` (one screen), or `--template grid` (a turn-based grid game).
2. Read the new game's `AGENTS.md` and `.claude/skills/shuyi-new-game/SKILL.md` before writing code.
3. `cargo shuyi docs <words>` before guessing a type's or a function's name.
4. `cargo shuyi check`, `cargo test` and `cargo shuyi run --act Confirm --frames 30` to see it work.
