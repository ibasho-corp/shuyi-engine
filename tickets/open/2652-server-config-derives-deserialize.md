---
id: "2652"
title: "ServerConfig, DirectorConfig and Proxy derive Deserialize, and the server's three RON mirror structs go"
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

# 2652 — The server's config read without mirror structs

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/server/src/config.rs:255-341` reads the server's RON settings
through mirrors of its own types:

- `File`, with a `Default` that copies `ServerConfig::new()` field by
  field;
- `From<File> for ServerConfig`, which rebuilds `DirectorConfig` through
  six `with_*` calls;
- `DirectorFile`, with its own `Default` through six getters;
- `ProxyFile`.

That is about 85 lines restating the fields of `ServerConfig`
(`config.rs:39-47`) and `DirectorConfig`
(`crates/net/src/director.rs:119-126`). `shuyi-net` already derives
`Deserialize` elsewhere (`fuzz.rs:18`, `lockstep/reveal.rs:67`), so the
dependency is there.

Each new config field that 2640, 2638, 2641, 2636 and 2634 plan costs 5
places today and 2 after this.

## Nick input

None.

## Scope

**In:**
- `#[derive(Deserialize)] #[serde(deny_unknown_fields, default)]` on
  `ServerConfig` and `DirectorConfig`.
- `#[derive(Deserialize)] #[serde(deny_unknown_fields)]` on `Proxy`,
  with `#[serde(default = "local")]` on its `from`.
- `from_ron` becomes `ron::from_str::<Self>`, mapping its error as
  today.
- `File`, `DirectorFile`, `ProxyFile`, their `Default`s and the `From`
  go.
- The getters' `.max(1)` clamps stay.
- **Behaviour:** none. Additive `Deserialize` impls only (CI's `api`
  job lists them as additions): no `Breaking:` line.
- **Either order with 2646:** if 2646 is done, `from_ron` still calls
  `check()` on what `ron::from_str::<Self>` gives; if not, nothing to do
  (2646 adds the call).

**Out (do not do):**
- New config fields: 2640, 2638, 2641, 2636 and 2634 add theirs.
- Changing a default or a clamp.

### Before and after

Before (about 85 lines):

```rust
#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct File { listen: SocketAddr, max_conns: u32, ..., director: DirectorFile, behind_proxy: Option<ProxyFile> }
impl Default for File { ... }
impl From<File> for ServerConfig { ... DirectorConfig::new().with_rooms_max(..)... }
struct DirectorFile { ... }
impl Default for DirectorFile { ... }
struct ProxyFile { ... }
```

After:

```rust
pub fn from_ron(text: &str) -> Result<Self, String> {
    ron::from_str::<Self>(text).map_err(|e| ...)
}
```

About 75 lines go.

## Implementation steps

1. Derive `Deserialize` on `DirectorConfig` (`crates/net`) with
   `deny_unknown_fields` and `default`.
2. Derive it on `ServerConfig` and `Proxy`.
3. Rewrite `from_ron`; delete the mirrors.

## Acceptance criteria

- [ ] `config.rs` has no `File`, `DirectorFile` or `ProxyFile`.
- [ ] Guard (AGENTS.md rule 14): `config/tests.rs` (an empty file gives
      the defaults, every field reads, a proxy without `from`, an
      unknown field refused, a bad value refused, a zero limit counts as
      one), the `config.rs:17-35` doc test and `tests/it/proxy.rs` pass
      unchanged; with no mirror, a new field can't be left out of the
      file reader.
- [ ] The completion notes count the lines removed (about 75 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The existing config tests, unchanged.
- Unit: `DirectorConfig` read from RON alone (every field, and an empty
  struct giving `DirectorConfig::new()`'s values).

## Completion notes

*(Filled in by the session that completes the ticket.)*
