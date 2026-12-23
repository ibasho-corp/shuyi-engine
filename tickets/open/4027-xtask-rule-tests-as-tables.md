---
id: "4027"
title: "xtask's rule-check tests become one table per check: about 1,550 near-twin test lines become about 650"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4027 — xtask's rule-check tests as tables

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

Many xtask checks are tested by a dozen tests that differ only in
literals. Example, `crates/xtask/src/toolchain.rs:467-500`:
`a_root_without_a_channel_fails`,
`a_template_channel_that_differs_fails_naming_that_file_only` and
`a_template_without_a_channel_fails` each do `Fixture::new(name)`,
`fixture.write(file, text)` and `assert_eq!(fixture.run(), [message])`.

A similarity scan of the finder counted about 1,550 such near-twin test
lines in `toolchain.rs`, `tickets`, `workflows`, `pins`/matrix, `docs`,
`book`, `workspace_builds`, `api`, `game_green`, `ci_reuse`,
`pr_title_rerun`, `peers` and `contract/compat`. Only `toolchain.rs`
was spot-checked by hand: recount each file before converting it.

3452 does the same for `crates/cli/src/web.rs` only.

## Nick input

None.

## Scope

**In:**
- Each file's tests whose bodies differ only in inputs and expected text
  become a `const CASES: &[Case]` table run by one test, which collects
  each mismatch with its row's name and asserts once at the end.
- A case that asserts more than a row's shape keeps its own test.
- `api/tests.rs`'s five listing-diff examples become one proptest
  (removed = base minus head, added = head minus base). Its new-crate
  example stays.
- The PR body maps each old test name to its row.
- **Behaviour:** none. Only tests change.
- **Either order with 4298:** if 4298 is done, its table of
  `contract/compat` cases stays and takes the older tests in as rows; if
  not, nothing to do (4298 adds rows to this ticket's table).

**Out (do not do):**
- Changing a check's code or messages.
- `crates/cli`'s web plugin tests: 3452.

**Estimated size:** about 1,500 lines changed (about 1,550 removed, 650
added in the tables).

**Split:** past 1,000 lines, stop after the first group (toolchain,
tickets, workflows, pins/matrix, docs, book, workspace_builds) and move
the second (api, game_green, ci_reuse, pr_title_rerun, peers,
contract/compat) into a new ticket.

### Before and after

Before (three of these, about 36 lines):

```rust
#[test]
fn a_template_without_a_channel_fails() {
    let fixture = Fixture::new("template-no-channel");
    fixture.write("templates/blank/rust-toolchain.toml", "[toolchain]\n");
    assert_eq!(fixture.run(), ["templates/blank/rust-toolchain.toml: ..."]);
}
```

After (one test and a 4-line row each, about 18 lines):

```rust
const CASES: &[Case] = &[
    Case { name: "template-no-channel", file: "templates/blank/rust-toolchain.toml",
           text: "[toolchain]\n", says: &["templates/blank/rust-toolchain.toml: ..."] },
    ...
];

#[test]
fn every_case_says_what_it_should() {
    assert_eq!(CASES.len(), 3);
    let wrong: Vec<_> = CASES.iter().filter_map(Case::mismatch).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
```

## Implementation steps

1. Record `cargo test -p xtask -- --list` before.
2. For each file of the first group: write `Case` and `CASES`, move each
   twin test into a row with its old name as `name`, keep every expected
   message word for word, delete the old tests.
3. The same for the second group. `api/tests.rs`'s five listing-diff
   examples become one proptest.
4. Record `cargo test -p xtask -- --list` after, and the name-to-row map,
   in the PR body.

## Acceptance criteria

- [ ] Guard (AGENTS.md rule 14): each table asserts `CASES.len()`
      against a literal, so a row can't quietly go missing.
- [ ] Every former expected message appears word for word in a row
      (the PR body's map lists each).
- [ ] The listing-diff proptest holds for random base and head listings.
- [ ] The completion notes count the lines removed (about 900 net
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The tables themselves.
- Property: the listing diff (generator: two random sets of item
  lines; property: removed = base minus head and added = head minus
  base; fixed inputs: the five old examples as regression rows).

## Completion notes

*(Filled in by the session that completes the ticket.)*
