# ADR-0227: Blender runs outside the engine, its scripts are the game's, and no engine file imports `bpy`

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 4007, 3102, 4008
- **Extends:** ADR-0002 §8 (an outside program under a copyleft license, run by the tools and never linked or shipped); ADR-0005 (an outside modelling tool reached through the contract)
- **Governs:** `crates/cli/src/contract/blender.rs`, `crates/cli/src/contract/blender/`, `crates/xtask/src/no_bpy.rs`, `skills/shuyi-import-art/`

## Context

Nick's decision of 2026-12-14 (D-2026-12-14.10) makes Blender the
outside modelling tool: games' walls, robots and props are made by
Blender Python scripts, deterministic and scriptable, and the engine
reads what they write (glTF 2.0, ticket 3102). Sprites rendered from
models (4008) run on the same runner.

Blender is under the GNU GPL (version 3 or later, as its license page
says: <https://www.blender.org/about/license/>). The Blender Foundation
holds that a Python script calling Blender's API (`bpy`) is a work based
on Blender, and so under the GPL too (the same page, on add-ons and
scripts). The engine is MIT OR Apache-2.0 and ships nothing under a
copyleft license (ADR-0002 §8, `AGENTS.md` rule 7). The files Blender
writes (a `.glb`, a `.png`) are the user's output, not Blender's code:
the page says so of the art it makes.

A run must be repeatable: the same script gives the same files, on a
developer's machine and in CI, or a game can't keep its models' sources
as the truth (ADR-0007 §1).

## Decision

1. **Blender is an outside program.** `shuyi blender run <script.py>`
   (the contract's op `blender`, `crates/cli/src/contract/blender.rs`)
   starts Blender as a separate process and reads its exit code, its
   log and the files it wrote. No engine crate links Blender, embeds
   its Python, or ships it; nothing a game builds needs it.
2. **One way to run it.** It finds the program in `shuyi.ron`'s
   `blender:` (from the project's root), then as `blender` on `PATH`,
   then in the usual install folders (Windows' `Program Files\Blender
   Foundation\Blender <version>`, the newest first, and Steam's; macOS'
   `/Applications/Blender.app`; Linux's `/snap/bin` and `/opt/blender`).
   It runs `blender --background --factory-startup --python-exit-code 1
   --python <script> -- --out <dir> --seed <n>`, with `PYTHONHASHSEED=0`:
   no user preferences or add-ons, no window, a fixed seed (0 unless
   `--seed`), and a Python exception as a failed exit. `--out` is the
   script's folder unless given. Not finding Blender is the setup code
   `SH1012`; a failed exit is `SH3024`, with each traceback and error
   line of the log as a problem (the traceback's line in the script),
   and its warning lines as warnings.
3. **A script promises its outputs.** Each line `# shuyi-output:
   <file>` names a file under `--out` that the script writes. The run
   removes those files first, so a stale one from an earlier run never
   passes, and answers `SH3025` for each it didn't write. The answer
   lists each output's size and SHA-256, so two runs are compared by
   their hashes.
4. **The engine reads what it makes.** Until 3102 loads meshes from
   glTF, a promised `.gltf` or `.glb` is checked for glTF 2.0 only (a
   `.gltf`'s `asset.version`, a `.glb`'s 12-byte header with its
   length), `SH3026` when it isn't, and the answer's limits say so.
   3102 replaces that check with a load as its meshes, under the same
   code.
5. **No engine file imports `bpy`.** The scripts are the game's own
   files, written by its developer or agent, under the license the game
   picks for them. The engine's skill (`shuyi-import-art`) describes
   Blender's API in prose and single calls, never a program.
   `cargo xtask check-bpy` (`crates/xtask/src/no_bpy.rs`, a fast gate)
   fails any tracked file with a line that imports it (`import bpy`,
   `from bpy …`, `__import__("bpy")`, `importlib.import_module("bpy")`).
   The test that runs the real Blender (CI's `blender` job, which
   installs it) runs a fixture of Python's standard library alone, which
   writes a glTF by hand: it checks the runner and Blender's determinism
   without a line of Blender's API.
6. **`shuyi doctor`** reports Blender as an optional check, with its
   version (`blender --version`'s first line): only `blender run` needs
   it.

## Consequences

- A game's models are scripts in its repository, made again by one
  command, and checked in CI where Blender is installed.
- The engine's license stays clean: what it ships is MIT OR Apache-2.0,
  and the gate keeps a `bpy` program out of it, including the skill
  pack and the templates.
- The engine can't show a complete modelling script, only describe one:
  a game's agent writes its own from the skill's calls.
- Blender's own output can still differ between its versions (its glTF
  exporter writes its version in `asset.generator`): a game pins its
  Blender in `shuyi.ron` to keep the bytes.
- The fake Blender of the tests checks the runner on every machine; the
  real one runs only in the CI job, which installs it.

## Alternatives considered

- **Link Blender as a library (`bpy` as a Python module) or embed its
  Python** — would make the engine's tools a work based on Blender,
  under the GPL.
- **Ship example scripts in the skill pack or the templates** — each
  imports `bpy`, so each would be GPL: the pack is part of what a game
  copies.
- **The outputs named on the command line (`--expect`)** — a promise
  kept apart from the script that keeps it drifts; a line in the script
  travels with it.
- **Check every file the run writes, without promises** — the run
  can't tell a file it wrote from one left over, and a missing model
  would pass.
- **A real Blender in every test** — most machines and CI runners don't
  have it; a fake checks the runner everywhere, and one job checks the
  real one.
