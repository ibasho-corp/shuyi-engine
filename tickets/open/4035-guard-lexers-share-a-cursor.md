---
id: "4035"
title: "The command guard's bash and PowerShell lexers share one Cursor: the fuel, peek and spent logic written once"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3956"]
nick_input: none
completed:
---

# 4035 — The guard's two lexers share one `Cursor`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/guard/src/bash.rs:43-90` and `crates/guard/src/powershell.rs:25-60`
write the same reader twice:

- the same `Lexer` fields: `chars`, `fuel: Cell<usize>`, `pos`, `out`
  and `after_or`;
- the same `new()`, and a byte-identical `peek` and `spent` (the same
  error string, "the command is too long to read, or its reading goes
  round");
- `powershell.rs` already calls `crate::bash::fuel` for its budget.

The fuel is the anti-hang logic: a reader that stops moving ends instead
of looping. It should be written once.

3956 rewrites quoting in both files, so this waits for it.

## Nick input

None.

## Scope

**In:**
- `crates/guard/src/cursor.rs` with `Cursor { chars, fuel, pos, out,
  after_or }` and `new`, `peek`, `peek_at`, `spent`, `at`, `bump` and
  `blanks(continuation)` (bash's `\` and PowerShell's backtick).
- `fuel` moves from `bash.rs` to `cursor.rs`.
- Each `Lexer` holds a `Cursor` plus its own fields (bash: `heredocs`,
  `case_depth`, `quoted`).
- **Behaviour:** none. `Lexer` is private, and `split` keeps its
  signature in both modules.

**Out (do not do):**
- Any change to what either lexer accepts or refuses.

### Before and after

Before (twice):

```rust
fn peek(&self) -> Option<char> {
    let left = self.fuel.get();
    if left == 0 { return None; }
    self.fuel.set(left - 1);
    self.chars.get(self.pos).copied()
}
```

After: once, in `cursor.rs`; each lexer calls `self.cur.peek()`.

About 75 lines go.

## Implementation steps

1. Write `cursor.rs` with its unit tests (fuel runs out, `peek` returns
   `None` after, `spent` errs).
2. Move `bash.rs`'s lexer onto it, then `powershell.rs`'s.
3. Delete the copies.

## Acceptance criteria

- [ ] `grep -n "fn peek(&self)\|fn spent(&self)" crates/guard/src`
      finds only `cursor.rs`'s.
- [ ] Guard (AGENTS.md rule 14): `cursor.rs`'s unit test that a reader
      that never advances stops when its fuel is spent, run through both
      lexers; `crates/guard/tests/rules.rs`, `forms.rs`, `hook.rs` and
      both files' unit tests pass unchanged.
- [ ] The completion notes count the lines removed (about 75 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Cursor`'s fuel and reads.
- The guard's existing rule, form and hook tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
