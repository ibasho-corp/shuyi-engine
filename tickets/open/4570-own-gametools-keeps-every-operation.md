---
id: "4570"
title: "The book's last two games, a new grid game and Hello, Grid offer every tool a short-path game has: `compare`, `run --session`, `bake` and the font check"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4570 — A game with its own `GameTools` keeps every tool a short-path game has

## Context

From the audit of 2026-12-22; read in the code, not run.

`GameTools` (`crates/cli/src/game.rs:519`) gives each operation a default
that answers "the game's tools don't offer it" (`unsupported`, `SH3001`) or
`None`. `BasicTools` (`crates/cli/src/basic.rs:362-509`) implements them. A
game that writes its own `impl GameTools` and forwards most methods loses,
silently, each one it forgets:

| Game | Lost |
| ---- | ---- |
| The book's steps 09 and 10 (`site/tutorial/{09-test,10-ship}/crates/game/src/tools.rs:136-221`) | `session_edited` (`compare`), `session_from` (`run --session`), `bake`, `font_atlas` (`check`'s text-against-font check) |
| The grid template (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:213`) and `evals/references/tic-tac-toe`'s copy of it | `session_edited` |
| `examples/hello-grid/src/tools.rs:206` | `session_edited` |

Step 08 returns `BasicTools` and has all four. So the step that teaches
testing, and the one called *Ship it*, have fewer tools than the step
before, while `09-test.md:36` says the game "calls `BasicTools` for the
rest". And `docs/contract.md:2594-2595` says Hello, Grid "writes every one"
and a grid game all but `autobalance_plan`.

Steps 09 and 10 have a second fault. Their `session` calls
`self.game.harness()` (`tools.rs:159`), which panics when the game's files
don't load (`crates/platform/src/basic.rs:557-570`), where
`BasicTools::session` answers the files' errors. So `run` and `scene` on a
broken level panic from step 09 on.

**Why it came back.** 3713 (done) added `session_edited` to the trait and
to `BasicTools`, and 2519 (done) `session_from`. No test asks a game that
writes the trait which operations it lacks, so each new one is lost there.
3465's `with_scene` (done) is what makes the book's fix small.

## Nick input

None.

## Scope

**In:**
- **Steps 09 and 10:** `basic()` returns
  `BasicTools::new(self.game).with_scene("grid map", …)`, and `session`,
  `session_edited`, `session_from`, `font_atlas` and `bake` forward to it.
  The panic goes with `session`.
- **The grid template and tic-tac-toe's reference:** `session_edited`, with
  the stage's scene, events and `--seed`.
- **Hello, Grid:** `session_edited`, through `bundle_over` and `ctx_from`
  (`examples/hello-grid/src/lib.rs:205`, `:614`).
- **The guard:** one helper that lists the operations a `GameTools` doesn't
  offer, and a test in each of these games that compares the list with a
  short one of its own, each entry with why.
- `docs/contract.md:2594-2599` says what each game really offers.

**Out (do not do):**
- Moving the template and the book onto the builder and deleting their
  `impl GameTools` (3762 does it).
- A `base()` method on `GameTools` whose defaults ask the engine's tools. A
  game with its own `session` would then answer `compare` with a session
  that has no scene: a poorer answer in place of a clear `SH3001`.
- `autobalance_plan`, `one_bit`, `voices` and `audio` where a game has
  nothing to give: they go in the guard's explained lists.

**Either order with 3762:** if 3762 is done, the template and the book
write no `impl GameTools`: do Hello, Grid, tic-tac-toe's reference, the
contract page and the guard's tests; if not, do all of it, and 3762 keeps
the guard's tests as they are.

## Implementation steps

1. Reproduce: in step 09, `cargo shuyi compare`, `cargo shuyi bake` and a
   `scene` with one line of `files/levels/1.map` broken. Keep the answers
   for the notes.
2. The helper, `shuyi_cli::contract::offers::not_offered(tools: &dyn
   GameTools) -> Vec<&'static str>`: it calls each method that has a
   default with an input it refuses cheaply (a file name that isn't there
   for `session_edited`, an empty record for `replay` and `session_from`)
   and keeps the names whose error `is_unsupported` (`game.rs:773`), or
   whose answer is `None`. Its doc says it is for a game's own test. It is
   a new public function: no break. A unit test holds its names to the
   trait's methods that have a default, read from `game.rs`' text, so a
   method added later fails it.
3. Hello, Grid's `session_edited`: read the file from `crate::bundle(None)`,
   apply `edit`, lay `Layer::owned` over it with `bundle_over`, load it, and
   answer the load's errors as an `Err`. `ctx_from` panics on them, so load
   through a `Result` first.
4. The template's `session_edited`: `self.game.over(layer)` in place of
   `self.game`, then `Tools::harness`'s seed and `session_of`. Copy it to
   `evals/references/tic-tac-toe`. Bless `plans.golden` for this file only.
5. Steps 09 and 10. The scene function takes `&Board` and gives the map's
   text and `serde_json::Value` data. The `scene` anchor stays, since
   `09-test.md:65` shows it. Correct the module doc's first line, which
   says `BasicTools` has no scene. Then `cargo xtask tutorial-steps
   --record 09` and `--write`, and read step 10's diff.
6. `09-test.md`'s lines 34 to 45 and the text around the scene.
7. The test in each game, with its explained list.

## Acceptance criteria

- [ ] **Guard:** a test in step 09, step 10, the grid template, tic-tac-toe
      and Hello, Grid calls `not_offered` and fails on any operation not in
      the game's own list. With Hello, Grid's `session_edited` removed by
      hand, its test fails, naming `session_edited`.
- [ ] `cargo shuyi compare` answers two clips in steps 09 and 10, in a
      fresh grid game and in Hello, Grid, and the scene's numbers differ
      when the changed value matters.
- [ ] `cargo shuyi bake` and `check` on step 10 answer as on step 08, with
      no "isn't checked against the font" limit.
- [ ] In steps 09 and 10 a level that doesn't load makes `scene` answer the
      file's error, with a test: no panic.
- [ ] `cargo xtask tutorial-steps --check` and `cargo xtask template-lines
      --check` pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-cli`): `not_offered` on `BasicTools`, on the contract's fake
  game, and on a type that implements only the three required methods; its
  names against the trait's text.
- Integration: each game's guard; `compare` through the contract on Hello,
  Grid with a file that isn't there and with an edit that breaks the file,
  both an error and no panic.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
