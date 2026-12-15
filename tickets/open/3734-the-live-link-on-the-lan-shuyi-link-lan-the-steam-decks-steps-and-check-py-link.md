---
id: "3734"
title: "The live link on the LAN: SHUYI_LINK_LAN for a Steam Deck or a second machine, its steps, and check.py's link mode for the web build"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2522"]
nick_input: none
completed:
---

# 3734 — The live link on the LAN, the Deck's steps, and `check.py link`

## Context

Split from 2522 by its **Size** clause: 2522 built the web build's live
link (`crates/cli/web/net.js`, `crates/app/src/web_socket.rs`,
`crates/app/src/page_link.rs`, the bridge `shuyi attach --serve` in
`crates/cli/src/contract/attach/serve.rs`, and
`shuyi_platform::link::Page` and `Request::Detached`), and its ADR,
[ADR-0190](../../docs/adr/0190-the-live-link-for-the-web-page-and-the-lan.md),
decides the LAN too (§6). This ticket builds the LAN half, the Deck's
steps and the web build's check in CI.

Why it matters: Nick wants Visions of Shuyi on the Steam Deck
(2026-10-15). Testing it at a desk today (3013) means the SteamOS Devkit
Client and MangoHud, with no screen stack, frame text or engine log. With
this, an agent or Nick at the computer reads the Deck build's screens and
log, takes its real picture and presses its keys.

**From 2522 (done):**
- The native listener is `crates/app/src/link.rs`: `decide` (a pure
  function of `SHUYI_LINK` and `DEBUG_TOOLS`), `token`, `Listener::bind`
  on `Ipv4Addr::LOCALHOST`, and `impl LinkEnd for Listener` (the trait
  in `crates/app/src/lib.rs` the web page's end implements too). Its log
  lines are `log::` calls with the target `"platform"` (3041).
- `tools/web-check/check.py` has `boot`, `frame` and `capture` modes, run
  by CI's `web-render` job. Hello, Grid's `shuyi.ron` `web` part lists
  `link` among its features, so `cargo shuyi web --link` builds its link
  build; the page dials out only with `#link=…&token=…` in its address.
- 2522's manual run in the browser pane is in its PR.

## Nick input

None.

## Scope

**In:**
- **The LAN, for native builds** (`crates/app/src/link.rs`), as
  ADR-0190 §6 says:
  - `SHUYI_LINK_LAN=<port>` binds `0.0.0.0:<port>` (every IPv4
    interface) instead of loopback. It is never the default. With both
    `SHUYI_LINK` and `SHUYI_LINK_LAN` set, it logs an error and listens on
    neither. The choice is `decide`'s, still a pure function, tested;
  - when it starts, it logs the port and the token, and a warning: any
    machine on the network that has the token can read this debug
    build's frames and send it input;
  - `SHUYI_LINK_TOKEN` (16 characters or more) is how a developer sets
    the token in the Deck's launch options: `SHUYI_LINK_LAN=7878
    SHUYI_LINK_TOKEN=<token> %command%`;
  - `crates/app/src/lib.rs`'s test `only_the_link_feature_reads_shuyi_link`
    still holds (the new variable is named in `link.rs` and `lib.rs` only).
- **The Deck's steps:** if 3012 is done, `docs/targets/steam-deck.md`
  gains "Attaching from your computer": the launch options above, how to
  find the Deck's address, and `shuyi attach <address>:7878 --token
  <token>`. If not, the steps go in `docs/contract.md`'s "Attaching to a
  running build", and 3012 links them (edit requested there).
- **`docs/contract.md`**'s "Attaching to a running build" gains the LAN
  (`SHUYI_LINK_LAN`, the warning, a firewall that may ask).
- **`tools/web-check/check.py link <dir>`** (2019's checker): it starts
  `shuyi attach --serve`, opens Hello, Grid's link build (`cargo shuyi
  web --link`) with the hash it prints, runs `shuyi attach … --act
  Confirm --json`, and checks that the screens changed. CI's
  `web-render` job runs it, and `crates/cli/web/README.md`'s *Checked in
  CI* lists it.

**Out (do not do):**
- the bridge on the LAN: it binds loopback only (ADR-0190 §7);
- TLS, the internet, finding builds on the LAN by themselves (1143);
- anything of the web page's link 2522 built.

**Estimated size:** about 450 lines (code 150, tests 150, `check.py` 80,
docs 70).

## Implementation steps

1. Read ADR-0190, `crates/app/src/link.rs` and its tests, and
   `tools/web-check/check.py`.
2. Add `SHUYI_LINK_LAN` to `decide` and `start`, with the tests.
3. Write the Deck's steps and the contract's section.
4. Add `check.py link` and its step in `web-render`.
5. Attach to a native build with `SHUYI_LINK_LAN` from a second machine
   or the Deck, or else through this machine's LAN address.

## Acceptance criteria

- [ ] A native build with `SHUYI_LINK_LAN` is attached from a second
      machine or a Deck on the same network, noted in the PR. With no
      second machine, it is attached from the same machine through its
      LAN address, and the PR says so.
- [ ] `SHUYI_LINK` and `SHUYI_LINK_LAN` together listen on neither (a
      test).
- [ ] The LAN listener's address is `0.0.0.0`, and a client reaches it
      (a test).
- [ ] CI's `web-render` runs `check.py link`, which presses Confirm in
      Hello, Grid's link build through `attach --serve` and sees the
      screens change.
- [ ] The Deck's steps are in `docs/targets/steam-deck.md` or
      `docs/contract.md`, as the scope says.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the LAN decision (`SHUYI_LINK`, `SHUYI_LINK_LAN`, both, neither,
  no debug tools).
- Integration: the LAN listener's address is `0.0.0.0`, and a client
  reaches it.
- CI: `check.py link` in `web-render`.
- Manual: a second machine or a Deck on the LAN.

## Completion notes
