---
id: "3839"
title: "Pin each baked kind's whole shape to the pack VERSION, not one sparse fixture's bytes"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3836"]
nick_input: none
completed:
---

# 3839 — Pin each baked kind's whole shape to the pack VERSION

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`pack::VERSION` (`crates/assets/src/pack.rs:89-112`) covers "the binary
form of the engine's own kinds"; it is bumped by hand, and a pack of
another version is refused, never migrated. The one guard is the
snapshot in `crates/assets/src/pack/tests.rs:755-785`: the postcard bytes
of one fixture value per kind, headed `pack format version {VERSION}`.
Two holes:

- **Sparse fixtures.** Per the finder, five of `FontAtlasDef`'s nine
  fields appear in its fixture only as empty or `None`. A change to the
  type inside such a field (a new field in `ink`'s struct, say) doesn't
  move the snapshot, so `VERSION` stays and old packs read wrong.
- **Re-acceptance.** Nothing stops a session from accepting a changed
  snapshot (`cargo insta accept`) without bumping `VERSION`.

ADR-0023's *Alternatives* keep a serde-traced shape hash "as an idea if
fixtures prove too easy to get around", and 2110's *Out* rejects it for
saves. This is that case for packs, but the default stays the option
with no new dependency: full fixtures and a version-to-hash table.

It waits for 3836, which extends the snapshot to all 27 `Bakeable`
kinds; this ticket fills those fixtures.

## Nick input

None.

## Scope

**In:**
- Each `Bakeable` kind's fixture fills every field, every `Option` with
  `Some`, every collection non-empty, and each enum variant at least
  once (several values per kind where one can't hold every variant).
- A `VERSION`-to-snapshot-hash table in the test: a changed snapshot
  with an unchanged `VERSION` fails.
- The rule in `docs/formats.md`'s pack section.

**Out (do not do):**
- Save migrations and save fixtures (2110).
- serde-reflection, unless the fixtures prove not enough: then a
  dev-only dependency (MIT OR Apache-2.0, checked with `cargo deny`)
  and an ADR-0023 addendum say why.

## Implementation steps

1. In `crates/assets/src/pack/tests.rs`, rewrite each kind's fixture as
   above; add a test per kind that fails when a fixture value has a
   `None`, an empty collection or a default enum variant the kind could
   fill (a `serde` walk over the value counting `serialize_none` and
   zero-length sequences).
2. Add `const SHAPES: &[(u32, u64)]`, each `VERSION` with the FNV hash
   of its snapshot text, and a test: the current snapshot's hash must
   be in the row of the current `VERSION`, and a new hash needs a new
   `VERSION` row.
3. Bump `VERSION` once if the fuller fixtures move the snapshot (the
   form didn't change, but the table starts here: say so in the
   completion notes; no pack actually changes).
4. Write the rule in `docs/formats.md`'s pack section.

## Acceptance criteria

- [ ] Every `Bakeable` kind's fixture has no `None`, no empty collection
      and covers each enum variant, checked by the per-kind test.
- [ ] Accepting a changed snapshot without a new `VERSION` row fails the
      version-to-hash test (the guard, `AGENTS.md` rule 14; checked once
      by hand, said in the completion notes).
- [ ] `docs/formats.md` states the rule.
- [ ] The completion notes have a `Guard:` line naming the
      version-to-hash test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the fixture-fullness test per kind; the version-to-hash test.
- Snapshot: the refreshed binary-form snapshot.

## Completion notes

*(Filled in by the session that completes the ticket.)*
