---
id: "3451"
title: "One flag cursor for the CLI's hand-rolled parsers, one wording for their errors, and contract ops that validate once"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3451 — One flag cursor for the CLI's hand-rolled parsers

## Context

The redundancy sweep of 2026-11-28 found about 26 hand-written flag
loops in `crates/cli` with the same shape. Each value-taking flag is 5–10
lines: take the next argument, refuse a missing one, parse a number,
check its range, and say which flag. Examples:

- `contract/attach.rs`, about 298–372: `--frames`, `--log-since`,
  `--perf-since` and `--for`;
- `contract/sfx.rs`, about 169–212;
- `contract/export.rs`, `run.rs` and `new.rs`;
- `reveal.rs`, `frame_png.rs`, `docs`, `playtest` and `bench`.

Their error texts differ for the same mistake. An unknown flag has three
wordings (read from the code, 2026-12-22):

- "unknown option: --x" in attach, import, new, patch, and in every op
  that takes the game's own options (`game.rs`);
- "unknown option --x" in export, reveal, lang_status and `basic.rs`;
- "no flag --x" in blender, changes, docs, sfx and voice.

sfx refuses a repeated flag ("given twice"), while attach lets `--keys`
repeat.

**Validation runs twice.** In `contract/attach.rs`, `parse_args` checks
the token, the address, the `follow_for`/`perf_follow` pairing and the
`perf_snapshot` rule, and `AttachInput::check` checks them again in other
words ("--for: only with --perf-follow" against "follow_for: only with
perf_follow").

**`export` has the opposite fault: its rules run only for the CLI.**
`parse_args` and `builds_nothing` (`contract/export.rs`) hold which
fields go together, and `ExportInput` has no `check`. The MCP server
sends its input straight to `dispatch`, so these are answered as if
nothing were wrong:

- `{"target":"web","release":true,"tag":"v9.9.9"}` builds, and the tag,
  which `plan` compares with the game's version, is never read;
- `{"plan":true,"target":"web","release":true}` answers a plan;
- `{"detect_recipient":"x.zip","target":"web","release":true}` builds
  nothing;
- `{"plan":true,"detect_recipient":"x.zip"}` ignores the file.

**`new` is read twice.** `new::questions::parse` takes out its ten flags
(`FLAGS`), then hands the rest to `new::parse_args`. To know which of the
rest carry a value it keeps a copy of their names, `TAKES_A_VALUE`. 3462
(done) guards the copy with tests, so nothing is broken; one loop needs
no copy.

About 250 lines go (estimated).

Amended 2026-12-22 (audit): every op's parser is in scope with a test that holds the wording, `export`'s rules reach MCP, and `new` is read once.

## Nick input

None.

## Scope

**In:**
- **`contract::args::Cursor`**, with:
  - `value(flag, what)`;
  - `number_in(flag, range, unit)`;
  - `once(slot, flag)`;
  - one arm for an unknown option and one for an extra positional
    argument.

  Each flag says whether it may repeat and whether a value may begin
  with `--`, as today.
- **The parsers move onto it**: that of every op of `Op::ALL` that takes
  flags, and reveal, frame_png, bench and lang_status. The larger ones go
  first: attach, export, run, new, reveal, frame_png, sfx, docs,
  playtest and bench.
- **`new` in one loop:** `questions::parse` fills `(NewInput, Flags)`
  from the cursor, and `new::parse_args` stays as a wrapper that refuses
  the wizard's flags. `TAKES_A_VALUE` and `Flags::read`'s second value
  check go. The three tests of `contract/flags/tests.rs` that import
  `FLAGS` or `TAKES_A_VALUE` are rewritten to guard the same things from
  `new`'s usage, `new --name --github` among them.
- **A rule about which fields go together lives in the input's `check`**,
  which the CLI and MCP both reach. An op whose `parse_args` repeats
  `check` calls it and drops its own copy.
- **`ExportInput::check`** takes `builds_nothing`'s rules, the `--tag`
  rule, and `asked_of`'s rule that `label` and `signing_key` go with
  `recipient`. `dispatch` reads the input and checks it before it picks
  plan, detect or export, and before it looks for a project, so wrong
  arguments are still refused first. `parse_args` keeps the reading of
  flags and that a target is given. The messages name fields.
- **One wording** for an unknown flag (`unknown option: --x`, as
  `game.rs` says it), a missing value, a bad number and a repeat, used by
  every parser.
- **The guard**, in `contract/flags/tests.rs`, whose `parser(op)` table
  reaches each op's parser: the error for `--no-such-flag` is the one
  text. `cli::replay_args` answers an `Option`, so it becomes a `Result`
  with that text. The ops the table gives a stub for (`lint`, `modules`,
  `doctor` and the session's) are listed as exceptions, with why.
- **Behaviour:** two `Behaviour:` lines in the completion notes: these
  messages change, and an MCP `export` with fields that don't go together
  answers `SH0001`. The docs and the tests that quote a message are
  updated.
- **The MCP schemas do not change:** `contract::flags`' test still
  passes.

**Out (do not do):**
- A generic argv-to-input mapper. Flag names don't map to fields
  (`--for` is `follow_for`), and step flags are ordered.
- The `check_keys`, `check_text` and `check_skills` wrappers in
  `lib.rs`, which print differently.
- xtask's parsers.
- Another op whose rules live only in its `parse_args`: look at each as
  it moves, and file what isn't `export` as a ticket.

**Estimated size:** about 1,200 lines changed (about 700 removed, 500
added, most of it tests' new message texts), estimated from the steps.

**Split:** past 900 lines, split off the parsers not yet moved (the
smaller ones: import, patch, blender, changes, voice, lang_status and
the like) into a new ticket. The guard's exception list names each of
them.

## Implementation steps

1. Write `crates/cli/src/contract/args.rs` with its unit tests.
2. Move one parser (`sfx`), and update its tests' texts.
3. `new` in one loop, and its three tests.
4. `ExportInput::check`, and `Op::Export`'s arm in
   `contract/dispatch.rs`.
5. Move the rest, one per commit. For each op with an input `check`,
   delete the duplicated checks from `parse_args`.
6. The guard, then `docs/contract.md` and the skill pack where they
   quote a message.

## Acceptance criteria

- [ ] Each parser still accepts every flag its usage names
      (`contract::flags`' test).
- [ ] Guard: a test over `Op::ALL` fails when an op's parser words an
      unknown flag its own way, and each exception in its list says why.
- [ ] The four `export` inputs of the Context, sent through `dispatch`,
      each answer `SH0001` and build nothing (`contract/dispatch/tests.rs`,
      with a game that panics if it is used).
- [ ] `grep -rn TAKES_A_VALUE crates/cli/src` finds nothing.
- [ ] `shuyi attach --for 5` without `--perf-follow` fails once, with
      the input check's wording.
- [ ] Every repeat and dash-value rule a parser had before is kept: a
      test per parser for a repeated flag.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Cursor`. A missing value, a number out of range, a repeat
  refused and a repeat allowed, a value beginning with `--` refused and
  allowed, and an unknown option.
- The parsers' existing tests, with the new texts.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
