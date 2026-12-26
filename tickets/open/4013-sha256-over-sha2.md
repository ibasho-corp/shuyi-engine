---
id: "4013"
title: "shuyi-cli's hand-written SHA-256 goes: its sha256 module wraps sha2, which the same crate already depends on"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4013 — `shuyi-cli`'s SHA-256 over `sha2`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/cli/src/sha256.rs` is a 262-line SHA-256 (FIPS 180-4): the `K`
table from :11, `compress` and a `Hasher`. Its header says it exists so
it "needs no crate of its own in the tree of every new game
(`tools/compile-budget.ron`)". That reason no longer holds:

- `crates/cli/Cargo.toml:101` has `sha2 = { version = "0.11",
  default-features = false }`, not optional (added for the MCP skills
  digest, 3434).
- `tools/compile-budget.ron:49` already counts `sha2`, `digest` and
  `block-buffer`.
- `crates/cli/src/mcp/resources.rs:24,50-57` already hashes with
  `sha2::Sha256::digest` and its own hex loop.

`shuyi-cli` has 37 `sha256::` uses. 3339 and 3495 cite `sha256.rs` as the
helper to reuse; the wrapper keeps the same functions, so they still
hold.

The export's exposure check also hashes each shipped byte more often than
it needs (counted from `crates/cli/src/export/disclosure.rs` on
2026-12-22, not timed). A file of an archived package is hashed in
`Inspector::file` through `hash_of` (`:709`), again in `inspect` for
`hashes` (`:802`), then its archive copy in `read_archive` for `listing`
(`:895`) and once more to compare (`:898`). `listing` is used only when
`shipped.varying` isn't empty (`:921-927`). A package that is its own
folder has no archive (`export/desktop.rs:214`), so it takes two passes
already.

Amended 2026-12-22 (audit): the exposure check's repeated hashing joins
this ticket.

## Nick input

None.

## Scope

**In:**
- `sha256.rs` becomes about 30 lines over `sha2`: `hex(bytes)`, a
  streaming `file(path)`, `Hasher(Sha256, u64)` with `update` and `hex`,
  and `lower_hex(&[u8])`.
- `mcp/resources.rs::digest`, `attach/serve.rs:149` and
  `reveal/commitment.rs:109` use `lower_hex` instead of their own hex
  loops.
- The NIST-vector and boundary tests stay unchanged.
- **The exposure check hashes each shipped byte twice, not four times**
  (*Context*). `Inspector::file`, through `file_at`, returns the plain
  hash it made and `inspect` keeps that (a varying file needs its plain
  hash apart). `read_archive` hashes each inner file once (a varying one
  also without its varying lines, for `listing`), and builds `listing`
  only when `varying` isn't empty. The hashes of files beside the package
  stay as they are: ADR-0070 section 2 wants them in every report.
- **Behaviour:** none. The module is private: the `api` job sees
  nothing. Every hash is the same.

**Out (do not do):**
- `crates/app/src/link.rs`'s hex helper: `shuyi-app` may not depend on
  `shuyi-cli`.
- A new dependency: `sha2` is already there.

### Before and after

Before: 262 lines (the `K` table, `compress`, padding, `Hasher`).

After:

```rust
use sha2::{Digest, Sha256};

pub(crate) fn hex(bytes: &[u8]) -> String { lower_hex(&Sha256::digest(bytes)) }
pub(crate) struct Hasher(Sha256, u64);
...
```

About 230 lines go.

## Implementation steps

1. Rewrite `sha256.rs` over `sha2`, keeping each `pub(crate)` fn's name
   and signature.
2. Point the three hex loops at `lower_hex`.
3. Update the module's header: why `sha2` (already in the tree).
4. In `export/disclosure.rs`, return and keep the hashes as the Scope
   says.
5. Add the guard.

## Acceptance criteria

- [ ] `crates/cli/src/sha256.rs` has no round constant and no
      `compress`.
- [ ] The NIST and boundary-vector tests, and the reveal and export hash
      fixtures, pass unchanged.
- [ ] The exposure report of the export fixtures is byte for byte the
      same, for a package with a varying file and for one without.
- [ ] Guard (AGENTS.md rule 14): a `shuyi-cli` unit test (or an
      engine-lint rule) fails if SHA-256's first round constant
      `0x428a_2f98` (or `0x428a2f98`) appears in any source under
      `crates/` but the guard's own (which builds the pattern from
      parts, so it doesn't match itself).
- [ ] The completion notes count the lines removed (about 230 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The existing vector tests.
- The guard's scan.

## Completion notes

*(Filled in by the session that completes the ticket.)*
