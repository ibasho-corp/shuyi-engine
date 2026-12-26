---
id: "4591"
title: "Two agents in one checkout: a second export waits for the first instead of deleting its files, and start says when it waits for another build"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/web.rs", "crates/cli/src/contract/export.rs", "crates/cli/src/mcp/child.rs", "crates/cli/src/worktrees/trim.rs"]
---

# 4591 — Two agents in one checkout

## Context

Found by the audit of 2026-12-22. Read in the code, not reproduced: step 1
reproduces it. Agents in worktrees of their own don't meet this.

**1. Two exports of one game share fixed paths, and nothing locks them.**
Cargo's lock covers only the compile.

- *The web's staging folder.* `package` (`crates/cli/src/web.rs:344`) always
  uses `<web.dist>.staging`, and removes it first when it exists. Agent A runs
  `export web --release` and is in `wasm-opt`, working in that folder. Agent
  B runs `verify --complete`, whose web check is a debug `export web` with
  its own `out` and the same `web.dist`
  (`crates/cli/src/contract/verify/ship.rs:703`). Debug and release are
  different cargo profiles, so B needn't wait for A. B deletes A's folder. A
  fails with `wasm-opt failed, and a release export needs it` (`web.rs:511`),
  which blames the wrong thing.
- *A silent one.* If B publishes between A's publish and A's packing, A's
  release package holds B's debug build.
- *The pack.* A packed export bakes to `<out>/<package>.pack`, compiles, then
  renames it (`crates/cli/src/export.rs:550`, `:618-621`). Of two exports
  with one `out`, the second fails with `move the pack …` after a whole
  build.
- *Editions.* `artifact()` (`export.rs:667`) has no edition in its path. Two
  editions with one `bin`, both built already, can copy each other's program.

4809 tells debug from release names and 4086 proves whose folder is emptied.
Neither covers two at once. `tickets/done` has no earlier fix of this class.

**2. A `start` that waits for another build looks like a hang.** The host
starts as `cargo run --quiet` with JSON messages
(`crates/cli/src/mcp/child.rs:257`). While another cargo holds the build
folder's lock no message comes, and `--quiet` hides cargo's own line about
it. The task says `building: starting cargo` for minutes (`:323`), and
`build_seconds` then counts the wait as building (`:353`).

## Nick input

None.

## Scope

**In:**
- **One export at a time in a build folder.** `crates/cli/src/export/hold.rs`:
  `Hold::take` opens `<target folder>/shuyi-export.lock` and tries
  `File::try_lock` (std; `worktrees/seed.rs:606` uses it). When it is held,
  it reports the step `export: waiting for another export of this game`
  (`crate::progress`) and blocks on `lock()`. The system frees it when a
  process dies, so none goes stale.
- **Where it is taken, once:**
  - in `contract::export::export`, before `ExportCx::of` makes the folder;
    held to the report's last write, and let go before `--run` starts the
    game;
  - in `web::run`, which keeps its name and signature and becomes the hold
    around an inner `pub(crate)` function. `export/web.rs:100` calls the
    inner one: it is held already. A loop that calls `web::run` for each
    build then holds it a build at a time.
- `bake` takes none: an export's `--content` bake is a child process and
  would wait for its own parent.
- **`start` says it waits.** `locked` and `is_locked` move from
  `worktrees/trim.rs:456-476` to a module both use. Before it spawns cargo,
  `Cargo::launch` tries the locks of the build folder. When one is held, the
  first step is `waiting: another cargo build is running in this checkout`,
  kept until cargo's first JSON message. `build_seconds` counts from that
  message, and `start` answers an optional `waited_seconds`.
- The build folder is looked up once for a server's life, not for each
  launch.
- **What it can't see**, said in the docs of `waited_seconds`: a wait for
  cargo's package cache; a build that takes the lock just after the look; and
  on a cold build the first unit's compile is counted as waiting.

**Out (do not do):**
- A folder for each export: `dist/web` is served while it is replaced (3080).
- An edition in the artifact's path.
- Builds that a person runs beside `shuyi`: cargo locks those.
- Two exports with different target folders and one `web.dist`.

## Implementation steps

1. The failing test first: `package` with a fake `WasmOpt` that starts a
   second `package` over the same `web.dist` while the first is inside
   `optimize`. Today the first fails.
2. `Hold`, with a test that a second handle waits and reports its step, and
   that dropping the first lets it go.
3. Take it in the two places. Check by reading that no path takes it twice:
   `verify` calls `export`, `export` calls the inner web build.
4. The shared lock reader, `Watched`'s first step and `Built`'s time.
5. The `session.start` schema and its `versions.json` line, and
   `docs/contract.md`'s *Progress*.

## Acceptance criteria

- [ ] Two web builds at once, through `web::run`'s hold with the fake
      `WasmOpt`: both finish, and each result holds its own program's bytes.
- [ ] `export web`, `export windows` and `verify --complete` each end with the
      lock free, and none waits for itself (a test with a deadline).
- [ ] While the lock is held by another handle, an export's status says it is
      waiting.
- [ ] A build folder whose `.cargo-lock` is held gives the waiting step; one
      artifact message later it is `building: 1 units done`.
- [ ] `build_seconds` leaves the wait out, and `waited_seconds` is absent when
      there was none.
- [ ] **Guard:** a test reads `crates/cli/src`, tests aside, and fails on a
      call of the inner web build outside `web.rs` and `export/web.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the hold; the lock reader (today's tests in `trim/tests.rs:384` move
  with it); `Watched` with and without a wait.
- Integration: the two builds at once.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
