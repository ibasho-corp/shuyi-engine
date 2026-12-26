---
id: "4113"
title: "The trivial with_<field> setters come from one with_fields! macro: the macro, its ADR-0039 amendment, and shuyi-ui's 65 setters"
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

# 4113 — `with_fields!` writes the trivial setters (part 1: the macro and `shuyi-ui`)

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

ADR-0039 kind 2 asks a growable type for `with_<field>` setters, and
each is written by hand: a doc line, `#[must_use]`, the signature, the
body and the brace, about 6 lines. A regex scan of non-test files for
`pub (const) fn with_x(mut self, v: T) -> Self { self.x = v; self }`
and the `Self { x, ..self }` form found 195 across the workspace: `ui`
65, `assets` 57, `core` 27, `net` 11, `server` 8, `app` 7, `platform` 6,
`sound` 6, `alloc-count` 5, `cli` 3.

The methods stay (ADR-0039 asks for them); only their spelling changes.
This ticket writes the macro and converts `crates/ui`. 3830 converts the
other crates that may use it.

Not every crate may. `tools/layers.ron` gives `shuyi-sound` and
`shuyi-alloc-count` an empty `engine` list, so neither can reach a macro
in `shuyi-core`, and their 11 setters stay hand-written. `shuyi-script`,
`shuyi-embed`, `shuyi-embed-macros`, `shuyi-guard`, `shuyi-sound-out` and
`shuyi-playdate` name no `shuyi-core` either. A new layer edge or a second
copy of the macro would cost more than those setters do.

Amended 2026-12-22 (audit): the check reads `tools/layers.ron` for the
crates it covers, and is an xtask check, not a rule of `shuyi lint`.

## Nick input

None.

## Scope

**In:**
- `with_fields!`: a `#[doc(hidden)] #[macro_export]` macro in
  `shuyi-core` (every crate that may depend on it can use it) that emits
  `#[must_use] pub [const] fn with_<f>(mut self, value: T) -> Self` with
  the given doc, keeping const-ness and the argument type exactly,
  `impl Into<String>` forms included.
- An amendment to ADR-0039 (the `write-adr` skill) naming it as the way
  to write a kind-2 setter whose whole body sets one field.
- `crates/ui`'s 65 trivial setters become macro rows. A setter with any
  logic stays as it is.
- A `cargo xtask` check for hand-written trivial setters (the guard), run
  by a gate. It isn't a rule of `shuyi lint`, which games run on their
  own code.
- **Either order with 3904:** if 3904 is done, convert the trivial
  setters it added too; if not, nothing more to do here (3904 writes its
  new setters with `with_fields!`).
- **Behaviour:** none. The public API listing stays byte-identical.

**Out (do not do):**
- The setters of the other crates: 3830.
- The setters of a crate with no `shuyi-core` in its `engine` list, and
  any new edge in `tools/layers.ron`.
- Normalising a setter's argument type to the field's own type: the API
  must not change.

### Before and after

Before (`crates/ui`, about 6 lines each):

```rust
/// The gap between rows, in cells.
#[must_use]
pub const fn with_gap(mut self, gap: u16) -> Self {
    self.gap = gap;
    self
}
```

After (one row each, in one invocation per type):

```rust
with_fields! {
    /// The gap between rows, in cells.
    const gap: u16,
    ...
}
```

About 260 lines go from `crates/ui`.

## Implementation steps

1. Write `with_fields!` in `crates/core/src/` with tests (a const
   setter, a non-const one, an `impl Into<String>` one).
2. Amend ADR-0039 (the `write-adr` skill).
3. Convert `crates/ui`'s setters, one module per commit.
4. Add the check: it fails on a hand-written `pub fn with_*` whose whole
   body is `self.x = v; self` or `Self { x: v, ..self }`. It covers
   `shuyi-core` and each crate whose `engine` list in `tools/layers.ron`
   names it, read through `crates/xtask/src/layers.rs`; the others are
   skipped by that data, not by a list kept by hand. An allowlist holds
   the covered crates 3830 hasn't converted yet, and 3830 empties it.

## Acceptance criteria

- [ ] CI's `api` job's listing is byte-identical (same names,
      const-ness, `#[must_use]`, argument types): no `Breaking:` line.
- [ ] `cargo doc` with `-D warnings` and `missing_docs` passes, so no
      doc was dropped.
- [ ] Guard (AGENTS.md rule 14): the check fails on a hand-written
      trivial setter in `crates/ui` (a test feeds it one), and skips a
      crate whose `engine` list has no `shuyi-core` (a test). A gate runs
      it.
- [ ] `tools/layers.ron` is unchanged.
- [ ] The completion notes count the lines removed (about 260 expected).
- [ ] ADR-0039 is amended.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the macro's three forms.
- The check on a fixture with a trivial setter, one with logic, and a
  crate it skips.
- `shuyi-ui`'s existing tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
