---
id: "3746"
title: "One command writes the fenced rules crate into any game, and every skill that names crates/rules says so"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3746 — One command gives any game its rules crate

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 3)
asked a fresh agent to turn a `blank` game into a box-pushing puzzle. The
`shuyi-stage-grid` skill it read (`skills/shuyi-stage-grid/SKILL.md`)
starts with "Change the rules first, with a unit test, in
`crates/rules`", but a `blank` game has no `crates/rules`, and nothing
says how to get one: `shuyi add` turns on modules only, and the template's
parts are picked once, by `shuyi new`.

So the agent ran `shuyi new ref-grid --template grid` in a scratch folder
and copied its rules crate by hand: `Cargo.toml`, `clippy.toml`,
`AGENTS.md`, `tests/layers.rs` and the playtest workflow, about 225 lines
of the 2,738 its game added. The book's own box pusher keeps its rules in
the game crate (`site/tutorial/10-ship/crates/game/src/rules.rs`), so
either way works; the skill names only one, and the one a blank game
can't reach.

**A second game has done it since** (audit of 2026-12-21). Wurmvor Idle,
made from `blank`, is played on panels and has no grid. Its
`engine-notes.md` (*No rules crate for a game without a map*) says it
copied `clippy.toml` and `tests/layers.rs` from the grid part by hand,
adapted `AGENTS.md`, and added the `rules:` line of `shuyi.ron`. A list
of files in the grid skill would not have reached it: it never read that
skill. `shuyi-stage-field` and `shuyi-test` also start with
`crates/rules` and don't say how to get one.

**Seen again** in 0.1.1's smoke test (2026-12-27, `evals/smoke/0.1.1.md`,
miss 4): the agent copied the grid template's rules crate files from the
engine's source.

## Nick input

`None.`

## Scope

**In:**
- **One command, `shuyi add rules`,** run in a game that has no rules
  crate. It writes `crates/rules` with its `Cargo.toml`, `clippy.toml`,
  `tests/layers.rs`, `AGENTS.md` and `CLAUDE.md`, and a small `TurnRules`
  state with one test. It adds the crate to the workspace, makes the game
  crate depend on it, and names it in `shuyi.ron`'s `rules:`. Run twice,
  the second run changes nothing and says so. A `crates/rules` that is
  already there is refused, with nothing written.
- **One copy of the fence.** The fence's files come from the grid part
  (`templates/shuyi-default/stages/top-down-grid/crates/rules/`), so they
  can't drift. Only the small `lib.rs` is new. 3614's idle part reuses
  the same files.
- **The skills say it.** A new game's `AGENTS.md` (*The layers*) already
  says a game keeps its rules in `crates/rules`. Every shipped skill that
  tells the reader to work there names the command for a game without
  one: `shuyi-stage-grid` (step 1), `shuyi-stage-field` (step 1),
  `shuyi-test` (step 1) and `shuyi-gates` (*The rules crate's fence*).
- `docs/contract.md`'s `add`, its MCP tool, and the base `AGENTS.md`.
- **Either order with 2543:** if 2543 is done, its finding for a rules
  crate with no fence names this command, and the grid part has no
  `tests/layers.rs`, so this command writes none (`lint` checks the
  layers); if not, write that file too, and 2543 takes it out when it
  lands.
- The book's box pusher keeps its rules in the game crate; the skill
  says why the book does (a teaching order) and that a game's
  `AGENTS.md` asks for the crate, so the two don't read as a conflict.
- The skill's worked example still runs (`cargo xtask check-skills`).

**Out (do not do):**
- Adding any other part after `shuyi new` (a stage, a kind): a bigger
  design.
- Changing the `blank` template.
- Moving rules a game already wrote in its game crate.

**Estimated size:** about 450 lines (code 200, tests 180, docs 70).

## Implementation steps

1. Read `crates/cli/src/contract/add.rs` and how `shuyi new` writes a
   part and merges a `Cargo.toml` and a `.ron` file (`docs/templates.md`).
2. Write the command over those, with its tests.
3. Write the case into the skills; link the book's page by its
   `shuyi://learn/…` URI and its site URL.
4. Run `cargo xtask check-skills`.

## Acceptance criteria

- [x] A blank game after `shuyi add rules` passes `cargo shuyi lint`,
      with the fence checked and no limit about it, and `cargo test`.
- [x] In it, a hash map or an `f64` in `crates/rules` fails `lint`.
- [x] A second run changes nothing. A `crates/rules` made by hand is
      refused and left as it was.
- [x] A test fails when a shipped skill tells the reader to work in
      `crates/rules` and doesn't name the command.
- [x] The skill pack (`skills/`) is updated (`cargo xtask docs-rules`, 3534).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a blank game made in a test, the command run on it, and
  the files it wrote compared with the grid part's.
- The skills' examples (`cargo xtask check-skills`) pass.

## Completion notes

`shuyi add rules` writes `crates/rules` (the grid part's `Cargo.toml`,
`clippy.toml`, `tests/layers.rs`, `CLAUDE.md` and the fence's part of
`AGENTS.md`, with a small `lib.rs` of its own), adds its dependencies to
the workspace, has `crates/game` depend on it and names it in
`shuyi.ron`. The answer gains `written`, the files written or edited.
The four skills, `docs/contract.md`, the MCP tool and the base
`AGENTS.md` name it.

Beyond the ticket:

- A game with uncommitted changes in a git checkout, and one not laid out
  as `shuyi new` makes it, are refused with nothing written.
- A grid game, or a game the command already wrote, answers
  `changed: false`.
- `crates/game/src/lib.rs` gets `use ::rules as _;`, and the rules'
  `lib.rs` `use shuyi_assets as _;`: without them every build warned of an
  unused dependency.
- `tests/layers.rs` is written because 2543 isn't done; 2543 takes it out.

A trial on a fresh `blank` game: `cargo test`, clippy with `-D warnings`
over all targets and features, `lint` and `rustfmt --check` of both
`lib.rs` passed.

`crates/cli/schemas/versions.json` gains a line here, as in other open
pull requests: whichever lands second makes the fingerprint line again.

CI's `coverage` job failed twice on a torn profile. The likely cause,
not reproduced here: the test's builds of a made game inherited the
coverage run's variables and wrote into its profiles. The test now takes
them off (`without_coverage`, `crates/cli/tests/it/main.rs`).

Guard: `a_build_of_a_tests_own_takes_nothing_of_a_coverage_run` holds the
variables taken off; nothing finds a new test that builds without it.

Book: none, the book's box pusher keeps its rules in its game crate on
purpose (`shuyi-stage-grid` says why), and `add rules` changes no chapter.

Templates: none, the template format and its composer are unchanged; `template.rs`
only gained a reader of one embedded file.

Behaviour: shuyi-cli: `add` takes `rules`, its answer has `written`, and a
new game's `AGENTS.md` names the command.

Follow-ups: none

Coordinated: told 2245, 3204, 3253, 3386, 3448, 3472, 3853, 4072, 4129,
4195, 4597, 4647 before the first edit; not 3091, auto mode refused that
message; no more after, the conductor's instruction being to send none.
