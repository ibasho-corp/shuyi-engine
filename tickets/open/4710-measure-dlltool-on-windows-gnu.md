---
id: "4710"
title: "Measure what dlltool costs a new game's first build on Windows GNU, and use a faster one if it is worth a package"
type: research
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4710 — Measure what dlltool costs a new game's first build on Windows GNU

## Context

From the audit of 2026-12-22. On Windows GNU the slowest unit of a cold
`shuyi` build is `windows-sys` 0.61.2: 129 s, 124 s of it in what cargo
calls codegen, on a machine at 100 % CPU (so read it as a share: 6 % of
the build's 1,952 unit-seconds). The crate is almost only declarations.

The likely cause, read and not yet proven: `windows-link` 0.2.1 declares
every function as `raw-dylib`, and for that rustc on windows-gnu runs an
outside program, `dlltool`, once per DLL. GNU's dlltool starts `as.exe`
twice each time. Counted in the main checkout's libraries: about 39 DLLs
for `windows-sys` 0.61 and about 82 for `windows` 0.62, which every game
with a window builds, for sound and controllers. One call took 2.3 s at
best and 4.4 s in the median with GNU's tool, and 1.5 s and 2.4 s with
LLVM's, 14 runs each under that load. 124 s over 39 DLLs is 3.2 s each,
which fits.

What it doesn't show:

- Nobody timed rustc itself with another tool.
- In that build no other unit waited for `windows-sys`'s codegen, so a
  faster one frees a processor and shortens the build little. The case
  that may matter is `windows` in a new game, at the end of its build.
- CI's `windows-latest` builds with MSVC, where no dlltool runs. The 45 s
  that `windows` takes there has another cause.
- Seeded worktrees never build these crates.

Three tools could do it: the pinned toolchain's own
(`lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained/dlltool.exe`),
MSYS2's `C:/msys64/mingw64/bin/dlltool.exe`, both installed, and LLVM's
`llvm-dlltool`, which isn't. `rustc -C help` on 1.100 lists
`-C dlltool=<path>`, used only on windows-gnu.

No ticket, ADR or configuration named dlltool before this one.

## Nick input

None.

## Scope

**In:**
- The measurement, and its stop: the ticket ends with its numbers when a
  new game's first build isn't at least 10 % shorter in wall time.
- If it is, with one of the two tools already installed: the flag beside
  lld's, in the engine's `.cargo/config.toml`, the template's and the
  tutorial steps', in the form those files have on the day.
- If only LLVM's tool is that much faster: the same, and `shuyi doctor`'s
  check and install line (`lld_check`,
  `crates/cli/src/contract/doctor.rs:612`), the run-gates skill's
  `reference/setup.md`, the quick start and `cargo xtask check-lld`
  cover the second program as they cover `ld.lld.exe`.

**Out (do not do):**
- The optimization level of `windows` and `windows-sys` (3384 does it).
- The MSVC host, and CI.
- `shuyi export`: it keeps only link arguments
  (`crates/cli/src/export/paths.rs`), so a release uses the default tool.
  Slower, but right.

## Implementation steps

1. On a quiet machine, find which dlltool rustc runs by default: put a
   small program that logs its arguments and calls the real one first on
   `PATH`, or watch the processes.
2. Prove the cause. In an empty target folder, build `windows-sys` and
   `windows` alone (a scratch crate with the features the game's lock
   turns on) with `--timings`, three times each: the default; each of the
   three tools with `-C dlltool`. If the tools' total is under a tenth of
   the crates' time, stop.
3. The whole thing: `shuyi new grid`, then its first `cargo build`, clean,
   three times with the default and with the best tool. Wall time and
   `--timings`.
4. Prove that the result works before writing any file: link the game with
   lld and that tool's import libraries, open its window, play a sound,
   run the workspace's tests. rustc's source says GNU ld can't read LLVM's
   import libraries, so with LLVM's tool the two flags go in and out
   together, and the template's comment on going back to GNU ld must name
   both.
5. Ship it or close the ticket. Write the numbers in
   `docs/research/` only if they are worth keeping; else in the notes.

## Acceptance criteria

- [ ] The notes have the table of steps 2 and 3: tool, crate or game,
      three times each, the machine and its load.
- [ ] The verdict follows the 10 % rule on the new game's wall time.
- [ ] If shipped: a new game builds, links, opens its window and plays a
      sound on Windows GNU with the flag; a machine without the program
      gets `doctor`'s line naming the fix, not a rustc error alone.
- [ ] If shipped: the notes say that each Windows GNU target folder builds
      once from cold.
- [ ] **Guard:** if shipped, `check-lld` fails a configuration that has
      one of the two flags without the other, when they depend on each
      other.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Only if shipped: `check-lld`'s and `doctor`'s unit tests for the new
  flag, and CI's `templates` job.

## Completion notes

*(Filled in by the session that completes the ticket.)*
