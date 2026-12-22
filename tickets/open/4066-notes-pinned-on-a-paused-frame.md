---
id: "4066"
title: "Notes pinned on a paused frame: in the debug view a person clicks a spot and types a note, the note is saved with the frame, its scene and its record, and the MCP tool notes hands them to the agent"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/debug", "crates/cli/src/contract", "crates/cli/src/mcp/server.rs", "docs/contract.md"]
---

# 4066 — Notes pinned on a paused frame

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 4) found that Google Labs' Pillowfort lets a person pause the game,
circle a spot or pin a note on the frame, and ask the AI to change it
(`https://blog.google/innovation-and-ai/models-and-research/google-labs/try-pillowfort/`).
Talos, Nilo and GDevelop have full editors; Shuyi's editor tickets
(2506, 2507, 2508) are parked.

Today a person who sees something wrong in a running Shuyi game has to
describe it in words to their agent, which then has to find the moment.
The debug view already pauses and steps frames (2316, done; ROADMAP
*Seeing inside a running game: the debug view*), and a debug build
already keeps the record of play and serves the scene over the live
link (`attach`, `docs/contract.md`). A note pinned on the paused frame
gives the agent the moment, the spot and the words at once. It is a
small piece of the editor that needs none of the parked work.

## Nick input

None.

## Scope

**In:**
- In a debug build, with the debug view paused, a pointer click on the
  frame starts a note at that spot (frame pixel and, when the scene's
  data names what is drawn there, the scene item); typing then `Confirm`
  saves it, `Cancel` drops it. The keys come from the debug menu's
  actions, never hard-coded (`AGENTS.md` rule 8, the `input-actions`
  skill).
- A saved note is a folder under the game's `.shuyi/notes/<n>/`: the
  frame as PNG, `note.ron` (text, pixel, scene item if any, frame
  number, screen, time), the scene's data as JSON, and the record of
  play up to that frame, so `replay` reaches it.
- A new contract operation `notes` (`shuyi notes [--open] [--done <n>]`)
  lists notes not marked done, each with its paths; `--done` marks one.
  The MCP tool `notes` answers the same and returns the frame as an
  image.
- The note is drawn as a numbered marker over the paused frame, as a
  debug gizmo, so it doesn't change the replay's hash (the debug view's
  rule: a gizmo is plain data, built read-only).
- A web debug build keeps notes in memory and serves them over the live
  link; `notes` reads them from an attached session.

**Out (do not do):**
- Drawing freehand shapes (circles, arrows): a spot and words first.
- Any edit of the game from the note: the agent does that with the
  contract's tools.
- Notes in release builds.

**Estimated size:** about 1,200 lines (code 650, tests 400, docs 150).

**Split:** past 1,000 lines, split off the web build and the attached
session (the last **In** item) into a new ticket.

## Implementation steps

1. Find the debug view's pause state and pointer input
   (`crates/ui/src/debug`, the code 2315 and 2316 added).
2. A note editor in the debug view: a click while paused, a one-line
   text field, the actions to save and drop.
3. Saving: the frame through the existing frame-to-PNG path, the scene
   as `scene` answers it, the record as `run --record` writes it.
4. The `notes` operation in `crates/cli/src/contract/notes.rs`, its
   input, output and text; the MCP tool, returning the PNG as image
   content as `frame_png` does.
5. The marker gizmo.
6. The live link: a `notes` request on an attached session.
7. `docs/contract.md`'s `notes` section; the `shuyi-debug-replay`
   skill's mention of it.

## Acceptance criteria

- [ ] A headless test drives the debug view: pause, click at (40, 30),
  type, `Confirm`; the folder holds the PNG, `note.ron` with that pixel,
  the scene and a record that `replay` plays to the same frame's hash.
- [ ] `shuyi notes` lists it; `--done 1` hides it from the next listing.
- [ ] The MCP tool returns the frame as an image with the note's text.
- [ ] A replay of the same record with the note's marker drawn has the
  same hash as one without.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `note.ron`'s format reads back what it wrote.
- Integration: the headless debug-view test above; the attached-session
  test.

## Completion notes
