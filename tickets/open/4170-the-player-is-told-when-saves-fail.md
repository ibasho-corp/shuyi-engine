---
id: "4170"
title: "A player is told once when their progress isn't being saved, with no code in the game"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 4170 — The player is told when saves don't work

## Context

Found by the audit of 2026-12-22, by reading the code.

In four cases a player loses everything they do, and only the log says
so:

- a browser that blocks `localStorage` (a sandboxed or third-party frame,
  some private windows): every call answers `Backend`
  (`crates/app/src/storage/local_storage.rs:143`);
- a full `localStorage`, or a full disk;
- a desktop with no data folder: `StorageAt::open`
  (`crates/app/src/storage/mod.rs:91-101`) swaps in a `MemoryStorage`, so
  every write even answers `Ok`;
- a store whose read failed at launch: what the player changes is then
  not kept, or is written over their real save (4107 is about that).

The Options and Profiles screens each have a message for their own
changes. For progress, the book's *Saves and settings* chapter tells each
game to "warn the player and play on", so every game must write that, and
the engine's own level select doesn't
(`crates/ui/src/screens/levels.rs:334`). A web game embedded in another
site's page is a likely case. The player finds out when they come back to
nothing.

## Nick input

**Decision:** Q1 below: whether every game shows the notice unless it says
no. It changes what players of every game see, Visions of Shuyi included.

## Open questions

- Q1 [product] When saving doesn't work, does the engine show a short notice over any game, unless the game turns it off? | default: yes, one line for eight seconds, once per failure | open

## Scope

**In:**
- **A fact:** `Ctx::saving() -> &Saving`, with `Saving` `Working`,
  `Failing(String)` (the last error) and `NotKept` (kept in memory only),
  `#[non_exhaustive]`.
- **Recorded in one place.** `ProfileStore`
  (`crates/ui/src/profiles.rs`) wraps the computer's storage, so writes
  through `computer_mut()` count as well as a profile's. A write or a
  delete that answers `Backend` makes it `Failing`, and so does a read
  that does, since the store it belongs to may not be written after. A
  later write that works makes it `Working` again, but a failed read
  counts for as long as that key hasn't been read. `InvalidKey` is a bug
  in the game: it changes nothing. `into_computer` hands the storage back
  without the wrapper.
- **`NotKept` comes from the platform:** `PlatformFacts` gains
  `saves_kept: bool`, `true` by default. `shuyi-app` says `false` where it
  fell back to memory. The harness and headless runs use `MemoryStorage`
  on purpose and keep `true`.
- **The notice:** `Game` draws one line over the top of the frame, above
  every screen and below the debug view, for eight seconds, the first
  time `saving()` stops being `Working`, and again only after it worked in
  between. It takes no input and moves nothing. Nothing at all is drawn
  while saving works, so no snapshot changes.
- **Its texts** are two keys, `saving.failing` and `saving.not_kept`, in
  the templates' source texts, the toy and hello-grid. A game without them
  shows no notice and gets one log line naming the keys (`Ctx::text`
  panics on a missing key in debug builds: ask `Lang::has`).
- **Off:** `GameData::SAVING_NOTICE: bool = true`. A game that turns it
  off draws its own from `saving()`.
- **An agent sees it:** the session's scene and `run`'s answer carry
  `saving` when it isn't `Working` (`docs/contract.md`, the schemas).
- The book's chapter shows `saving()` in place of "warn the player".

**Out (do not do):**
- The log lines and the Key bindings screen's message (4169).
- The window's record and crash reports, which open a storage of their
  own.
- Toasts (4102): this is one line of its own and waits on no kit.
- Offering the save as a file from the notice (3254 has the export).
- Trying a failed save again.

**Estimated size:** about 700 lines (code 260, tests 320, docs 120).

## Implementation steps

1. Ask Q1 with the `ask-nick` skill. On "no", make `SAVING_NOTICE`
   `false` by default and go on; the fact is wanted either way.
2. The wrapper and `Saving` in `shuyi-ui`, with tests over
   `FaultyStorage`.
3. `PlatformFacts::saves_kept` and its value in `StorageAt`. `StorageAt`'s
   `place()` is already `Unknown` in that case.
4. The notice in `Game`, after the stack is drawn, with the engine's own
   colors (`EngineColor`), wrapped to the frame's width.
5. The texts, the contract field and its schemas, the book and the
   `shuyi-screen` skill.

## Acceptance criteria

- [ ] A level won over `FaultyStorage::new().failing_writes()` shows the
      notice once; a second failed write shows nothing more; after a write
      that works and another that fails it shows again.
- [ ] A storage whose reads fail at launch shows it on the first frame.
- [ ] A write with a bad key changes nothing.
- [ ] A plain harness run, and every existing snapshot, is unchanged.
- [ ] With `saves_kept: false` the notice has the other text.
- [ ] A game without the text keys, and one with `SAVING_NOTICE` off,
      draw nothing, and `saving()` still answers.
- [ ] The scene of a session over a failing storage says `saving`, and
      one over a working storage doesn't have the field.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each change of `Saving`, through a profile's keys and through
  `computer_mut()`.
- Snapshot: the notice on 100 × 32 and on the narrowest console a
  template offers.
- Integration: the contract's scene with and without the field.

## Completion notes

*(Filled in by the session that completes the ticket.)*
