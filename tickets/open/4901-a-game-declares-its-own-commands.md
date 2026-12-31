---
id: "4901"
title: "A game declares its own commands, and cargo shuyi parses, documents and runs them"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/game.rs", "crates/cli/src/lib.rs", "crates/cli/src/help.rs"]
---

# 4901 — A game declares its own commands, and cargo shuyi parses, documents and runs them

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. game#1235 tidies the same wrappers inside
   the game; the follow-up works in either order with it.
2. **The job in one sentence:** a game's tool program has a few commands of
   its own (cut its bought pictures, record winning plays), and running,
   refusing and explaining them is one line each.
3. **The friction numbers:** no friction review. The game's
   `crates/tools/src/main.rs` has a wrapper for each command that checks the
   arguments, prints the usage, prints the outcome and picks the exit code
   (about 280 lines, leaving out commands that other tickets remove). Three
   commands parse options by hand (about 250), and a second program forwards
   the names to this one (78). The audit estimates 400 net lines gone, or 280
   after game#1235, with about 80 test lines, and 25 to 40 fewer for each new
   command.
4. **The generic shape:** `GameTools` (`crates/cli/src/game.rs`) gives the
   engine's operations what they need from a game. A name that the engine
   doesn't know ends in `other_command` (`crates/cli/src/lib.rs`): "unknown
   command". So a game with one command of its own writes a dispatcher, a
   parser and a help text around the engine's.
5. **An example from a game that isn't tactics:** a puzzle game's
   `cargo shuyi solve-levels --all`, which writes the best score of each
   level.

## Nick input

None.

## Scope

**In:**
- **`GameTools::commands(&self) -> Vec<GameCommand>`**, none by default, and
  **`BasicTools::with_command(GameCommand)`** for a game on the short path,
  whose `GameTools` is the engine's (`crates/cli/src/basic.rs`).
- **`GameCommand`**, `#[non_exhaustive]`:
  ```rust
  GameCommand::new("solve-levels", "writes each level's best score", solve)
      .word("level", "the level to solve")
      .flag("--all", "every level")
      .value("--tries", "N", "how many tries a level (100)")
  // fn solve(root: &Path, args: &CommandArgs) -> Result<String, String>
  ```
- **Parsing by the engine:** an unknown option, a missing value and an extra
  word are refused as an engine command refuses them (`SH0001`, exit 2).
  `CommandArgs` has `flag`, `word`, `value` and `number::<T>`, whose error names
  the option and the text it got.
- **The outcome:** the text on stdout and exit 0, or `<name>: <error>` on
  stderr and exit 1.
- **Help:** `cargo shuyi` lists the game's commands under the engine's.
  `--help` and `help <name>` print the usage made from the declaration.
- **A name the engine has** is refused when the program starts, naming it. An
  engine release may add a name that a game uses: the message says to rename
  the game's command, and `docs/contract.md` says that a new engine command
  gets a `Behaviour:` line.
- **From the installed `shuyi`** too: a name that it doesn't know, in a
  project with a tool program, goes to that program
  (`run_in_game_program`). The program answers "unknown command" for both.
- **Either order with 4583:** if 4583 is done, its `help <name>` reads the
  game's commands too; if not, 4583 covers them when it lands.
- **Either order with 4589:** if 4589 is done, a command fails with its
  `ToolError`; if not, with a `String`, and 4589 changes it with the rest.
- Additive only: a method with a default. The game's PR that moves the pin
  follows.

**Out (do not do):**
- A game's commands as MCP tools, or with `--json`: their answers have no
  schema.
- Commands inside the running game: 2356.
- An argument parser from outside (`clap`): the engine's own commands use
  none.
- What the commands do.

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. `GameCommand` and `CommandArgs`, with the parser as a pure function.
2. The dispatch in the game's program, and the clash of names.
3. The help: the list and each usage.
4. The step from the installed `shuyi`.
5. The toy game's tools get one command. The book's chapter on a game's
   tools, and the skill that covers it.

## Acceptance criteria

- [ ] The toy's command runs, refuses a wrong option with exit 2 and the usage, and is in the help.
- [ ] A game's command with an engine command's name stops the program with a message that names it.
- [ ] `shuyi <name>` and `cargo shuyi <name>` answer the same.
- [ ] A game on `BasicTools` declares a command with `with_command`.
- [ ] An unknown name still answers as today in a game with no commands of its own.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the parser, one case for each refusal; `number` with a bad text.
- Property: the parser never panics, and what it accepts it reads back.
- Snapshot / integration: the toy's tool program: the help, one good run and
  one failed run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
