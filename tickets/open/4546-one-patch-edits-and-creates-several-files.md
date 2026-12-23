---
id: "4546"
title: "One patch edits and creates several data files, checked together and written all or none, and an op can test the value it changes"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/patch.rs", "crates/assets/src/ron_text/edit.rs", "crates/cli/src/mcp.rs", "docs/contract.md"]
---

# 4546 — One patch edits and creates several data files

## Context

Found twice by the audit of 2026-12-22, by reading the code.

A change to a game's data often spans files: a new foe is a row in a
table, a feature on a map, a name in `en.ron` and a scenario in
`play.ron`. `shuyi patch` (3773, done) takes one `file`
(`PatchInput`, `crates/cli/src/contract/patch.rs:204`), so today:

- **The game is broken between two calls.** The map names a foe the table
  doesn't have yet. If the second patch is refused, the first stays.
- **It is two calls a file.** The tool's description
  (`crates/cli/src/mcp.rs:1147`), the `shuyi-test` skill and the book's
  *Tools for agents* all teach a first call with no ops, for the hash.
  `base` is optional, but without it nothing guards the edit.
- **`patch` can't make a file.** A new level or language file fails at
  `fs::read` with `SH3004` (line 494), so the agent writes it by hand and
  no kind checks it.
- **RFC 6902's own guard, `test`, is refused by name.** `PatchOpKind` is
  `#[non_exhaustive]` and says that it may come.

3773 left several files and `test` out as scope. No decision is against
them.

**The gain,** counted from the calls: four files go from 8 guarded calls
(4 unguarded) to 1, and one guarded edit from 2 calls to 1. How often
agents make such edits isn't measured. Each call over MCP also starts the
game's tool program (`mcp/server.rs:1817`), after a rebuild when the last
patch changed a file under `files/`. 4015 plans to answer it from a warm
host, so don't count that time as this ticket's gain.

## Nick input

None.

## Scope

**In:**
- **`files` in `PatchInput`**: a list of `FilePatch { file, ops, base,
  text, delete }`. Today's `file`, `ops` and `base` stay as the form for
  one file, and exactly one of the two forms is given (`SH0001`
  otherwise). A file twice in a set is refused. `FilePatch` is
  `#[non_exhaustive]` with a constructor (ADR-0039).
  - `text` creates the file with this text. It is refused when the path
    exists, and beside `ops` or `base`. The path keeps `inside`'s rules
    (in the root, no link, never `shuyi.ron`), its folder must exist, and
    the text must read as a kind that claims the name, or be RON in a
    `.ron` file.
  - `delete: true` removes a file. It needs `base` and is what undoes a
    creation.
- **All or none.** Each file is planned first, in memory: today's steps 1
  to 3. A set with one error writes nothing, and its answer has every
  file's errors. Then every temporary file is written, every hash checked
  again, and each is renamed in order. If a rename fails, the files
  already renamed get their old bytes back, and the answer says so.
- **Checked as one set.** A file that names another file of the set reads
  its planned bytes, not the disk's: a new sound and the manifest that
  names it pass together.
- **`test`**: `Edit::Test { path, value }` in `ron_text::apply` and
  `PatchOpKind::Test`. It passes when the value at `path` reads as the
  same `ron::Value` as `value`. Otherwise the patch is refused with the
  op's index and the value found. It adds nothing to the undo. On a
  `.map` or a `.dlg` it reads the value the other ops address. A patch
  with a `test` has no "no base given" limit.
- **The answer**: `files`, one entry a file (what `PatchOutput` says of
  one), and `inverse_files`, the undo of the whole set in the input's
  shape. For a set the answer's own `file`, `base` and `hash` are empty,
  and `changed` and `written` speak of the set. A one-file patch answers
  as it does today.
- **The command line**: `patch --files <json | @file.json>`.
- **The words**: `PATCH` in `mcp.rs`, the `shuyi-test` skill (step 7), the
  book's page and `docs/contract.md` teach one call with a `test` on what
  was read, and `base` when the whole file matters.

**Out (do not do):**
- Rust files, `shuyi.ron`, and any file `patch` refuses today.
- A set that survives a crash between two renames: no file system renames
  several files as one. `docs/contract.md` says so where it describes the
  race today.
- `copy`.
- Suggested fixes in a problem's answer.

**Either order with 4545:** if 4545 is done, the planned bytes are looked
up before the disk in its folder reader; if not, they are laid over the
files `folder_bundle` reads.

**Either order with 4580** (`sfx --cue` writes a sound and its cue): if
4580 is done, its writes move onto this plan and commit; if not, nothing to
do (4580 uses them).

**Either order with 4064:** if 4064 is done, its check runs once before
and once after the whole set, and `after_write` is the set's; if not,
nothing to do (4064 runs it so).

**Either order with 3793:** if 3793 is done, the answer it keeps for a
lost patch covers a set, its `inverse_files` too; if not, nothing to do
(3793 keeps a set's answer).

**Either order with 2882:** if 2882 is done, change the sentence on
`patch` in `INSTRUCTIONS` to the one-call form; if not, nothing to do
(2882 writes that sentence).

**Estimated size:** about 950 lines (code 400, tests 420, docs 130).

## Implementation steps

1. `Edit::Test` in `crates/assets/src/ron_text/edit.rs`: its value is
   checked as the others' are, `apply_one` gives the same text and no
   undo, and the property test over edit lists draws it.
2. Split `patch()` into `plan` (one file: its path, old bytes, new bytes,
   undo, kinds, errors) and `commit` (a list of plans). Make the one-file
   form a set of one, and run today's tests unchanged.
3. Add `files`, creation and deletion, then the overlay of planned bytes
   in `FileCx`.
4. The answer, `text()`, the arguments, the schemas and their
   `versions.json` line (`docs/contract.md`, *Changing an input or an
   answer*). Every change is additive.
5. The tool list is near `TOOLS_LIST_BUDGET`, which only goes down: make
   room by shortening `PATCH`, whose two-call text goes.
6. The skill, the book and `docs/contract.md`.

## Acceptance criteria

- [ ] A set of three files whose third fails leaves all three byte for
      byte as they were, and the answer names the third's errors.
- [ ] When the third rename is made to fail, the first two files have
      their old bytes again.
- [ ] A set that creates a `.sfx.ron` and names it in `audio.ron` passes in
      either order of the two files. The same edit of `audio.ron` alone is
      refused.
- [ ] `inverse_files` sent back gives every file its old value, and
      removes the file the set created.
- [ ] A `test` that doesn't hold writes nothing and names the op and the
      value found, on a `.ron` file and on a `.map`.
- [ ] Every test of `patch` from before this ticket passes unchanged.
- [ ] `TOOLS_LIST_BUDGET` isn't raised.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Edit::Test` (equal by value and not by text, a path that isn't
  there, inside a list of ops); each refusal of the two forms, `text` and
  `delete`.
- Property: over generated sets of small RON files, a set then its
  `inverse_files` reads back as the first values; a set with one bad op
  changes no byte.
- Integration: a set over MCP starts the game's program once (the counting
  fake `Launches`, `crates/cli/src/mcp/server/tests.rs`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
