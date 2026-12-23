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

**The same class in `leaving_out`.** `Layer::leaving_out` takes a caller's
slice that `Bundle::left_out` searches with `binary_search`
(`crates/assets/src/bundle.rs:796-800`), so an unsorted one silently answers
false.

**And a file another layer has.** `left_out` is true when any layer's list
names the path, even when another layer has the file and `bytes` reads it.
The audio manifest's check then skips the read
(`crates/assets/src/audio.rs:1164`), so a mod's, a DLC's or a target's
sound is never checked and has no measured length.

Amended 2026-12-22 (audit): `leaving_out`'s list is checked too, and
`left_out` is false for a file some layer has.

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
- `Layer::leaving_out`'s list gets the same const check. The game uses
  `leaving_out` (3541's notes name its `playdate_left_out.rs`): the worker
  checks first that its list is sorted.
- **A file another layer has is not left out.** `Bundle::left_out` answers
  `!self.has(path) && …`, and its doc and `DecodeCx::left_out`'s say so.
  `import_settings::orphan` asks `has` first and doesn't change. A
  `Behaviour:` line.
- Every hand-written table in the workspace that is out of order is put
  in order (the compile fails on each).
- A `Behaviour:` line: a table out of order is refused.

**Out (do not do):**
- Sorting the table for the caller: a `static` slice can't be sorted in
  place, and a sorted copy would allocate.

## Implementation steps

1. A `const fn` that compares two `&str` byte by byte, and the loop in
   `Layer::table`, `Layer::leaving_out` (and wherever the class step
   finds).
2. Fix the tables and lists the build then refuses.
3. `Bundle::left_out` asks `has` first.
4. Tests.

## Acceptance criteria

- [ ] A table out of order is refused, naming its two paths (a test with
      `#[should_panic]` on a table made at run time).
- [ ] A table with a path twice is refused.
- [ ] `files!`'s table is sorted (test over a folder whose names sort
      differently by bytes and by case).
- [ ] An unsorted `leaving_out` list is refused.
- [ ] With a trimmed layer under a layer that has the sound, `left_out` is
      false, the sound's length is measured, and a bad WAV there is refused.
- [ ] The completion notes' `Guard:` line names the check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: out of order, twice, in order, `files!`; an unsorted `leaving_out`
  list; a file left out by one layer and held by another.

## Completion notes

*(Filled in by the session that completes the ticket.)*
