---
id: "4585"
title: "`shuyi new` refuses a full folder and a name cargo can't build before it asks anything, and takes the crate's name for a game called 2048"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/new.rs", "crates/cli/src/contract/new/**", "crates/cli/src/template/compose.rs"]
---

# 4585 — `shuyi new` refuses early, and takes a crate name

## Context

Found by the audit of 2026-12-22, by reading. Four gaps in one command:

1. **The answers are lost.** `new_with`
   (`crates/cli/src/contract/new/questions.rs:712`) settles every question
   first: the name, the id, the catalog's concerns, the targets and up to
   six on GitHub, with a `gh api user`. Only then does `template::apply`
   (`crates/cli/src/template/compose.rs:1139`) find that the folder isn't
   empty and refuse. The refusal prints no command that would repeat the
   answers.
2. **A game named 2048 can't be made.** `crate_name` (`new.rs:215`) wants
   a letter first, and nothing else sets the crate's name, so `2048` and a
   name with no Latin letter are refused with no way out. An accented
   letter becomes a dash without a word: `Café Noir` is `caf-noir`, in the
   package, the program and the default id.
3. **Some names make a game that can't build.** The template uses the
   crate's name for the package, the `[[bin]]` and a dev-dependency on
   itself (`crates/game/Cargo.toml.tmpl`). By cargo's rules (known, not run
   here) a program can't be called `build`, `deps`, `examples` or
   `incremental`, and a game called `shuyi` clashes with its dependency.
   `new` answers ok, and the first build fails.
4. **A flag that does nothing.** Without `--github`, `--owner` and the two
   visibilities are refused, but `--private <kinds>` and
   `--private-folder` with no `--private-url` are taken and dropped
   (`questions.rs:572-592`). 2592 (done) chose that, `docs/contract.md:179`
   says it for `--private`, and a test holds it (`questions/tests.rs:683`).
   It reads as "my text files are kept apart" when nothing is.

## Nick input

None.

## Scope

**In:**
- **The folder first.** The emptiness check becomes a function of its own,
  called at the top of `new_with` when a prompter will ask and `--force`
  isn't given. `apply` keeps its own check, whose message lists the files
  it would write over.
- **`--crate-name <name>`**, `NewInput::crate_name: Option<String>` (the
  type is `#[non_exhaustive]`), and so the MCP `new` tool's too. `name_of`
  uses it in place of the one made from the name. The wizard asks for it
  only when the name makes none, `wizard::command` prints it, and the
  refusal of a name with no crate name says the flag. The default id
  follows it. `new --github` passes it to `repos` as `--name`, whose
  `game_slug` (`crates/cli/src/repos.rs:963`) makes it from the game's
  name again.
- **Accented Latin letters** become their plain letter (`cafe-noir`).
- **`check_crate_name`**, for both ways: the letters, cargo's forbidden
  program names, the engine's crate names, and Windows' device names
  (`con`, `nul`…). It names the clash and the flag.
- **The two private flags**, where no repository is made and nothing was
  asked: refused with no `--private-url`, naming it. With one, the kinds
  and folders named go into `limits`, with the `repos --private-folders`
  command that uses them. `--private-folder` with `--set private-files=no`
  is refused. This changes 2592's rule.

**Out (do not do):**
- A font for a title in Japanese or Cyrillic. The template's atlas has
  Latin letters, and `shuyi check` makes each character it can't draw an
  error. When the name holds one, `new` says so in `limits`.
- `new`'s next steps (3488 does it), and a game made from another (3496
  does it).

## Implementation steps

1. For each reserved name, make the game and run `cargo metadata` and
   `cargo build` on it, and keep only what fails. Try `test`, `core`,
   `std`, `game` and a Rust keyword too: `game` is also the library's
   name.
2. `check_crate_name` and the folding, with the table of names.
3. The field, the flag, the usage text, the wizard's question,
   `wizard::command`, `repos`.
4. The early folder check; the private flags and their pinned test.
5. `docs/contract.md`, `docs/templates.md`, the schemas (`cargo xtask
   contract` writes them), and the `shuyi-new-game` skill.

## Acceptance criteria

- [ ] On a folder that isn't empty, a scripted prompter is shown no
      question, `gh` isn't called, and the answer is `SH0001`.
- [ ] `shuyi new 2048 --crate-name twenty-48` makes a game called 2048
      whose tests pass, tried in CI's `templates` job in place of the
      *long name* step's second game or beside it.
- [ ] Each name that step 1 found to fail is refused by name, in the
      folder's name, `--name` and `--crate-name` alike.
- [ ] `Café Noir` makes `cafe-noir`.
- [ ] The command `new` prints makes the same game, with the flag in it.
- [ ] `--private text` alone is refused, and the wizard's answer "no" to
      GitHub still makes a game.
- [ ] The completion notes have a `Behaviour:` line for each of the three
      changed refusals, and a `Guard:` line naming the names' table and the
      folder test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: a table of names, each to its crate name or its refusal; every
  combination of the private flags; `repos`' name after `new --github`.
- Integration: the `templates` job's game.

## Completion notes

*(Filled in by the session that completes the ticket.)*
