---
id: "4255"
title: "The book, the home page and the contract say how fast a new game rebuilds, which linker it uses and which Macs it runs on, as they are today"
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

# 4255 — The rebuild times, the linker and the Macs, as they are today

## Context

Three pages people read before they pick the engine say things that
stopped being true:

- **The book's *Fast compiles*** (`site/content/learn/book/fast-compiles.md`)
  gives a rebuild of 0.7–1.0 s on Linux and 1.8–1.9 s on Windows, and says
  below that it takes "from 0.9 to 1.3 seconds on Linux". CI measures 0.15
  to 0.26 s and 0.52 to 1.19 s (`tools/compile-budget.ron`, 4221;
  calibration run 49984921496 on `7e683badb`, checked by run
  49987398977).
- **Its linker bullet** says that on Windows with the GNU toolchain
  "MSYS2's linker stays". A new game links with `lld`
  (`-fuse-ld=lld` in the template's `.cargo/config.toml`).
- **The home page's card** (`site/data/features.toml:91`) says "about a
  second on Linux and two on Windows".
- **The contract** (`docs/contract.md:974`) says the macOS package is
  "one universal `.app`". The exporter builds `aarch64-apple-darwin`
  alone, for macOS 14.2 and later (`crates/cli/src/export/desktop.rs:45`
  and `:51`). An owner of an Intel Mac reads that the game runs on it.

Nobody was told: no docs rule links the budget or the linker's file to
those pages.

**Two ADRs still decide the old way**, and an agent reads them before it
edits the files they govern:

- ADR-0049 §3 says "No linker is written into `.cargo/config.toml`". The
  template's names MSYS2's gcc as the linker, and since 3985 (done) has
  gcc link with lld, which `a_new_game_from_the_template_selects_lld`
  (`crates/cli/src/export/paths.rs`) holds. No ADR records either step.
- ADR-0055 §5 says effects load into a quad-snd `AudioContext`. ADR-0252
  removed quad-snd and doesn't name ADR-0055 in its header.

Amended 2026-12-22 (audit): a new ADR amends the two that still decide the old linker and the old sound player.

## Nick input

None.

## Scope

**In:**
- The book's table: CI's ranges with their date and run id, the GNU
  column measured again on Nick's machine, and the prose below it agrees.
- A row for a rebuild after an edit in one of the game's own library
  crates, marked as measured by hand. **Either order with 3415:** if 3415
  is done, take its report's times instead; if not, measure by hand, and
  3415 replaces the row.
- The linker bullet says what the template sets on each system, and why.
- *When it's slow* says the first `cargo shuyi` or `cargo test` after
  `cargo run` compiles the engine again. **Either order with 3383:** if
  3383 is done, leave this line out; if not, write it, and 3383 takes it
  out.
- The home page's card, with the same numbers in one plain sentence.
- The contract's line: one `.app` for Apple silicon, macOS 14.2 and
  later. A test in `crates/cli` reads that line and compares it with the
  exporter's triples and `MACOS_FLOOR`.
- A rule in `tools/docs-rules.ron`: a change of `tools/compile-budget.ron`
  or the template's `.cargo/config.toml` asks for the book's page and the
  card. The row for the compile budget in `docs/README.md` names both.
- **A short ADR** (`write-adr`): a new game on Windows GNU links with
  lld through MSYS2's gcc. It says why (rustup's own linker lacks import
  libraries a game needs), gives 3980's measured numbers, and that
  `WINAPI_NO_BUNDLED_LIBRARIES` goes with it. Its `Amends:` line names
  ADR-0049 §3, and as a second item ADR-0055 §5 (effects play through
  `shuyi-sound`, ADR-0252). No older ADR is edited: the adr-index bot
  writes their changed-by lines on `main`.

**Out (do not do):**
- Writing the table from CI's output, or a CI warning when it drifts.
- An Intel or universal build of the macOS package.

**Estimated size:** about 190 lines (tests 40, docs 150).

## Implementation steps

1. Run `cargo xtask compile-times` on Nick's machine for the GNU column.
2. Edit the three pages, then add the contract's test and the docs rule.
3. Write the ADR, with the numbers from 3980's ticket in `tickets/done/`.

## Acceptance criteria

- [ ] Each time in the book's table is CI's from a run it names, or says
      it was measured by hand, on what machine and when.
- [ ] No page says a new game links with MSYS2's linker or that the
      macOS package is universal
      (`git grep -n "universal\|MSYS2's linker" site docs/contract.md`).
- [ ] **Guard:** changing `MACOS_FLOOR` or the macOS triples alone fails
      the contract's test, and changing `tools/compile-budget.ron` alone
      fails `cargo xtask docs-rules`.
- [ ] The new ADR's `Amends:` line names ADR-0049 §3 and ADR-0055 §5, and
      `cargo xtask check-docs` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the contract's macOS line against the exporter's constants.
- The docs rule on a diff that touches only the budget.

## Completion notes

*(Filled in by the session that completes the ticket.)*
