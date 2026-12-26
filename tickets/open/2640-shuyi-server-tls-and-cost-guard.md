---
id: "2640"
title: "shuyi-server serves TLS with its certificate reloaded on SIGHUP, and a monthly cost guard refuses new players past an egress budget"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2616"]
nick_input: none
completed:
---

# 2640 — shuyi-server: TLS with a reload on SIGHUP, and the monthly cost guard

## Context

- 2616 (done) built `crates/server` (`shuyi-server`): `run(config,
  game)` serves a `Director`'s rooms over **plain** WebSocket on one
  port, with `/healthz`, `/stats`, the limits (`max_conns`, `per_ip`
  with `behind_proxy`, `max_msg_bytes`, `queue_max`), the tick loop, and
  the stop on SIGTERM or Ctrl-C with `Closing` to every player. Its
  ticket's **Split** moved its steps 5 and 6 here, unwritten: TLS with
  its reload, and the cost guard with its state file. Read
  `crates/server` whole first; its crate docs list `/stats`' fields as a
  contract (2619 reads them).
- **TLS is mandatory in production** (2618's ADR, ADR-0155): the web
  client is served over HTTPS (GitHub Pages), and a browser blocks a
  plain `ws://` from such a page. The certificate is a Let's Encrypt IP
  certificate on the 6-day shortlived profile, renewed by certbot, whose
  deploy hook copies `fullchain.pem` and `privkey.pem` into
  `/etc/trails-server/tls/` and runs `systemctl reload trails-server`:
  a SIGHUP (2618).
- **The host** (2618): Oracle Cloud Always Free; Oracle's free egress is
  10 TB a month. ADR-0155 §3 counts a `Step` message as its payload, 2 B
  of WebSocket header, 22 B of TLS 1.3 record and 52 B of TCP/IPv4: 74 B
  a message beside the payload, which the guard adds so its count tracks
  what the host bills.
- 2615's `Director` has no switch to refuse `Play`: its `seat` answers
  `Refusal::Busy` only when every room is full and no more may open.
- **What builds on it:** 2618 (certbot's deploy hook sends the SIGHUP;
  `StateDirectory=` holds the guard's file), 2619 (`/stats`' egress and
  certificate fields), 2634 (the server's rustls), 2637 (`state_dir`)
  and 2638 (its country table reloads on the same SIGHUP: keep the
  reload a step others can join, not a branch only the certificate
  takes).
- What exists, checked on 2026-12-02: `deny.toml`'s `[bans] deny`
  already lists `aws-lc-rs`, `aws-lc-sys`, `webpki-roots` and
  `webpki-root-certs` (2617). The local gate and CI run `cargo deny
  --all-features check` (2617), so a feature of this crate needs nothing
  in `[graph]`. `rustls` 0.23 (`ring`, `std`, `tls12`), `rustls-pki-types`
  and `rcgen` 0.14 (`crypto`, `ring`, a dev-dependency) are in
  `Cargo.lock` already, for `shuyi-app`'s client (2617); `tokio-rustls`
  is not.

## Nick input

None.

## Scope

**In:**

- **TLS**, optional: `ServerConfig::with_tls(Option<TlsConfig>)` and
  `tls()`, RON `tls: Some((cert: "/etc/trails-server/tls/fullchain.pem",
  key: "/etc/trails-server/tls/privkey.pem"))`. `TlsConfig` is
  `#[non_exhaustive]` with `TlsConfig::new(cert, key)` (two paths, no
  numbers; ADR-0039).
  - `tokio-rustls` 0.26 (MIT OR Apache-2.0; check its manifest) with
    `default-features = false`, and `rustls` with `default-features =
    false, features = ["ring", "std", "tls12"]`, its config built with
    `ServerConfig::builder_with_provider(ring)` as 2617's client does, so
    no other crate's provider choice changes it. Never aws-lc-rs, never
    `webpki-roots` or `webpki-root-certs`.
  - The certificate chain and the key are read with `rustls-pki-types`'
    PEM reader (`PemObject`) into a resolver of our own
    (`ResolvesServerCert`) that holds the `CertifiedKey` behind a lock.
    At start a file that doesn't read is a `ServerError` (a new variant:
    the enum is `#[non_exhaustive]`). On SIGHUP (Unix only; on Windows
    only at start) the files are read again: a file that doesn't parse
    keeps the old certificate and logs one line; the next connection
    gets the new one.
  - The handshake comes first on each socket, inside the head's 5
    seconds: generalize `conn::serve` and `route` from `TcpStream` to
    any stream (`read_head` and `Player` are generic already).
  - **Either order with 2661:** if 2661 is done, `route` and `answer` take
    any stream already, and its paused-clock tests
    (`crates/server/src/conn/tests.rs`) gain a case where the TLS
    handshake uses up the head's 5 seconds; if not, this ticket makes them
    generic.
  - Without `tls`: plain, as now (local development, the tests, and a
    Cloudflare Tunnel, 2618's fallback).
  - A log line at each certificate load, and the start line says TLS or
    plain WebSocket.
- **The cost guard:**
  - An egress counter of every byte the server writes, frames and HTTP
    answers, plus 74 B a message; a pure type whose arithmetic is
    unit-tested.
  - Saved to a state file in `state_dir` (a new setting; 2618's
    `StateDirectory=trails-server`), every minute and at the stop,
    written to a temporary file then renamed. No `state_dir`: the count
    lives in memory only.
  - Reset at the start of each calendar month, UTC. The month comes from
    unix seconds by a pure function (days from civil); the clock is read
    in the I/O layer and passed in, never read in the logic.
  - `monthly_egress_budget` (bytes), default 1 TB (10¹²): past it, new
    players get `Refusal::Busy`, `/healthz` is `503` with the body
    `budget`, and the players already in keep playing.
  - `Director::set_open(bool)` in `shuyi-net` (and `is_open`): closed,
    `Play` is answered `Busy` and counted in `refused.busy`.
- **`/stats`** gains `egress.month_bytes`, `egress.budget_bytes` and
  `cert_loaded_at` (unix seconds of the last certificate load, `null`
  without TLS), in the crate docs' table, which 2619 reads.
- `crates/server/README.md` and the crate docs say how TLS reloads and
  what the guard counts.

**Out (do not do):**

- Certbot, systemd, the firewall and the production config: 2618.
- Reading a certificate's expiry: 2619 reads it from the handshake.
- HTTP/2, ALPN, client certificates, UDP, WebTransport, compression.
- A TLS cargo feature: the crate never reaches a game's client build
  (rule 13 holds through the game's `server` feature, 2789).

**Estimated size:** about 1,400 lines (code 600, tests 650, docs 150),
doubled from the steps' count.

**Split:** past 1,000 lines, split off steps 4–6 (the cost guard, its
state file and `set_open`) into a new ticket written with the
`write-ticket` skill, blocked by this one, and added to the `blocked_by`
of 2618 and 2619.

## Implementation steps

1. `Cargo.toml`: `tokio-rustls`, `rustls`, `rustls-pki-types` with their
   features audited; `rcgen` as a dev-dependency (MIT OR Apache-2.0, on
   ring).
2. `TlsConfig`, its RON, and the resolver with its PEM loads.
3. The handshake in `conn::serve`, and the reload on SIGHUP beside
   `serve::signals`.
4. `Director::set_open` and its tests in `crates/net/src/director/tests.rs`.
5. The egress counter, the month function, the state file and its
   minute's save.
6. The refusal, `/healthz`'s `budget` and `/stats`' new fields.
7. The tests below, and the docs.

## Acceptance criteria

- [ ] A TLS handshake works with an `rcgen` self-signed certificate, and
      a client plays a room over it.
- [ ] On Unix, a SIGHUP after rewriting the files serves the new
      certificate to the next connection; one after writing a file that
      doesn't parse keeps the old one and logs one line.
- [ ] With the egress budget set below what was sent, `Play` gets
      `Busy`, `/healthz` is `503 budget`, and a player already seated
      keeps getting steps.
- [ ] The state file survives a restart (`/stats` reads its count), and a
      state file of an earlier month reads as 0.
- [ ] `/stats` holds the new fields as the docs list them.
- [ ] `cargo tree -p shuyi-server -i aws-lc-rs` and `-i webpki-roots`
      find nothing; `cargo deny --all-features check` passes.
- [ ] 2616's tests pass unchanged.
- [ ] It builds and its tests pass on Linux and Windows GNU; the signal
      tests run on Unix only.
- [ ] The book's chapter is updated (2854, 2856), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `TlsConfig`'s RON (with and without `tls`, an unknown field
  refused); the month function over leap years (2024-02-29, 2100 not a
  leap year), the turn of a year and the epoch; the egress counter's
  arithmetic and its month's reset; `Director::set_open`.
- Integration, in `crates/server/tests/`, on `127.0.0.1:0`: the TLS
  play, the budget's refusal, the state file's restart and its old
  month. The SIGHUP test in a test program of its own
  (`tests/reload.rs`, Unix): a signal reaches the whole process, and
  `tests/signals.rs`' SIGTERM stops every server in its program.

## Completion notes
