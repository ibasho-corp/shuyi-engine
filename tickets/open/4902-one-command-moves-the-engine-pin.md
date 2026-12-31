---
id: "4902"
title: "One command moves a game to another engine release or commit, checks the move, and builds it on a local checkout"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/lib.rs", "crates/cli/src/contract/changes/lock.rs"]
---

# 4902 — One command moves a game to another engine release or commit, checks the move, and builds it on a local checkout

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. The game's follow-up deletes its two
   commands once its pin has this.
2. **The job in one sentence:** a game moves to a newer engine, or to a
   commit that isn't released yet, or to the engine's code on this disk, with
   one command, and CI can check that nothing was left half moved.
3. **The friction numbers:** no friction review. The game wrote this in
   `crates/xtask/src/engine.rs` (416 lines, 469 of tests) and
   `crates/engine-watch/src/pin.rs` (173 and 175). The audit estimates 400
   net lines and 450 test lines gone. Its record of what each move gave the
   game, and its report from GitHub, stay in the game.
4. **The generic shape:** a game names the engine in several places that must
   agree: a version for each engine crate, a `[patch.crates-io]` table for a
   commit, and `Cargo.lock`. The engine only reads a pin
   (`crates/cli/src/contract/changes/lock.rs`), and 2523's skill has an agent
   edit each line by hand.
5. **An example from a game that isn't tactics:** Wurmvor Idle, an idle game
   in `tools/games.ron`, reports its CI at the engine commit that it pins.

## Nick input

None.

## Scope

**In:**
- **`shuyi engine pin <version | commit>`**: writes the pin into the root
  `Cargo.toml`, then has cargo write the lock for the engine's crates alone.
  When any step fails, the manifest and the lock are put back as they were.
  - A release is a version for each engine crate.
  - A commit has two forms, and a game keeps the one it has: `git` and `rev` on
    each dependency, as `shuyi new` writes it
    (`crates/cli/src/contract/new.rs`, `dependency`), or a version and a
    `[patch.crates-io]` table, as Visions of Shuyi does. A game on a release
    that moves to a commit gets the patch, since other crates may name the
    engine by version. A `branch` becomes the `rev`.
  - The engine is fetched with git, without its files, into a cache under
    `target/`: it gives the crates' version at the commit, which a patch must
    match or cargo leaves it unused, and says whether the commit is on `main`
    (`git merge-base --is-ancestor`). `--any-commit` allows one that isn't.
  - The address is the engine's own, and a test gives another.
- **`shuyi engine pin --check`**: the manifest, the patch and the lock agree,
  and none names a checkout on this disk. Exit 1 with one line for each
  problem and the command that repairs it. `--json` answers the version, the
  commit and the problems, so that a CI script doesn't read `Cargo.toml`.
- **`shuyi engine checkout [--off]`**: clones the engine at the pin into a
  folder that git ignores, or fetches one that is there, and writes the patch
  that builds the game on it, in a file that git ignores. The first time it
  adds the tracked lines that this needs, and says which: the optional
  `include` in `.cargo/config.toml`, two in `.gitignore`, and the workspace's
  `exclude` in `Cargo.toml` if cargo needs it (test that). A game with `git`
  dependencies has its patch under the engine's address in place of
  crates.io. It never changes a
  checkout with work in it. `--off` removes the patch and writes the lock for
  the pin again.
- **Both run from the installed `shuyi`** with no game program: a game that
  doesn't compile on an engine must be able to leave it. `cargo shuyi engine`
  works while the game builds.
- **Only what it understands:** an engine line in a form that it doesn't know
  is a refusal that names the line, never a guess. It keeps the file's
  comments and order (`toml_edit`).
- **A pin file is optional:** a game that keeps the commit in a file of its own
  names the file in `shuyi.ron`, and `pin` writes it too.
- **Either order with 2523:** if 2523 is done, its skill's step that edits the
  manifest calls `shuyi engine pin`; if not, 2523 writes the step with it.
- `docs/contract.md` and an ADR: the forms of a pin, and why these commands
  run without the game.

**Out (do not do):**
- Fixing the game's code after a move: 2523.
- Taking the template's later files: 4575.
- What changed between two pins: `shuyi changes` answers it.
- A game's own record of its moves.
- Opening a pull request, or moving a pin from CI.

**Estimated size:** about 1,500 lines (code 600, tests 700, docs 200).

**Split:** past 1,000 lines, split off `checkout` into a new ticket.

## Implementation steps

1. Read the game's `engine.rs` and `pin.rs`, and list the forms of a pin that
   it, Wurmvor Idle and a new game of `shuyi new` have today.
2. The manifest: read a pin, write a pin, as pure functions over the text.
3. The lock and the check, beside `lock.rs`'s reader: one reader for both.
4. `pin`, with the step that puts the files back.
5. `checkout` and `--off`.
6. The docs, the ADR, and the skill that covers a game's worktrees.

## Acceptance criteria

- [ ] A move from a commit to another and back leaves `Cargo.toml` as it was, byte for byte, in each of the two forms; so does one from a release to a commit and back.
- [ ] A commit whose version isn't the one the manifest had still builds: the versions move with it.
- [ ] A failed move leaves both files as they were.
- [ ] `--check` fails for each file that disagrees, and names the command that repairs it.
- [ ] The commands run in a game that doesn't compile.
- [ ] `checkout` refuses a folder with changes in it, and changes nothing there.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each form of a pin, read and written; each problem of `--check`; a
  manifest with a form it doesn't know.
- Property: writing a pin and reading it gives the same pin.
- Snapshot / integration: a new game of `shuyi new` moved between two local
  engine commits, with no network.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
