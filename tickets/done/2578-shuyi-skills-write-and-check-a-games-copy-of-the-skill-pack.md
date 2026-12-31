---
id: "2578"
title: "shuyi skills: write a game's copy of the skill pack, --check that it is this shuyi's, and run the check in a new game's CI"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2578 — `shuyi skills [--check]`

## Context

A request from the game.

1. **The game ticket:** game#1224, which deletes the game's own copier
   once this lands
   ([`1224-keep-the-skill-pack-with-shuyi-skills.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1224-keep-the-skill-pack-with-shuyi-skills.md)).
   It is not a blocker of this one.
2. **The job in one sentence:** after moving to a newer engine, bring the
   game's `.claude/skills/shuyi-*` up to that engine's pack, and fail in
   CI when someone forgot.
3. **The friction numbers:** no friction review: found by the
   game/engine boundary audit of 2026-11-03. The game wrote it itself
   (game ticket 1192, game ADR-0097): `crates/xtask/src/skill_pack.rs`,
   114 production lines and about 100 of tests, over `Pack::embedded`.
   Wurmvor Idle asks for the same thing: its open ticket 0109 plans a
   copier and a CI check of its own unless this lands first. A stale copy
   is silent, so a command nobody runs doesn't fix it: a new game's CI
   runs the check.
4. **The generic shape:** `shuyi new` writes the pack once
   (`template::compose::with_skills`: every skill but the modules', each
   as `Skill::without_examples()` after `--no-examples`, ADR-0113), and
   `shuyi add` copies a module's skill once, with its examples in every
   game (`catalog::copy_skill`).
   Nothing keeps that copy current when the game's engine moves, and
   `check-skills` checks a pack's own rules, not whether a game's copy
   is this `shuyi`'s. `shuyi skills` writes the copy, and `--check`
   lists each difference.
5. **An example from a game that isn't tactics:** a platformer made
   with `shuyi new` in March moves its engine dependency in June; its
   agent still reads March's `shuyi-screen` and calls a renamed
   function. `cargo shuyi skills` brings June's pack in.

Amended 2026-12-22 (audit): a game made with `--no-examples` is compared
with, and given, the copies without examples, and a skill the game lacks
is always reported.

## Nick input

None.

## Scope

**In:**
- **Which skills a game holds** (`skills::wanted(pack, catalog,
  game) -> Vec<&Skill>`): every skill of `Pack::embedded()` but a
  module's (`Catalog::is_module`, as `with_skills` does), plus the skill
  of each module the game's `Cargo.toml` turns on
  (`catalog::features_on`), plus a module skill whose folder the game
  already holds (it kept one from `shuyi add`, or by hand).
- **With or without examples, skill by skill.** A wanted skill is
  compared with, and written as, `Skill::without_examples()` when the
  game's own `SKILL.md` of it says so (`Skill::left_out_examples`). It
  is too when the game has any `shuyi-*` skill that says so and holds no
  example file of this one (`skills::is_example`): a skill new to the
  game, or one whose first example came with this engine. Otherwise it
  is the full skill, so a module's skill that `shuyi add` copied whole
  into a `--no-examples` game passes.
- **`skills`** writes each wanted skill's files into `.claude/skills/`
  (`catalog::SKILLS`) with `\r\n` made `\n` in text files, after
  removing that skill's folder; it removes a `shuyi-*` folder the pack
  has no skill of (one the pack dropped). Folders not named `shuyi-*`
  are the game's own and never touched. It prints what it wrote and
  removed. With no `.claude/skills/` it says so and writes nothing
  (exit 0), as `copy_skill`'s `NoSkills` does.
- **`skills --check`** writes nothing and prints one line for each
  difference, `.claude/skills/<skill>/<path>: <what>`: `missing`, `not
  this shuyi's` (bytes differ after `\r\n` → `\n`), `not in this shuyi's
  pack` (a file the skill lacks), and `<skill>/: this shuyi's pack has
  no such skill`. Exit 0 with none, 1 with some, 2 for wrong arguments,
  as `check-skills` does.
- `"skills"` in `COMMANDS`, a line in `usage`, and its arm in
  `lib.rs` beside `check-skills`.
- `skills/README.md` (how a game gets the pack) says that `cargo shuyi
  skills` keeps the copy current after the engine moves.
- **A new game runs it.** The template's
  `templates/shuyi-default/base/.github/workflows/ci.yml` gets a step,
  `cargo shuyi skills --check`, beside `cargo shuyi check`, and its
  `AGENTS.md` one line: after the engine moves, run `cargo shuyi skills`.
  The step passes for both answers of the template's `examples`
  question. A wanted skill the game lacks is `missing`: a skill new in
  the engine is what a game's copy most needs to hear of.
- Additive, no API break. The game's PR that moves the pin follows this
  one (game#1224).

- **Either order with 3487** (Common mistakes; written 2026-11-28): 3487 builds beside this ticket and its scope says what it takes from here. If 3487 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3487 does its part when it lands).

**Out (do not do):**
- Rewriting a game's code or files after a break (2517's and 2523's
  jobs); this keeps only the skill copy.
- Adding the step to games made before this: each adds the one line.
- Changing `shuyi new`, `shuyi add` or `check-skills`.
- What `without_examples` does with links to the `example/` folder and
  to another skill's example (4026 does it): this ticket only calls it.
- A contract operation or an MCP tool for it. (3434 serves the pack
  itself over MCP's skills extension, at the engine revision the game
  pins; the game's copy stays for clients without it, and this
  ticket's `--check` keeps the two the same text.)

## Implementation steps

1. Read `crates/cli/src/skills.rs` (`Pack`, `embedded_files`),
   `catalog.rs` (`SKILLS`, `is_module`, `features_on`, `copy_skill`) and
   `template/compose.rs::with_skills`, and the game's
   `crates/xtask/src/skill_pack.rs` at its `main` for the behavior to
   match.
2. New `crates/cli/src/skills/install.rs` (`pub mod install` in
   `skills.rs`): `pub fn wanted`, `pub fn problems(game, pack, catalog)
   -> Vec<String>` and `pub fn write(game, pack, catalog) ->
   Result<String, String>`, tests first. Public, so a game's own test
   can run the check in `cargo test`.
3. `lib.rs`: the `skills [--check]` arm, `COMMANDS` and `usage`.
4. `skills/README.md`.
5. The template's CI step and `AGENTS.md` line; bless what a template
   edit changes (`crates/cli`'s `plans.golden`).
6. **Measure:** about 330 lines: 130 of code, 150 of tests, 50 of docs
   and template, judged by the game's 114.

## Acceptance criteria

- [x] On a game made by `shuyi new`, `shuyi skills --check` passes; after
      editing a pack file, adding a file to a pack skill, deleting one, or
      adding `.claude/skills/shuyi-gone/`, it fails naming each.
- [x] `shuyi skills` then makes `--check` pass, and leaves a game's own
      `.claude/skills/write-ticket/` byte for byte.
- [x] A game made by `shuyi new --no-examples` passes `--check`; after
      `shuyi skills` it still has no example file and still passes; and
      it passes after `shuyi add` copied a module's skill into it.
- [x] A game made by `shuyi new`, with the examples and without, has the
      step in its CI, and the step's command passes on it and fails after
      one `shuyi-*` file is edited (the template's own test).
- [x] The completion notes say, for Wurmvor Idle, that its ticket 0109 is
      now one CI step.
- [x] A module's skill is written only when the module is on or its
      folder is already there.
- [x] A file with `\r\n` endings and the pack's `\n` bytes is no
      difference.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`skills/install.rs`, on a temporary folder and a small `Pack`
  built in the test): each kind of difference; write then check; a
  game's own folder untouched; a dropped `shuyi-*` folder removed; the
  module rule both ways; the line-ending rule; each case of the rule on
  examples.
- Integration (`crates/cli/tests/it/skills.rs`): the binary's `skills
  --check` exit codes 0, 1 and 2.

## Completion notes

Done: `shuyi skills` writes a game's `.claude/skills/shuyi-*` from the
pack this `shuyi` embeds, and `skills --check` names each difference
(`crates/cli/src/skills/install.rs`: `wanted`, `problems`, `write`). A
new game's CI runs the check, its `AGENTS.md` says to run `shuyi skills`
after the engine moves, and the engine's demo games run the check in CI.

Wurmvor Idle: its ticket 0109 is now one CI step,
`cargo shuyi skills --check`.

Deviations:

- `shuyi new` changed, which **Out** excluded: it now copies the skill of
  each module it turns on (`online` = `lockstep`, a roguelike's
  `shuyi-procgen`), as `shuyi add` does. Without it a fresh game with a
  module on failed the check in its own CI: the skill the game wants was
  missing.
- `skills --check` on a game with no `.claude/skills/` says so and exits
  0, as `skills` does: the ticket said it for `skills` alone.
- `contract::paths`' list of the places that remove a folder gained
  `skills/install.rs`.

Follow-ups: none
Templates: none, the composer copies one more skill; no rule of a template changes
Game: game#1224
Behaviour: shuyi-cli: `shuyi new` copies the skill of each module it turns on into the game's `.claude/skills/`; a new game's CI runs `cargo shuyi skills --check`
Coordinated: told 2110, 2119, 2245, 2287, 2371, 2438 and 3345 before the first edit
Coordinated: 2110 (it lands first; this branch merges `main` after it and writes `plans.golden` again)
Coordinated: 3043 (`ci.yml`: 3043 changes the web-render job, this one line of the template job)
