---
id: "2664"
title: "The TLS client's crypto provider no longer comes from a deprecated function, and rustls moves past 0.23.47"
type: infra
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2664 — rustls past 0.23.47: a crypto provider that isn't deprecated

## Context

- `shuyi-app`'s `net` feature (2617) builds its TLS settings from
  `rustls::crypto::ring::default_provider()`
  (`tls_config` in `crates/app/src/net/native.rs`; the test server in
  `crates/app/tests/net.rs` too).
- rustls 0.23.48 deprecates that function: "no support for post-quantum
  algorithms". CI builds with `-D warnings`, so on Dependabot's PR 1137
  every job that compiles `shuyi-app` with `net` failed on the new
  warning. An `allow` to pass is not an answer (`AGENTS.md` rule 6).
- PR 1137 therefore holds rustls at **0.23.47**, the last version without
  the deprecation, and `.github/dependabot.yml` ignores `>= 0.23.48,
  < 0.24`.
- What 0.23.48 and 0.23.49 change besides, from their release notes:
  P-384 is preferred over X25519 and P-256 in the default groups; a
  TLS 1.3 server picks the most secure group the client offers; a client
  sends two key shares; a server fix for a second `ClientHello`; more
  constructors that use the process's default provider are deprecated
  (we use none). Neither notes a security fix.
- The other built-in provider, aws-lc-rs, is banned in `deny.toml`
  because it needs NASM on the GNU toolchain (2617). `ring` has no
  post-quantum key exchange.
- 2640 (the server's TLS) plans rustls over ring too: it takes what this
  ticket decides.

## Nick input

None.

## Scope

**In:**
- Choose where the provider comes from, and record the choice as an ADR
  (the `write-adr` skill). Weigh at least:
  - a `CryptoProvider` built here from rustls's public parts
    (`crypto::ring::DEFAULT_CIPHER_SUITES`, `DEFAULT_KX_GROUPS`). In
    0.23.49 ring's signature algorithms, random source and key provider
    are private to rustls, so this writes or imports those three;
  - aws-lc-rs, if its current release builds on the GNU toolchain with
    no NASM installed; check that first, with its license and what it
    adds to a game;
  - another maintained provider under ADR-0002 §8's licenses.
- One function both the client and its tests take the provider from.
- rustls at the newest 0.23 in every kept lock, and its `ignore` entry
  in `.github/dependabot.yml` removed.

**Out (do not do):**
- An `allow` or `expect` of `deprecated`.
- The server's TLS (2640).
- rustls 0.24.

## Implementation steps

1. Check the options above against the newest rustls 0.23; write the ADR.
2. Change `tls_config` and `tests/net.rs` to the chosen provider; move
   `deny.toml`'s ban and `crates/app/Cargo.toml`'s comments if it changes.
3. `cargo xtask update-locks -p rustls`; remove the `ignore` entry.
4. Point 2640's text at the ADR.

## Acceptance criteria

- [ ] No call of `rustls::crypto::ring::default_provider` is left, and no `allow` or `expect` of `deprecated` was added.
- [ ] `Cargo.lock` holds a rustls newer than 0.23.47, and `.github/dependabot.yml` has no `ignore` for it.
- [ ] `crates/app/tests/net.rs` passes over `ws://` and `wss://` on Windows (GNU host) and in CI.
- [ ] `cargo deny check` passes, and the completion notes say what a game with `net` grows by.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: `crates/app/tests/net.rs`' TLS echo, with the new
  provider on both ends.

## Completion notes

*(Filled in by the session that completes the ticket.)*
