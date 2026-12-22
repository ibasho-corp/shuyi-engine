---
id: "4030"
title: "xtask's CLI tests: one table for 'takes no arguments', and no whole-repository runs that a unit real-repo test already makes"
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

# 4030 — xtask's CLI tests trimmed

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/xtask/tests/cli.rs` has:

- `*_takes_no_arguments` tests (for example `check_links` at :43 and
  `check_docs` at :60) with the same 6-line body. The refusal they test
  is generic code, `usage.rs:177-179`.
- 9 `*_passes_on_the_repository` tests (:36, :53, :70, :210, :227, :244,
  :261, :268, :295). Each runs the binary over the whole repository,
  and most have a unit test that already runs the check on the real
  repository: `links.rs:702`, `layers.rs:973`, `modules/tests.rs:360`,
  `pins.rs:927`, `devcontainers/tests.rs:316`, `toolchain.rs:446`,
  `tickets.rs:3508`. CI also runs each check directly.

## Nick input

None.

## Scope

**In:**
- The `*_takes_no_arguments` tests become one test looping over the
  commands whose usage takes no arguments. `tests/cli.rs` can't see the
  binary's private `usage` module, so it reads `src/usage.txt`
  (`include_str!`) and applies the rule of `usage::takes_arguments`; a
  new such command is then covered without a new test.
- The binary repository-pass tests whose check has a unit real-repo
  twin (the seven above) go.
- One binary test stays for dispatch and root discovery from a foreign
  working directory, and `ticket_lint`'s `game#` warning assertion
  stays.
- **Either order with 4021:** if 4021 is done, its all-entries test in
  `usage/tests` reads `usage.txt` already: reuse its reading of the
  entries for the list; if not, write the reading here, and 4021 keeps
  this table working when it changes `usage.rs`.
- **Behaviour:** none. Only tests change.

**Out (do not do):**
- The checks themselves, or CI's direct check runs.

### Before and after

Before (one per command, 6 lines each):

```rust
#[test]
fn check_links_takes_no_arguments() {
    let out = xtask(&["check-links", "extra"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("takes no arguments"));
}
```

After (one):

```rust
#[test]
fn every_command_without_arguments_refuses_one() {
    for command in no_argument_commands() { /* the same asserts, naming the command */ }
}
```

About 150 lines go, and about 7 fewer whole-repository scans per
`cargo test -p xtask`.

## Implementation steps

1. Write the table test and `no_argument_commands()`.
2. Delete the per-command refusal tests.
3. Delete the seven repository-pass tests listed above, after checking
   each unit twin still runs on the real repository.
4. Keep the dispatch/root-discovery test and the `game#` warning.

## Acceptance criteria

- [ ] Guard (AGENTS.md rule 14): the table test asserts the refusal for
      every command whose usage takes no arguments, read from the
      entries, so a new one is covered and none is dropped silently.
- [ ] Each deleted repository-pass test names its unit twin in the PR
      body, and that twin passes.
- [ ] The completion notes count the lines removed (about 150 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The table test; the kept dispatch test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
