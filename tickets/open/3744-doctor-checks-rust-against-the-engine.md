---
id: "3744"
title: "shuyi doctor holds the machine's Rust to the engine's rust-version, and Quick start's build from source says to update Rust first"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3744 — shuyi doctor holds the machine's Rust to the engine's rust-version

## Context

The first release smoke test (3459; its log `evals/smoke/91fefa9b.md`,
*Setup*, miss 1) installed `shuyi` as the book's Quick start says before a
release, *Build the tools from source*:

```bash
cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine shuyi-cli
```

Outside the repository there is no `rust-toolchain.toml`, so cargo used
the machine's default `stable`, which was 1.98.1. The engine's
`rust-version` is 1.100, and cargo refused: "cannot install package
`shuyi-cli 0.1.0`, it requires rustc 1.100 or newer". Then `shuyi doctor`,
outside a game, said `ok rust: rustc 1.98.1`. A game's own
`rust-toolchain.toml` hides the gap later, but the first command a newcomer
runs fails, and the tool meant to check the machine says it's fine.

Friction, not a break: cargo's error names the version. **From 3511
(done):** the published minimum is below the pin, 1.98 today (ADR-0238);
this ticket reads whatever `rust-version` the engine publishes.

## Nick input

`None.`

## Scope

**In:**
- `shuyi doctor`'s `rust` check (`crates/cli/src/contract/doctor.rs`)
  compares the default `rustc` (outside a game) or the game's toolchain
  (inside one) with the `rust-version` of the `shuyi` it was built from
  (`env!("CARGO_PKG_RUST_VERSION")`), and fails an older one with a help
  line naming `rustup update stable` (or the game's pinned toolchain).
  `shuyi setup` then installs it, as it does a missing piece.
- Quick start's *Build the tools from source*
  (`site/content/learn/book/quick-start.md`) names the Rust version the
  build needs (the engine's `rust-version`, kept equal by a check, not
  copied by hand) and says to run `rustup update stable` first.
- **Either order with 4217:** if 4217 is done, a game's `rust-version`
  is the engine's minimum, not its pin: inside a game, compare the
  toolchain with that, and write the test fakes with it; if not,
  nothing to do (4217 makes the fakes follow the new value).
- **From 2890 (done):** the sentence goes in *Build the tools from
  source*, which 2890 left as it was. Chapter 1 now holds 1,791 words
  against its cap of 1,800 in `tools/book-budget.ron` (`cargo xtask
  check-book`), so trim as many words from the section as the sentence
  adds, or raise the cap with a `//` comment on its row saying why.

**Out (do not do):**
- Changing the engine's `rust-version` or the pin (3511, `bump-rust`).
- The install scripts and prebuilt archives (3562): they need no Rust.

## Implementation steps

1. Add the comparison to the `rust` check, with a fake for the tests
   beside the existing ones (`Fake::rust`).
2. Teach `setup` the fix (an update, not an install).
3. The Quick start sentence; `cargo xtask check-install` if it reads the
   section.

## Acceptance criteria

- [ ] `shuyi doctor` fails `rust` when the default `rustc` is older than
      the CLI's `rust-version`, naming the command that fixes it.
- [ ] Inside a game, the check reads the game's toolchain.
- [ ] Quick start's build-from-source section says to update Rust first.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the `rust` check with a fake older, equal and newer `rustc`.

## Completion notes
