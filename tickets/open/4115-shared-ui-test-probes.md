---
id: "4115"
title: "shuyi-ui's and shuyi-platform's tests share their probes: pointer constructors, AudioQueue::take_cues, one empty font and image table and a toy probe screen replace the copies"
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

# 4115 — Shared test probes in `shuyi-ui` and `shuyi-platform`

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
  Five more places write the same inline:
  `screens/profiles/pointer_tests.rs:147`, `debug/tests.rs:173`,
  `widgets/ask/pointer_tests.rs:77`, `widgets/ask/tests.rs:54` and
  `widgets/menu/tests.rs:36`. And `cue(sound)` in
  `screens/key_bindings/tests.rs:89` builds a whole toy context to learn
  a menu sound's cue, which `AudioConfig::DEFAULT.cue(sound)` says.
- **Pointer input.** Three trios of `hover`/`still`/`click(hit: Hit) ->
  PointerInput`: `widgets/ask/pointer_tests.rs:41-57`,
  `widgets/menu/pointer_tests.rs:36-52` and
  `widgets/name_entry/pointer_tests.rs:29-45`. Two copies of
  `over(hit, click)`: `screens/key_bindings/pointer_tests.rs:29` and
  `screens/profiles/pointer_tests.rs:95`. Seven more places set the same
  fields by hand: `screens/options/pointer_tests.rs:45` (`pointer`) and
  `:167`, `screens/profiles/pointer_tests.rs:41` (`pointer_at`),
  `screens/layout_picker/tests.rs:293-302`, `widgets/popup/tests.rs:97`
  (`click(p, item)`) and `:137`, and
  `widgets/name_entry/lang_tests.rs:228`.

A game's widget tests need the same probes and have to write them too.

The toy game's tests repeat themselves the same way:

- **The empty font and image table**, five copies:
  `crates/platform/src/app/tests.rs:302-306`, `session/tests.rs:28-32`,
  `link/tests.rs:652-655`, `crates/platform/tests/it/session.rs:26-28` and
  `crates/app/src/facts.rs:191-192`.
- **A toy's `look`**, again in several of those files, and as a trait,
  `LookOfToy` (`app/tests.rs:291-300`).
- **Toy screens of one short update** that draw nothing: `Theme`
  (`app/tests.rs:1249` and `crates/platform/tests/it/main.rs:204`, the same
  code), `Holds` (`crates/platform/tests/it/session.rs:643` and
  `crates/ui/tests/it/sessions.rs:12`, the same code), and others of that
  shape, such as `Ticks`, `Looper`, `Synth` and `Forgetful`.

Amended 2026-12-22 (audit): the copies under `screens/`, the pop-up and
the language tests join the list, the guard reads what a copy does, not
what it is called, and the toy game's probes in `shuyi-platform` are in.

## Nick input

None.

## Scope

**In:**
- `PointerInput::hovering(hit)`, `resting(hit)` and `clicking(hit)` in
  `crates/ui/src/input/pointer.rs`, next to `PointerInput::at`.
- `AudioQueue::take_cues() -> Vec<String>` in `crates/ui/src/audio.rs`:
  the cues of `take()`, in order.
- The copies go; `menu/pointer_tests.rs`'s `sounds` (which builds its
  own queue) keeps a wrapper over `take_cues`. The two `over`s and the
  hand-set places call the constructors.
- `pointer` and `pointer_at` keep a small helper: the hit they look up
  may be none (the profiles' test clicks at (1, 1), outside every box),
  so they start from `PointerInput::at` when there is none, and set `at`
  to the pixel when there is one.
- `pub static FONT: FontAtlasDef` and `pub static IMAGES: ImageTable`, both
  empty, in `shuyi_ui::toy` (`crates/ui/src/toy.rs`, behind the existing
  `toy` feature). They replace the five copies. No new feature of
  `shuyi-platform`: `Look` is its type, so each crate keeps a one-line
  `look`, and `harness` must not turn `shuyi-ui/toy` on, since every game's
  tests use `harness`.
- A `#[cfg(test)]` module in `crates/platform/src` with `look`,
  `toy_start()` (the start of `toy::game_on(setup.ctx(toy::ctx()))` with a
  text card) and `loaded(start) -> (App<Toy>, HeadlessPlatform)` (frames at
  0 and 16 ms), used by the app, session and link unit tests. `LookOfToy`
  goes.
- `shuyi_ui::toy::Probe`, a screen made from a closure:
  `Probe::new("name", |ctx, input| Transition)` with `.actions(&[..])`,
  drawing nothing. It replaces the toy screens of one short update whose
  `draw` is empty (`Forgetful`'s returns `Pop`); check each one first.
- **Behaviour:** none. The new pub items are additive (CI's `api` job
  lists them as additions; `PointerInput` stays as ADR-0039 has it).
- **Either order with 4649:** if 4649 is done, `AudioQueue::take_cues` may be
  there already, and its `ScreenRig::cues` replaces the copies that hold a
  screen; if not, 4649 calls this ticket's `take_cues`.

**Out (do not do):**
- The glyph row readers: 3204.
- Finding a hit area's centre in the Harness tests
  (`crates/ui/tests/it`, Hello, Grid's `focus.rs`): 3472 builds that
  lookup for its `ClickHit` step.
- `game/tests.rs:779`'s `click(volume)`, which builds an
  `AudioRequest`, not a pointer.
- Toy screens that draw or are read back by type.
- `crates/platform/src/basic/tests.rs`, which loads its own game, not the
  toy.
- `crates/playdate/src/driver/tests.rs`, which uses a real atlas.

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

About 350 test lines go net (estimated from the bodies: 115 from the
widgets' trios and the `sounds` copies, about 35 from the rest of the
pointers and cues, and about 200 from the toy game's probes).

## Implementation steps

1. Add the three constructors and `take_cues`, each with a doc and a
   unit test.
2. Replace the copies, one file per commit.
3. Add `FONT`, `IMAGES` and `Probe` to `toy.rs`, and the platform crate's
   test module; replace those copies.
4. Add the guard.

## Acceptance criteria

- [ ] `grep -rn "fn hover(hit\|fn still(hit\|fn click(hit\|fn over(hit" crates/ui/src`
      finds nothing.
- [ ] Guard (AGENTS.md rule 14): a `crates/ui` test scans the test
      sources under `crates/ui/src` and fails, naming the file and line,
      on `.clicked = ` outside `input/pointer.rs`, or on
      `.cue().map(str::to_owned)` outside `audio.rs`. A place it must let
      through is in a list in the test, with its reason.
- [ ] `rg -n 'FontAtlasDef::new\(0, 0,' crates` finds only `toy.rs`, and
      the guard test fails on another such line under `crates`.
- [ ] The completion notes count the lines removed (about 350 net
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each constructor's fields; `take_cues` on music, sound and
  voice requests (only the ones with a cue).
- Every converted test passes with its assertions unchanged. `clicking`
  sets `over` too, which `lang_tests.rs:228` and `popup/tests.rs:137`
  didn't: check that those tests still mean what they say.

## Completion notes

*(Filled in by the session that completes the ticket.)*
