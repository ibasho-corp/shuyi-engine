---
id: "4075"
title: "A refused or failed tool call names what is wrong: the input's field, the likely kind of a file first, and a broken file's own code and line"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract", "crates/cli/src/mcp", "docs/contract.md"]
---

# 4075 — A failed tool call names what is wrong

## Context

Found by the audit of 2026-12-21, on `main` at `5494238bb`. Each case
hides the fault an agent has to fix:

1. **A wrong input isn't named.** MCP `docs` with `{"query": 5}` answers
   `input: invalid type: integer 5, expected a string` and the help
   `read the usage`. No field is named, and an MCP client has no usage.
   Every input goes through `dispatch::read`
   (`crates/cli/src/contract/dispatch.rs:56-59`), and `start` through
   its own copy (`mcp/server.rs:1860`).
2. **`import` blames other formats first.** Hello, Grid's `palette.ron`
   with one bad colour gives 14 errors. The first says a sound effect's
   name must end in `.sfx.ron`. The real one, line 6's colour, is the
   7th. Every kind that claims `.ron` adds its errors in the registry's
   order (`contract/import.rs`, `import`), with no word on whose error
   it is, and one line is there twice.
3. **`patch` says a broken file is a permissions problem.** On a copy
   of Hello, Grid's `intro.dlg` with an `@if` added after its `@end`,
   `import` names line 19. `patch` answers `SH3004`, `not RON: more after
   the value at 1:3`, and the help says to check the folder's
   permissions.
4. **A game that doesn't start loses the file's code.** `BasicGame`'s
   `ctx` joins the content errors into one text, and `code_of`
   (`crates/cli/src/game.rs:780`) makes any such text `SH3002`, "the
   game's tools failed". `check` on the same game gives the file's code
   and line. This one was read, not run.

## Nick input

None.

## Scope

**In:**
- **Inputs:** a wrongly typed value names its place, in JSON's words:
  `script.steps[2].wait: a number, not the string "1"`. Over MCP the help
  points at the tool's input schema. One reader serves every operation
  and `start`. `serde_path_to_error` (MIT OR Apache-2.0, already in
  `Cargo.lock` through Shuyi Crew) gives the path. Check its license
  again when adding it.
- **`import`:** the errors of the kind the file most likely is come
  first. Each error names its kind, none is listed twice, and a tie says
  to pass `--kind`. The limit about other tools' files stops naming
  tickets 1123 and 1124.
- **`patch`:** a file whose format can't read it answers that format's
  errors, with their codes and lines, for `.dlg` and `.map` too.
- **Starting a game:** when a session doesn't start, the shared start
  path asks the game's own `check`. If it finds errors, the answer has
  the first one's code, file and line, and says how many there are.
- A `Behaviour:` line for each changed code.

**Out (do not do):**
- Changing the error types of `BasicGame` or `GameTools`: it breaks the
  games that use them, and `GameTools::check` already returns the typed
  errors (4589 does it).
- Loaders' own messages: 2247.
- The compiler's errors: 3415.

- **Either order with 1123:** if 1123 is done, its formats are kinds of
  `import` like the rest, and the limit names only what is still
  missing; if not, nothing to do (1123 takes its name out of the limit).
- **Either order with 1124:** the same: if 1124 is done, the limit
  leaves its formats out; if not, nothing to do (1124 does that).
- **Either order with 4589:** if 4589 is done, the start path reads the
  code, file and line from `ToolError::Content` and doesn't run `check`
  for them; if not, it asks `check` as above, and 4589 changes that.

**Estimated size:** about 850 lines (code 350, tests 400, docs 100).

## Implementation steps

1. The input reader and its table test.
2. The likely kind: a kind whose file name rule matches beats one that
   only claims the extension, then the one that read furthest.
3. `patch` over the same choice.
4. The start path: `run`, `clip`, `verify` and the MCP host start a
   session each in its own way today. Find every caller of `code_of` on a
   session's error.

## Acceptance criteria

- [ ] Guard: a table test sends each tool of `tools/list` one wrongly
  typed value for each of its fields, and every answer names the field.
- [ ] The palette above, kept as a fixture, answers its colour error
  first, named as the palette's, and lists no error twice.
- [ ] `patch` on the broken `.dlg` names line 19, not RON.
- [ ] Guard: a game with one broken file gives the same code, file and
  line from `check`, `run`, `scene`, `clip` and MCP `start`.
- [ ] A game that fails to start with sound files still answers
  `SH3002`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader on a wrong type, an unknown field, a missing field
  and a nested step; the likely kind on each standard kind's fixture.
- Integration: the two guards.

## Completion notes

*(Filled in by the session that completes the ticket.)*
