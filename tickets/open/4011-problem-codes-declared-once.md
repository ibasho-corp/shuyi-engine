---
id: "4011"
title: "Each problem code is declared once: a codes! row gives the const, its doc, its class from the digit, and its page"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4011 — Each problem code declared once

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/cli/src/contract/codes.rs` is 979 lines. It declares 64
`pub const X: Code = Code("SHnnnn")` and then 74 `row!(` entries that
name each code again. The `row!` macro (`codes.rs:271-283`) takes the
const, its kebab name, its class and the `"SHnnnn"` file literal
separately, and hard-codes `retired: false`.

Two tests only check that the repeats agree: `codes/tests.rs:45` checks
the class against the code's first digit, and `:60` recomputes the
const's name from the kebab name. Declared once, both are true by
construction.

## Nick input

None.

## Scope

**In:**
- A `codes!` macro taking rows of
  `SHnnnn CONST "name": "title" => "help" [retired]`. It emits the
  doc'd `pub const`s and `TABLE`, the class from a `const fn` over the
  code's first digit, and the page from
  `include_str!(concat!("../../errors/", stringify!(SHnnnn), ".md"))`.
- The rows naming `shuyi_assets`' imported codes stay rows.
- The two by-construction tests go; one test that each page's heading
  equals its row's title comes in.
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
2. Convert the 64 consts and their rows; keep the imported codes' rows.
3. Delete `codes/tests.rs:45` and `:60`; add the heading-equals-title
   test.
4. Check the 74 page titles against the rows while converting, and fix
   a mismatch in the page (name it in the notes).

## Acceptance criteria

- [ ] `codes.rs` names each code's `SHnnnn` once.
- [ ] CI's `api` job reports no change to `contract::codes`' consts: no
      `Breaking:` line.
- [ ] Guard (AGENTS.md rule 14): `codes/tests.rs`'s gate (well-formed,
      has a page, is used, no page without a row) plus the new
      heading-equals-title test; a class or a const name can no longer
      disagree with its code because neither is written twice.
- [ ] `tests/it/toy.rs` and `tests/it/binary.rs` pass unchanged (they
      pin the exit codes).
- [ ] The completion notes count the lines removed (about 440 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the class `const fn` for each digit; heading equals title.
- The existing codes gate and integration tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
