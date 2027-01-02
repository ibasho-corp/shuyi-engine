---
id: "3491"
title: "shuyi merge-file: a structural three-way merge of a game's RON files and maps for git, so two agents' edits to one level or table merge by value"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3491 — A structural three-way merge for git

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [21:02] and [35:28]. In a test with real `git`, ten small features merged into the grid start one after another: 8 of 9 merges conflicted, in 81 places.

- "Lists merge by index when the lengths agree …" becomes: "A list whose entries all have an `id`, or all a `name`, each used once in all three texts, merges by that key, as a map does; entries only `theirs` added go after `ours`' last. Any other list is one value: a side that changed it wins, and both changing it is a conflict."
- The driver becomes `if command -v shuyi >/dev/null; then shuyi merge-file %O %A %B %P; else git merge-file -L ours -L base -L theirs %A %O %B; fi`. It compiles no game in the middle of a merge.
- `.gitattributes` in the template gains `crates/game/src/parts.rs merge=union`.

**Done when**, besides the criteria below: ten branches that each add an entry to `en.ron`, `audio.ron` and `play.ron` merge with 0 conflicts and 10 new entries in each. **Guard:** that test, `crates/cli/tests/it/merge_file.rs`, with real `git` and no compile.

## Context

**Context Engine** (`docs/research/2924-agentic-engines.md` (Part 3, the field) §3) merges its project files structurally, three
ways, so parallel agents (or a person and an agent) can edit the same level. **VibeGame's**
dashboard detects edits that conflict while agents work.

Shuyi's data is plain text (RON, `.map`), and the template's `shuyi-worktrees` skill sends
agents to worktrees that merge back with git. Git's line merge conflicts when two agents add
an entry at the end of the same RON map, or change two cells in one row of a `.map`.

What the engine has already:
- `shuyi_assets::ron_text` reads a RON text into spans (`parse`, `Node`, `Pointer`,
  `Node::at_pointer`), and `apply(text, edits)` replaces, adds and removes values by pointer,
  keeping the text's comments and layout.
- `crates/cli/src/template/ron_merge.rs` merges two RON files on those spans, for template
  parts, and brings an added entry's own comment lines with it (`leading`, `Merge::insert`),
  which `apply`'s `Edit::add` doesn't: an edit carries a value alone.

Neither is three-way. That is what is missing.

Amended 2026-12-22 (audit): the span reader is public in `shuyi-assets`, so its move is gone
and the merge builds on it; comments only `theirs` added get a rule and tests.

## Nick input

None.

## Scope

**In:**
- **`shuyi merge-file <base> <ours> <theirs> <path>`**, git's merge-driver arguments
  (`%O %A %B %P`):
  - **RON:** parse the three texts with `ron_text::parse`, and walk struct fields and map
    entries by key. A side that changed a value the other didn't wins. Both changing it the
    same way is one change. Both changing it differently is a conflict.
    - `ours`' text is the one written. Where only `theirs` changed a value or took an entry
      out, that is one `ron_text::Edit` on it (`replace`, `remove`).
    - An entry only `theirs` has is inserted with its comment lines, as `ron_merge` inserts
      one: share that code, don't copy it.
    - Lists merge by index when the lengths agree; otherwise one side's list is taken whole
      when the other left it alone; anything else is a conflict. `apply` reads each edit
      against the text the one before gave, so a list is replaced whole, or its edits run from
      the end.
    - **A comment is never lost silently.** When `theirs` changed, added or removed a comment
      that the edits don't carry (outside an added entry), the file goes to the line merge.
  - **`.map`** (the grid text of `stages/top-down-grid/crates/game/files/stage.map`): the
    header is RON and merges as above. The rows merge character by character when the three
    have the same size; otherwise the file goes to the line merge. No map type of the game is
    needed, so `MapText::write_back`, which needs the game's terrain and features, isn't used.
  - **On a conflict** it writes git's conflict markers around the smallest value that
    conflicts, not the file, and exits 1. On success it writes `ours` and exits 0.
  - **The line merge** is `git merge-file`'s result, unchanged: also for a text that doesn't
    parse, an edit `apply` refuses, and a merged text that doesn't parse again.
- **The template:**
  - a `.gitattributes` with `*.ron merge=shuyi` and `*.map merge=shuyi`.
    **Either order with 4510:** if 4510 is done, the template has a
    `.gitattributes` that keeps text LF: add the two merge-driver lines to
    it; if not, make the file with the two lines, and 4510 adds its own;
  - `cargo shuyi repos` sets `merge.shuyi.driver` to `cargo shuyi merge-file %O %A %B %P ||
    git merge-file -L ours -L base -L theirs %A %O %B`, so a game whose code doesn't build
    mid-merge still gets git's line merge. That fallback also runs on exit 1: make sure a
    conflict already written isn't merged over (a test);
  - `doctor` reports a missing driver as an optional check with the line that sets it, as it
    does for hooks.
- `skills/shuyi-worktrees/SKILL.md`: a section on merging worktrees back.
- **Either order with 3879:** if 3879 is done, build the splice on its
  list of strings and comments and run its merge property over this merge
  too; if not, nothing to do (3879 changes this merge's splice when it
  lands).

**Out (do not do):**
- Rust files: git's merge.
- A merge of `.dlg` or other formats: a follow-up each, named in the completion notes.
- Several agents' roles and territories: 3492.

**Estimated size:** about 800 lines (code 350, tests 330, docs 120).

## Implementation steps

1. Write the three-way walk in `crates/cli/src/merge_file.rs`: three `Node`s in, a list of
   `Edit`s, insertions and conflicts out. Make `ron_merge`'s insertion usable from it.
2. Apply them to `ours`, write the conflict markers, and compare `theirs`' comments with the
   result's for the fallback.
3. Write the `.map` merge: split at the separator line, the header as RON, the rows by cell.
4. Add the command (`COMMANDS`), the template's `.gitattributes`, the driver in `repos`
   (`crates/cli/src/repos.rs`) and the check in `doctor`.
5. Write the skill section, `docs/contract.md`'s CLI-only list, then `run-gates`.

## Acceptance criteria

- [ ] Two branches that each add a different entry to `files/en.ron` merge with no conflict
      through the driver, keeping both entries, `ours`' comments and the comment line above
      `theirs`' new entry (an integration test with real `git` in a temp repository).
- [ ] Two branches that change the same entry differently give conflict markers around that
      value only, and the driver's fallback leaves them.
- [ ] A comment that only `theirs` added or changed is in the merged file, or in a conflict.
- [ ] Two branches that change different cells of one `.map` row merge cell by cell.
- [ ] A file that doesn't parse gets git's own line merge.
- [ ] No second RON span reader exists: `merge_file.rs` imports `shuyi_assets::ron_text`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the merge rules on small RON trees (each case in the Scope, two list removals in one
  merge among them); the `.map` cells.
- Property: merging with `theirs == base` gives `ours` byte for byte, and with `ours == base`
  gives `theirs`' values in `ours`' layout.
- Integration: git with the driver, in a temp repository.

## Completion notes

*(Filled in by the session that completes the ticket.)*
