---
id: "3575"
title: Every RON writer takes one LF-pinned config, and clippy refuses a bare PrettyConfig
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3575 — Every RON writer takes one LF-pinned config, and clippy refuses a bare PrettyConfig

## Context

`PrettyConfig::new()` (of `ron`) and `::default()` end lines with the
OS's line end, so a file written on Windows has CRLF. Each writer was
pinned to `\n` by hand: `storage/bundle.rs`, `font_atlas.rs`, then
2518's `to_ron`, then 2279's `sfx::to_text` after `shuyi sfx --out`
wrote mixed ends on Nick's machine (2853). Each fix tested its own
writer, so the next writer came back with the same bug (the survey in
3574). Four still write the OS's ends on `main` today:

- `crates/cli/src/template.rs:191` (`answers.ron`, which a game commits);
- `crates/cli/src/export/recipient/ledger.rs:108` (the ledger, committed);
- `crates/ui/src/profiles.rs:236` and `crates/ui/src/input/bindings.rs:494`
  (player files).

## Nick input

None.

## Scope

**In:**
- One function per layer that hands out a `PrettyConfig` with
  `.new_line("\n")` (in `shuyi-assets`, which the others may use, or
  one in each crate the layers allow: `tools/layers.ron` decides).
- Every writer in the workspace takes it, the four above included.
- `clippy.toml`'s `disallowed-methods` lists `PrettyConfig::new`
  and `PrettyConfig::default` (their full paths under `ron`), with a reason that names this
  ticket. The one function that builds the config is the one place that
  allows it, with a comment.

**Out (do not do):**
- Changing what the files hold, other than their line ends.

## Implementation steps

1. Add the function, with a test that its output has no `\r` on every
   target (`cfg(windows)` runs it for real in CI's Windows leg).
2. Move every caller (`grep -rn "PrettyConfig::" crates`) to it.
3. Add the `disallowed-methods` entries; clippy on the workspace passes.

## Acceptance criteria

- [x] `grep -rn "PrettyConfig::new\|PrettyConfig::default" crates` finds only the one function.
- [x] Clippy fails a new `PrettyConfig::new()` anywhere in the workspace.
- [x] `answers.ron` and the ledger are LF on Windows (a test of each text).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the function's output has no `\r`; the four writers' texts have none.

## Completion notes

- `shuyi_assets::ron::pretty_config()` is the one function: RON's pretty
  form with `.new_line("\n")`. Every crate with a RON writer already
  depends on `shuyi-assets` (`tools/layers.ron` allows it), so one
  function serves them all. Beside it,
  `shuyi_assets::ron::to_string_pretty` is the one pretty writer: it ends
  lines with `\n` whatever its config says.
- Deviation: both name `ron`'s types, which ADR-0119 keeps out of the
  public API (CI's `api` job refused them), so both are `#[doc(hidden)]`,
  the engine's own and not covered by semver. A game sets
  `.new_line("\n")` on `ron`'s config itself, as the `shuyi-gates` skill
  says.
- All 14 writers in the workspace start from it: the four of the ticket
  (`answers.ron`, the ledger, profiles, player keys) and the ten pinned by
  hand before (`sfx::to_text`, the font atlas, the reveal kit and its
  salts, the crash report, the session record, the storage bundle,
  Hello, Grid's `balance.ron`, Snake's golden record, the perf snapshot
  test).
- Tests: the function's output has no `\r` (a unit test and a doc test);
  `answers.ron`, the ledger, profiles and player keys each have a test
  that their text has none. They run for real on CI's Windows leg, and
  ran here on Windows.
- Deviation: `PrettyConfig::default` is the `Default` trait's method,
  and clippy's `disallowed-methods` can't name a trait impl's method
  (it warns the path "does not refer to a reachable function"), and a
  `Default::default()` whose type is only inferred names nothing at all
  (found in review). So the guard is on the writers instead:
  `clippy.toml`'s `disallowed-methods` lists `PrettyConfig::new` and
  `ron`'s five pretty writers (`ron::ser::to_string_pretty` and
  `to_writer_pretty`, `Options::to_string_pretty`, `to_writer_pretty` and
  `to_io_writer_pretty`), and every writer goes through
  `shuyi_assets::ron::to_string_pretty`, which pins `\n` on any config,
  default included. A planted `ron::ser::to_string_pretty(&1,
  Default::default())` and a `PrettyConfig::new()` in `shuyi-ui` were
  refused. The two functions have an `#[expect]` with the reason.
- Deviation: the player-keys test of a file saved before 1106 expected
  the writer to give CRLF back on Windows. It now checks that the CRLF
  form reads the same as the LF one, and that the file is saved back as
  LF.
- The game has three RON writers of its own (`crates/tools/src/lettering.rs`,
  `crates/tools/src/voice/files.rs`, `crates/ui/src/settings.rs`; `gh
  search code --repo Zafnok/visions-of-shuyi PrettyConfig`), on `ron`'s
  own config. They are the game's to move to `pretty_config()` and to
  guard with the same `clippy.toml` lines, at its pin move.

Templates: none, the template format is unchanged: `answers.ron` holds the same answers, its lines now ended by `\n` on Windows too.
Crash: none, the crash report's text is unchanged: its writer was LF-pinned before and only moved to the shared config.
Behaviour: shuyi-ui: profiles and player key files written on Windows end lines with `\n` (they were CRLF); both forms read the same.
Behaviour: shuyi-cli: `answers.ron` and the recipient ledger written on Windows end lines with `\n` (they were CRLF).
Book: none, the public API is unchanged: `pretty_config` and `to_string_pretty` are hidden (ADR-0119), and no chapter of the book writes a RON file.
Skills: `shuyi-gates` says to set `.new_line("\n")` on `ron`'s config under its line endings.
Guard: `clippy.toml`'s `disallowed-methods` refuses `ron`'s five pretty writers and `PrettyConfig::new` anywhere in the workspace, so every pretty RON text goes through `shuyi_assets::ron::to_string_pretty`, and `the_pretty_writer_ends_lines_with_lf_whatever_its_config_says` holds it to `\n` for a CRLF config and a default one.
Follow-ups: none
