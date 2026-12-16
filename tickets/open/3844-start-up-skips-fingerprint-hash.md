---
id: "3844"
title: "Start-up stops hashing every embedded byte: the bundle fingerprint is computed at build time or on demand"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3844 — Start-up stops hashing every embedded byte: the bundle fingerprint is computed at build time or on demand

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Before the first card, a game hashes every byte it ships:

- `crates/platform/src/basic.rs:375-376`: `made()` calls
  `self.bundle().fingerprint()`; `start` (`:405`) and `preview_start`
  (`:462`) call it first thing.
- `crates/assets/src/bundle/fingerprint.rs:27-30` hashes every layer that
  doesn't `stand_for` a pack.
- The consumers are a record (`crates/platform/src/app.rs:1474`) and a
  replay (`crates/platform/src/session.rs:281`).

Laziness alone doesn't help games that record every run: snake
(`examples/snake/src/screens.rs:250`) and trails build a `TickRecord` from
`made()` at play start, and hello-grid passes `.made(made())` itself
(`examples/hello-grid/src/lib.rs:665`). So step 1 below (the embed macro
emits the table's fingerprint, and the embedded layer stands for it)
helps every game and comes first; laziness is step 2.

About 20 ms per 73 MB of embedded files, warm cache; a cold start also
pages in the whole embedded section.

## Nick input

None.

## Scope

**In:**
1. `shuyi_embed`'s `table!`/`files!` macro emits the table's fingerprint
   as a constant at compile time, and the embedded layer `stand_for`s it,
   so `Bundle::fingerprint` costs O(layers) for an embedded game.
2. `Start`'s `made` becomes lazy (a `OnceLock` or an on-demand method),
   forced by record, replay and saves.

**Out (do not do):**
- The "Made with Shuyi Engine" card (3279) and rewind (2357), which use
  `Made`: unchanged here.
- Changing what a fingerprint is: the value stays byte-identical.

## Implementation steps

1. `crates/embed-macros`: compute the same hash `fingerprint.rs` computes
   over the embedded files, at expansion, and emit
   `const FINGERPRINT: [u8; N]`.
2. `crates/embed`: the embedded layer's `stand_for` returns it.
3. `crates/platform/src/basic.rs`: `made` is computed on first use.
4. Callers that read `Start.made` read the lazy value; a `Breaking:` line
   if `Start.made`'s type changes.

## Acceptance criteria

- [ ] **Guard:** a platform test: `BasicGame::start` over a counting
      source reads zero file bytes before the first frame.
- [ ] **Guard:** a recorded run's `made` equals `bundle.fingerprint()`
      computed by reading the bytes (a test hashing the embedded files the
      slow way and comparing with the macro's constant).
- [ ] The golden fingerprint in `crates/assets/tests/golden/formats.ron`
      is unchanged.
- [ ] The time from `start` to the first frame for hello-grid, before and
      after, is in the completion notes (median of 10, warm cache), with
      the embedded size.
- [ ] A `Breaking:` line for `Start.made` if its type changes, with its
      `migration` block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the macro's constant equals the runtime hash for a fixture table.
- Platform: the counting source.
- The existing record and replay tests unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
