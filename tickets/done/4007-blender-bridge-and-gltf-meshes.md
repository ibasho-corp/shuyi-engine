---
id: "4007"
title: "Blender as the outside modelling tool: `shuyi blender run` runs a game's own scripts in headless Blender, and checks that its glTF output is glTF 2.0"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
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

- [x] With a fake Blender, `shuyi blender run` passes the script, the seed and the output folder, and reports its errors.
- [x] An output the script promised and did not write is reported with a problem code.
- [x] No file in the engine imports `bpy` (a check in `cargo xtask` gates).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Integration tests with a fake Blender; a loader test on a checked-in glTF.

## Completion notes

What was done:

- `shuyi blender run <script.py> [--out <dir>] [--seed <n>]`, the contract
  op `blender` and its MCP tool (`crates/cli/src/contract/blender.rs`,
  ADR-0227). Blender comes from `shuyi.ron`'s new `blender:`, then
  `PATH`, then the usual install folders (Windows' `Blender Foundation`,
  newest first, and Steam's; macOS; Linux's `/snap/bin`, `/opt/blender`).
  It runs `--background --factory-startup --python-exit-code 1 --python
  <script> -- --out <dir> --seed <n>` with `PYTHONHASHSEED=0`. A script
  promises its files with `# shuyi-output: <file>`; they are removed
  before the run and answered with their size and SHA-256. Tracebacks (at
  the script's line) and error lines are problems, warning lines warnings.
- New problem codes: `SH1012` no-blender, `SH3024` blender-failed,
  `SH3025` missing-output, `SH3026` gltf-output, each with its page.
- `shuyi doctor` has an optional `blender` check, with its version.
- `cargo xtask check-bpy` (`crates/xtask/src/no_bpy.rs`), a fast gate
  (`no bpy`): no file git tracks or would add imports `bpy`.
- A fake Blender (a `.cmd` on Windows, a shell script elsewhere) in
  `crates/cli/tests/it/blender.rs`; the same file's real-Blender test runs
  `tests/fixtures/blender/triangle.py` (Python's standard library alone)
  twice with one seed and once with another. It passed locally on
  Blender 5.3. CI's new workflow `.github/workflows/blender.yml` installs
  Ubuntu's Blender and runs it with `SHUYI_REQUIRE_BLENDER=1`, so it
  can't skip there.
- Docs: `docs/contract.md` (the op, its annotations and group, doctor),
  the `shuyi-import-art` skill's *Models from Blender*, the book's
  *Models from Blender* in *Assets and formats*, the README's op list.

Deviations:

- 3102 is not done, so the check is the "if not" branch, plus a glTF 2.0
  read of each promised `.glb` (its header) and `.gltf` (its
  `asset.version`), `SH3026`: the ticket's "loader test on a checked-in
  glTF" reads `tests/fixtures/blender/triangle.gltf` through it. 3102's
  clause now says it replaces that check with a load as meshes.
- The MCP tool didn't fit under `TOOLS_LIST_BUDGET` (it only goes down):
  the listed output schemas now drop their top `description` (every
  answer's was "What an operation answers.") and the `type` beside a
  `const` (each answer's `op`), and `project`'s description is shorter.
- `doctor::Probe` gained `names_in` (a provided method, default none), to
  list the Windows install folder's versions.
- The CI job is a workflow of its own, run when the runner or its
  fixtures change, not a `ci.yml` job: it installs Blender, which no
  other job needs, and stays out of `tools/ci-jobs.ron`.
- CI's `check-context` failed on `main`'s own numbers: a new `grid`
  game's two `AGENTS.md` came to 7,893 bytes after the template's was
  cut, and its cap of 17,800 is more than 5 % above that. This PR lowers
  the cap to 8,300 in `tools/context-budget.ron`, as the check asks.
- The title says the glTF is checked for glTF 2.0, not that it loads as
  3102's meshes, which is 3102's.

Behaviour: shuyi-cli: `doctor` lists an optional `blender` check after `ssh-keygen` (never failing it)
Behaviour: shuyi-cli: the MCP `tools/list` output schemas have no top `description`, and no `type` beside a `const`; the `project` property's description is shorter
Behaviour: shuyi-cli: `shuyi.ron` reads a `blender:` (a path from the project's root)

No break: the contract keeps version 62 (`cargo xtask contract`: no break
of a client); `Op` is `#[non_exhaustive]`, and `Config` and the new types
too. Searched the game (`gh search code --repo
ibasho-corp/visions-of-shuyi` for `"ssh-keygen" doctor`, `outputSchema`
and `blender`): no hit.

Size: 2,175 counted lines, not split: the op, its codes, schemas, pages and
contract rows land together (the contract's tests tie each op to them),
the gate is ADR-0227's guarantee for the same change, and all of it was
finished and tested when the count passed 1,500.

Coordinated: 4006 (#986 lands first; 4007 merges main, puts Op::Blender after Op::Voice, keeps both doctor checks, appends its own versions.json line, and makes room under #986's lowered TOOLS_LIST_BUDGET without raising it)
Coordinated: 4002 (#987 and #988 each append a versions.json line and keep under TOOLS_LIST_BUDGET; the later regenerates the schemas; SH22nn and SH1012/SH3024–SH3026 don't collide)
Coordinated: 3364 (#985 lands first; 4007 re-quotes gates.rs's fast-set arrays in footprint.ron with "sound budget" and "no bpy" at its merge)
Coordinated: 3942 (footprint.ron: separate entries; the second keeps both and reruns `sound-parity give-up`)
Coordinated: 3980 (doctor.rs and gates.rs in separate hunks; run-gates' SKILL.md nears check-context's 8,000-byte cap: the PR that passes it moves prose to a reference file, no cap raise)
Coordinated: 3975 (#974 adds a required `Probe::files`: 4007's test `Machine` implements it at the merge; doctor's optional names and contract.md's doctor paragraph keep both)
Coordinated: 3974, 3799, 3502, 3991 (separate hunks in lib.rs, gates.rs and the run-gates table; the Blender job is its own workflow, not in ci.yml, so `ci-result`, `JOBS` and `tools/ci-jobs.ron` are untouched)

Follow-ups: none

Game: nothing to adopt, the game names no Blender script and no changed
doctor or MCP field.
