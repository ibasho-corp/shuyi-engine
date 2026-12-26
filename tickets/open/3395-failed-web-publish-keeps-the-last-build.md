---
id: "3395"
title: "A web build that can't replace web.dist leaves the last build whole, and the tools' file moves wait out a short Windows hold"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/web.rs", "crates/cli/src/mcp/aside.rs", "crates/cli/src/contract/patch.rs", "crates/cli/src/contract/paths.rs"]
---

# 3395 — A web build that can't replace web.dist leaves the last one whole

## Context

Found by the audit of 2026-12-22, by two auditors. Read in the code, not
reproduced.

**The broken promise.** `crates/cli/src/web.rs:24-27` says "a failed build
leaves the last one as it was". That holds for a failure before `publish`
(the test `a_failed_build_leaves_the_last_one_as_it_was`, `web.rs:1552`),
and not for one inside it. `publish` (`web.rs:430-452`) removes each entry
of `web.dist`, then renames the staged files in, and returns at the first
error. `package` then removes the staging folder whatever happened
(`web.rs:372`). So one file that can't be removed or moved costs part of
the old build and all of the new one.

On Windows, a file that another program holds open without sharing delete
can't be removed. The quick start has the author serve `dist/web` with
Python's `http.server`, which opens each file it sends. The window is
short: a big `.wasm` must be on its way at that moment.

**One try each.** `mcp/aside.rs` has `retrying` (`:63`): it tries a step
again for two seconds while Windows answers 5 or 32, because a scan of a
new file holds it for some 30 ms. It is private to that file. The other
renames in `shuyi-cli`, each of a file written a moment before, try once:

| Where | What moves |
| ----- | ---------- |
| `web.rs:449` | the staged web build |
| `web.rs:725` | `wasm-opt`'s output over the binary |
| `export.rs:620` | the baked pack into the package |
| `export/playdate.rs:747`, `:930` | the Playdate's files and pack |
| `contract/patch.rs:686` | a patched data file over the old one |
| `contract/voice.rs:432` | a voice clip |
| `worktrees/seed.rs:455` | a seeded build folder |

No failure is recorded at these; the retry there is prevention. One is
also misreported: when `web.rs:725` is refused, `WasmOptRun::Failed`
makes a release export say `wasm-opt failed` (`web.rs:510`), though it
ran. 2564 (done) added the retry for the MCP server's own move only, so
the class stayed open.

3080 (done) made the staging folder and kept `web.dist` itself in place,
so that a server running in it goes on serving. That stays.

**From 4076 (done):** `run_wasm_opt` answers `WasmOptRun::Failed` with its
error, and an output that couldn't replace the binary already says `wasm-opt
ran but replacing the binary failed`, not `wasm-opt failed`. The retry of
that rename is still this ticket's.

## Nick input

None.

## Scope

**In:**
- **`publish` is all or nothing.** Move each entry of `web.dist` into a
  sibling `<name>.staging-old`, move the staged entries in, then remove
  the sibling. On an error, take the new entries out, move the old ones
  back, and return an error that names the file and says another program
  (a server, a browser) may hold it. If moving back fails too, leave the
  sibling and give its path.
- **A sibling left by a crash.** Before a build stages anything, each
  entry of `<name>.staging-old` that `web.dist` lacks is moved back, and
  the sibling is then removed. So a file whose only copy is there is
  never deleted.
- **One helper file**, `crates/cli/src/held.rs`: `retrying` with its
  constants, moved from `aside.rs`, and `replace(from, to)` over it. Every
  row of the table uses it, and `aside.rs` too.
- **`patch`:** its open-for-write probe (`patch.rs:678`) is where a hold
  is met first, so it waits too. The base's hash is read after the last
  wait and before the rename, as now, so a file that changed meanwhile is
  still refused.
- **The `wasm-opt` outcome:** a finished `wasm-opt` whose output can't be
  put in place is its own error, with the system's words.
- `contract/paths.rs`'s `REMOVES_FOLDERS` row for `web.rs` gets its new
  count and reason (ADR-0253).
- **Either order with 4801** (the Playdate's two moves copy when a rename
  can't cross drives): if 4801 is done, its `moved` moves to `held.rs` and
  its first try is `held::replace`; if not, nothing to do (4801 builds
  `moved` on `held::replace`). Its cache's rename uses `held::replace` too.
- **Either order with 4525** (`replace.rs`, new bytes over a file): if 4525
  is done, the rename in its `replace`, and the one `patch` keeps, are
  `held::replace`; if not, nothing to do (4525 uses it).
- **Either order with 3866** (the voice record and manifest written whole):
  if 3866 is done, its renames use `held::replace`; if not, nothing to do
  (3866 uses it).

**Out (do not do):**
- Tests' scratch folders (4087, 4025).
- `wasm-opt`'s own crash and the library it is given (4076, done).
- `cargo xtask`'s renames in the eval runner, which runs in CI on Linux,
  and `shuyi-app`'s saves and logs, which have their own fallbacks.
- `fresh` and `readied`, which remove a folder a run then fills again.
- Keeping the staged build after a failed publish: the next build makes
  it again.

## Implementation steps

1. Move `retrying` and its three scripted-answer tests to `held.rs`.
2. Split `publish` so that its moves go through a function argument, for a
   test to make the n-th one fail.
3. Write the move out, the move in, the way back and the recovery.
4. Use `held::replace` at the table's sites; then `patch`.
5. Correct the module doc of `web.rs`, and `crates/cli/web/README.md` or
   the quick start if they say what happens to a folder being served.

## Acceptance criteria

- [ ] **Guard:** for a last build of three entries and a new one of
      three, a test makes each move of `publish` fail in turn. After each,
      `web.dist` holds exactly the last build's files with their bytes.
- [ ] Windows only: a test holds one file of `web.dist` open without
      sharing delete (`OpenOptionsExt::share_mode`) past the bound. The
      build fails, the error names the file, and the last build is whole.
      Held for 50 ms, the build succeeds.
- [ ] A `<name>.staging-old` with one entry `web.dist` lacks is recovered
      by the next build, also when that build then fails.
- [ ] A successful build leaves no sibling folder.
- [ ] Windows only: `patch` on a file held for 50 ms succeeds; a file
      changed during the wait is refused as a stale base.
- [ ] **Guard:** a test over `crates/cli/src`, like the one of
      `REMOVES_FOLDERS`, finds `fs::rename` outside tests in `held.rs`
      alone.
- [ ] A release export whose optimized binary can't be moved in place
      doesn't say `wasm-opt failed`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the failing-move table, the recovery, `retrying`'s own tests, the
  rename scan, the `wasm-opt` outcome over `FakeWasmOpt`.
- Windows: the held files.

## Completion notes

*(Filled in by the session that completes the ticket.)*
