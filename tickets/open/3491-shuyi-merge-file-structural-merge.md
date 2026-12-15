---
id: "3491"
title: "shuyi merge-file: a structural three-way merge of a game's RON files and maps for git, so two agents' edits to one level or table merge by value"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3491 — A structural three-way merge for git

## Context

**Context Engine** (`docs/research/2924-agentic-engines.md` (Part 3, the field) §3) merges its project files structurally, three
ways, so parallel agents (or a person and an agent) can edit the same level. **VibeGame's**
dashboard detects edits that conflict while agents work.

Shuyi's data is plain text (RON, `.map`), and the template's `shuyi-worktrees` skill sends
agents to worktrees that merge back with git. Git's line merge conflicts when two agents add
an entry at the end of the same RON map, or change two cells in one row of a `.map`.

The engine already reads RON text by value spans: `crates/cli/src/template/ron_merge.rs` (703
lines) merges two RON files while keeping the first's text and comments, for template parts.
It is not three-way, and it is private to `template`.

## Nick input

None.

## Scope

**In:**
- **Move the span reader** out of `template/ron_merge.rs` into `crates/cli/src/ron_text.rs`
  (its `Node` and `Delim`), used by both.
- **`shuyi merge-file <base> <ours> <theirs> <path>`**, git's merge-driver arguments
  (`%O %A %B %P`):
  - **RON:** read the three files into span trees, and merge struct fields and map entries by
    key. A side that changed a value the other didn't wins. Both changing it the same way is
    one change. Both changing it differently is a conflict.
    - Lists merge by index when the lengths agree; otherwise one side's growth is applied when
      the other left the list alone; anything else is a conflict.
    - `ours`' text and comments are kept, with `theirs`' values spliced in, as `ron_merge`
      does.
  - **`.map`** (the grid text of `stages/top-down-grid/crates/game/files/stage.map`): merge
    cell by cell when the three have the same size; otherwise fall back to the line merge.
  - **On a conflict** it writes git's conflict markers around the smallest value that
    conflicts, not the file, and exits 1. On success it writes `ours` and exits 0.
  - **Anything it can't parse** goes to `git merge-file`'s result, unchanged.
- **The template:**
  - a `.gitattributes` with `*.ron merge=shuyi` and `*.map merge=shuyi`;
  - `cargo shuyi repos` sets `merge.shuyi.driver` to `cargo shuyi merge-file %O %A %B %P ||
    git merge-file -L ours -L base -L theirs %A %O %B`, so a game whose code doesn't build
    mid-merge still gets git's line merge;
  - `doctor` reports a missing driver as an optional check with the line that sets it, as it
    does for hooks.
- `skills/shuyi-worktrees/SKILL.md`: a section on merging worktrees back.

**Out (do not do):**
- Rust files: git's merge.
- A merge of `.dlg` or other formats: a follow-up each, named in the completion notes.
- Several agents' roles and territories: 3492.

**Estimated size:** about 1,300 lines (code 600, tests 500, docs 200).

**Split:** past 900 lines, split off the `.map` cell merge into a new ticket.

## Implementation steps

1. Move the span reader, keeping `template`'s tests green.
2. Write the three-way merge over spans in `crates/cli/src/merge_file.rs`, with its conflict
   markers.
3. Write the `.map` cell merge.
4. Add the command (`COMMANDS`), the template's `.gitattributes`, the driver in `repos`
   (`crates/cli/src/repos.rs`) and the check in `doctor`.
5. Write the skill section, `docs/contract.md`'s CLI-only list, then `run-gates`.

## Acceptance criteria

- [ ] Two branches that each add a different entry to `files/en.ron` merge with no conflict
      through the driver, keeping both entries and `ours`' comments (an integration test with
      real `git` in a temp repository).
- [ ] Two branches that change the same entry differently give conflict markers around that
      value only.
- [ ] Two branches that change different cells of one `.map` row merge cell by cell.
- [ ] A file that doesn't parse gets git's own line merge.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the merge rules on small RON trees (each case in the Scope); the `.map` cells.
- Property: merging with `theirs == base` gives `ours` byte for byte, and with `ours == base`
  gives `theirs`' values in `ours`' layout.
- Integration: git with the driver, in a temp repository.

## Completion notes

*(Filled in by the session that completes the ticket.)*
