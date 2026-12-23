---
id: "4561"
title: "A passing verify proves something: a scenario fails when the game logged an error, and says so when its expectations held before it played"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/verify.rs", "crates/cli/src/contract/verify/ship.rs", "crates/cli/src/contract/session.rs", "crates/ui/src/log.rs", "docs/contract.md"]
---

# 4561 — A passing verify proves something

## Context

Found by the audit of 2026-12-22, by reading the code. `verify` is how an
agent and a game's CI say "it works". Three passes mean less than they
look.

**A logged error passes.** `verify::play`
(`crates/cli/src/contract/verify.rs:459`) builds the whole `run` answer,
the log with each line's level in it. Then it judges the scenario's
expectations and `/quit`, and nothing else. An `error` line changes
nothing. Only the MCP session counts such lines (`new_problems`), and
neither CI nor `verify --complete` uses that. Today the engine itself logs
few errors (a failed load, `crates/platform/src/app.rs`), so this mostly
hides the game's own. 4082 makes it matter more: an unknown sound cue
panics today, which fails a scenario, and becomes one `error` line there.

**Steps that do nothing pass.** Expectations are read once, after the last
step (`verify.rs:521`). A scenario "the shop opens" that ends still on the
title passes with `expect: [Is("/top_screen", "title")]`.

**A win that is never won.** `Expect::Exists` holds on `null`
(`crates/cli/src/expect.rs:88`). A game whose scene has `outcome:
Option<…>` and whose `win` is `[Exists("/scene/data/outcome")]` is "won" on
the first frame of play: `verify` prints `(won)`, and the ship bar's `win`
and `restart` parts read that word. The grid template is right only
because it points one level deeper (`/scene/data/outcome/Won`).

The agent that writes the game also writes `play.ron`, so an empty proof is
the likely mistake. No earlier ticket fixed one of these: 3475 and 4002
(done) built `verify`, and 3781 (done) made a step that can't play fail.

## Nick input

None.

## Scope

**In:**
- **An error line fails the scenario.** After the expectations and the
  `/quit` rule, a scenario whose game logged a line at level `error` fails
  with its frame, category and text. One with an expectation whose pointer
  starts with `/log` is judged by that expectation instead, as `/quit` is
  today. `warn` lines are counted in the verdict's `limits` and fail
  nothing.
- **The error isn't lost.** The log keeps its last 500 lines
  (`LOG_LINES`, `crates/ui/src/log.rs:135`). `LogRing` also keeps the first
  error line pushed and how many there were, whatever it drops. `Session`
  gets a provided method for them, whose default reads `log()`, so a game's
  own `Session` keeps compiling.
- **The ship bar's own plays** (`ship::played_each`, `ship.rs:308`) fail
  the part that played them, with the same message.
- **Expectations that already held.** For a scenario with steps and
  expectations, take one `run_output` of the fresh session before
  `session.play`. When every expectation already holds on it, the verdict
  gets a limit: "every expectation held before the steps: expect something
  the steps change". It still passes: "a wall stops you" is a fair
  scenario.
- **`win` or `lose` that holds through a `null`.** When one of them holds
  at a scenario's end and one of its `Exists` found `null`, the verdict
  gets a limit that names the pointer and says to use `Has`, or a deeper
  pointer.
- **Under `--complete`**, `win` and `lose` are read on the answer `bar`
  already has after `ship.play` (`in_play`, `ship.rs:245`). One that holds
  there fails its part: "holds as play starts", with the pointer and the
  value.
- `docs/contract.md` (*verify*), the pages of SH2206 and SH2207, the
  `shuyi-test` skill, and a `Behaviour:` line for each verdict that
  changes.

- **Either order with 4082:** if 4082 is done, add a scenario test in which
  a cue `audio.ron` lacks fails `verify` by its error line; if not, 4082
  adds that test, and its check in the template's own test isn't needed.

**Out (do not do):**
- Scenarios that expect nothing at all: 4079 reports them.
- Keeping private text out of a public CI log: 3784. This ticket adds one
  more place where `verify` prints a game's text.
- Failing on warnings.
- Error lines found by random play: 3479.

## Implementation steps

1. `LogRing`: `first_error() -> Option<&LogLine>` and `errors() -> u32`,
   kept in `push`, with tests that fill the ring past its capacity.
   `take` empties them with the rest.
2. `Session::first_error` with a default, `Headless` reading the ring, and
   a small struct for its answer (`#[non_exhaustive]`, ADR-0039).
3. `verify::play`: the snapshot before the steps, then the three rules, in
   this order: expectations, quit, error line. Keep each as a small
   function.
4. `ship::played_each` and the `win`/`lose` parts.
5. Run every shipped `play.ron` (Hello Grid, Snake, the `blank` and grid
   templates). A new limit or failure there is a fault to fix in that
   guide, never a rule to loosen.

## Acceptance criteria

- [ ] A fake game that logs one error on frame 2 and then 2,000 other lines
      fails its scenario, naming frame 2 and the text.
- [ ] The same game passes a scenario that expects `Holds("/log", …)` or
      any other pointer under `/log` that holds.
- [ ] A scenario whose steps change nothing it expects passes with the
      limit. One with no steps gets none.
- [ ] `win: [Exists("/scene/data/outcome")]` with a `null` outcome gets the
      limit in plain `verify`, and fails the `win` part under
      `--complete`.
- [ ] No shipped `play.ron` gets a new limit or failure.
- [ ] **Guard:** the fake game above is one fixture that "passes for no
      reason" in each of the ways listed, and a test holds that `verify
      --complete` names each one.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `LogRing`'s first error past its capacity; each rule in
  `verify::play` alone and with a failed expectation (which wins).
- Integration: the fixture through the contract, and each shipped guide.

## Completion notes

*(Filled in by the session that completes the ticket.)*
