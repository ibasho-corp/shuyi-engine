---
id: "3828"
title: "Cap the nesting of a .dlg file so a deeply nested one is refused instead of aborting the CLI and the MCP server, guarded by a small-stack depth property"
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

# 3828 — Cap the nesting of a .dlg file so a deep one is refused, not a process abort

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

Dialogue's walk recurses with no limit. `walk_steps`
(`crates/assets/src/dialogue/walk.rs`) calls itself for each step
inside another, and nothing caps the depth: the parser's `open_if`
(`parse.rs`) adds to its open blocks for as long as the file goes on. The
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

A list of recursive readers kept by hand is no guard: it can't fail for a
reader nobody listed. The registry can say what there is.
`fuzz::registry()` (`crates/assets/src/fuzz.rs`, behind the `fuzz`
feature, which this crate's tests turn on) holds the standard formats,
`.dlg` among them, and those of a game's own types, and `Formats::walk`
runs each of them on the same bytes. The one inside a `.dlg` line, the
expression of `@if` and `@set`, already has a limit with its test
(`story::MAX_DEPTH`, 16).

Amended 2026-12-22 (audit): the guard runs every registered format on deep text instead of a list kept by hand, and `write_scene` refuses a scene the parser would.

## Nick input

None.

## Scope

**In:**
- A nesting limit in `parse_dlg` (`crates/assets/src/dialogue/parse.rs`)
  that covers the open block stack and the `@if` blocks inside a
  reaction: deeper input gives one `ContentError` at the opening line of
  the block past the limit.
- A depth property run on a thread with a 256 KiB stack.
- A test that runs every format of `fuzz::registry()` on deeply nested
  text, on a small stack.
- `write_scene` (`dialogue/write.rs`) gives a new `WriteError::TooDeep`
  for a scene built in code that is nested past the limit, instead of
  writing a file its own parser refuses. The enum is `#[non_exhaustive]`,
  so this is no break.

**Out (do not do):**
- Changing the limits of `message`, `ron_text` or JSON.
- Rewriting the walk as an iterative loop (the limit makes the
  recursion safe; an iterative walk is a separate change if ever
  needed).

## Implementation steps

1. Add `pub const MAX_NESTING: usize = 64;` to the dialogue parser
   (`parse.rs`), and count depth where a block opens (the open stack and
   a reaction's `@if`). Past it, push one `ContentError` naming the
   line of the opening block and the limit, and skip that block's body:
   count the blocks that open and close inside it, up to its own closing
   line, or each inner `@endif` gives "@endif without an open @if".
2. Check that `walk_steps`, `print_scene` and the drop of a
   `ParsedScene` stay within the limit for what parsing accepted. A
   `Scene` built in code has no such limit: `write_scene` measures its
   depth first, stopping one level past `MAX_NESTING`, and gives
   `WriteError::TooDeep`. `print_scene` returns a text and no error, so
   its docs say what it prints past the limit doesn't read back.
3. Add a proptest in `crates/assets/src/dialogue/tests.rs`, run inside
   `std::thread::Builder::new().stack_size(256 * 1024)`. Generator:
   a depth `d` in `1..=4 * MAX_NESTING` of nested `@if`, `@choice` and
   reaction `@if` blocks, mixed. Property: parse, walk, `print_scene`
   and drop never abort; for `d <= MAX_NESTING` the scene round-trips
   (print then parse gives the same scene); for `d > MAX_NESTING` the
   only error is the depth error.
4. Keep as fixed cases: 5000 nested `@if`; the same file through
   `--print`; a `@choice` whose reaction nests `@if` 5000 deep.
5. In `crates/assets/src/fuzz/tests.rs`, on the small stack, run
   `Formats::walk` of `fuzz::registry()` on 100,000 repeats of each
   opener: `(`, `[`, `{`, `Some(`, `@if a` on a line (after an `@scene`
   line) and `{a, select, other {`. Each format gives a value or errors,
   never an abort. An abort ends the whole test program, so print the
   opener and the format's id before each decode (the `path` function
   `walk` takes is called with the id). A format registered later is
   covered with no edit. First check that RON's own limit (128 levels)
   fits 256 KiB in a debug build; if it doesn't, use the smallest size it
   fits for this test, and say so in the notes. `ron_text` and `message`
   are no formats of the registry: add one case each, one level past
   their limit.

## Acceptance criteria

- [ ] A `.dlg` file nested 5000 deep gives a `ContentError` at the
      opening line of block 65, through `shuyi import` and `shuyi check`.
- [ ] The depth property holds on a 256 KiB stack over 256 cases.
- [ ] The three fixed cases pass.
- [ ] `write_scene` of a scene 65 levels deep gives `WriteError::TooDeep`;
      one of 64 is written and reads back.
- [ ] Guard (AGENTS.md rule 14): the depth property, the fixed cases, and
      the registry test, which fails when a format of `fuzz::registry()`
      overflows the small stack on one of the openers.
- [ ] The completion notes have a `Behaviour:` line (a `.dlg` nested
      past 64 levels is refused).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the depth property (step 3), on a small stack.
- Unit: the three fixed files (step 4); the registry on deep text (step
  5); `write_scene` at the limit and one past it.

## Completion notes

*(Filled in by the session that completes the ticket.)*
