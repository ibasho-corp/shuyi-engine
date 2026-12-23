---
id: "4265"
title: "A game's tool program leaves out 28 crates it rarely uses: the wizard's prompts, the TTF outlines and the web bridge are shuyi-cli features a new game turns off"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/Cargo.toml", "crates/cli/src/contract/new.rs", "crates/cli/src/contract/new/prompts.rs", "crates/cli/src/font_atlas.rs", "crates/cli/src/text_font.rs", "crates/cli/src/contract/attach.rs", "tools/compile-budget.ron", ".github/workflows/ci.yml"]
---

# 4265 — shuyi-cli's rarely used crates behind features

## Context

Found by the audit of 2026-12-22.

A new game's first `cargo shuyi` builds `shuyi-cli` whole. Three groups of
outside crates in it serve one path each, and few games take that path:

| Feature | Crates | Used only in | For |
| ------- | ------ | ------------ | --- |
| `prompts` | `dialoguer`, `console`, `windows-sys` and 3 more | `contract/new/prompts.rs` | the wizard of `shuyi new`, which a game that exists has no use for |
| `outlines` | `skrifa`, `ab_glyph_rasterizer` and 10 more | `font_atlas/outline.rs`, called by `font_atlas.rs` and `text_font.rs` | `font-atlas --px` and `text-font` |
| `serve` | `tungstenite` and 9 more | `contract/attach/serve.rs` | `attach --serve` |

`tools/compile-budget.ron` counts them: 6 + 12 + 10 = 28 crates, "in the
game's tools only".

**Measured** (2026-12-22, Nick's PC, a clean debug build of the `shuyi`
program, the machine at 100 % CPU, so shares count and seconds don't): the
three groups take 140 + 150 + 28 = 318 of 1,952 unit-seconds, 16 %.

**What that doesn't say.** A game's tool program also builds the window
backend and the sound crates, so its share is smaller. `windows-sys` is 129
of the 318 and isn't built on Linux. And these crates ran beside the
longest path of that build, not on it, so the clock may gain little on a PC
with many cores. A CI runner with 4 cores has more to gain. So the ticket
measures a game's build first.

`corners` and `jis` (`crates/cli/Cargo.toml:47-59`) are the pattern: a
command whose feature is off says which feature to turn on (`lib.rs:1037`).

**Either order with 3517:** if 3517 is done, the features go on the crate
that holds each module, and `shuyi-cli` forwards them, so a game names one
crate; if not, put them on `shuyi-cli`, and 3517 moves them with their
modules.

## Nick input

None.

## Scope

**In:**
- **Measure first** a new `shuyi new --template grid` game's clean `cargo
  build --example tools --features tools`, on CI's Linux and Windows
  runners, three runs each: as it is, and with the three groups cut out by
  hand. Stop and close the ticket when both the clock and the CPU time fall
  by less than 5 % on both systems.
- **Three features of `shuyi-cli`**, each making its dependencies optional:
  `prompts`, `outlines`, `serve`. A new `default` feature turns on all
  three, so `cargo install shuyi-cli`, the prebuilt programs and today's
  games keep every command.
- **A new game turns them off.** `dependency()`
  (`crates/cli/src/contract/new.rs:310`) writes the whole inline table that
  stands for `{{engine.cli}}`, so it gains `default-features = false` for
  `cli`. The tutorial's steps and the examples follow.
- **Without the feature**, `font-atlas --px`, `text-font` and `attach
  --serve` answer as `corners` does: the feature, and the line to add. They
  also say that an installed `shuyi` has it. `font-atlas` without `--px`
  works as before. `new` without `prompts` works from its flags and
  `--answers`, and says so when it would have asked.
- **Only `Terminal` and its theme** use `dialoguer` in `prompts.rs`.
  `Prompter`, `ask`, the lists and the scripted prompter stay outside the
  feature.
- **CI builds `shuyi-cli` with `--no-default-features`** too (clippy and
  its tests). In the engine's workspace, features join up and would hide a
  missing `cfg`.
- The book (`assets-and-formats.md`, which names `font-atlas --px` and
  `text-font`), `docs/contract.md` (`attach --serve`) and the skills that
  name these commands say which feature a game needs.

**Out (do not do):**
- `addr2line` and `crash --symbols`: 3553 does it.
- `sha2`, `lewton`, `hound` and `flate2`: the MCP server and `export` use
  them.
- A shipped game's size: none of this reaches it.

**Estimated size:** about 650 lines (code 250, tests 200, workflows and
docs 200).

## Implementation steps

1. The measurement and its stop rule. Keep the table for the notes.
2. The features in `Cargo.toml`, with comments as `corners` has. The
   `[package.metadata.docs.rs]` list and `API_CRATES`
   (`crates/xtask/src/api.rs`) follow: a test holds them equal.
3. `#[cfg(feature = …)]` on the three modules and their callers. Start with
   `cargo check -p shuyi-cli --no-default-features` and follow the errors.
4. The three answers, through one helper that `corners` uses too.
5. `dependency()`, `plans.golden`, the tutorial's `Cargo.toml` files. Check
   that `shuyi add` still edits a table with `default-features` in it.
6. The CI step, and the check below in the `templates` job.
7. `tools/compile-budget.ron`: run `cargo xtask compile-times --budget`.
   Lower `dependencies` if the count falls. The count reads `cargo
   metadata`, which may still list crates a feature leaves out: say which
   it was in the file's comment.

## Acceptance criteria

- [ ] The notes have the clean build's clock and CPU time before and after,
      on Linux and Windows, and its count of units.
- [ ] **Guard:** CI's `templates` job fails when `cargo tree -p <new game>
      --features tools -e normal` names `dialoguer`, `windows-sys` through
      `console`, `skrifa` or `tungstenite`.
- [ ] `cargo clippy` and `cargo test` of `shuyi-cli` pass with
      `--no-default-features`, in CI.
- [ ] In a new game, `cargo shuyi text-font` answers with the feature's
      name and the line to add, and works after that line is added.
- [ ] `cargo install --path crates/cli` gives a `shuyi` whose wizard,
      `text-font` and `attach --serve` work.
- [ ] The public API listing is unchanged with the default features.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the answer of each command without its feature; `new` without
  `prompts` given too few flags.
- Integration: CI's `templates` job, as above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
