---
id: "3773"
title: "`shuyi patch`: the editor, agents and the CLI edit a data file through one contract operation, checked against the file's hash and the game's formats, answered with the ops that undo it"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3417"]
nick_input: none
completed: 2026-12-13
---

# 3773 — `shuyi patch` edits a data file, with undo

## Context

Split off 3417 at its **Split** line: 3417 shipped the pointers, the
four edits and their inverse in `shuyi_assets::ron_text`, and this
ticket is its steps 5–8, the contract operation every tool writes
through. Three kinds of tool will write a game's data files: an agent,
the editor's inspector (2507, parked) and `shuyi upgrade` (2517). This
gives them one write path that checks the result against the game's
formats and refuses a file that changed since the tool read it.

What Shuyi has (checked 2026-12-12):

- **3417 (done)**: `ron_text::Pointer::parse`, `Node::at_pointer`,
  `ron_text::Edit` (`replace`, `add`, `remove`, `move_to`; `#[non_exhaustive]`
  variants `Replace { path, value }`, `Add { path, value }`,
  `Remove { path }`, `Move { from, path }`), `ron_text::apply(text,
  &[Edit]) -> Result<Applied, EditError>` with `Applied { text, inverse }`,
  and `ron_text::set_entry` / `remove_entry`. `Pointer` shows as RFC 6901
  text (`Display`). The rules are the module doc of
  `crates/assets/src/ron_text.rs` and `docs/formats.md`'s section on
  editing a RON file. A failed edit is `EditError::AtEdit { index, error }`.
- **The contract**: `Op` (`crates/cli/src/contract.rs`) has 29
  operations; none edits a data file by path. `VERSION` is 62. Every
  operation is an MCP tool (`crates/cli/src/mcp.rs`,
  `crates/cli/src/mcp/host.rs`). `runs_the_game` and `with_game` are in
  `crates/cli/src/contract/cli.rs`. The schemas are in `crates/cli/schemas`
  with their fingerprint in `crates/cli/schemas/versions.json`.
- **The format check**: `import` (`crates/cli/src/contract/import.rs`)
  reads a file as every kind whose formats know it, through `Importers`
  (`Importers::standard()`, or `GameTools::importers` in
  `crates/cli/src/game.rs`), and gives each `ContentError` with its line.
- **The hash**: `shuyi_assets::fnv::Hasher` (`crates/assets/src/fnv.rs`)
  with `sized(&[u8])`, `no_std` and the same on every platform.
- **Problem codes**: `crates/cli/src/contract/codes.rs`; the last `SH3`
  code is `SH3020` (`DEBUG_FILE`), so the next free is `SH3021`.
- **2273 (open)** writes `MapText::write_back` and
  `dialogue::write_scene` for `.map` and `.dlg` files.
- **2294 (open)** applies a scene's overrides by JSON Pointer; it plans
  to apply them through this operation's code.

## Nick input

None.

## Scope

**In:**
- **One contract operation, `patch`** (`crates/cli/src/contract/patch.rs`,
  `Op::Patch`, name `patch`): `shuyi patch <file> --ops <json or
  @file.json> [--base <hash>] [--dry-run] [--print] [--json]`.
  - `file` is from the project's root; a path outside it is refused
    (`SH0001`).
  - The ops are a JSON list of RFC 6902 objects with RON values:
    `{"op": "replace", "path": "/hero/x", "value": "3"}`, `add`,
    `remove`, and `move` with `from`, read into `ron_text::Edit`s
    through `Pointer::parse`. `copy` and `test` are refused by name
    (`SH0001`).
  - `base` is the hash of the bytes the tool read: the 64-bit
    `fnv::Hasher::sized` of the file, written as 16 lowercase hex
    digits. A file whose hash is not `base` is refused with nothing
    written, under a new problem code (the next free `SH3` code, `SH3021`
    on 2026-12-12) that says to read the file again and redo the edit.
    With no `--base` it applies to the file as it is, and the answer has
    a limit line saying no base was checked.
  - The edits go through `ron_text::apply`; its `EditError` (with the
    failed edit's index) is refused as `SH0001`, the index and message
    in the answer.
  - After the edits, the new text is read as every kind that read the
    old text, through the same `Importers` `import` uses. A kind that
    read it before and doesn't now refuses the patch, with each
    `ContentError` and its line. A file no kind reads is only checked to
    parse as RON, with a limit line saying so.
  - The file is written only if every check passes and `--dry-run` is
    not given. It is written to a temporary file beside it, its hash is
    checked against `base` once more, and the temporary file is renamed
    over it.
  - An empty op list writes nothing and answers the file's hash: a
    tool's way to get its `base`.
  - The answer, `PatchOutput` (`#[non_exhaustive]`): `file`; `base` (the
    hash before); `hash` (after); `changed`; `written`; `kinds` (each
    kind that read it); `inverse` (`Applied::inverse` in the same JSON
    shape as the input, so it is a patch of its own with `base` set to
    `hash`); and `text` with `--print` or `--dry-run`.
  - It needs the game's kinds, so `runs_the_game` lists it and
    `with_game` runs it, as `import`. Without a game tool program it uses
    `Importers::standard()` with `import`'s limit line.
  - The MCP tool `patch` takes the same input; `ops` is a JSON list.
  - `patch.input.json`, `patch.output.json` and the fingerprint in
    `schemas/versions.json`. A new operation breaks no client, so the
    contract's `VERSION` stays (ADR-0150).
- **2273 wasn't done:** a `.map` or `.dlg` file is refused as not RON
  (`SH3004`); 3783, blocked by 2273, edits the value its format reads.
- **2294 wasn't done:** nothing to do here. A scene's loader can't link
  `shuyi-cli`, so 2294 applies its overrides with `ron_text::apply`, the
  edits this operation makes.
- Docs: a `patch` row in `docs/contract.md`'s operations table; the
  book's `tools-for-agents.md` shows an agent's patch with `base` and its
  undo; the skill pack's `shuyi-test` skill names `patch` as the way an
  agent changes a data file, and `check-skills` passes.
- No API break: only new items. No game PR has to follow this one.

**Out (do not do):**
- The pointers, the edits and their inverse: 3417 (done).
- The editor's undo stack, watching the files it has open and reloading
  on an outside change: 2507 (parked) and 2506's research. This ticket
  gives them the inverse ops and the stale-base refusal.
- Picking and dragging in the live view, whose drags become patches:
  3416.
- Game panels and inspector hints: 3418.
- Checking a value against 2515's JSON schema. The format's own decode
  is the stronger check.
- Format upgrades: 2517's `shuyi upgrade` keeps its own rewrite.
- Editing a running game's state. A patch edits a file; the game sees it
  by hot reload (2220).
- `copy` and `test` ops, and JSON values converted to RON. A value is
  RON text.
- Several files in one patch.

**Estimated size:** about 1,000 lines (code 500, tests 400, docs 100),
without the `.map` and `.dlg` path; that part adds about 400.

**Split:** past 1,000 lines, split off the `.map` and `.dlg` path into a
new ticket blocked by this one.

## Implementation steps

1. Read `crates/assets/src/ron_text.rs`'s module doc and
   `ron_text/edit.rs` (3417), `contract/import.rs`, and how
   `contract/cli.rs` and `mcp/host.rs` run `Op::Import`. If 2273 is
   done, read `MapText::write_back` and `dialogue::write_scene`.
2. Add `contract/patch.rs`: the input and output types, argument
   parsing, the ops' JSON to `Edit`s and back, the hash, the format
   check through `Importers`, and the atomic write. Add `Op::Patch`
   everywhere `Op::Import` is listed (`contract.rs`: the list, the name,
   the schema pair; `contract/cli.rs`: `runs_the_game` and `with_game`;
   `mcp.rs` and `mcp/host.rs`).
3. If 2273 is done, add the `.map` and `.dlg` path.
4. Add the new problem code in `contract/codes.rs`, with its page for
   `explain`.
5. Write the schemas (`shuyi schema --out crates/cli/schemas`) and their
   fingerprint.
6. Docs: as Scope's docs bullet says.

## Acceptance criteria

- [x] `shuyi patch` with a stale `--base` answers the new code, and the
      file's bytes don't change.
- [x] `shuyi patch` whose result a kind that read the file can't read
      (a palette's color made `"blue"`) is refused with that kind's
      `ContentError` and its line, and nothing is written.
- [x] `shuyi patch` on a path outside the project, or with a `copy` op,
      answers `SH0001`.
- [ ] ~~If 2273 is done: a `shuyi patch` that renames a map (`/name`)
      changes only the `name` line of a `.map` file with comments, and
      one that edits a scene's step keeps the `.dlg` file's comment
      lines.~~ (not done: moved to 3783)
- [x] `shuyi patch --dry-run` and `--print` give the new text, and
      `--dry-run` writes nothing (`--print` writes, as Scope says); an
      empty op list answers the file's hash.
- [x] The answer's `inverse`, sent back as a patch with `base` set to
      the answer's `hash`, gives a file that reads as the same value as
      before; for a patch of `replace` ops only, the same bytes.
- [x] The MCP tool `patch` gives the same answer as the CLI's `--json`
      on the same input.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the ops' JSON both ways; the stale base, the format refusal,
  the dry run, the empty op list, a path outside the project, a refused
  op name.
- Snapshot / integration: `shuyi patch --json` on a fixture project,
  through the CLI and through the MCP host, with its schemas checked by
  the contract's schema test.

## Completion notes

What was done:

- `crates/cli/src/contract/patch.rs`: `Op::Patch`, `shuyi patch <file>
  [--ops <json | @file.json>] [--base <hash>] [--dry-run] [--print]`, and
  the MCP tool `patch`. The file is read from the project's root (a path
  with `..`, a root or a drive, or a link leading out, is `SH0001`), its
  hash checked against `base`, the ops applied through
  `ron_text::apply`, the new text read as every kind that read the old
  one through `import`'s `Importers` (a new `FileCx` and
  `Importers::read_each` in `contract/import.rs`, which `import` now
  uses too), and the file written to a temporary file beside it, its
  hash checked again, then renamed over it.
- `SH3021` (`stale-base`) with its page, `crates/cli/errors/SH3021.md`.
- `patch.input.json`, `patch.output.json` and a fingerprint line; the
  contract stays at version 62 (`cargo xtask contract`: no break).
- Docs: `docs/contract.md` (the row, the section, the MCP tables),
  `docs/formats.md`'s pointer to it, the book's `tools-for-agents.md`
  (*Changing a data file*), the `shuyi-test` skill (step 7), the README's
  `shuyi-cli` row and the program's usage.
- Settled what named it: 2273 (its `.map`/`.dlg` line points at 3783),
  2294 (applies overrides with `ron_text::apply`, never `shuyi-cli`).

Deviations:

- `PatchOp` is one flat object, as RFC 6902's are: `op` (`PatchOpKind`:
  `replace`, `add`, `remove`, `move`), `from`, `path`, `value`, with
  constructors. A field its kind lacks or doesn't take is `SH0001` with
  the op's index (`op 0: \`remove\` takes no \`value\``); `copy` and
  `test` are refused by serde's `unknown variant \`copy\``. An enum
  tagged by `op` was tried first: its listed schema was 1,800 bytes
  longer, and its tags wrote `"const": "add"`, which the answer schemas'
  test reads as another operation's name.
- `PatchOutput` has `errors` too, the ticket's "each `ContentError` and
  its line": a format refusal is `ok: false` with them and no code, as
  `import`'s and `check`'s errors are.
- `--ops` is optional: none is the empty list (the file's hash). An
  `@file.json` is read from the project's root, as the file is: the
  game's tool program runs there.
- The inverse's map keys are written as the file writes them
  (`/"text"`, not `/text`): 3417's `ron_text` pins them so.
- The MCP tool list was 48 bytes under its budget (`TOOLS_LIST_BUDGET`),
  and `patch` adds about 4 KB. Room was made, not budget: the listed
  input and output schemas leave out their top's `$schema` (MCP reads a
  schema without one as 2020-12, ours) and `title` (the Rust type's
  name), about 5 KB over 31 tools. The checked-in schema files keep
  both; `docs/contract.md` says so.
- The ticket counted 29 operations; `Op` had 30 (`verify` too).
- Three functions passed clippy's 100 lines with the new branch:
  `patch` (its read and its apply are helpers), the host's `one_off`
  (`with_kinds`) and `lib.rs`'s `run` (`with_standard_kinds`).

- From CodeRabbit's review: a link is refused (the rename would replace
  the link, not the file it names), and so is a read-only file; the
  temporary file is made with `create_new` (never through a link already
  there) and takes the file's permissions before its bytes; through MCP a
  `project` named and not found is refused for `patch`, never read as
  the session's folder; an edit that a new kind reads says in `limits`
  that `inverse` may be refused by it; the printed undo line escapes an
  apostrophe for a shell; an empty patch with `--print` gives the text.
  The window between the second hash check and the rename stays: no file
  system offers a rename on condition, and `docs/contract.md` says so.
- From its second review: a read-only file is refused only when a write
  is due (no ops and `--dry-run` still answer); `patch` with no
  `project` still edits the session's folder outside a project (only a
  `project` named and not found is refused); a patch that wrote its file
  is never sent again to a fresh server when the engine moved under the
  MCP session. The new file takes the old one's mode or read-only flag,
  not its owner or access lists: `docs/contract.md` says so.
- From its third review: a project's `shuyi.ron` is refused (it says how
  the game is built and run, and a patch that broke it would leave its
  project unfound for the undo); an empty patch gives a file's text only
  when a kind reads it or it is RON.
- From its fourth review: the project file is refused under any case of
  its name (`SHUYI.RON`); whether a file is RON is asked of the `ron`
  crate, which reads raw names (`r#type`) and stops at 128 levels of
  nesting. `ron_text`'s own parser has no such limit and runs out of
  stack on a text nested 100,000 deep, so `patch` refuses a file or an
  op's value that `ron` doesn't read before `ron_text` sees it. The limit in
  `ron_text` itself, for its other callers, is 3818.
- From its fifth review: each op's value is read under the file's
  `#![enable(…)]` lines, so an undo whose value needs them applies; a
  project file that is there and doesn't load is refused (`SH1002`)
  for `patch`, from the CLI and through MCP, never taken as "no
  project" with the working folder as the root. A patch whose answer is
  lost after its write (the host stops before its reply) is 3793.
- From its sixth review: `patch` edits only data, a file named `.ron` or
  one a kind of the game's formats reads (JSON reads as RON, and
  `.mcp.json` or an agent's settings say what to run); a file is written
  only if this process may open it to write, not when its read-only flag
  is merely clear.
- From its seventh and eighth reviews: `patch` refuses a `shuyi.ron`
  between the folder and its project that the lookup passes over (a
  folder, a link that leads nowhere, a pipe, one it may not look at), so
  neither the project above nor none stands in for it
  (`Project::passed_over`). The lookup itself, which every command uses,
  is as it was: changing it moved `mcp --ready` and `import` too. Through
  MCP, a `project` written as the session folder's own path counts as
  none given, as `docs/contract.md` now says.
- From its ninth review: the MCP check reads a `project` from the
  session's folder, as the lookup does, and a project named there whose
  `shuyi.ron` the lookup passes over is refused as not reading
  (`SH1002`), not as missing; `docs/contract.md` says an `inverse` names
  its file by path and bytes, not by checkout.
- From its tenth review: the MCP tool `patch` is marked destructive
  (`destructiveHint: true`): it writes over a file, and a kind may refuse
  its undo, so a client asks before it runs.

Follow-ups: 3783, 3818, 3793

Size: 2,220 counted lines, not split further: the `.map`/`.dlg` path,
the ticket's split point, moved to 3783; what is left is one operation
that can't land in parts (an `Op` without its CLI and MCP wiring, its
schemas or its section of `docs/contract.md` fails the contract's tests),
the review's fixes guard its one write, and 932 of the lines are tests.

Behaviour: shuyi-cli: `shuyi mcp`'s `tools/list` lists each tool's input
and output schema without its top's `$schema` and `title` (the schema
files and `shuyi schema` keep them).

Searched the game for `$schema` and
`inputSchema` (`gh search code --repo ibasho-corp/visions-of-shuyi`): no
hit.

Book: `site/content/learn/book/tools-for-agents.md`, *Changing a data
file*.

Coordinated: told the sessions of 2107, 2141, 2171, 2419, 2643, 3296,
3370, 3772 and 3774 (`cargo xtask tickets peers`).
Coordinated: 2171 (#901 adds a paragraph to `skills/shuyi-test/SKILL.md`'s
*Proving a level winnable*, this one to its step 7; neither raises its
version; the second to land merges `main` and keeps both).
Coordinated: 2107 (#907 adds a `RENAMED` line to `contract/flags.rs` and
`--state` to `docs/contract.md`'s `new`; different lines from `patch`'s;
the second to land merges `main` and keeps both).
Coordinated: 2178, 2177, 2179 and 2644 (each adds or changes a row or a line of `docs/formats.md`, this
one changes one sentence of its section on editing a RON file; the
second to land merges `main` and keeps both).
Coordinated: 3952 (it adds a sentence to `docs/contract.md`'s `doctor`,
this one the `patch` row, section and MCP tables; the second to land
merges `main` and keeps both).
Coordinated: 3785 and 3790 (each edits `crates/cli/src/mcp/{server,host}.rs`,
`mcp.rs`, the schemas and `docs/contract.md` (3790 the `shuyi-test`
skill and the book's chapter too), on different lines; the
second to land merges `main`, regenerates the schemas and their last
fingerprint line, and checks the tool list's budget).
Coordinated: 3781 (it edits `crates/cli/src/mcp/host.rs`'s `step` and
`docs/contract.md`'s Steps, this one the Import arm and the `patch`
lines; the second to land merges `main` and keeps both).
