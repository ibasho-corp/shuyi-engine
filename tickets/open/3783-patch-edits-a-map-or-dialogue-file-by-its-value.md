---
id: "3783"
title: "`shuyi patch` edits a `.map` or `.dlg` file by the value its format reads, keeping its comments"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["2273", "3773", "3822"]
nick_input: none
completed:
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

- [ ] A `shuyi patch` that renames a map (`/name`) changes only the
      `name` line of a `.map` file with comments.
- [ ] A `shuyi patch` of a map with one feature at `/features/(x:1,y:8)`
      moves it, and its inverse puts it back.
- [ ] A `shuyi patch` that edits a scene's step keeps the `.dlg` file's
      comment lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a `.map` rename, a feature at `/features/(x:1,y:8)` and its inverse,
  a `.dlg` step edit with comments kept, a value the format refuses.
- Snapshot / integration: `shuyi patch --json` on a fixture map.

## Progress

- Steps 1–4: the hook (`ImportKind::value`, `write_value`; `Importers::kind_written_back`, `map_kind`), `patch`'s by-value path and its `value` answer, the tests, hello-grid and the template on `map_kind`, the docs. Next: build and run the tests (the machine's paging file was full from other sessions' builds), regenerate the schemas.

## Completion notes

*(Filled in by the session that completes the ticket.)*
