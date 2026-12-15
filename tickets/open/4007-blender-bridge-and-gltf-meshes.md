---
id: "4007"
title: "Blender as the outside modelling tool: `shuyi blender run` runs a game's own scripts in headless Blender, and its glTF output loads as 3102's meshes"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4007 — Blender as the outside modelling tool

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The Reddit run made its walls, robots and weapons with Blender Python
scripts: deterministic, scriptable, and the tool artists already use.
Nick, 2026-12-14: lean on Blender for now; modelling stays outside the
engine, as long as the engine reads what it makes
([decision](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

**Licenses (rule 7).** Blender is GPL. The engine never links it and
ships no script that imports `bpy`: the Blender Foundation treats a
script using Blender's Python API as covered by the GPL. So the engine
runs Blender as an outside program, and the scripts are the game's own
files, written by its developer or agent. The skill describes the API
in prose and short calls; it ships no `bpy` program. The ADR records
this and cites Blender's license page.

## Nick input

`None.`

## Scope

**In:**
- `shuyi blender run <script.py> [--out <dir>]`: finds Blender (PATH,
  the usual install folders, or `blender:` in `shuyi.ron`), runs it
  headless with a fixed seed and the factory settings, and reports its
  log lines as problems.
- `shuyi doctor` says whether Blender is found and its version.
- **Either order with 3102:** if 3102 is done, `shuyi blender run`
  checks that each glTF 2.0 output loads as its meshes; if not, it
  checks only that the files exist, and 3102 adds the load check.
- Two runs of the same script give the same files (a test with a fake
  Blender, and a CI job that runs the real one where installed).
- An ADR (Blender outside, GPL kept out) and a skill section.

**Out (do not do):**
- Shipping Blender or any `bpy` script. Maya or other tools.
- Sprite renders (4008).

**Estimated size:** about 900 lines (code 400, tests 250, docs 250).

## Implementation steps

1. Write the ADR (write-adr).
2. Write the runner in `crates/cli` with a fake Blender in tests.
3. Check the glTF output (through 3102 if it is done).
4. Add the doctor line, the MCP tool and the skill section.

## Acceptance criteria

- [ ] With a fake Blender, `shuyi blender run` passes the script, the seed and the output folder, and reports its errors.
- [ ] An output the script promised and did not write is reported with a problem code.
- [ ] No file in the engine imports `bpy` (a check in `cargo xtask` gates).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Integration tests with a fake Blender; a loader test on a checked-in glTF.

## Completion notes

*(Filled in by the session that completes the ticket.)*
