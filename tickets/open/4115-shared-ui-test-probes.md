---
id: "4115"
title: "shuyi-ui's tests share their probes: PointerInput hovering, resting and clicking constructors and AudioQueue::take_cues replace 8 sounds() and 9 pointer-helper copies"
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

# 4115 — Shared test probes for pointers and played cues in `shuyi-ui`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/ui/src`'s tests write the same small probes again and again:

- **Played cues.** 8 test copies of `fn sounds(..) -> Vec<String>`
  (`grep -rn "fn sounds(" crates/ui/src`, which also finds the unrelated
  method `audio.rs:777`): `screens/key_bindings/pointer_tests.rs:42` and
  `tests.rs:78`, `screens/options/pointer_tests.rs:66` and `tests.rs:57`,
  `widgets/menu/pointer_tests.rs:60`, and
  `widgets/name_entry/lang_tests.rs:35`, `pointer_tests.rs:53` and
  `tests.rs:30`. Most are `audio.take()` then
  `filter_map(|r| r.cue().map(str::to_owned))`.
- **Pointer input.** Three trios of `hover`/`still`/`click(hit: Hit) ->
  PointerInput`: `widgets/ask/pointer_tests.rs:41-57`,
  `widgets/menu/pointer_tests.rs:36-52` and
  `widgets/name_entry/pointer_tests.rs:29-45`.

A game's widget tests need the same probes and have to write them too.

## Nick input

None.

## Scope

**In:**
- `PointerInput::hovering(hit)`, `resting(hit)` and `clicking(hit)` in
  `crates/ui/src/input/pointer.rs`, next to `PointerInput::at`.
- `AudioQueue::take_cues() -> Vec<String>` in `crates/ui/src/audio.rs`:
  the cues of `take()`, in order.
- The copies go; `menu/pointer_tests.rs`'s `sounds` (which builds its
  own queue) keeps a wrapper over `take_cues`.
- **Behaviour:** none. The new pub fns are additive (CI's `api` job
  lists them as additions; `PointerInput` stays as ADR-0039 has it).

**Out (do not do):**
- The glyph row readers: 3204.
- `game/tests.rs:750`'s `click(volume)`, which builds an
  `AudioRequest`, not a pointer.

### Before and after

Before (three files):

```rust
fn hover(hit: Hit) -> PointerInput {
    let mut p = PointerInput::at(1, 1);
    p.moved = true;
    p.over = Some(hit);
    p
}
fn still(hit: Hit) -> PointerInput { PointerInput { moved: false, ..hover(hit) } }
fn click(hit: Hit) -> PointerInput { ... }
```

After: `PointerInput::hovering(hit)`, `resting(hit)`,
`clicking(hit)`, and `c.audio.take_cues()`.

About 115 test lines go net.

## Implementation steps

1. Add the three constructors and `take_cues`, each with a doc and a
   unit test.
2. Replace the copies, one file per commit.
3. Add the guard.

## Acceptance criteria

- [ ] `grep -rn "fn hover(hit\|fn still(hit\|fn click(hit" crates/ui/src`
      finds nothing.
- [ ] Guard (AGENTS.md rule 14): a `crates/ui` test scans its test
      sources and fails if a `fn sounds(` returning `Vec<String>`, or a
      local `fn hover(hit: Hit)`, comes back.
- [ ] The completion notes count the lines removed (about 115 net
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each constructor's fields; `take_cues` on music, sound and
  voice requests (only the ones with a cue).
- Every converted test passes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
