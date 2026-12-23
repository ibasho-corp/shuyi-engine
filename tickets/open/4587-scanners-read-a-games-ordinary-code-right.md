---
id: "4587"
title: "`shuyi lint` skips the whole of a generic test helper, and the line count keeps a file named `notice.rs`"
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

# 4587 — The source scanners read a game's ordinary code right

## Context

From the audit of 2026-12-22. Two scanners misread code an agent may well
write in a game. Both faults are latent: no file of the engine, the
template, the examples or the tutorial meets them today, so no current
number or answer is wrong. Read from the code, not run.

**A test item that ends too early.** `shuyi lint` (check-keys and
check-text), in every new game's gates, skips `#[cfg(test)]` items through
`mark_item` (`crates/cli/src/rust_lines.rs:32`). It ends an item at the first
line where the brackets balance and the code ends with `;`, `}` or `,`.
rustfmt writes a `where` clause on lines of its own that end in a comma
outside any bracket:

```rust
#[cfg(test)]
fn press<T>(t: T)
where
    T: Into<Key>,
{
    tap(Key::F);
}
```

The marking stops at `T: Into<Key>,`, and `check-keys` reports `Key::F` as a
key named in the game's code. A generic parameter list that rustfmt breaks
over lines (`fn press<`, `    A: Into<Key>,`, `>(`) ends it too, as `<` isn't
counted as a bracket. The same function serves the marker comments of both
checks, check-text's `const` items (`check_text.rs:293`) and
`template-lines` (`template_lines.rs:147`), which would count the body as
game code. A `mod tests { … }` block isn't affected, and most tests are in
one.

**A file that isn't counted.** `kind_of`
(`crates/xtask/src/template_lines.rs:90`) leaves a file out when its name
holds `LICENSE`, `LICENCE`, `NOTICE` or `COPYING`, before it looks at the
extension. So `src/notice.rs`, `src/notice_board.rs`, `src/licenses.rs` and
`files/notices.ron` count as 0 lines. A notice on screen and a page of
licenses are ordinary parts of a game. The counter will grade agents' games
and cap the references, where a file that vanishes makes a game look
shorter.

## Nick input

None.

## Scope

**In:**
- `mark_item`: an item that opens with `fn`, `impl`, `struct`, `enum`,
  `trait`, `union`, `mod` or `type` (after its attributes, `pub`, `pub(…)`,
  `const`, `async`, `unsafe` and `extern "…"`) never ends at a comma: only at
  a `;` or a closing `}`. Everything else (a field, a variant, a match arm, an
  argument) ends as today.
- `kind_of`: a `.rs` or `.ron` file is never left out for its name. The rest
  of the rule stays, so `files/LICENSE-font.txt`, `LICENSE-MIT` and
  `LICENSE-APACHE-2.0` stay left out.

**Out (do not do):**
- How a line is lexed (`lex`): 4022.
- Using the line count in the eval's grade (4041) and its caps (3464).
- What the two checks look for.

## Implementation steps

1. Tests first, seen failing. In `rust_lines.rs`: the function above, a
   generic `impl` with a `where` clause, a parameter list broken over lines,
   a `where T: Z,` on one line, a trait's method with a `where` clause that
   ends in `;`, and a `struct` with one. Beside them, what must not change:
   a marked field, variant, match arm and argument each end at their comma.
2. In `check_keys.rs`: a key named inside such a helper gives no hit, and one
   in the next real function still does. In `check_text.rs`: a marked item
   with a `where` clause.
3. `mark_item`: find the item's first word when the marking starts; keep it
   for the walk.
4. `kind_of`, with rows in its table test
   (`template_lines/tests.rs:85`): `src/notice.rs` and `src/licenses.rs` are
   code, `files/notices.ron` is data, and the font's license is left out.
5. Run `cargo xtask template-lines` and `shuyi lint` on the repository before
   and after: the same output.

## Acceptance criteria

- [ ] Each case of steps 1, 2 and 4 has its test. They are this ticket's
      guard.
- [ ] `cargo xtask template-lines` prints the same table as before.
- [ ] `cargo xtask template-lines --check` passes with no change to
      `tools/line-budget.ron`.
- [ ] The completion notes have a `Behaviour:` line for `shuyi-cli`: a test
      item with a `where` clause is skipped whole.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `mark_item` over the cases of step 1, through `exempt_lines`;
  `check-keys` and `check-text` over one each; `kind_of`'s table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
