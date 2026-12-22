---
id: "3838"
title: "shuyi-assets puts a problem at its line in one call everywhere: ContentError::near at the 8 sites 2247 doesn't list, one line_u32, one credit check"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["2247"]
nick_input: none
completed:
---

# 3838 — A problem at its line in one call, everywhere in `shuyi-assets`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

2247 adds `ContentError::near(self, source, needle)` in
`crates/assets/src/error.rs` and uses it at the `match line_of(` sites it
lists: `bundle.rs`, `credits.rs`, `dialogue.rs`, `font.rs` and
`format.rs` (`tickets/open/2247-loader-errors-in-one-call-each.md`,
Scope). The sweep found more sites of the same shape, which end in
`Some(l) => e.at(l, None)`
(`grep -rn "Some(l) => e.at(l, None)" crates/assets/src`, 8 hits):

- `audio/groups.rs:245`;
- `audio.rs:1088` and `:1098`;
- `credits.rs:331`;
- `names.rs:273` and `:305`;
- `voice.rs:306` and `:383`.

And two more copies:

- `fn to_u32` is defined 4 times: `csv.rs:245`,
  `import_settings.rs:321`, `json.rs:135` and `ron.rs:168`, and
  `grid_map` has two more conversions of a line number.
- The rules for a third-party credit are checked twice:
  `audio.rs:1335` `credit_problems` and `credits.rs:319`
  `from_source`.

## Nick input

None.

## Scope

**In:**
- Each site above that 2247 didn't convert uses `ContentError::near`.
- One `pub(crate) fn line_u32` in `error.rs` replaces the four `to_u32`
  copies and `grid_map`'s two conversions.
- `palette::line_of_key` is written over `line_of`.
- One `pub(crate) fn third_party_problems` used by
  `audio::credit_problems` and `credits::from_source`.
- **Behaviour:** none. Every `file:line: message` text stays.

**Out (do not do):**
- 2247's own sites and its `Entries`/`all_ok` helpers: 2247.

### Before and after

Before (8 sites):

```rust
let e = ContentError::new(file, message);
match line_of(source, needle) {
    Some(l) => e.at(l, None),
    None => e,
}
```

After:

```rust
ContentError::new(file, message).near(source, needle)
```

About 100 lines go beyond 2247's own scope.

## Implementation steps

1. Convert the 8 sites (those 2247 left).
2. Add `line_u32`; delete the four `to_u32` and `grid_map`'s two.
3. `palette::line_of_key` over `line_of`.
4. `third_party_problems`, used by both credit checks.
5. The guard.

## Acceptance criteria

- [ ] `grep -rn "Some(l) => e.at(l, None)" crates/assets/src` finds
      nothing.
- [ ] Guard (AGENTS.md rule 14): a test in `error.rs` (or an
      engine-lint rule) scans `crates/assets/src` and fails on
      `Some(l) => e.at(l, None)` or a second `fn to_u32`.
- [ ] The existing message tests pass unchanged (they pin the
      `file:line: message` text).
- [ ] The completion notes count the lines removed (about 100
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `line_u32` at 0, 1 and past `u32::MAX`; `third_party_problems`
  on a credit missing each field.
- The existing loader message tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
