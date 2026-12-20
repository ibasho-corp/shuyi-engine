---
id: "4052"
title: "check-leaks searches for a private language pack's and data table's text, and fails a public file byte-equal to a private one"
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

# 4052 — check-leaks searches private language packs and tables, and flags byte-equal private files

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game made with
   private files (`shuyi new --set private-files=yes`, 2590) that keeps
   most of its text in language packs and data tables, and its bought
   art in the private repository. The request is this engine ticket.
2. **The job:** a private string or a bought picture pasted into the
   public repository fails CI, as a private dialogue line does today.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `check-leaks` (`crates/cli/src/check_leaks.rs`)
   reads only `.dlg` scripts and `.map` maps from the private checkout
   (its module doc, *Quotes*), and searches the tracked files for their
   lines and rows. A game whose text lives in `lang/<tag>/*.ron` packs
   and data tables is not covered, and a private file committed publicly
   whole (a bought sprite sheet, a table) is found only if it is text of
   those two kinds.
5. **An example from another genre:** a narrative game's lines kept in
   language packs; a card game's private card list; any game with
   bought art under a license that forbids redistribution.

## Nick input

None.

## Open questions

- Q1 [technical] Where does `leaks.text` sit, relative to what? | default: under `private_assets.leaks`; the private checkout | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) How are placeholders and short strings handled? | default: literal runs, the `.dlg` rules | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] What is the hash check's floor? | default: 256 bytes | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Is 4012 done? | default: no, it is open | settled by doc: `tickets/open/4012-one-workflow-leak-checker.md`

## Scope

**In:**
- `check-leaks` reads the string values of the private checkout's
  `lang/<tag>/*.ron` packs, and of the files that a new
  `private_assets.leaks.text` list of globs names (a game's own tables:
  RON, JSON, CSV), and searches the tracked files for them with the
  `.dlg` phrase rules ([`Leaks::phrase`], `short`).
- A hash check: any tracked file byte-equal to a file of the private
  checkout fails, naming both paths only, never content. It skips files
  under a size the ADR-free doc comment names (an empty file, a
  one-line license) so common boilerplate doesn't match.
- The new `Leaks` field is additive (`Leaks` follows ADR-0039).
- The `shuyi-private-files` skill's §6 and the book.
- **Either order with 4012:** if 4012 is done, the new rules live in
  the one checker it leaves and its template test covers them; if not,
  add them to `check_leaks.rs` as it is, and 4012 carries them over when
  it merges the two checkers.

- **Settled by the cold read:**
  - `leaks.text` sits under `private_assets.leaks` in `shuyi.ron`; its globs are relative to the private checkout, and a file's format comes from its extension.
  - A pack string is searched by its literal runs between placeholders, each held to the `.dlg` rules (`Leaks::phrase` and `Leaks::short`), so a one-word string is never searched.
  - The hash check skips files under 256 bytes.

**Out (do not do):**
- Image similarity: only exact bytes are compared.
- Keeping private text out of CI logs (3784).

**Estimated size:** about 800 lines (code 300, tests 350, docs 150).

## Implementation steps

1. Read `crates/cli/src/check_leaks.rs` and its tests, and 2590's
   `private_assets`.
2. Read the packs' and the named files' strings into the phrase search.
3. Add the hash check of tracked files against the private checkout.
4. Add `leaks.text`, the skill's §6 and a paragraph in the book.

## Acceptance criteria

- [ ] A fixture whose public README quotes a string of a private language pack fails, naming the README's line and the pack's file, without quoting the string.
- [ ] A string from a file named in `leaks.text` is found the same way.
- [ ] A public file byte-equal to a private picture fails, naming both paths.
- [ ] A project without `leaks.text` and with no packs gets the same result as before (the existing tests pass unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a pack's nested strings read; the size floor of the hash check.
- Integration: fixtures for a pack leak, a table leak and a byte-equal
  picture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
