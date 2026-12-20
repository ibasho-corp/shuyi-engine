---
id: "3761"
title: "A file an MCP tool writes stays inside the project, and a tool that replaces a file is marked destructive"
type: bug
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 3761 — A file an MCP tool writes stays inside the project, and a tool that replaces a file is marked destructive

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #762 (ticket
3713, `clip` and `compare`).

1. **An output path can leave the project.** Each contract operation
   that writes a file joins the path it is given onto its folder and
   writes there, making folders on the way, with no check:
   - `clip` and `compare`: `root.join(out)`, then `create_dir_all` and
     `fs::write` (`crates/cli/src/contract/clip.rs:385-390`);
   - `bake`: its `out` (`crates/cli/src/contract/bake.rs:512`), its
     `sheet` (`bake.rs:525`), and its `audio` folder, which
     `clear_audio` **removes whole** with `fs::remove_dir_all` before the
     bake writes into it (`bake.rs:453-465`), so `"audio": "../.."`
     deletes a folder outside the project. Its `content` is already
     checked (`content_folder`, `bake.rs:312`, refusing `/`, `:`, `\`,
     `.`, `..` and empty parts): the one field of the contract that is;
   - `sfx`: its `out` and `wav`, from the working folder
     (`crates/cli/src/contract/sfx.rs:152`);
   - `attach`: `--screenshot` (`crates/cli/src/contract/attach.rs:903`)
     and `--perf-follow` (`attach.rs:712`, `File::create`, which empties
     a file that is there);
   - `export`: its `out` folder (`crates/cli/src/export.rs:433`);
   - `playtest`: its `history` folder
     (`crates/cli/src/contract/playtest.rs:320`).

   `Path::join` with an absolute path drops the base, and nothing refuses
   a `..` part, so through the MCP server one tool call (from a prompt a
   page or a file injected, say) can write or empty any file the user
   can, or remove a folder: `{"out": "../../.bashrc"}`, `{"out":
   "C:/Users/…"}`, `{"audio": "../.."}`. Of the output fields, none is
   checked; `bake.content`, an input folder, is the only field of the
   contract with a containment check.

2. **The annotations say these tools lose nothing.** `Effect::Loses` is
   documented as "files replaced, a running game ended"
   (`crates/cli/src/mcp.rs:709`), but `access()` gives `clip`, `compare`,
   `bake`, `sfx` and `attach` `Access::writes` (`mcp.rs:772-773`, 780,
   784, 793), so their `destructiveHint` is false although each
   replaces a file of the same name without asking. 3471 classed `bake`
   and `sfx` as "writes the project, not destructive". That holds only
   for new files, not for files they replace. An MCP client decides which
   calls to ask the person about from these hints.

**Earlier fix of the class:** none in the contract. 2207 (done) refused
absolute, `..`, backslash and empty parts for a bundle layer's paths
(`check_path` in `crates/assets/src/bundle.rs:329`), and that is the
shape to follow here. No ticket in `tickets/done` checked a contract
operation's output path (searched for "path traversal", "outside the
project", "absolute path").

**Why the MCP server and not the CLI:** a person's shell is theirs, and
CI relies on it. `ci.yml:407` runs `cargo shuyi bake --target desktop
--out ../../target/debug/hello-grid.pack` from `examples/hello-grid`. The
MCP server takes its input from an agent, which may have read something
hostile. So the check sits where the MCP server hands an input to an
operation, and the CLI keeps paths as given.

## Nick input

None.

## Open questions

- Q1 [technical] Where does the check sit, given that `mcp/host.rs`'s
  `Host` sees only the calls that run the game, and the server answers
  `bake`, `sfx`, `export`, `attach` and the rest itself? | default: where
  a call enters the server, `tools/call` and a task's alike, and in the
  host too | settled by agent: **In**, the host line
- Q2 [fact] Which text fields does an operation write, beyond the list
  above? | default: read each operation's use | settled by doc:
  `crates/cli/src/mcp/outputs.rs` (`path_fields`): also `run` and
  `scene`'s `perf_out`, `blender`'s `out` and `patch`'s `file`; and
  `compare`'s GIF is `clip.out`
- Q3 [technical] Is `new`'s `dir` checked? | default: no, a fourth role,
  as a game made beside the session's folder is the tool's use | settled
  by agent: **In**, the `path_fields` line
- Q4 [technical] `bake.content` through `inside` would take a `\`, which
  `content_folder` refused (the game's tool program is built with the
  path) | default: it still refuses one | settled by agent: **In**, the
  `content_folder` line

## Scope

**In:**
- One function, `contract::paths::inside(given: &str) -> Result<(),
  BadOutput>` (a new module `crates/cli/src/contract/paths.rs`), that
  refuses an empty path, an absolute one (`/x`, `\x`, a drive such as
  `C:` or `C:/x`, a UNC `\\host\x`), any `..` part, and an empty,
  `.` or `:` part, splitting on both `/` and `\`. Its rules are 2207's `check_path`, with backslashes
  read as separators instead of refused (a Windows agent writes them).
- One table, `path_fields(op: Op, session: bool) -> &'static
  [(&'static str, PathRole)]` (in `crates/cli/src/mcp/outputs.rs`), that classes **every text input field of every
  operation** as `PathRole::Writes` (an output path: checked),
  `PathRole::Reads` (a path only read), `PathRole::Makes` (`new`'s
  `dir`, not checked) or `PathRole::NotAPath`, nested fields by their
  place (`clip.out`, `start[].flag`). The
  `Writes` rows include at least `clip.out`, `compare.out`, `bake.out`,
  `bake.sheet`, `bake.audio`, `sfx.out`, `sfx.wav`, `attach.screenshot`,
  `attach.perf_follow`, `export.out` and `playtest.history`. The MCP
  server (`tools/call` and a task's call, `crates/cli/src/mcp/server.rs`)
  and its host (`crates/cli/src/mcp/host.rs`) check each `Writes` field
  present in a call's input against `inside` before it runs the operation, and
  answers `SH`-coded `WRONG_ARGUMENTS` naming the field and the path.
  Nothing is written or removed.
- **The guard is per field, from the schemas, not per operation.** A
  test walks every `Op`'s input schema (`contract::op_schemas`, session
  tools too) and fails on any field whose type is text (or a list of
  text) that has no row in `path_fields`, and on any row whose field
  the schema doesn't have. So a new field, on a new operation or on one
  that already has rows (as `bake.audio` was), fails CI until someone
  classes it. Operations that write only fixed paths (`new`'s folder is
  the project it makes; `add` edits the game's own `Cargo.toml`) class
  their fields like the rest, each with a comment.
- `bake.content_folder`'s check and `inside` become one: `content` is
  checked by `inside` plus its "is a folder" test, and still refuses a
  `\` (it is written with `/`), and its message keeps naming the field.
- `access()` (`crates/cli/src/mcp.rs`): every tool that may replace a
  file that is already there is `Access::loses`: `clip`, `compare`,
  `bake` (which also empties its `audio` folder), `sfx` (with `out` or
  `wav`), `attach` (with `screenshot` or `perf_follow`). Each row's
  comment says what it replaces or removes.
  `idempotent` stays as it is. `export` is already `loses`.
- `docs/contract.md`: one paragraph under the MCP server's section
  saying output paths through MCP are relative and stay inside the
  folder, and which tools are destructive and why.
- A `Behaviour:` line in the completion notes: through MCP, an absolute
  or `..` output path is refused, and five tools' `destructiveHint` is
  now true.

**Out (do not do):**
- The CLI: `cargo shuyi … --out <anything>` keeps working as now
  (`ci.yml:407` relies on it).
- Symbolic links inside the project that point out of it: the project's
  own links are the project's choice.
- Input paths that are only read (`import`, `replay`'s record,
  `crash`'s report): reading leaks nothing an agent couldn't read with
  its own tools, and a separate ticket can follow if one is wanted.
- Refusing to replace an existing file: the tools replace their own
  outputs by design; the annotation says so instead.

## Implementation steps

1. Write `crates/cli/src/contract/paths.rs` with `inside` and
   `BadOutput` (an enum: `Empty`, `Absolute`, `Parent`; `Display` names
   the problem). Unit-test it as below.
2. Write `PathRole` and `path_fields(op)` beside `access()` in
   `crates/cli/src/mcp.rs`, classing every text field of every input
   schema. To class a field, read where the operation uses it: a field
   reaching `fs::write`, `File::create`, `OpenOptions`, `create_dir_all`,
   `remove_dir_all`, `remove_file`, `fs::copy` or `fs::rename` is
   `Writes`.
3. The class guard: the schema-walking test of **In** (every text field
   has a row, every row names a real field). Give it a fixture schema
   with one unclassed field to show it fails.
4. In `mcp/host.rs`, before dispatch, read each listed field of the
   call's JSON input (a string, or absent) and refuse a bad one.
5. Change the five rows of `access()` to `loses`, and update the
   annotation tests in `crates/cli/src/mcp/tests.rs` and
   `crates/cli/tests/it/mcp.rs`.
6. `docs/contract.md`; gates.

## Acceptance criteria

- [x] Through the MCP server, `clip` with `out` `../x.gif`, `/tmp/x.gif`,
      `C:/x.gif` or `\\host\x.gif` answers `WRONG_ARGUMENTS` naming
      `out`, and no file is written (checked in a temporary folder whose
      parent is watched).
- [x] The same for `bake.out`, `bake.sheet`, `bake.audio`, `sfx.out`,
      `sfx.wav`, `attach.screenshot`, `attach.perf_follow`, `export.out`
      and `playtest.history`: one test each. For `bake.audio` `../x`, a
      folder `x` beside the project is still there afterwards.
- [x] `out` `clips/a.gif` and `clips\a.gif` still write inside the
      project.
- [x] The CLI's `cargo shuyi bake --out ../x.pack` still writes (a test
      of the CLI path).
- [x] `tools/list` gives `destructiveHint: true` for `clip`, `compare`,
      `bake`, `sfx` and `attach`.
- [x] Guard: the schema-walking test fails when any text input field of
      any operation has no row in `path_fields`, also on an operation
      that has other rows, and when a row names a field the schema lacks
      (shown on a fixture schema).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`contract/paths.rs`): empty, `.`, `a/../b`, `..`, `/a`, `\a`,
  `C:`, `C:/a`, `c:\a`, `\\h\a` refused; `a`, `a/b.gif`, `a\b.gif`,
  `a.b/c` accepted.
- Integration (`crates/cli/tests/it/mcp.rs`): each listed field refused
  over the server, no file written; one accepted path written inside.
- Unit (`mcp/tests.rs`): the annotations of the five tools.
- The class guard of step 3 and its fixture test.
- Unit (`bake`): `content` still refuses what `content_folder` refused,
  through `inside`.

## Completion notes

- `crates/cli/src/contract/paths.rs`: `inside(given)` refuses an empty
  path, an absolute one (a root, a drive, a UNC path), a `..` part, and
  an empty, `.` or `:` part, `/` and `\` both separating parts.
  `BadOutput` has a fourth variant, `Colon`, beside the ticket's three: a
  `:` in a later part is a Windows stream, and `content_folder` refused
  it.
- `crates/cli/src/mcp/outputs.rs`: `PathRole` and `path_fields(op,
  session)` class every text field of every tool's input, nested ones by
  their place (`clip.out`, `script.steps[].drop`); `refused` gives the
  `SH0001` answer naming the field and the path. It sits in its own
  module, not in `mcp.rs` (already 1,840 lines).
- The check runs where a call enters the server (`tools/call`, and a
  task's call, which falls back to `tools/call` when refused), and in
  `Host::call`. **Deviation:** the ticket put it in the host alone, which
  sees only the calls that run the game (Q1).
- **Deviation:** more fields write than the ticket listed (Q2): `run`
  and `scene`'s `perf_out`, `blender`'s `out` and `patch`'s `file` are
  `Writes` too, and `compare`'s GIF is `clip.out`. `new`'s `dir` is a
  fourth role, `Makes`, not checked (Q3).
- `bake`'s `content_folder` goes through `inside`, and still refuses a
  `\` (Q4); its test adds the cases `inside` refuses.
- `access()`: `clip`, `compare`, `bake`, `sfx` and `attach` are `loses`,
  each row saying what it replaces or empties.
- **Deviation:** the CLI test is `sfx --out ../x.sfx.ron` from a
  folder (`the_cli_writes_an_output_path_as_given_even_out_of_its_folder`),
  not `bake --out ../x.pack`, which needs a whole game. CI's own
  `bake --out ../../target/debug/hello-grid.pack` step on Hello, Grid
  (`ci.yml`) is the bake case.
- Docs: `docs/contract.md` (the annotations table, a bullet *Output
  paths stay inside*), and the book's `tools-for-agents.md`.

Guard: `every_text_field_of_every_tool_is_classed` walks every tool's input schema and fails on a text field with no row in `path_fields`, or a row with no field (its fixture: `the_class_guard_fails_on_an_unclassed_field_and_on_a_row_with_no_field`); `an_output_path_leaving_the_folder_is_refused_and_nothing_written` drives a real `shuyi mcp`
Behaviour: shuyi-cli: through the MCP server, an output path that is empty, absolute or has a `..`, empty, `.` or `:` part is refused with `SH0001` naming the field, and nothing runs; the CLI keeps paths as given
Behaviour: shuyi-cli: `tools/list` gives `destructiveHint: true` for `clip`, `compare`, `bake`, `sfx` and `attach`
Behaviour: shuyi-cli: `bake`'s refusal of a `content` root ends with why, in brackets, and a `:` anywhere in it is refused as before
Book: `site/content/learn/book/tools-for-agents.md` says which tools are destructive and that output paths stay inside.
Skills: none, no schema, template, format or problem code changed; the refusal is `SH0001`'s.
Game: nothing to adopt, the game drives no MCP tool with an output path (searched `destructiveHint`, `content_folder` and `"out": "../` in ibasho-corp/visions-of-shuyi: only its own test helper named `content_folder`).
Coordinated: 3591 (both edit `docs/contract.md`: 3591 the `doctor` section, 3761 the MCP server's; no shared lines)
Follow-ups: none
Nick input: none
