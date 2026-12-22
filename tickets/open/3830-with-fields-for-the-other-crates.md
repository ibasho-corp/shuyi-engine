---
id: "3830"
title: "The trivial with_<field> setters of shuyi-assets, core, net, server, app, platform, sound and alloc-count come from with_fields!"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4113"]
nick_input: none
completed:
---

# 3830 — `with_fields!` for the other crates' setters (part 2)

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

4113 writes `with_fields!` and converts `crates/ui`'s 65 trivial
setters. The same scan found about 130 more: `assets` 57, `core` 27,
`net` 11, `server` 8, `app` 7, `platform` 6, `sound` 6, `alloc-count` 5
(and `cli` 3). `crates/assets/src/audio.rs`'s `SoundCue` and `MusicCue`
repeat `with_looped` and `with_group` byte for byte (`audio.rs:315-327`
and `:591-603`).

Some setters break ADR-0039's "the field's own type" rule: `audio.rs`'s
`with_group(impl Into<String>)` sets an `Option<String>` field. The
macro must reproduce each one exactly as it is, or the API breaks.

## Nick input

None.

## Scope

**In:**
- Every trivial setter (whole body `self.x = v; self` or
  `Self { x: v, ..self }`) in the crates above becomes a `with_fields!`
  row, one crate per commit, keeping its name, const-ness, argument type
  and doc.
- 4113's engine-lint rule loses its allowlist of crates not yet
  converted.
- **Behaviour:** none. The public API listing stays byte-identical.

**Out (do not do):**
- A setter with any logic (a clamp, a conversion beyond the argument's
  own `Into`): it stays hand-written.
- Fixing setters that break ADR-0039's type rule: that would break the
  API.

### Before and after

Before (`audio.rs:315-327`, the same again at `:591-603`):

```rust
/// Whether the cue loops.
#[must_use]
pub const fn with_looped(mut self, looped: bool) -> Self {
    self.looped = looped;
    self
}
```

After:

```rust
with_fields! { /// Whether the cue loops.
               const looped: bool, ... }
```

About 520 lines go.

## Implementation steps

1. For each crate in turn (`assets`, `core`, `net`, `server`, `app`,
   `platform`, `sound`, `alloc-count`, `cli`): convert its trivial
   setters, run its tests and `cargo xtask api`.
2. Empty the engine-lint rule's allowlist.

## Acceptance criteria

- [ ] CI's `api` job's listing is byte-identical: no `Breaking:` line.
- [ ] Guard (AGENTS.md rule 14): 4113's engine-lint rule runs over every
      crate with no allowlist, and passes.
- [ ] `cargo doc` with `-D warnings` and `missing_docs` passes.
- [ ] The completion notes count the lines removed (about 520 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Each converted crate's existing tests, unchanged.
- The engine lint over the whole workspace.

## Completion notes

*(Filled in by the session that completes the ticket.)*
