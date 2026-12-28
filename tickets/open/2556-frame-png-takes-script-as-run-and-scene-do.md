---
id: "2556"
title: "One list of a script's step flags: frame-png takes --script, and run, scene and clip take --crank"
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

# 2556 — One list of a script's step flags

## Context

Found by the skill pack's authors (1134), writing the skills' worked
examples. `cargo shuyi frame-png stage.png --script "Enter Right"`
exits 2 with `unknown option: --script`:

- `docs/contract.md`, *The operations*, says a step is `--script "Enter
  Up"` (or `--keys`) for every operation that plays one, and `run` and
  `scene` take both.
- The grid template's `crates/rules/AGENTS.md` lists `cargo shuyi
  frame-png stage.png --script "Enter Right"` in its table of tools, so a
  new `grid` game's own rules show a command that fails.
- The skill pack works around it: `skills/shuyi-cinematic/SKILL.md`
  (step 6) and `skills/shuyi-test/SKILL.md` (step 6) name only `--keys`
  for `frame-png`.

The cause is a list kept four times. `frame_png::parse_step`
(`crates/cli/src/frame_png.rs`) reads all seven step flags and returns
`None` for any other. Four parsers match a list of their own before they
call it, and the lists have drifted (read from the code on 2026-12-22):

| Parser | Lacks |
| ------ | ----- |
| `frame_png::parse_args` | `--script` |
| `contract::run::parse_args` (`run` and `scene`) | `--crank` |
| `contract::clip::clip_arg` (`clip` and `compare`) | `--crank` |
| `contract::attach::parse_args` | `--drop` |

A flag a list lacks falls to the game's own options and is refused as an
unknown one. The Harness plays a crank step (`Step::Crank` in
`crates/platform/src/script.rs`), so `run`, `scene` and `clip` can play
one from their JSON input already.

The link's refusals are written twice the same way: `plain_frames`
(`crates/platform/src/script.rs`) refuses a crank, a debug step and a drop,
and `link::check_play` (`crates/platform/src/link.rs`) repeats the first
two with its own `matches!`.

Amended 2026-12-22 (audit): one list of the flags instead of a fix to one
of four copies, one place for the link's refusals, and `attach` stops
listing a flag it always refuses.

## Nick input

None.

## Scope

**In:**
- `pub(crate) const STEP_FLAGS: &[&str]` beside `parse_step` in
  `frame_png.rs`: `--keys`, `--script`, `--pad`, `--act`, `--wait`,
  `--crank` and `--drop`. `parse_step` and the four parsers above test
  `STEP_FLAGS.contains(&arg)`, the parsers in place of their own list.
- **A step a command can't play is refused by name,** not as an unknown
  option. `attach` now reads `--drop`, so `link::check_play` must refuse
  `Step::Drop` with "drop: not over the live link yet", as it refuses a
  crank.
- **The link's refusals are written once.** `check_play` keeps
  `step.check()` for `Step::Act`, whose name is looked up when the play
  starts, and asks `script::plain_frames(step, PadKind::default())` (made
  `pub(crate)`) for every other step, putting the step's number before its
  error. Its own two `matches!` go, so a new refusal is written in
  `plain_frames` alone. The waits' check stays.
- **`attach` stops listing `--crank`,** which the link always refuses: its
  line in `attach::usage` (`crates/cli/src/contract/attach.rs`), its name
  under `attach` in `docs/contract.md` and its `(Op::Attach, "--crank",
  "steps")` row in `RENAMED` go. The parser still reads it and gives the
  clear refusal (`crates/cli/src/contract/attach/tests.rs`).
- **`docs/contract.md`'s *Steps*** says which operations refuse which step.
  Today it says it of the crank alone.
- **The usages:** `frame_png::usage` lists `--script "F2 Up f"` beside
  `--keys`, as the same step. `run::usage` (which is `scene`'s too) and
  `clip::usage` (`compare`'s too) list `--crank -30`. Each flag a usage
  gains needs its row in `RENAMED` (`crates/cli/src/contract/flags.rs`:
  `--crank` for `Run`, `Scene`, `Clip` and `Compare`) and its name in
  that operation's section of `docs/contract.md`; tests check both.
- **The skill pack** says `frame-png` takes `--script` too:
  - `skills/shuyi-cinematic/SKILL.md`, step 6: "its steps are
    `--script` (or `--keys`), `--pad`, `--act` and `--wait`", as `run`'s are;
  - `skills/shuyi-test/SKILL.md`, step 6: the same words;
  - any other skill that says `frame-png` takes only `--keys` (grep
    `skills/` for `frame-png`).
  `cargo shuyi check-skills skills --tickets tickets/open` passes.
- A `Behaviour:` line: `--crank` is now a step of `run`, `scene`, `clip`
  and `compare`, so a game with a start option of its own named
  `--crank` has it read as a step there. The worker searches the game
  for such an option first, and says in the line what it found.

**Out (do not do):**
- new step kinds, and what else the link plays or refuses: 2583 (the debug
  step), 3472 (held and pointer steps), 2353 (the language step) and 2356
  (the command step) do theirs;
- playing a crank or a drop over the live link;
- the grid template's `AGENTS.md` table: 4735 makes its line say `--keys`,
  which stays right when `--script` works.

## Implementation steps

1. In `crates/cli/src/frame_png.rs`, add `STEP_FLAGS`, and use it in the
   four parsers.
2. Make `link::check_play` ask `script::plain_frames`, with its guard
   test in `crates/platform/src/link/tests.rs`.
3. Update the usages (`attach`'s loses `--crank`), `RENAMED` and
   `docs/contract.md` (*Steps*, and each operation's section).
4. Add the tests below.
5. Change the skills' lines named in Scope, and run
   `cargo xtask skill-examples shuyi-cinematic shuyi-test`.
6. Run the gates.

## Acceptance criteria

- [ ] `cargo shuyi frame-png stage.png --script "Enter Right"` works on a
      game made with `shuyi new --template grid`, and draws the same
      frame as `--keys "Enter Right"`.
- [ ] `run`, `scene`, `clip` and `compare` take `--crank 30`, and a
      headless run of the toy plays it.
- [ ] `attach` with `--drop a.txt` fails with "drop: not over the live
      link yet" before it connects.
- [ ] No parser in `crates/cli/src` matches a list of step flags of its
      own.
- [ ] `link::check_play` has no refusal of its own for a kind of step, and
      `attach --help` and `docs/contract.md`'s *attach* don't list
      `--crank`, while `attach --crank 30` still fails with "step 1: crank:
      not over the live link yet".
- [ ] *Steps* in `docs/contract.md` says which operations refuse which
      step.
- [ ] `frame-png --help` lists `--script`, no skill says `frame-png`
      takes only `--keys`, and `check-skills` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, the guard: every entry of `STEP_FLAGS` makes `parse_step` return
  `Some`, and each of the four parsers, given each entry with a value it
  takes, never answers "unknown option". `parse_step` returns `None`
  for a flag not in `STEP_FLAGS` before its `match`, so a step added to
  the `match` alone works in no command.
- Unit, the refusals' guard: `a_step_that_cant_be_played_is_refused_at_once_naming_it`
  (`crates/platform/src/link/tests.rs`) takes one sample of each `Step`
  kind through a `match` with no wildcard, and checks that `check_play` and
  `script::frames` agree on each.
- Unit: `frame_png::parse_args` with `--script "Enter Right"` gives the
  same `Script` as `--keys "Enter Right"`; `--script` with a key name the
  Harness doesn't know is an error, as with `--keys`.
- Integration: the worked examples of `shuyi-cinematic` and `shuyi-test`
  (CI's `skills` job).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
