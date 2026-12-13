---
id: "3470"
title: "scene --query: a JSONPath (RFC 9535) query over the scene's data answers every match with its pointer, or their count"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3470 — Query the scene's data with JSONPath

## Context

`scene --path` (2581, done; ADR-0084 §5) answers one value by JSON
Pointer. "Which units have under 5 hit points?", "how many coins are
left?", "where are all the doors?" take the whole scene and the agent's
own filtering, or one call per value.

- **Unity-MCP's RQL** (`objects | where name starts-with "Tree" |
  count`) claims about 5x fewer prompt tokens and 2–3 calls a task
  against 30–37 with one tool per action.
- **Arcane's store** queries by path with combinators (`query(state,
  "enemies", {alive: true})`, `lt`/`gt`/`oneOf`, `*`).
- **Bevy's BRP** has `world_query` and find-by-name.

JSONPath is a standard (RFC 9535, 2024) agents already know, and every
match has a normalized path that maps to a JSON Pointer, so an answer
leads straight back to `--path` and to 3773's `patch`.

No new dependency: no JSONPath crate is in `Cargo.lock`, and the subset
below is small. Writing it here keeps `cargo deny` unchanged.

## Nick input

None.

## Scope

**In:**
- **`shuyi_cli::contract::query`** (`crates/cli/src/contract/query.rs`):
  parse and run a JSONPath query over a `serde_json::Value`:
  - `$`, `.name`, `['name']`, `[n]` (negative from the end), `[*]` and
    `.*`, `..name` and `..*`, slices `[a:b]`;
  - filters `[?…]` with `@`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`,
    `||`, `!`, parentheses, existence (`[?@.cursor]`), on integers,
    strings, booleans and `null`; a number with a fraction is refused
    (the scene's data holds no floats: the float ban, ADR-0032);
  - the functions `length()` and `count()` of RFC 9535 §2.4; `match()`,
    `search()` and `value()` are refused with a message (no regex
    engine is added);
  - a query of at most 256 characters; at most 1,000 matches answered
    (`dropped` counts the rest).
- **`scene --query <jsonpath>`** (CLI) and `query` on the session's
  `SceneInput` and the one-off `scene`'s input: answers `matches`, each
  `{pointer, value}` in document order (`pointer` the RFC 6901 form of
  the normalized path), and leaves the scene out, as `--path` does.
  `--count` (`count: true`) answers only `count`. A query that doesn't
  parse is `SH0001` with the column; one that matches nothing answers
  `matches: []`, ok.
- One of `path`, `query` and `shape` per call (else `SH0001`).
- **Either order with 3469:** if 3469 is done, a `Condition` may be
  `{"query": "…", "count": {"ge": 1}}` (its integer comparisons on the
  match count); if not, nothing to do (3469 is told so in its Out).
- Docs: `docs/contract.md` (*The scene's data*: `--query`, the subset,
  an example on Hello, Grid), the `shuyi-test` skill.

**Out (do not do):**
- Queries over anything but the scene's data (frame items: 3468's
  boxes; files: 3773).
- Writing through a query (3773 patches by pointer).
- Regex functions.

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. Read `crates/cli/src/contract/run.rs` (`SceneAsk`, `scene_answer`),
   `crates/cli/src/mcp.rs` (`SceneInput`), RFC 9535 §2 and its normalized
   paths (§2.7).
2. Write the parser and evaluator with unit tests, including the RFC's
   own examples that fall in the subset.
3. Wire `query` and `count`; schemas and `versions.json`.
4. Docs and skill. Gates.

## Acceptance criteria

- [ ] `scene --stage --seed 0 --query '$..x'` on Hello, Grid answers the
      x of the goal, the hero and the foe with pointers `/goal/x`,
      `/hero/x`, `/foe/x`, in document order.
- [ ] `--query '$.map.cells[?@ == 1]' --count` answers the number of
      wall cells, equal to a count in the test from `--path /map/cells`.
- [ ] Each match's `pointer`, given to `--path`, answers its `value`
      (a property test over random data).
- [ ] A query with `3.5` or `match()` is refused with a message naming
      it; an unparsable query gives its column.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each selector and filter operator; the RFC 9535 examples in the
  subset; negative indexes and slices; the caps.
- Property: pointer round trip (above).
- Integration: Hello, Grid in `examples/hello-grid/tests/it/contract.rs`.

## Completion notes
