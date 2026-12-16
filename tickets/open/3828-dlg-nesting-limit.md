---
id: "3828"
title: "Cap the nesting of a .dlg file so a deeply nested one is refused instead of aborting the CLI and the MCP server, guarded by a small-stack depth property"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3828 — Cap the nesting of a .dlg file so a deep one is refused, not a process abort

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Dialogue's walk recurses with no limit. `walk_steps`
(`crates/assets/src/dialogue/walk.rs:149`) calls itself for each step
inside another (`deeper`, line 176), and nothing caps the depth. The
only property over nesting (`crates/assets/src/dialogue/tests.rs:1820`)
uses `prop_recursive(2, 8, 3, ..)`, so it never builds more than 8
levels. The sibling format `message` caps its depth (`MAX_DEPTH = 8`,
`crates/assets/src/message.rs:57`).

The finder made a file of 5000 nested `@if` blocks and imported it with
a debug build of `shuyi` (`target/debug/shuyi.exe`). The process died
with "thread 'main' has overflowed its stack". The same file at 2000
levels imported cleanly. A stack overflow is an abort, not a panic: the
CLI and the MCP server (which reads `.dlg` for `check` and `import`) go
down with no error. These numbers are from a debug build; a release
build's frames are smaller, so its threshold is deeper, but the
recursion is unbounded in both.

3818 fixed the same harm for RON (`ron_text` and deep nesting) and
covered RON only. No open ticket covers `.dlg`; 3337 (crash minidumps)
is about reporting a crash, not this one.

## Nick input

None.

## Scope

**In:**
- A nesting limit in `parse_dlg` (`crates/assets/src/dialogue/parse.rs:128`)
  that covers the open block stack and the `@if` blocks inside a
  reaction: deeper input gives one `ContentError` at the opening line of
  the block past the limit.
- A depth property run on a thread with a 256 KiB stack.
- A test listing every recursive text reader in `shuyi-assets` with its
  depth limit.

**Out (do not do):**
- Changing the limits of `message`, `ron_text` or JSON.
- Rewriting the walk as an iterative loop (the limit makes the
  recursion safe; an iterative walk is a separate change if ever
  needed).

## Implementation steps

1. Add `pub const MAX_NESTING: usize = 64;` to the dialogue parser
   (`parse.rs`), and count depth where a block opens (the open stack and
   a reaction's `@if`). Past it, push one `ContentError` naming the
   line of the opening block and the limit, and skip that block's body.
2. Check that `walk_steps`, `print_scene` and the drop of a
   `ParsedScene` stay within the limit by construction (they only see
   what parsing accepted).
3. Add a proptest in `crates/assets/src/dialogue/tests.rs`, run inside
   `std::thread::Builder::new().stack_size(256 * 1024)`. Generator:
   a depth `d` in `1..=4 * MAX_NESTING` of nested `@if`, `@choice` and
   reaction `@if` blocks, mixed. Property: parse, walk, `print_scene`
   and drop never abort; for `d <= MAX_NESTING` the scene round-trips
   (print then parse gives the same scene); for `d > MAX_NESTING` the
   only error is the depth error.
4. Keep as fixed cases: 5000 nested `@if`; the same file through
   `--print`; a `@choice` whose reaction nests `@if` 5000 deep.
5. Add a test that lists each recursive text reader in `shuyi-assets`
   with its limit (`message`'s `MAX_DEPTH`, `ron_text`'s (3818), JSON's
   (`serde_json`'s 128) and `.dlg`'s `MAX_NESTING`) and, for each,
   parses a file one level past the limit on the small stack and
   expects an error, not an abort.

## Acceptance criteria

- [ ] A `.dlg` file nested 5000 deep gives a `ContentError` at the
      opening line of block 65, through `shuyi import` and `shuyi check`.
- [ ] The depth property holds on a 256 KiB stack over 256 cases.
- [ ] The three fixed cases pass.
- [ ] Guard (AGENTS.md rule 14): the depth property, the fixed cases,
      and the list-of-readers test, which fails when a recursive reader
      in `shuyi-assets` has no limit or isn't listed.
- [ ] The completion notes have a `Behaviour:` line (a `.dlg` nested
      past 64 levels is refused).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the depth property (step 3), on a small stack.
- Unit: the three fixed files (step 4); the readers list (step 5).

## Completion notes

*(Filled in by the session that completes the ticket.)*
