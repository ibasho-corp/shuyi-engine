---
id: "4011"
title: "Each problem code is declared once: a codes! row gives the const, its doc, its class from the digit, and its page"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4011 — Each problem code declared once

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/cli/src/contract/codes.rs` declares 65
`pub const X: Code = Code("SHnnnn")` and then 75 `row!(` entries that
name each code again (the other ten are `shuyi_assets`'). The `row!` macro
(`codes.rs:274-286`) takes the const, its kebab name, its class and the
`"SHnnnn"` file literal separately, and hard-codes `retired: false`.

The gate (`gate`, `codes/tests.rs:37`) checks among other things that the
repeats agree: at `:45`, the class against the code's first digit. Declared
once, that is true by construction. At `:60` it makes the const's name from
the kebab name, to look for a use of it.

**That search for a use is loose and slow.** It counts a doc comment's link
as a use (``[`codes::STALE_BASE`]``, `patch.rs:12`), and a test module whose
file isn't named `tests.rs` (`contract/patch/tests/by_value.rs`). So a code
whose last real use goes still passes. And it goes over the sources again
for each row, up to 75 partial passes, in a debug build (not timed).

Amended 2026-12-22 (audit): the counts are corrected, and the gate's search
for a use counts code alone, in one pass.

## Nick input

None.

## Scope

**In:**
- A `codes!` macro taking rows of
  `SHnnnn CONST "name": "title" => "help" [retired]`. It emits the
  doc'd `pub const`s and `TABLE`, the class from a `const fn` over the
  code's first digit, and the page from
  `include_str!(concat!("../../errors/", stringify!(SHnnnn), ".md"))`.
- The rows naming `shuyi_assets`' imported codes stay rows, their class
  from the same `const fn`.
- The gate's class check goes; one test that each page's heading equals
  its row's title comes in.
- The gate reads each source once, into the set of names written after
  `codes::`, and looks each row up in it. It skips a file with a `tests`
  folder in its path as it skips `tests.rs`, and a line that starts with
  `//`. The const's name still comes from the kebab name: `codes!` takes
  both, so a row whose two names disagree fails here.
- **Behaviour:** none. Same `pub const` names and values, same table.

**Out (do not do):**
- Renaming, renumbering or retiring a code.
- The pages' text.

### Before and after

Before (two places per code):

```rust
/// The arguments don't fit the operation.
pub const WRONG_ARGUMENTS: Code = Code("SH0001");
...
row!(WRONG_ARGUMENTS, "wrong-arguments", Usage, "SH0001",
     "Wrong arguments", "..."),
```

After (one row):

```rust
codes! {
    SH0001 WRONG_ARGUMENTS "wrong-arguments": "Wrong arguments" => "...",
    ...
}
```

About 794 lines of Rust become about 350: about 440 go.

## Implementation steps

1. Write `codes!` and the `const fn` class-from-digit.
2. Convert the 65 consts and their rows; keep the imported codes' rows.
3. Delete the gate's class check (`codes/tests.rs:45`) and its case in the
   fake tables; add the heading-equals-title test.
4. Check the 75 page titles against the rows while converting, and fix
   a mismatch in the page (name it in the notes).
5. The gate's one pass. If it finds a code that only a comment or a test
   names, say which in the notes and retire it in a ticket of its own; its
   row goes in a short list the gate lets off, with that ticket's id.

## Acceptance criteria

- [ ] `codes.rs` names each code's `SHnnnn` once.
- [ ] CI's `api` job reports no change to `contract::codes`' consts: no
      `Breaking:` line.
- [ ] Guard (AGENTS.md rule 14): `codes/tests.rs`'s gate (well-formed,
      has a page, is used, no page without a row) plus the new
      heading-equals-title test; a class can no longer disagree with its
      code because it is no longer written.
- [ ] With the fake tables, a use only in `crates/b/src/tests/x.rs` and
      one only in a doc comment both answer `no source uses
      codes::MISSING_FILE`.
- [ ] `tests/it/toy.rs` and `tests/it/binary.rs` pass unchanged (they
      pin the exit codes).
- [ ] The completion notes count the lines removed (about 440 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the class `const fn` for each digit; heading equals title.
- Unit: the gate's two new cases above, beside its present ones.
- The integration tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
