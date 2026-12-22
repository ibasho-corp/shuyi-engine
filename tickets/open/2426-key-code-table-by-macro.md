---
id: "2426"
title: "shuyi-app's KeyCode-to-Key map and its test inverse come from one key_table! macro"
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

# 2426 — `KeyCode` to `Key` from one table

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/app/src/keys.rs` writes the map between macroquad's `KeyCode`
and the engine's `Key` twice:

- `to_key` (:24) has 93 `=>` arms between lines 24 and 121;
- its hand-written test inverse `code_for` (:623) has 93 arms between
  lines 623 and 720;
- `every_key_is_mapped_from_a_key_code` (:761) checks the two copies
  against each other.

A new `Key` is two edits that must agree.

## Nick input

None.

## Scope

**In:**
- A `key_table!` `macro_rules!` with `same:` (`A`, `B`, ... the same
  name on both sides), `renamed:` (`Key0` to `Digit0`, `GraveAccent` to
  `Backquote`) and `sided:` (several codes to one key: `LeftShift |
  RightShift` to `Shift`, `Enter | KpEnter` to `Enter`; the inverse takes
  the first) sections, expanding into
  `to_key` (still a `match`) and the `#[cfg(test)]` `code_for`.
- The two hand matches go.
- **Either order with 2435** (every key works on the web): if 2435 is
  done, the web notes above `to_key` are gone and a test walks every
  keyboard key through the web page's table: keep it, walking this
  ticket's table. If not, leave the notes, and 2435's test walks the table
  made here.
- **Behaviour:** none. `to_key` is `pub(crate)`: no API change.

**Out (do not do):**
- Changing which codes map to which keys, or the web notes above
  `to_key`.
- 2882's backend-input doc: it cites `to_key`'s line; if 2882 is still
  open, update its line reference in this PR (a fact fix, not a scope
  change).

### Before and after

Before (twice, 93 arms each):

```rust
KeyCode::A => Key::A,      // to_key
...
Key::A => KeyCode::A,      // code_for
```

After (once):

```rust
key_table! {
    same: A B C D E ...,
    renamed: Key0 => Digit0, ..., GraveAccent => Backquote,
    sided: LeftShift | RightShift => Shift, LeftControl | RightControl => Ctrl, ...,
}
```

About 155 lines go.

## Implementation steps

1. Write `key_table!` in `keys.rs`.
2. Move every arm of `to_key` into it; generate `code_for` under
   `#[cfg(test)]`.
3. Delete both hand matches.
4. If the engine lint reads the macro's single-letter idents as keys,
   give it a reasoned exception in its own file, never an `#[allow]`
   (`AGENTS.md` rule 6).

## Acceptance criteria

- [ ] `keys.rs` names each `KeyCode`-to-`Key` pair once.
- [ ] Guard (AGENTS.md rule 14): `every_key_is_mapped_from_a_key_code`
      runs over `Key::ALL`, so a `Key` without a code still fails, and
      the pairs can no longer disagree because they are written once.
- [ ] `every_game_key_has_a_key_code` and `keys/merge_tests.rs` pass
      unchanged.
- [ ] The completion notes count the lines removed (about 155 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally, and the engine lint passes.

## Tests required

- The existing key tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
