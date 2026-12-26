---
id: "3907"
title: "The first release ships no `#[deprecated]` item: a test fails one while the release is open, and the spelling check says when an alias is kept"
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

# 3907 — The first release ships no `#[deprecated]` item: a test holds it, and the spelling check says when an alias is kept

## Context

Found by the retro of PRs #720–#830 (2026-12-04).

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§4 (3556, #817) amends ADR-0170 §2: **before the first release a rename
keeps no alias.** A rename is a `Breaking:` line and a `migration`
block, and the old name goes in the same PR. ADR-0195's *Consequences*
say "no item ships deprecated", and the version policy
([ADR-0254](../../docs/adr/0254-version-policy.md) §4) starts
deprecating with the first release.

**Last fixed:** 3556 removed the aliases there were (3442's UK names and
2226's `english`) and left no guard, only a sentence in the `work-ticket`
skill. Nothing fails a new `#[deprecated]` item. Worse, the one check that
reads deprecations asks for one: `spellings`
(`crates/xtask/src/api_text.rs:381`) tells the session that meets a UK
name to "keep `{name}` one release as a `#[deprecated]` alias
(ADR-0170)" (line 402).

A search of `crates/` on 2026-12-22 finds no `#[deprecated]` item outside
xtask, whose matches are its own text, its tests and a fixture. So the
guard lands with nothing to fix.

**It matters for one release.** Every engine crate gets its first release
with 0.1.0. From then on an engine crate may hold deprecated items, and
line 402's advice is right again. The first release doesn't wait for this
ticket (D-2026-12-16.4). If 0.1.0 is on crates.io when this is picked up,
close it with no work.

Amended 2026-12-22 (audit): a test that reads the source while the release
ticket is open replaces the crates.io requests, the per-crate release
status, `--require-index` and the lexer scan.

## Nick input

None.

## Scope

**In:**
- **A test in `crates/xtask/src/api_text/tests.rs`.** While the release's
  ticket (`tickets::release::RELEASE`) is in `tickets/open/`, it reads
  every tracked `.rs` file of `crates/`, `crates/xtask/` left out, and
  fails on a `#[deprecated` or a `#[cfg_attr(…, deprecated`, wherever it
  stands on the line, outside a line that is a `//` comment. It names the
  file, the line and the fix: delete the old item, and write a `Breaking:`
  line with a `migration` block (ADR-0195 §4). `#[allow(deprecated)]` and
  `#[expect(deprecated)]` pass. With the release ticket done, the test
  passes whatever it finds. CI's `xtask-tests` job runs it on every push,
  so it reports on the PR that adds the item, and a release needs that CI
  green (`cargo xtask game-green`).
- **The spelling message** (`api_text.rs:402`) says both rules: before the
  crate's first release keep no alias and write a `Breaking:` line
  (ADR-0195 §4); after it, keep `{name}` one release as a `#[deprecated]`
  alias (ADR-0170). The struct field's message keeps its text.
- **For the game:** nothing changes.

**What it doesn't catch, on purpose:**
- a `cfg_attr` split over several lines;
- a crate added after 0.1.0, before that crate's own first release. ADR-0195
  §4's rule holds there too, and only the message says it. An alias there
  harms no game.

**Out (do not do):**
- Asking crates.io which crates are released, or any step in the release
  workflow.
- Removing an alias one release later: ADR-0254 §4, and 2523's `shuyi
  upgrade` migrations.
- File keys in the UK spelling (`colour:`): ADR-0170 §3 keeps them.

## Implementation steps

1. Read `api_text.rs`'s `spellings`, and `tickets/release.rs` (how it
   tells that the release is open).
2. Write the matcher as a function over one file's text, with its table
   test, then the test over the tree.
3. Reword the message, and the tests that match its text.

## Acceptance criteria

- [ ] The matcher finds `#[deprecated]`, `#[deprecated(note = "x")]`,
      `#[cfg(windows)] #[deprecated] pub fn old() {}` and
      `#[cfg_attr(feature = "x", deprecated)]`. It passes
      `#[expect(deprecated)]`, `#[cfg_attr(test, allow(deprecated))]` and
      a `// #[deprecated]` comment (a table test).
- [ ] Guard: the test over the tree passes on `main`, and fails with the
      file and line when a `#[deprecated]` item is added to
      `crates/core/src/` (tried once by hand, said in the notes).
- [ ] The spelling message names both rules (test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the matcher's table; the spelling message.
- Over the repository: the guard.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
