---
id: "3773"
title: "`shuyi patch`: the editor, agents and the CLI edit a data file through one contract operation, checked against the file's hash and the game's formats, answered with the ops that undo it"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["3417"]
nick_input: none
completed:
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
- **Either order with 2273:** if 2273 is done, a patch to a `.map` or
  `.dlg` file edits the value its format reads, not the text: the ops'
  pointers address that value's serde tree (ADR-0084 §5), a `GridMap`
  (`/name`, `/tiles/...`, `/features/...`) or a `DialogueFile`
  (`/scenes/0/...`); the file is read through its kind, the edits apply
  to the value, the result is written through 2273's
  `MapText::write_back` and `dialogue::write_scene` (and `remove_scene`
  for a scene that goes), and the inverse ops are computed on the value
  the same way. **The value's tree is RON's, not JSON's:** a
  `GridMap`'s `features` is keyed by `Pos`, a struct, and `serde_json`
  refuses a non-string object key (`key must be a string`), so the value
  is never turned into a `serde_json::Value`. It is printed as RON
  (`ron::to_string`), edited with 3417's `ron_text::apply` (whose map
  keys read as RON text, `/features/(1,8)`, and whose inverse is checked
  there), and read back through the kind's format, which refuses what
  doesn't decode. A test patches a map with one feature at
  `/features/(1,8)` and at `/name`. The kinds hook for this sits beside `ImportKind::read`
  in `contract/import.rs`, for the engine's map and dialogue kinds and a
  game's (`GameTools::importers`). If 2273 isn't done, a `.map` or
  `.dlg` file is refused as not RON (`SH3004`), and this ticket writes a
  ticket for that part, blocked by 2273.
- **Either order with 2294:** if 2294 is done, move its pointer
  application into this operation's code and have it call that; if not,
  nothing to do (2294 applies its overrides through this operation).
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

- [ ] `shuyi patch` with a stale `--base` answers the new code, and the
      file's bytes don't change.
- [ ] `shuyi patch` whose result a kind that read the file can't read
      (a palette's color made `"blue"`) is refused with that kind's
      `ContentError` and its line, and nothing is written.
- [ ] `shuyi patch` on a path outside the project, or with a `copy` op,
      answers `SH0001`.
- [ ] If 2273 is done: a `shuyi patch` that renames a map (`/name`)
      changes only the `name` line of a `.map` file with comments, and
      one that edits a scene's step keeps the `.dlg` file's comment
      lines.
- [ ] `shuyi patch --dry-run` and `--print` give the new text and write
      nothing; an empty op list answers the file's hash.
- [ ] The answer's `inverse`, sent back as a patch with `base` set to
      the answer's `hash`, gives a file that reads as the same value as
      before; for a patch of `replace` ops only, the same bytes.
- [ ] The MCP tool `patch` gives the same answer as the CLI's `--json`
      on the same input.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the ops' JSON both ways; the stale base, the format refusal,
  the dry run, the empty op list, a path outside the project, a refused
  op name.
- Snapshot / integration: `shuyi patch --json` on a fixture project,
  through the CLI and through the MCP host, with its schemas checked by
  the contract's schema test.

## Progress

- Steps 1–5: `contract/patch.rs` (flat RFC 6902 `PatchOp`), `Op::Patch`
  wired in the CLI, MCP and host, `SH3021`, schemas and fingerprint;
  the tool list kept under its budget by dropping each listed schema's
  top `$schema` and `title`. Lib tests pass. Next: the binary test, the
  book, the skill, the follow-up ticket 3783 (`.map`/`.dlg`, blocked by
  2273), gates.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
