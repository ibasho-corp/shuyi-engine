---
id: "3792"
title: "A new game's agent runs the fast checks before a push and CI runs the rest, its AGENTS.md keeps what every session needs, and it notes where the engine was wrong"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3792 — A new game's agent harness

## Context

The harness audit of 2026-12-13 (see 3945's Context) read what a new
game's agent loads: `templates/shuyi-default/base/AGENTS.md` (2,275
words, about 3.6k tokens with the private-files part, loaded every
session through `CLAUDE.md`) and the shipped skills. The engine changed
its own harness this way already (ADR-0166 fast gates locally, ADR-0167
the trim once a day); new games still get the old one.

1. **The gate ritual.** *The gates*: "Before every commit, run what CI
   runs": workspace clippy, workspace tests, `check`, `check --target
   all`, `check-keys` and `lint`, "then `cargo shuyi trim-targets`". It
   runs before every commit, not before a push. It checks some things
   twice (`lint` already runs `check-keys`, SH2101; clippy and the
   tests already cover the rules crate's fence). And it ends with a disk
   chore on every run. The template's CI already runs the full list on
   every PR.
2. **Stale steps.** `shuyi-gates` step 4: "Commit `Cargo.lock`, and once
   it is there add `--locked` to the cargo commands in CI". The
   template's `ci.yml` already fails without the lock and already passes
   `--locked`.
3. **A checklist that repeats the gates.** `shuyi-input`'s *Before you
   commit input work* has six boxes; the ones on keys in code and in
   text are what `lint` (SH2101) fails. A screen that declares no
   actions is only a warning in `check --target all`
   (`crates/cli/src/contract/check.rs`), so that box stays a real
   check, and two are judgment no gate covers: try a rebound key, and
   read key-naming text as a controller player would.
4. **Always-loaded material the skills hold.** The Linux setup, *Git's
   hooks and worktrees* (`shuyi-worktrees`), an 18-row tool table
   (`cargo shuyi --help`, `explain`, `docs`), *The short path* and *The
   stages* (`shuyi-new-game`), *Releasing* (`shuyi-ship`). The engine's
   own 3513 measured that rules placed late in a long file get skimmed.
5. **One rule, four copies.** The rules crate's fence ("pure and
   deterministic … never by loosening `clippy.toml`") is in the base
   `AGENTS.md`, the grid stage's `crates/rules/AGENTS.md`, `shuyi-gates`
   and partly `shuyi-stage-field`. The base copy exists partly because
   `crates/rules/` has no `CLAUDE.md`, so Claude Code doesn't load that
   folder's `AGENTS.md`. Only the rules crate's copy has the `#[expect]`
   escape.
6. **No way to say the engine was wrong.** The shipped text covers a
   game's own failures well (problem codes, `limits`, exit codes). It
   says nothing of what to do when a skill names a command that doesn't
   exist, `docs` contradicts the code, or a tool fails silently. The
   agent works around it or retries, and the evidence is lost. The
   engine collects these misses for itself (`release-smoke-test`); a
   game can't.

Kept, and checked: every approval in the shipped text (ask before
pushing a tag, never publish the `-debug` draft, the github `agent`
answer only the developer gives, private files never in the public
repository).

## Nick input

None. Filing a report on the engine stays the developer's call: the
agent only writes the note.

## Scope

**In:**
- *The gates* (template `AGENTS.md`) and `shuyi-gates`: before a push,
  `cargo fmt --all --check`, `cargo shuyi lint`, and the touched
  crates' clippy and tests; CI runs the full list on every PR; run its
  other commands locally to reproduce a CI failure. "Tests are the
  review" and "never weaken a gate" stay.
- `check-keys` leaves the agent's pre-push list (`lint` runs it when
  `shuyi.ron` has `check_keys`) but stays in `ci.yml`: with `check_keys`
  missing, `lint` reports a limit and passes without scanning
  (`crates/cli/src/contract/lint.rs`), while `check-keys` fails, so CI
  keeps it as the gate that catches an unscanned game.
  `trim-targets` leaves the list for `shuyi-worktrees` ("when the disk
  runs low, or now and then").
- `shuyi-gates` step 4 becomes "Commit `Cargo.lock`: CI fails without
  it."
- `shuyi-input`'s checklist keeps the screen-action box (`check
  --target all` only warns on a screen with no actions, so the agent
  reads its warnings), the two judgment items, and a line saying `lint`
  fails a key named in code or text; the boxes `lint` already fails go.
- The template `AGENTS.md` keeps the rules (layers, skin, actions,
  `ctx.platform`), the gates, a "which skill for what" list, `docs` and
  `explain` for lookups, and every approval line; the rest moves to the
  skills that already hold it. A word budget for it, checked by the
  template tests.
- The grid stage gets `crates/rules/CLAUDE.md` with `@AGENTS.md`; the
  base `AGENTS.md`'s layer bullet is one line with its why and a
  pointer; the table of what to use instead lives in `shuyi-gates`
  only.
- A short section in the template `AGENTS.md`: when the engine, a skill
  or a tool is wrong or missing something, stop after one fix attempt,
  write the command, its answer and the engine's revision to
  `engine-notes.md` in the game, and tell the developer. The developer
  decides whether to report it.

- From 3774 (done): the template's gate list ends with `cargo shuyi
  verify`, its tool table names it, and its CI runs it after the tests.
  Keep all three in the slimmer file: a change is done when its
  scenarios pass.

**Out (do not do):**
- The game's CI list itself.
- The skill pack's stale capability text and descriptions (3791).
- Visions of Shuyi's own `AGENTS.md`: it takes what it wants at its
  next template update.

**Estimated size:** about 700 lines (template and skill text 550,
tests 150).

## Implementation steps

1. Measure the template `AGENTS.md` by section; write it in the notes.
2. Edit *The gates*, `shuyi-gates`, `shuyi-input`,
   `shuyi-worktrees`.
3. Slim the template `AGENTS.md`, moving each piece to the skill that
   holds it (grep first that it does).
4. `crates/rules/CLAUDE.md` in the grid stage's part; the template
   tests' expected files.
5. The engine-notes section; the word budget and its test.
6. `cargo xtask template-lines --check`, the templates job's local
   steps (`run-gates`), `cargo shuyi check-skills`.

## Acceptance criteria

- [x] A new game's `AGENTS.md` asks for the fast checks before a push,
      not the full list before every commit, and holds every approval
      line.
- [x] It is at most 1,200 words (private-files part excluded), and a
      template test fails past that.
- [x] A new grid game's `crates/rules/AGENTS.md` loads in Claude Code.
- [x] It says what to do when the engine is wrong, and the developer
      files any report.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Template tests: the word budget; the grid stage writes
  `crates/rules/CLAUDE.md`; a new game's CI still passes (CI's
  `templates` job).

## Completion notes

The template `AGENTS.md`, measured by section before (words, `wc`): the
opening 49, *The layers* 301, *On Linux* 85, *Git's hooks and worktrees*
106, *The tools* 884, *The skills* 96, *The short path* 206, *The
stages* 212, *When the game outgrows the short path* 135, *Releasing*
176, *The gates* 66: 2,359 in all. After: the opening, *The layers* 200,
*The gates* 149, *Looking things up* 132, *Which skill for what* 104,
*When the engine is wrong* 98, *Ask the developer first* 63: 831, and
under 900 with `{{engine.docs}}` filled in.

- *The gates*: before a push, `fmt`, `lint`, the touched crates' clippy
  and tests, and `verify` (3774's last gate kept, with "a change is done
  when its scenarios pass"); CI runs the full list on every PR, and a
  command of it runs locally to reproduce a failure. `check-keys` left
  the agent's list and stays in `ci.yml`; `trim-targets` left it for
  `shuyi-worktrees` ("when the disk runs low, or now and then").
- `shuyi-gates`: the same split (step 2 the fast checks, step 3 CI's
  list), why `lint` with no `check_keys` passes unscanned and CI keeps
  `check-keys`, `check --target all`'s warnings, and step 5 "Commit
  `Cargo.lock`: CI fails without it." Its description says before a
  push, not before every commit; its worked example's comments follow.
- `shuyi-input`: *Before you push input work* keeps the screen-action
  box (with why: `check --target all` only warns), the rebound-key and
  controller-text boxes, and a line that `lint` fails `SH2101`.
- What left `AGENTS.md`, and where it is: the tool table to `cargo
  shuyi` alone (its usage lists every command), `docs` and `explain`
  (kept as *Looking things up*); the Linux setup and the weekly
  `engine-changes` issue to `shuyi-new-game`, which had neither; the
  stage module's parts (`Own`, `own`, `first`, `screens`,
  `crash_record`, `Tools`) and `Carry` to `shuyi-new-game`'s *The short
  path*, which named the rest; *When the game outgrows the short path*
  was already `shuyi-new-game`'s *When to leave it*
  (`shuyi-cinematic`'s pointer to it moved); *Releasing* was already
  `shuyi-ship`'s step 8; git's hooks to `shuyi-worktrees`, which had the
  seed and the trim; the `scene`, `replay` and `playtest` builder notes
  were already `shuyi-new-game`'s *Tools of its own*.
- The rules crate's fence: the base `AGENTS.md`'s layer bullet is one
  line with its why and a pointer to `crates/rules/AGENTS.md`; the grid
  stage writes `crates/rules/CLAUDE.md` (`@AGENTS.md`), so Claude Code
  loads that folder's rules; the rules crate's `AGENTS.md` points to
  `shuyi-gates` for the table of what to use instead.
- *When the engine is wrong*: one fix attempt, then a note in
  `engine-notes.md` (the command, its answer, what was expected, the
  engine's revision from `Cargo.lock` or the checkout), and the
  developer is told and decides whether to report it.
- *Ask the developer first* gathers the approvals the old text held
  (pushing a tag, never publishing `vX.Y.Z-debug`) with the `github`
  question's `agent` answer and `cargo shuyi repos`, which lived only in
  `shuyi-new-game` and the private-files part. The private-files part
  is unchanged.
- Tests: `a_new_games_agents_md_keeps_to_its_word_budget_and_its_approvals`
  (`AGENTS_WORDS = 1_200`, blank and grid, and the lines that must stay),
  and the grid test reads the rules crate's `AGENTS.md` and its
  `CLAUDE.md`. `plans.golden` blessed.

Deviations: the ticket names `cargo shuyi --help` for the tool list; it
answers "unknown command: --help" and then the usage, with exit 2, so
the file says `cargo shuyi` alone lists the tools (it prints the usage).
Its `--help` is ticket 3974's.

Book: the *Tools for agents* chapter says what a game's `AGENTS.md`
holds now and what `engine-notes.md` is for; *Testing* says the fast
checks are `AGENTS.md`'s and the full list `shuyi-gates`'.

Skills: `shuyi-gates`, `shuyi-input`, `shuyi-worktrees`,
`shuyi-new-game`, `shuyi-ship` and `shuyi-cinematic` edited as above.

Templates: `docs/templates.md`'s row of the `stage-top-down-grid` part
names the rules crate's `AGENTS.md` and `CLAUDE.md`.

No guide changes: this adds no direction, module or move.

No break.

Behaviour: shuyi-cli: `shuyi new` writes a shorter `AGENTS.md` (the checks before a push, `engine-notes.md`, the lines that ask the developer first), and a grid game gets `crates/rules/CLAUDE.md`

Coordinated: 3791 (3791 owns the form of every skill description and keeps what 3792 changes in `shuyi-gates`' and `shuyi-worktrees`'; whoever lands second merges the hunks)
Coordinated: 3795 (both edit `tools-for-agents.md`, in different paragraphs; whoever lands second keeps both)
Coordinated: 3794 (both edit `tools-for-agents.md`, in different paragraphs; whoever lands second keeps both)
Coordinated: 3781 (both change `plans.golden`; whoever lands second re-blesses it)
Coordinated: 3796 (`shuyi-new-game`'s pin bullet keeps 3792's closing clause and gains 3796's `SH3022` sentences; whoever lands second merges them, drops the template `AGENTS.md` sentence and re-blesses `plans.golden`)
Coordinated: 3513 (its `tools/context-budget.ron` caps a new grid game's `AGENTS.md` and `crates/rules/AGENTS.md`; whoever lands second sets the caps from the sizes after both)
Coordinated: 3949 (#955 moves every open ticket to the new model pairs; whichever of #949 and #955 merges second moves 3974 and 3975 to `sonnet-5.5 / gpt-6.1-terra`)
Coordinated: 3783 (#961 and #949 both change `plans.golden`; whoever lands second re-blesses it)
Coordinated: 3982 (both edit `skills/shuyi-worktrees/SKILL.md`, in different sections; whoever lands second keeps both)

Follow-ups: 3974, 3975
