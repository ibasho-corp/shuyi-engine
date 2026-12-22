---
id: "3843"
title: "Check pack paths with the bundle's path rules when a pack opens"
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

# 3843 — Check pack paths with the bundle's path rules when a pack opens

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

Every layer path is meant to be normal: `check_path`
(`crates/assets/src/bundle.rs:329-349`) refuses an empty path, a
backslash, an absolute path or a drive, a `..` part, and an empty or `.`
part. But only `Layer::owned` and `Layer::replace` call it
(`bundle.rs:413`, `448`). A pack's `check_listing`
(`crates/assets/src/pack.rs:656`) checks the index's order and sizes,
not its paths' shape, and `Pack::into_layer` (`pack.rs:1331`) and the
lending `into_layer` (`crates/assets/src/pack/source.rs:324`) build a
table from the index's paths with no check.

**The counterexample (reasoned from the code, not run):** a pack whose
index lists `../x` or `a//b` opens, and its layer serves a path
`Layer::owned` would refuse. Low impact today: no tool extracts packs to
disk. 2147 (mods) will load packs from outside the game, and 3761's path
rule for MCP outputs is a different rule.

## Nick input

None.

## Scope

**In:**
- `check_path` becomes `pub(crate)`, and `check_listing` calls it on
  every entry; a bad one is a new `PackError::BadPath { path, problem }`
  (`PackError` is `#[non_exhaustive]`, so it is additive).
- A `fuzz::pack` assertion that every opened path passes `check_path`.
- **Either order with 3831:** if 3831 is done, `fuzz::pack` already
  uses each decoded value: add the path assertion beside it; if not, add
  it alone (3831 adds its use of values beside it).

**Out (do not do):**
- 3761's rule for MCP outputs.
- Changing `check_path`'s rules.

## Implementation steps

1. In `crates/assets/src/bundle.rs`, make `check_path` and `BadPath`
   `pub(crate)`.
2. In `crates/assets/src/pack.rs`'s `check_listing`, call it on every
   path and return `PackError::BadPath`; add the variant and its
   `Display`.
3. In `crates/assets/src/fuzz.rs`'s `pack`, assert that every path of an
   opened pack passes `check_path`.
4. Add a unit test that writes six packs, one per bad path (`""`,
   `a\b`, `/a`, `C:/a`, `../a`, `a//b`), and expects `BadPath` from each.

## Acceptance criteria

- [ ] Each of the six bad-path packs fails to open with
      `PackError::BadPath` naming the path (unit test; the guard,
      `AGENTS.md` rule 14).
- [ ] `fuzz::pack` asserts every opened path passes `check_path`, and the
      kept pack inputs still replay.
- [ ] The completion notes have a `Behaviour:` line (a pack with a bad
      path is refused) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the six bad-path packs.
- Fuzz: the `pack` target with the path assertion.

## Completion notes

*(Filled in by the session that completes the ticket.)*
