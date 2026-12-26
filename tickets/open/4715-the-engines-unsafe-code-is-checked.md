---
id: "4715"
title: "The engine's unsafe code is checked: the Playdate release arm is compiled and linted, each block says why it holds, and Miri runs what it can"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4715 — The engine's unsafe code is checked

## Context

Four crates hold `unsafe` code: `shuyi-app`, `shuyi-sound-out`,
`shuyi-alloc-count` and `shuyi-playdate`. The audit of 2026-12-22 read the
allocators and the sound's ring and **found nothing unsound**. What it found
is that little would notice if that changed:

- **The Playdate code that ships is compiled by no CI step.** The module
  `crates/playdate/src/device/` exists only with `--cfg shuyi_playdate_sdk`.
  CI and `gates.rs` build it once, in debug (`ci.yml:1703`, `gates.rs:594`).
  `alloc_sdk.rs` has another arm for release: `static ALLOC: SdkAlloc` and
  `heap() -> None` (`:25-46`). Only a developer's own `shuyi export playdate`
  builds that. Clippy never reads the module at all.
- **Most of its blocks don't say why they hold.** The word `unsafe` stands on
  87 lines there, and few have a `// SAFETY:` comment. Clippy's
  `undocumented_unsafe_blocks` is on in `shuyi-sound-out` alone, as ADR-0021
  §6 asks of that crate. This ticket extends that rule to the other three.
- **Some web functions that take a pointer are declared safe.**
  `web_socket.rs` declares its own `unsafe fn`, each call with its reason.
  `storage/web.rs:29-48` (four of five), `pack_file.rs:48` and
  `sound-out/src/sys.rs:140` say `safe fn`, so safe code beside them could
  hand JavaScript any address to write to. Today's callers are right.
- **Nothing runs Miri**, Rust's checker for undefined behaviour. Two pieces
  can run under it as they are: the tagged heap counter, which every debug
  build of a game allocates through
  (`crates/alloc-count/src/counter/tagged.rs`), and the ring that hands boxes
  to the audio thread (`sys.rs:14-121`), whose memory orderings are tested
  only on the machines CI has. `SdkAlloc`'s pointer code can't yet: only its
  arithmetic (`heap.rs`) builds on a PC.

## Nick input

None.

## Scope

**In:**
- Clippy in release over `shuyi-playdate` with the device's `cfg`, in CI's
  `no-std` job and its gate in `gates.rs`.
- `undocumented_unsafe_blocks` for every crate, and the comments it asks for.
- The pointer-taking web functions as `unsafe fn`.
- A weekly Miri job over the counter, the ring and the Playdate allocator.

**Out (do not do):**
- A change in what any of this code does. A fault a check finds is fixed here
  if it is a few lines; else it is a ticket, with a `Security:` line if a
  player's data could reach it.
- Miri on Nick's machine, on macroquad, or on code that calls the system.
- The Playdate SDK in CI: its license gives no leave.
- A thread sanitizer.

**Estimated size:** about 600 lines (code 250, tests 200, workflows and docs
150), estimated.

**Split:** past 900 lines, split off steps 5 and 6 (Miri) into a new ticket.

## Implementation steps

1. The release arm first: `cargo clippy --release -p shuyi-playdate --target
   thumbv7em-none-eabihf --locked -- -D warnings` with `RUSTFLAGS=--cfg
   shuyi_playdate_sdk`, beside the debug build in both places. Fix what it
   finds. Note the step's seconds.
2. `undocumented_unsafe_blocks = "warn"` in `[workspace.lints.clippy]` and in
   the written-out copies of the three crates; sound-out's line leaves
   `lint_copy::ALLOWED` (`crates/xtask/src/lint_copy.rs:25`).
3. In `device/mod.rs`'s `extern` block, the functions that take and return no
   pointer become `safe fn` (`pd_millis`, `pd_elapsed`, `pd_crank_change`,
   `pd_crank_docked`, `pd_language`, `pd_set_refresh_rate`,
   `pd_mark_updated_rows`, `pd_fileplayer_any_underrun`), after reading in
   `shim/shim.c` that each is sound for any argument: their blocks go. Write
   the reason of each block left. "The SDK copies it" is a claim about the
   SDK: check it in `shim.c` or say what it rests on.
4. The web functions of the third bullet become `unsafe fn`, each called in
   one block with its reason. The storage, pack-file and sound tests
   `*_js_provides_exactly_the_functions_*` in `crates/cli/src/web.rs` then
   read both words, as net's does. They also fail a `safe fn` whose
   parameters hold `*const` or `*mut`, in every plugin's file.
5. Miri, the cheap try: in a workflow run by hand, on fuzz.yml's dated
   nightly with `miri` and `rust-src` added, `cargo miri test -p
   shuyi-alloc-count` and `cargo miri test -p shuyi-sound-out --lib
   sys::tests`, with `-Zmiri-many-seeds` for the second. Under `cfg(miri)`
   lower the 200,000 values of `nothing_is_lost_or_doubled…` and proptest's
   cases. If the sound crate's dependencies can't build under Miri, move
   `Ring` and its ends into a file with no dependency that a test-only target
   includes. If a piece can't run in under 10 minutes, leave it out and say
   why.
6. `SdkAlloc`'s `GlobalAlloc` body becomes generic over a small `Raw` trait
   (`unsafe fn realloc(ptr, size) -> *mut u8`), built on a PC under
   `cfg(test)`, the SDK's call one implementation and the system's allocator
   the test's. Test it with a model as `alloc-count`'s tests do: allocate,
   grow, shrink and free at alignments 1 to 4,096, the contents kept. Then add
   it to Miri's run.
7. `.github/workflows/miri.yml`: weekly, by hand, and on a PR that changes
   those files. A step fails when a run executed no test. `run-gates`'
   `reference/code.md` names both checks.
8. Amend ADR-0021 §6: its rule on comments holds for every crate with
   `unsafe`.

## Acceptance criteria

- [ ] CI compiles and lints the release arm: a type error put into
      `#[cfg(not(debug_assertions))] heap` fails the `no-std` job.
- [ ] Guard: an `unsafe` block without a comment fails clippy in each of the
      four crates (shown once by hand), and `cargo xtask lint-copy` passes
      with no exception for that lint.
- [ ] Guard: a `safe fn` with a pointer among its parameters fails a test.
- [ ] The Miri job ran on the PR: tests run and seconds for each piece, in the
      notes. An off-by-one put into `SdkAlloc`'s offset fails it.
- [ ] A Playdate export still builds on a machine with the SDK, or the notes
      say that nobody could try it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `SdkAlloc` over the test's allocator, against a model.
- Unit: the plugins' tests with the two words and the pointer rule.
- CI: the `no-std` job and one run of the Miri job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
