---
id: "4712"
title: "The guards that scan test sources read the repository once and miss no test module"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4712 — The guards that scan test sources read the repository once and miss no test module

## Context

Rule 14 of `AGENTS.md` asks each fix for a guard, and several guards are tests
that read the engine's own sources. The audit of 2026-12-22 found them slow,
and not agreeing on what a test is.

**Slow.** `no_test_writes_a_program_in_its_own_process` (3931,
`crates/cli/src/test_exe_guard.rs`) took 5.5 s and
`no_test_drops_a_listener_to_find_a_free_port` (4237, `test_port_guard.rs`)
6.4 s in the Linux test leg of 2026-12-22 (nextest's times). They also run in
every local `cargo test -p shuyi-cli`. Read in the code:

- each walks `crates/`, `examples/`, `templates/` and `fuzz/` and reads every
  `.rs` file itself, about 1,300 in `crates/` alone;
- `is_test_file` (`test_exe_guard.rs:91`) works out the tidy path of every
  known test module again for every file. About 750 module paths against
  about 800 files is 600,000 paths built, in each of the two tests;
- both join four lines into a new `String` at every line of test code, though
  about 40 files hold any of the words they look for.

**The rules differ.**

- `crates/xtask/src/heap_counts.rs` (3929) knows a test file by its name or
  folder only. A module declared `#[cfg(test)] mod x;` in its parent has
  neither, so `crates/ui/src/frame/onebit/speed_tests/timing.rs` and
  `crates/cli/src/contract/fake.rs` are never read. A count of the whole
  process's heap written there would pass. `test_exe_guard::test_modules`
  solved this later, in another crate.
- `test_lines` takes everything after a file's first `#[cfg(test)]` as test
  code. In `crates/cli/src/contract.rs` that is line 69, `#[cfg(test)]
  pub(crate) mod fake;`: the rest of the file is no test.
- `contract/codes/tests.rs:18` makes the opposite mistake in the same place:
  it reads the file up to line 69 only, so a problem code used just below it
  would be reported as unused.

Nothing trips on these today.

**One guard reads nothing.** `crates/app/tests/log_lines.rs` (139 lines, a
test program of its own) guards 3311: macroquad's macros printed a literal
`{e}` on the web. Since 3041 every line goes through the `log` crate, which
fills `{e}` in, and each call starts with `target:`, which makes the scan
skip it. What can still go wrong is a direct `miniquad::error!`: it goes
round the log file, the filter and the crash report's lines. The scan passes
one that has its argument after the string.

4025 and 4087 each plan one more such scan.

## Nick input

None.

## Scope

**In:**
- One reader, `crates/cli/src/test_sources.rs`: std only, no module of its
  own, so xtask can include it with `#[path]` as it does `test_exe.rs`.
- The two guards of `shuyi-cli` as two rules of one test. `heap_counts` and
  the codes' gate take what is test code from the reader.
- `log_lines.rs` replaced by a clippy rule.

**Out (do not do):**
- `cargo xtask check-no-std` (a shipped command), `crates/core/tests/schemas.rs`
  (it runs on wasm32), and the plain text searches in `crates/app`
  (`render/target.rs`, `capture/tests.rs`, `lib.rs`).
- `pr_base`'s and `ci_reuse`'s guards: their rules count braces.
- The scans 4025 and 4087 add: each adds its own, as a rule here if this is
  done first.
- A real Rust parser.

## Implementation steps

1. The cheapest cut first: tidy the module paths once into a
   `HashSet<PathBuf>`, and look a file's ancestors up in it. Time both tests
   before and after (`cargo nextest run -p shuyi-cli --lib guard`, median of
   3), and write it down.
2. `test_sources.rs`: `Sources::read(root, dirs)`, which walks as `rust_files`
   does (skips `target` and hidden folders, fails on what it can't read) and
   finds the declared test modules once. Each file gives `tests()` and
   `code()`, its numbered lines that are and aren't test code.
3. What is test code: a test file or a declared module, whole. Else, from an
   item under `#[cfg(test)]` or `#[cfg(all(test` to the end of the file,
   unless that item ends in `;` on its own line (`mod fake;`, a `use`): then
   it is that item alone.
4. `struct Rule { needles, left_out, find, advice }`: one test reads the
   files once and runs each rule over the files whose raw text holds one of
   its needles (`from_mode(`, `set_mode(`, `.mode(`, `CARGO_BIN_EXE_`;
   `TcpListener::bind(`). It reports every problem, grouped by rule, with
   today's two messages. Keep the "wasn't read" checks and both readers' unit
   tests.
5. `heap_counts.rs` includes the reader and drops its walk and
   `is_test_file`. `codes/tests.rs`'s `without_tests` becomes `code()`. A
   real find of either is fixed here.
6. `clippy.toml`: `disallowed-macros` for `miniquad::log`, `error`, `warn`,
   `info`, `debug` and `trace`, the reason naming the log sink and
   `log::…!(target: …)`. One `#[expect(clippy::disallowed_macros, reason =
   …)]` on `to_console` (`crates/app/src/log_sink.rs:355`), and one on `say`
   in `examples/sound_probe.rs` through `cfg_attr(target_arch = "wasm32", …)`.
   Delete `crates/app/tests/log_lines.rs`. CI lints `shuyi-app` for wasm32
   already (`ci.yml:399`), without the probe's feature: lint that example
   once by hand.
7. A line in the `work-ticket` skill's §5 names the reader, for the next
   guard. `scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] The two rules together take under 2 s on CI's Linux leg, from 11.9 s
      (nextest's times in the notes).
- [ ] Each line the two guards' unit tests must catch holds one of its rule's
      needles (a test).
- [ ] Guard: a fixture tree with a `#[cfg(test)] mod x;` file, a mid-file
      `#[cfg(test)] mod y;` with code after it, an inline `mod tests {` and a
      CRLF file gives the right `tests()` and `code()`.
- [ ] `heap_counts` finds a whole-process count planted in a module declared
      under `#[cfg(test)]` (a test).
- [ ] The codes' gate finds a code used only after such a declaration (a
      test).
- [ ] `miniquad::warn!("{}", e)` put in `storage/mod.rs` fails clippy (the
      output in the notes; the old scan passed it).
- [ ] The notes count the lines removed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader on the fixture tree; the needles against each reader's
  cases; `heap_counts` and the codes' gate as above.
- The two rules over the repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
