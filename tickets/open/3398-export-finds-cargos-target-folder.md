---
id: "3398"
title: "shuyi web and shuyi export package the program cargo just built, wherever cargo's configuration puts its target folder"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/web.rs", "crates/cli/src/export.rs"]
---

# 3398 — web and export package the program cargo just built

## Context

Found by the audit of 2026-12-22, four times over. `web::target_dir`
(`crates/cli/src/web.rs:233`) works out cargo's build folder by hand:
`CARGO_TARGET_DIR`, else `target` beside the manifest that `cargo
locate-project --workspace` prints. Cargo has two more ways to set it, and
`crates/cli/src` reads neither:

- `[build] target-dir` in a `.cargo/config.toml` (the game's, a parent
  folder's, or the one in the home folder);
- the variable `CARGO_BUILD_TARGET_DIR`.

With either set, cargo builds in one folder and the engine reads another:

- `ExportCx::build` runs cargo, then returns `artifact(triple)`
  (`crates/cli/src/export.rs:667-675`, `:777`), a path joined under the
  wrong folder. It never asks whether cargo wrote it. `web::run` does the
  same through `wasm_artifact_path` (`web.rs:222`, `:324`).
- **Nothing there:** the command fails on a missing file, after a whole
  compile.
- **An older build there** (the setting came later): that old program is
  packaged, and the answer says ok.
- The release path remap (`paths::remaps`) names the wrong folder too.

Checked: `cargo metadata --no-deps` in a throwaway package whose
configuration says `target-dir = "elsewhere"` answers that folder in
`target_directory`. The packaged old program was read from the code, not
run: step 1 reproduces it. How common such a setting is wasn't measured.

The right reader exists: `crates/xtask/src/crew.rs:244` takes
`target_directory` from `cargo metadata --no-deps`. The engine's own test
game sets `build.target-dir` (`crates/cli/src/export/tests/editions.rs:672`)
but builds its `ExportCx` by hand and stops at `prepare`, so no test sees
this. No earlier ticket fixed this class.

`ExportCx::of` already runs `cargo metadata --no-deps` (`export.rs:437`,
`:1263`) and drops the two fields that answer the question. Then it runs
`locate-project` twice (`:460`, `:461`), and a web export twice more
(`web.rs:277`, `:278`).

## Nick input

None.

## Scope

**In:**
- **One reader**, `crates/cli/src/workspace.rs`: `pub(crate) struct
  Workspace { root, target_dir }`, filled from `workspace_root` and
  `target_directory` of `cargo metadata --no-deps --format-version 1`.
- `ExportCx::of` fills `workspace` and `target_dir` from the metadata it
  already reads. The Playdate's build folder and the `shuyi-export` work
  folder follow, as both hang off `cx.target_dir`.
- A web export hands its `Workspace` to the web build, which doesn't ask
  again. `shuyi web` asks once.
- `web::target_dir`, `web::workspace_root` and `web::run` are public:
  they keep their names and signatures, over the new reader. No API
  breaks.
- **The fallback**, when cargo doesn't answer (a folder with no
  manifest): `CARGO_TARGET_DIR` from the root, else `root/target`, as
  today's test at `web.rs:1043-1047` expects.
- A `Behaviour:` line: an export and a web build read the target folder
  cargo's configuration names.

**Out (do not do):**
- `mcp/forward.rs`'s `workspace` (`:247`): it wants the root alone, of a
  folder that may not be a game.
- `shuyi worktrees` (`worktrees/seed.rs:232`, `trim.rs:326`) and
  `doctor`'s `target-compression` check (`contract/doctor.rs:425`). They
  look at a folder named `target/` on purpose, and package nothing.
- `target/shuyi` (`contract/bake.rs:60`): the engine's own folder in the
  project, which isn't cargo's.
- The full `cargo metadata` and `cargo tree` calls of `paths::outside`,
  `live_link` and `notices`: they answer other questions.
- Reading each artifact's path from cargo's JSON messages. It would also
  be right, but it takes cargo's output away from the person watching.

**Either order with 3546:** if 3546 is done, `Workspace` replaces its
`shuyi_cli::tools::workspace_manifest`, and its callers move here; if
not, 3546 adds no `workspace_manifest` and uses `Workspace`.

## Implementation steps

1. Reproduce it: in a scratch game from `shuyi new`, run `cargo shuyi
   web`. Set `[build] target-dir` in its `.cargo/config.toml`, change a
   text in the game, and run it again. Write in the completion notes
   which program `web.dist` holds.
2. Add `workspace.rs`:
   - `Workspace::read(root: &Path) -> Workspace`, which falls back;
   - under it a private function that takes the `Command`, so a test can
     add or remove variables without touching its own process's;
   - a parser of the JSON alone, shared with step 3.
3. `export.rs`: add `workspace_root` and `target_directory` to the private
   `Metadata` struct (`:379`). Make the private `metadata` function answer
   a small struct in place of its tuple (its four callers: `ExportCx::of`,
   `package_and_program`, `version_of` and `disclosure::build_inputs`),
   and fill `workspace` and `target_dir` from it.
4. `web.rs`: split `run` into the public function, which reads the
   `Workspace`, and a `pub(crate)` one that takes it. `export/web.rs:100`
   calls the second with `cx.workspace` and `cx.target_dir`. Delete
   `target_dir_of`, and move its fallback cases to `workspace.rs`.
5. Add the guard test, then the docs: `docs/targets/desktop.md` or the
   book's export chapter, whichever names where a build goes, and the
   doc comments that say `CARGO_TARGET_DIR` else `target`.

## Acceptance criteria

- [ ] In a scratch package whose `.cargo/config.toml` says `target-dir =
      "elsewhere"`, with a decoy program in `target/`, `Workspace::read`,
      `web::target_dir` and `ExportCx::of(…).artifact(…)` all name
      `elsewhere`.
- [ ] The same with `CARGO_BUILD_TARGET_DIR`. `CARGO_TARGET_DIR` wins over
      both, and a relative one is taken from the project's root.
- [ ] A folder with no manifest still answers `root/target`.
- [ ] `export windows` runs no `cargo locate-project`, and a web export
      none either (read from the code: by `rg`, `locate-project` is in
      `mcp/forward.rs` alone).
- [ ] **Guard:** a test reads `crates/cli/src`, tests aside, and fails on
      `CARGO_TARGET_DIR` or `"locate-project"` outside `workspace.rs` and
      `mcp/forward.rs`.
- [ ] `cargo xtask api` finds no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the JSON parser; the fallback with the variable set, empty,
  relative and absent (today's cases in `web.rs:1010-1030`).
- Integration: the scratch package above. It runs `cargo metadata
  --no-deps` only, so it builds nothing and needs no network.
- The guard's scan.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
