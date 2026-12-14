---
id: "3783"
title: "`shuyi patch` edits a `.map` or `.dlg` file by the value its format reads, keeping its comments"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2273", "3773", "3822"]
nick_input: none
completed: 2026-12-14
---

# 3783 — `shuyi patch` edits a `.map` or `.dlg` file by its value

## Context

Split off 3773, which shipped `shuyi patch`
(`crates/cli/src/contract/patch.rs`) for RON files before the map and
dialogue writers existed, so a `.map` or `.dlg` file is refused there as
not RON (`SH3004`). This ticket is that part. 2273 (done) wrote
`MapText::write_back`; its `.dlg` half was split off as 3822 (done),
which wrote `dialogue::write_scene` and `remove_scene`.

A `.map` file is a RON header, a `---` line and a grid; a `.dlg` file is
scenes, `#` comments and continued lines. Neither is one RON text, so the
ops' pointers address the value the format reads (ADR-0084 §5): a
`GridMap` (`/name`, `/tiles/...`, `/features/...`) or a `DialogueFile`
(`/scenes/0/...`).

**The value's tree is RON's, not JSON's:** a `GridMap`'s `features` is
keyed by `Pos`, a struct, and `serde_json` refuses a non-string object
key (`key must be a string`), so the value is never turned into a
`serde_json::Value`. It is printed as RON (`ron::to_string`), edited with
3417's `ron_text::apply` (whose inverse is checked there), deserialized
back into the kind's value, and only then written as the file's text and
read by the format's own reader (`MapText::read` needs the `---` line, so
it never reads the edited RON). `ron_text` matches a map key by its RON
text, and `Pos` is a struct with named fields, so `ron::to_string` writes
a feature's key `(x:1,y:8)` and its pointer is `/features/(x:1,y:8)`, not
`/features/(1,8)`; a test pins the form the printing gives.

## Nick input

None.

## Scope

**In:**
- A hook beside `ImportKind::read` in `contract/import.rs` for a kind
  whose file isn't RON: read the file as its value, print the value as
  RON, and write a changed value back through the kind's writer; the
  engine's map and dialogue kinds have it, and a game's
  (`GameTools::importers`) can.
- In `patch`: for a file such a kind reads, the ops apply to the printed
  value through `ron_text::apply`, the edited RON is deserialized as the
  kind's value, written through 2273's `MapText::write_back` or
  3822's `dialogue::write_scene` (`remove_scene` for a scene that goes), and the
  inverse ops are those `ron_text::apply` gave on the value. The written
  text is read by the format's reader before it replaces the file. The
  hash check, the temporary file and the answer stay 3773's.
- `docs/contract.md`'s `patch` section: the `.map` and `.dlg` path
  replaces its line saying they are refused.

**Out (do not do):**
- Everything 3773 shipped: the operation, its hash, its format check.
- The write-back itself: 2273 (the map's) and 3822 (the dialogue's).

**Estimated size:** about 400 lines (code 200, tests 170, docs 30).

## Implementation steps

1. Read 3773's `contract/patch.rs`, 2273's `MapText::write_back`, and
   3822's `dialogue::write_scene` and `remove_scene`.
2. Add the hook to `ImportKind` and the map and dialogue kinds.
3. Route a file such a kind reads through it in `patch`.
4. Docs: `docs/contract.md`'s `patch` section, the book's
   `tools-for-agents.md` if its example changes.

## Acceptance criteria

- [x] A `shuyi patch` that renames a map (`/name`) changes only the
      `name` line of a `.map` file with comments.
- [x] A `shuyi patch` of a map with one feature at `/features/(x:1,y:8)`
      moves it, and its inverse puts it back.
- [x] A `shuyi patch` that edits a scene's step keeps the `.dlg` file's
      comment lines.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a `.map` rename, a feature at `/features/(x:1,y:8)` and its inverse,
  a `.dlg` step edit with comments kept, a value the format refuses.
- Snapshot / integration: `shuyi patch --json` on a fixture map.

## Completion notes

What was done:

- `contract/import.rs`: `ImportKind` has two more methods, `value` (the
  file read as the kind's value and printed with `ron::to_string`) and
  `write_value` (RON text read back as the value and written into the
  file's text); a kind has them through `ByValue`. Two public builders
  add such a kind: `Importers::kind_written_back::<K>(summary,
  write_back)`, for any kind of a game's whose text isn't RON, and
  `Importers::map_kind::<T, F>(format, terrain, summary)`, which
  registers the `.map` format and the `map` kind written back through
  `MapText::write_back` (when a `map` format was registered before, the
  kind is only read: that reader and this writer may disagree). The engine's dialogue kind is now added with
  `kind_written_back` and a writer that takes out each scene gone
  (`remove_scene`) and writes each scene changed or added
  (`write_scene`), by id; it refuses an edit of what follows from the
  text (the file's `file`, `story`, `var_lines`, a scene's `file`,
  `line`, `lines`) alone, takes them from the text when a scene's
  content changes too (so a whole scene replaced is undone), renames a
  scene in place (its `@scene` line, `renames` and `rename_scene`), its
  comments kept, writes a new scene after the scene before it
  (`insert_scene`), and reads
  the text it wrote back: the scenes in their order, with the line ids
  the parser gives, so a scene moved is refused. Every kind written back
  first checks that the edited value reads back as itself, so a field the
  kind doesn't have is refused, not dropped (CodeRabbit's review).
- `mcp.rs`: `patch`'s tool description says a `.map` or `.dlg` is edited
  as its value, with the struct key `/features/(x:1,y:8)`; it was
  tightened to stay under the tool list's budget.
- `contract/patch.rs`: a file one of its reading kinds edits by value
  goes through `by_value`: the ops apply to the printed value
  (`applied_to`, the old op checks), the kind writes the result, and the
  text written is read again by every kind as before (`read_again`,
  split out of `patch` for clippy's length). `inverse` is the ops
  `ron_text::apply` gave on the value. A value the kind doesn't read or
  write is refused as `SH0001`, nothing written, and so is an edit whose
  undo wouldn't give the content back, checked by applying it to the
  value written (what the text decides aside: a dialogue's line ids and
  places). The answer has a new `value` field: the value read from the
  text written (a dialogue's line ids as its text gives them after a
  rename; with no ops, the file's), with `--print` or `--dry-run`, so a
  tool sees the pointers' shape.
- Hello, Grid and the top-down-grid template add their map kind with
  `map_kind`, so their `.map` files are patched.
- Tests: `patch/tests/by_value.rs` (a map renamed changes only its
  `name` line and is undone to the same bytes; the feature at
  `/features/(x:1,y:8)`, the form `ron` prints, moved and moved back to
  the same bytes; three values the format refuses; a `.dlg` step edited
  with its comments kept, and undone; a scene removed; a scene's `line`
  refused), and Hello, Grid's
  `patch_moves_a_piece_on_the_stage_map_through_its_value_and_back`,
  whose `--json` answer is the snapshot `patch_stage_map` (the contract's
  version masked, so a later version doesn't touch it).
- Docs: `docs/contract.md`'s `patch` section, and the book's
  `tools-for-agents.md` (an example on a map).

Deviations:

- The ticket says "the engine's map and dialogue kinds have it": the
  engine's importers have no map kind, since a map's terrains are the
  game's (`GridMap<T, F>`). The engine gives a game `Importers::map_kind`
  instead, and Hello, Grid and the template use it; with the engine's
  importers alone a `.map` is still refused as not RON (`SH3004`), as
  the existing test checks.
- The `value` answer field was added (not named in the ticket): without
  it a tool has no way to read the value's RON, which `import --print`
  gives in Rust's debug form. The schemas gained it with no break
  (`cargo xtask contract`: no break, version 62 kept).

Size: 1,299 counted lines after the rounds of review fixes, past
the planned 1,000; it would split cleanly at the dialogue's writer
(`write_dialogue`, `renames`, `insert_scene` and their tests) apart from
the hook and the map, but both halves are finished and tested, so it
stays one PR.

Behaviour: shuyi-cli: `patch` of a `.dlg` file the engine's dialogue kind reads edits its value and writes it back, instead of refusing it as not RON (`SH3004`)
Behaviour: shuyi-cli: `patch` answers `value`, the value of a file edited through its value, with `--print` or `--dry-run` (null otherwise)

No break: `PatchOutput` is `#[non_exhaustive]`, and the two builders are
new. The game (`gh search code --repo ibasho-corp/visions-of-shuyi
Importers`, `PatchOutput`): its importers add RON kinds (battles, world
maps, pools, classes, items), which keep the RON path; only `.dlg` files
the engine's dialogue kind reads change, as the `Behaviour:` line says.

Game: nothing to adopt, its kinds are RON files; a `.dlg` it patches is edited as the `Behaviour:` line says, and its maps would need `map_kind` only if it patches `.map` files
Skills: none, the pack's `patch` example (`shuyi-test`) edits a RON tuning file, which is unchanged
Coordinated: 3792 (both change `crates/cli/src/template/plans.golden`; whichever of #961 and #949 lands second merges `main` and re-blesses it with `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`, never hand-resolved)
Coordinated: 3796 (`docs/contract.md`: separate sections, either lands first; `plans.golden`: whichever of #961 and #951 lands second merges `main` and re-blesses it)
Coordinated: 3818 (both change `contract/patch.rs`'s `applied`; whichever of #961 and #962 merges second merges `main` and fits the other's shape: #961's `applied` / `applied_to` split, #962's order with "not RON" before the data-file check)
Coordinated: 3983 (both change `crates/cli/src/mcp.rs`: #961 the `patch` tool's description, 3983 four lines in `main`; separate hunks, either lands first, and 3983 touches no tool description, so the list's budget holds)
Follow-ups: none
