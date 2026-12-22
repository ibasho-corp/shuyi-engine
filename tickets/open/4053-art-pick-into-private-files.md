---
id: "4053"
title: "art-pick copies a pick from a person's own bought packs into a game's private files, with a credit"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3495"]
nick_input: none
completed:
---

# 4053 — art-pick copies a pick from bought packs into a game's private files

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an icon-driven game
   with private files (2590) whose art comes from packs its owner bought
   and keeps on their own machine. The request is this engine ticket.
2. **The job:** a person picks icons from a bought pack on their disk,
   and the picks land in the game's private repository with a credit,
   never in its public tree.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 3495's `cargo shuyi art-pick --from <folder>
   --into <game>` copies picks into the public
   `crates/game/files/picked/<pack>/` and leaves bought packs out
   (its Out: rule 7). Rule 7 binds the engine's own repository; a game
   may ship bought art, but a pack's license usually forbids putting it
   in a public repository. A game with private files (2590, ADR-0111)
   has a private checkout made for exactly that.
5. **An example from another genre:** any commercial game that buys an
   asset pack: a platformer's tileset, a card game's frames.
6. **What the game does today:** a person copies each pick into the
   private repository by hand and adds its credits row (its
   `docs/architecture.md`, §15).

## Nick input

None.

## Open questions

- Q1 [fact] Is 3495 done? | default: no; this ticket waits for it (`blocked_by`) | settled by doc: `tickets/open/3495-cc0-art-picker-for-agents.md`
- Q2 [fact] (needs Q1) What are the credits' format and `is_custom`? | default: `crates/assets/src/credits.rs` | settled by doc: `crates/assets/src/credits.rs`
- Q3 [technical] (needs Q1) How does `--into` learn a pick is bought? | default: its credit's `Custom (<seller>)` license | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] (needs Q1) No `--seller` and no terminal? | default: fail, naming `--seller` | settled by agent: Scope, *Settled by the cold read*
- Q5 [fact] (needs Q1) How is the private checkout found? | default: `private_assets` in `shuyi.ron` | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `art-pick --from <folder> --into-private <game>` copies the picks to
  `<the game's private checkout>/files/picked/<pack>/`, and writes a
  credit per pack in the private files' credits with license
  `Custom (<seller>)` (the seller asked at the prompt, or given with
  `--seller`) and its `files`.
- It is refused, with a message naming the fix, when the game has no
  private checkout (no `private_assets` in `shuyi.ron`, or the folder
  isn't there).
- `--into` (the public tree) refuses a pick credited as a bought work
  (`Custom (<seller>)`, `crates/assets/src/credits.rs`'s `is_custom`),
  naming `--into-private`.
- The `shuyi-import-art` and `shuyi-private-files` skills.

- **Settled by the cold read:**
  - With no `--seller` and no terminal, `--into-private` fails, naming `--seller`.
  - The private checkout is found from `private_assets` in `shuyi.ron`, as every private-files command finds it (ADR-0111).
  - A pick counts as bought when its pack's credit, written by 3495's `--from` path or given with `--seller`, has a `Custom (<seller>)` license.

**Out (do not do):**
- Downloading bought packs, or any store's API.
- The picker page and `--from` themselves (3495).

**Estimated size:** about 400 lines (code 150, tests 150, docs 100).

## Implementation steps

1. Read 3495's `art_pick.rs` as it landed, and the private files'
   layout (2590, the `shuyi-private-files` skill).
2. Add `--into-private` and `--seller`, with the refusals.
3. Add the credit writing into the private credits.
4. Update the two skills.

## Acceptance criteria

- [ ] With a fixture private checkout, `--into-private` copies the picks under `files/picked/<pack>/` there and writes a credit `cargo shuyi check` accepts.
- [ ] Without a private checkout it is refused, naming `shuyi new --set private-files=yes` or `shuyi repos`.
- [ ] `--into` with a pick credited `Custom (<seller>)` is refused, naming `--into-private`.
- [ ] No file is written in the game's public tree by `--into-private`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: `--into-private` end to end over a fixture pack and a
  fixture private checkout; each refusal.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
