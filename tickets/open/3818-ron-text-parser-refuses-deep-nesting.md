---
id: "3818"
title: "`ron_text`'s parser refuses nesting deeper than `ron` reads, instead of running out of stack"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3818 — `ron_text`'s parser refuses deep nesting

## Context

Found by CodeRabbit's review of 3773 (PR #919). `shuyi_assets::ron_text`
(2244, 3417) has its own comment-keeping parser, `ron_text::parse`. It
recurses once per level of nesting with no limit (`parse_value` and the
container parser in `crates/assets/src/ron_text.rs`). A text nested
100,000 deep, such as `[[[[…]]]]`, runs the thread out of stack and
aborts the process.

The `ron` crate stops at 128 levels (`Options::recursion_limit`,
`Error::ExceededRecursionLimit`), so a game never loads such a file. But
every caller of `ron_text` parses the text before `ron` does:

- `ron_text::apply` (3417): `parse` comes before `read_by_ron`, and each
  edit's value goes through `one_value` too;
- `set_field`, `append_to_list`, `set_entry`, `remove_entry`;
- `shuyi compare` (`contract/clip.rs`, through `set_field`);
- `shuyi new`'s template merge (`template/ron_merge.rs`, through `parse`).

3773's `patch` guards its own calls: it reads the file, and each op's
value, with `ron` first, and refuses what passes `ron`'s limit
(`crates/cli/src/contract/patch.rs`, `applied`). That guard covers one
caller only.

## Nick input

None.

## Scope

**In:**
- A depth limit in `ron_text`'s parser equal to `ron`'s default (128),
  past which `parse` answers a `ParseError` ("nested deeper than RON
  reads") at the line and column where it went too deep. Every public
  function that parses (`parse`, `apply`, `set_field`, `append_to_list`,
  `set_entry`, `remove_entry`) gets it through `parse`.
- Then `patch`'s own `ron` check in `applied` can go, or stay as the
  error message's source: say which in the completion notes.

**Out (do not do):**
- Changing `ron`'s limit, or reading deeper files.

## Implementation steps

1. Add a depth counter to `ron_text`'s parser and the error.
2. Test each public function with a text and a value nested past the
   limit, and one at the limit that still parses.
3. The module doc's rules, and `docs/formats.md`'s section on editing a
   RON file, say the limit.

## Acceptance criteria

- [ ] `ron_text::parse` of `[` × 100,000 then `]` × 100,000 answers an
      error and doesn't abort, and so do `apply`, `set_field`,
      `append_to_list`, `set_entry` and `remove_entry`.
- [ ] A text nested 128 deep, as `ron` reads it, still parses.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each public function past the limit and at it.

## Completion notes

*(Filled in by the session that completes the ticket. A `bug` adds a
`Guard:` line.)*
