---
id: "4064"
title: "`patch` answers with the errors it brought to the game's other files: the game's check runs over the file before and after the patch"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/patch.rs", "crates/cli/src/contract/dispatch.rs", "crates/cli/src/contract/check.rs", "crates/cli/src/game.rs", "crates/cli/src/basic.rs", "docs/contract.md"]
---

# 4064 — `patch` answers with the errors it brought to the game's other files

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It names this gap again. Talos' FAQ (`talosengine.ai/faq`, read 2026-12-31) still says that its critic checks after every write.

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 6) found that Talos Engine runs its `critic.check` on every write an
agent makes (unreachable goals, missing scripts, budgets;
`https://docs.talosengine.ai/latest/api/tools/index.html`), and
Enginewright reads each write back (`github.com/shanyup/enginewright-unreal-mcp`).
A benchmark of the same months (GameSWE, cited in the report, its arXiv
id not verified) found that at least 31% of agents' failures were agents
saying a check passed when it hadn't.

Shuyi's `check`, `lint` and `verify` exist (`docs/contract.md`), but the
agent has to call them. `patch` already refuses text a kind no longer
reads (`crates/cli/src/contract/patch.rs`), yet the game's own validators
(`crates/cli/src/contract/check.rs`, `fn check`) run only when called. An
agent that renames a value another file refers to learns of it only if it
remembers to run `check`.

**A second `check` in the same process can't see the write.**
`BasicTools::check` is `self.game.data()` (`crates/cli/src/basic.rs:392`),
over files that `files!` embedded when the tool program was compiled. After
a patch it reads the old bytes, so a plain check before and after would
always agree, and the answer would be the false "it passed" this ticket is
against. The edited bytes must be laid over the game's files, as `compare`
does (`session_edited`, `basic.rs:403`, over `BasicGame::over`).

**Of the operations that write, only `patch` fits.** `import` writes
nothing: it reads a file and answers. `add` edits `Cargo.toml` and copies a
skill, which only a new build can judge. `sfx` runs with no game, and
nothing refers to its new file yet. `autobalance --apply` writes the file
the game names: Hello, Grid's is `balance.ron` beside `shuyi.ron`, which
`check` doesn't load.

Amended 2026-12-22 (audit): the check runs over the patched bytes, not the
embedded ones, and `add`, `import`, `sfx` and `autobalance` left the
scope. Other open tickets change `patch` too: the clauses in the Scope say
what each order does.

## Nick input

None.

## Scope

**In:**
- **The game's tools over edited files:** a provided method of
  `GameTools`, `fn over(&self, layer: Layer) -> Option<Box<dyn GameTools +
  '_>>`, `None` by default: the same tools with `layer` laid over the
  game's files. `BasicTools` answers it with `BasicGame::over`. Whole
  tools, not only their `check`, since `check::check` also reads the font
  atlas and the text, and a game's own `check` proves more (the grid
  template's stage can be won).
- **Every tools type that wraps a `BasicGame` by hand** answers it too, or
  it would always be `None` there: the grid template's `Tools`, the book's
  steps 09 and 10, and tic-tac-toe's reference. Hello, Grid loads its files
  its own way, and keeps the default.
- **`patch` runs `check::check` twice**, over the file's old bytes and over
  its new ones, and answers a new field `after_write`: the errors and
  warnings that are new (by code, file and message), and the ones it
  fixed. `dry_run` takes the same path and writes nothing.
- A write stays written whatever `after_write` holds. The answer is not ok
  when it has a new error, with a limit naming how many and the first one,
  so an agent can't miss it. `inverse` undoes the write, as before.
- **When it can't tell, it says so:** `after_write` is `null`, with a limit
  that names `cargo shuyi check`, when the tools answer `None` and when the
  file is outside `shuyi.ron`'s `assets` folder. It is never an empty list
  there. `play.ron` is the exception: `check` reads it from the disk, so a
  written patch of it is checked with the game as it is.
- A game with `private_assets` gets a limit too: a private file of the same
  path is read before the patched one, and hides it.
- A flag `--no-check` (`no_check` in JSON) skips both runs, for a batch of
  writes that is checked once at its end. `check` runs whole: the contract
  has no partial check today, and a reference broken in another file is
  the point.
- The MCP tool takes the same field, and its output schema gains it.
- `after_write` is a new type, `#[non_exhaustive]` with a constructor
  (ADR-0039). `patch::patch` keeps its signature: the checked form is a
  function beside it, which the dispatcher calls with the game and the
  project.
- **Either order with 4015:** if 4015 is done, its `Needs::of` calls
  `patch` fresh on the code alone: make a `patch` without `no_check` need
  the code and the files, since `after_write` runs the game's `check`
  (`import` writes nothing and keeps its need); if not, nothing to do
  (4015 gives `patch` that need).
- **Either order with 4546:** if 4546 is done, `patch` runs the check once
  before and once after a whole set of files, and `after_write` is the
  set's; if not, nothing to do (4546 runs it so for a set).
- **Either order with 4519:** if 4519 is done, `patch` takes both checked
  games from `GameTools::edited` (an edit that answers the old text, then
  the new) and adds no `over`, and the tools types named above answer
  `edited`; if not, this ticket adds `over` as above, and 4519 moves the
  check of `patch --dry-run` onto `edited`.

**Out (do not do):**
- `add`, `import`, `sfx` and `autobalance --apply` (the Context says why).
- Running `lint`, `verify` or `playtest` after a write: they are slow
  or play the game. A follow-up can add them to the hook if the field
  proves useful.
- Undoing a write that brought errors.
- Writes made by the game itself or by an editor outside the contract.

**Estimated size:** about 650 lines (code 250, tests 300, docs 100).

## Implementation steps

1. `GameTools::over` in `crates/cli/src/game.rs`, and `BasicTools`'s. Its
   docs say that the layer replaces one already laid over, and that
   `Layer::owned` keeps its bytes for the program's life: a patch keeps the
   file twice.
2. In `crates/cli/src/contract/check.rs`, `AfterWrite { new_errors,
   new_warnings, fixed }` and `fn after_write(before: &CheckOutput, after:
   &CheckOutput) -> AfterWrite`, comparing problems by code, file and
   message, not by order or line.
3. The checked form in `patch.rs`: map the patched path, from the
   project's root, into the files folder (`Config::assets`, `assets` by
   default). Check over the old bytes, patch, check over the new ones.
4. `dispatch.rs`'s `with_kinds` hands it the game and the project.
5. The other tools types' `over`. Run `cargo xtask template-lines --check`
   and `cargo xtask tutorial-steps --check`.
6. The flag in `parse_args` and the usage; the MCP input schema through
   the existing derivation.
7. `docs/contract.md`: `patch`'s *Answers* names `after_write`, and what
   it can't see.

## Acceptance criteria

- [ ] **Guard:** a `patch` that renames a value another file refers to
  answers not ok, its `after_write.new_errors` naming the other file's
  error. The test's game has its files embedded with `files!` and
  `BasicTools`, not a fake whose `check` reads the disk. The file stays
  patched, and its `inverse` gives an answer with that error under
  `fixed`.
- [ ] `--dry-run` of the same patch answers the same new error and writes
  nothing.
- [ ] On a new grid game, a `patch` of `stage.map` that walls the hero in
  answers that the stage can't be won.
- [ ] A write that changes nothing the game checks answers ok with an
  empty `after_write`.
- [ ] A file outside the files folder, and tools without `over`, answer
  `after_write: null` with the limit.
- [ ] `--no-check` answers `after_write: null` and runs no check (a test
  game's check counts its calls).
- [ ] The MCP tool's schema lists `after_write`; `shuyi schema patch.output`
  shows it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `after_write` over problem lists in different orders, with
  repeats; the path mapped into the files folder.
- Integration: `patch` on a `BasicTools` game with a cross-reference, on
  the grid template, and on `play.ron`.

## Completion notes
