---
id: "3981"
title: "Tests that read a built program map it instead of reading it into memory"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3981 — Tests map a built program instead of reading it

## Context

Found by the session-memory survey of 2026-12-14 (see 3978's Context).

`crates/cli/src/contract/crash/symbols/tests.rs` reads the test program
itself with `fs::read(std::env::current_exe())` (`read`, line 23, called
by `offset_of` and the symbol-table test). The `shuyi-cli` library's
test program is about 182 MB, because it keeps its DWARF (ticket 2520).
Each of the tests that call `read` holds its own copy, and nextest or
the test harness runs them at once:

- MEASURED: the `contract::crash::` tests peak at 578 MB together,
  against 175–206 MB for one of them alone.
- The `shuyi-cli` library's test process peaks at 325–746 MB overall,
  so this is about half of it, in every local and CI run.

`Symbols::open` already maps the file (`addr2line`'s loader), and
`memmap2` is already in `Cargo.lock` through it. A map costs almost no
private memory: the pages are the file's.

## Nick input

None.

## Scope

**In:**
- `symbols/tests.rs`: `read` maps the file (`memmap2::Mmap`) and
  returns the map, and `object::File::parse` reads it. `memmap2` joins
  `shuyi-cli`'s `[dev-dependencies]` at the version the lock file has
  (MIT OR Apache-2.0; check with `cargo deny check licenses`).
- `crates/cli/tests/it/binary.rs:789` and `:869` read the built
  `shuyi.exe` (`fs::read(env!("CARGO_BIN_EXE_shuyi"))`, about 100 MB):
  map it the same way.
- Any other test or test helper in the workspace that reads a whole
  built program or test program into memory: `grep -rni
  "fs::read(.*\(current_exe\|CARGO_BIN_EXE\|exe\|program\|binary\)" crates --include=*.rs`,
  checking each hit that is in test code. Change each one the same way.
- The guard: a test in `crates/xtask` over the test-only files and
  modules. Per file, it collects:
  - **program functions**: a `fn` whose body calls `current_exe()` or
    names `env!("CARGO_BIN_EXE_…")` and returns it (`this_program`);
  - **reader functions**: a `fn` that passes one of its parameters to
    `fs::read` (`read`).

  It fails, naming the file and line, on `fs::read` or a call of a
  reader function whose argument is `current_exe()`, an
  `env!("CARGO_BIN_EXE_…")`, a call of a program function, or a
  variable bound to one of those. Its fixtures include today's
  `symbols/tests.rs` chain (`read(&this_program())`) and `binary.rs`'s
  direct `fs::read(env!("CARGO_BIN_EXE_shuyi"))`, both refused, and a
  `fs::read` of a data file, which passes.

**Out (do not do):**
- Production code: `Symbols::open` already maps.
- A `static` copy shared by the tests: it would keep 182 MB alive for
  the whole run.

## Implementation steps

1. `symbols/tests.rs`: map instead of read.
2. `binary.rs:789` and `:869`, the grep, and the same change for each
   hit in test code.
3. The xtask guard and its fixture test.
4. Measure the `shuyi-cli` library test process's peak before and
   after (`cargo nextest run -p shuyi-cli --lib contract::crash`), and
   write both in the notes.

## Acceptance criteria

- [ ] No test-only code in the workspace reads a built program or the
      test program with `fs::read`, directly or through a helper: the
      guard passes on the repository and fails on each fixture of
      *Scope*.
- [ ] The crash tests pass, and the peak before and after is in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard over a fixture.
- The existing crash tests, unchanged in what they assert.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
