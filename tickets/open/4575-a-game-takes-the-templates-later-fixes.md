---
id: "4575"
title: "A game made by shuyi new takes the template's later fixes with one command, which merges them into the files the game changed"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4249"]
nick_input: none
completed:
---

# 4575 — A game takes the template's later fixes

## Context

Found by the audit of 2026-12-22.

`shuyi new` writes a game's CI workflows, scripts, `.cargo/config.toml`,
lints, toolchain file and `AGENTS.md` once. Nothing changes them afterwards.

- Between 2026-12-01 and 2026-12-19 at least 11 engine PRs changed what a new
  game gets. About 8 of them are in files outside `crates/*/src`: CI retries
  that outlast a network failure, faster linking, a workflow's fix. A game
  made the day before each one keeps the old file.
- The tickets say so and stop there. 4242's notes: a game "keeps its own copy
  of `export.yml` as it is". 4084: "takes the new one itself". 3792's notes
  speak of the game's "next template update", and there is no such thing.
- 2578 refreshes the skills, 2517 the renamed fields of content files, 2523
  the Rust code and the pin. None touches these files.

**Who can use it.** Only games made by `shuyi new`: today that is one,
Wurmvor Idle, and later every new game. Visions of Shuyi wasn't made from the
template, and gains nothing here.

**What is there already.** `compose`
(`crates/cli/src/template/compose.rs:886`) is pure: "The same input always
gives the same plan". The template is embedded in `shuyi-cli`, so the old
engine's own tools still make the old files. `shuyi.ron`'s `created_with`
keeps the template, its version and the answers
(`crates/cli/src/project.rs:188`), and no tool reads it. The version can't
name the engine: it has been `1.0.0` all along. 4249 adds what else a
second plan needs: the engine that wrote the files, and the name, id and
storage they were filled with.

## Nick input

None.

## Scope

**In:**
- **`shuyi new --plan <dir>`**, run in a game: writes the plan of its
  `created_with`, made by **this** `shuyi`, into the empty folder `<dir>`,
  and nothing else. Run before the pin moves (`cargo shuyi new --plan
  target/template-base`), it is the base. When the game was moved already,
  the message says how to get the old tools: `cargo install --locked
  shuyi-cli` at the recorded engine, into a folder under `target/`.
- **`shuyi new --update --base <dir>`**, run in the game after the move. For
  each file of the base or of this `shuyi`'s plan:
  - the template didn't change it: skipped;
  - the game's copy equals the base's: replaced;
  - both changed: `git merge-file`, with ordinary conflict markers;
  - new in the template: added, unless the game has a file there;
  - gone from the template: listed, and left;
  - the game deleted it: listed, and left deleted.

  Text is compared with `\r\n` as `\n`. One line is printed for each file it
  touched or listed. At the end `created_with` names this engine.
- **Left alone**, each named if the template changed it: `crates/*/src`, the
  game's `files/` and `.claude/skills/` (2578's). So a change of the template's code is heard
  of, and never merged into a game's own.
- **`--check`**: writes nothing, prints the same lines, and exits 1 when a
  file would change. It exits 2 for wrong arguments and for a dirty git tree,
  as `--update` does: git is the undo.
- A game with no `created_with`, or one from before 4249, is told which
  options to give. **From 4249 (done):** a new game made with `--engine-rev`
  at a commit that wasn't its `shuyi`'s own, or on a checkout older than
  4249, has no `engine`, `name`, `id` or `storage` there either (ADR-0261
  §3); its `Cargo.toml` names the commit, and its `app` the rest. A template id this `shuyi` lacks is refused.
- `docs/templates.md` (the "No tool reads it" sentence goes),
  `docs/contract.md`, and a short ADR: what is merged, what never is, and why
  the base is made by the old tools and not stored in the game.
- **Either order with 2523:** if 2523 is done, its skill's steps gain the two
  commands, one before the pin moves and one after; if not, 2523 writes them
  from this ticket's.

**Out (do not do):**
- Moving the pin or fixing code (2523).
- Undoing a conflict, or a merge that understands RON or YAML.
- Running it from CI, or opening a PR.
- A copy of the old plan kept in the game's repository.

**Estimated size:** about 1,100 lines (code 450, tests 500, docs 150).

**Split:** past 1,000 lines, split off `--check` and the two "listed" cases'
report into a new ticket.

## Implementation steps

1. Check on Wurmvor Idle, by hand and before any code: compose its answers at
   its first engine and at `main`, and count the files in each case above.
   If fewer than five files would change, say so in the notes and ask whether
   the ticket is still worth its size.
2. `created_with` read into `Answers` and `Fill`, and the plan written to a
   folder: a pure function from a `Project` to a `Plan`, shared by both.
3. The three-way decision as a pure function over three optional texts, with
   its own tests, then the files.
4. The arguments, the messages and the exit codes.
5. The docs and the ADR.

## Acceptance criteria

- [ ] `--plan` in a new game writes byte for byte what `shuyi new` wrote.
- [ ] A game made from a changed fixture template, with one workflow edited:
      after `--update` every other file equals a fresh game's, the edited one
      holds both changes, and `shuyi.ron` names the new engine.
- [ ] Both sides changing one line leave conflict markers, the file is named,
      and the exit code is 1.
- [ ] A file the game deleted stays deleted; one the template dropped stays;
      both are listed.
- [ ] A template change under `crates/game/src` is named and changes nothing.
- [ ] `--update` twice in a row changes nothing the second time.
- [ ] `--update` over a dirty tree writes nothing.
- [ ] A workflow's `uses: …@<commit>` moves to the new engine's commit.
- [ ] The notes hold step 1's counts for Wurmvor Idle.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the decision over every case, line endings among them.
- Property: with no edit by the game, an update equals a fresh plan outside
  the folders left alone.
- Integration: the fixture game in a scratch git repository, through the
  binary, for each exit code.

## Completion notes

*(Filled in by the session that completes the ticket.)*
