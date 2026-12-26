---
id: "3382"
title: "Every string the web shims hand to wasm is sized in UTF-8 bytes: a scan over the JS files, the glGetString fix, and a property over dropped files' names"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3382 — Every string the web shims hand to wasm is sized in UTF-8 bytes

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3307 fixed a dropped file's non-ASCII name on the web: the shim sized
its buffer by the string's `.length` (UTF-16 units) and wrote UTF-8 into
it, so the name was cut. It fixed that one place. The same mistake is
live in `crates/cli/web/mq_js_bundle.js`'s `glGetString`: it sizes the
buffer by `t.length + 1`, then calls `stringToUTF8` into it, so a
non-ASCII GL string is cut. The shader and program info-log copies
write `charCodeAt` per byte, which mangles non-ASCII text too. There are
11 `.js` files in `crates/cli/web/`, and nothing checks them for this
class.

Impact is low: GL strings are almost always ASCII. The class matters
because the next shim that hands a player's text to wasm repeats it.

## Nick input

None.

## Scope

**In:**
- A test in `crates/cli/src/web.rs` that scans every `.js` file in
  `crates/cli/web/` and fails on `allocate_vec_u8` sized from a string's
  `.length`.
- The `glGetString` fix, noted in `crates/cli/web/README.md` as a local
  change to the vendored bundle.
- A proptest over `DroppedFile::new`'s names
  (`crates/platform/src/dropped.rs:45`).

**Out (do not do):**
- The info-log copies, unless the scan's rule covers them (note them in
  the README if left).
- A PR or issue upstream (`AGENTS.md` rule 12): the fix is local.

## Implementation steps

1. In `web.rs`'s tests, read each `crates/cli/web/*.js` and fail on
   `allocate_vec_u8(` whose argument comes from a `.length` of a string
   (a variable assigned from `.length + 1` or `.length` of a value that
   isn't a `TextEncoder` output), naming the file and the offset.
2. Patch `glGetString` to size the buffer with
   `new TextEncoder().encode(t).length + 1`, and record the patch in
   `web/README.md`'s list of local changes.
3. In `crates/platform/src/dropped.rs`'s tests, a proptest over names of
   ASCII, accented, CJK and emoji text with path separators: the name
   `DroppedFile::new` keeps is the generated name's last path part,
   whole.
4. Keep 3307's name as a fixed case.

## Acceptance criteria

- [ ] The scan fails on today's bundle and passes after the patch.
- [ ] The name property holds over 1,024 cases.
- [ ] `web/README.md` lists the `glGetString` patch.
- [ ] Guard (AGENTS.md rule 14): the JS scan test and the name proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the JS scan.
- Property: dropped files' names.

## Completion notes

*(Filled in by the session that completes the ticket.)*
