---
id: "4007"
title: "Blender as the outside modelling tool: `shuyi blender run` runs a game's own scripts in headless Blender, and its glTF output loads as 3102's meshes"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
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

## Open questions

- Q1 [fact] Is 3102 done, so the run checks that each glTF loads as its meshes? | default: no | settled by doc: 3102 (open, `blocked_by` 2201 and 3101)
- Q2 [product] May the engine run Blender, which is GPL? | default: yes, as an outside program, never linked, with no `bpy` script shipped | settled by doc: D-2026-12-14.10
- Q3 [technical] How does a script promise its outputs? | default: a line `# shuyi-output: <file>` in the script, the file under `--out` | settled by agent: Scope, ADR-0227 §3
- Q4 [technical] What does the check do before 3102? | default: each promised file exists, and a `.gltf` or `.glb` says glTF 2.0 (its `asset.version`, the GLB header), so the checked-in glTF's test reads something | settled by agent: Scope, ADR-0227 §4
- Q5 [technical] How does a CI job run the real Blender while no file imports `bpy`? | default: a fixture script of Python's standard library alone, which writes a glTF by hand, run in Blender's Python; the job installs Blender and sets `SHUYI_REQUIRE_BLENDER` | settled by agent: Scope, ADR-0227 §5
- Q6 [technical] The default `--out`, the seed, and how they reach the script | default: the script's folder; seed 0 unless `--seed`; after `--` as `--out <dir> --seed <n>`, with `PYTHONHASHSEED=0` | settled by agent: Scope, ADR-0227 §2

## Scope

**In:**
- `shuyi blender run <script.py> [--out <dir>] [--seed <n>]`: finds
  Blender (`blender:` in `shuyi.ron`, then PATH, then the usual install
  folders), runs it headless (`--background --factory-startup`) with a
  fixed seed (0 unless `--seed`; the script reads `--out <dir> --seed
  <n>` after `--`, and `PYTHONHASHSEED` is 0), and reports its log's
  errors and tracebacks as problems and its warnings as warnings. The
  script promises each output with a line `# shuyi-output: <file>`
  (under `--out`, which is the script's folder unless given); a promised
  file is removed before the run, so a stale one never passes.
- `shuyi doctor` says whether Blender is found and its version (an
  optional check).
- **Either order with 3102:** 3102 is not done, so `shuyi blender run`
  checks that each promised file exists, and that a `.gltf` or `.glb`
  says glTF 2.0; 3102 adds the load check.
- Two runs of the same script give the same files (a test with a fake
  Blender, and a CI job that runs the real one: a script of Python's
  standard library alone, so no file imports `bpy`).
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

## Progress

- Orient: done; branch `t4007-blender-bridge`, ADR-0227 reserved, peers told. Next: the ADR.
- ADR-0227 written. Runner (`contract/blender.rs`, op `blender`, codes SH1012, SH3024–SH3026), doctor line, MCP tool (room made under `TOOLS_LIST_BUDGET`), `check-bpy` fast gate, CI job `blender.yml`, contract doc, skill and book sections: done; lib tests pass, the real Blender 5.3 run passes locally. Next: integration tests, 3102's clause, fast gates, archive.

## Completion notes

*(Filled in by the session that completes the ticket.)*
