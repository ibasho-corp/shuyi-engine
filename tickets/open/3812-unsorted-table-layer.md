---
id: "3812"
title: "A layer of an unsorted table is refused where it is made, not read as missing files"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3812 — A layer of an unsorted table is refused where it is made

## Context

Found by 3518's outside module (`tools/outside-module/`). Its test wrote
a table of files by hand:

```rust
static FILES: &[(&str, &[u8])] = &[
    ("hello.probe", HELLO),
    ("loud/hello.probe", HELLO),
    ("loud/_folder.meta", b"(shout: (shout: true))"),
];
```

`Layer::table` says the table is "sorted by path"
(`crates/assets/src/bundle.rs`), and this one isn't (`_` sorts before
`h`). Nothing said so. `Bundle::files_under` walks the table and lists
`loud/_folder.meta`, but `Bundle::bytes` finds a file by binary search
(`table_get`, `binary_search_by`) and misses it, so:

- `Formats::check_import_settings` read it as empty bytes and reported
  `Unexpected end of RON` at line 1 of a file that is fine;
- `DecodeCx::import_settings` didn't find the folder's settings, so the
  file under it read with the defaults.

A wrong answer far from the mistake, with no error naming it. `files!`
sorts its table, so only a hand-written table (a test's, a doc's, an
outside crate's) meets it. An `owned` layer is a `BTreeMap`, sorted.

`grep -rln "sorted" tickets/done` finds no earlier fix of this.

## Nick input

`None.`

## Scope

**In:**
- `Layer::table` checks the table is sorted by path, each path once,
  and panics naming the first two paths out of order. It is a
  `const fn`: the check is a loop over bytes that runs in `const`, so a
  `static` table out of order fails to compile, and one made at run
  time panics there.
- The class: every place a `Files::Table` is made from a caller's slice
  (`Layer::table`, `Layer::dir`'s `Embedded`, `Embedded::__from_table`).
  `files!` output is sorted already: a test says so.
- Every hand-written table in the workspace that is out of order is put
  in order (the compile fails on each).
- A `Behaviour:` line: a table out of order is refused.

**Out (do not do):**
- Sorting the table for the caller: a `static` slice can't be sorted in
  place, and a sorted copy would allocate.

## Implementation steps

1. A `const fn` that compares two `&str` byte by byte, and the loop in
   `Layer::table` (and wherever the class step finds).
2. Fix the tables the build then refuses.
3. Tests.

## Acceptance criteria

- [ ] A table out of order is refused, naming its two paths (a test with
      `#[should_panic]` on a table made at run time).
- [ ] A table with a path twice is refused.
- [ ] `files!`'s table is sorted (test over a folder whose names sort
      differently by bytes and by case).
- [ ] The completion notes' `Guard:` line names the check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: out of order, twice, in order, `files!`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
