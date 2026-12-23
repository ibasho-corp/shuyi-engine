---
id: "2638"
title: "shuyi-server admits players from the countries a game allows: a country table from a free file, checked when a connection opens, a refusal the game can show, and nothing kept"
type: feature
milestone: "Engine: networking"
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2616", "2640", "2618", "2790"]
nick_input: none
completed:
---

# 2638 — Admit players from the countries a game allows

> **Waits for trails online** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.7): delve pauses until trails, the small online game, runs on a real server (2618) and is played from its title screen (2790).

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`, *delve is offered
  in the United States only*): unfiltered chat between strangers may
  bring duties under the UK's Online Safety Act or the EU's Digital
  Services Act, and Nick chose to offer delve in the US only rather than
  spend on it: "if that means georestricction to US only then yea".
- The check is by the connection's address. A VPN gets around it, and
  the decision says so: it shows delve isn't offered elsewhere, and that
  is as far as it goes.
- What 2616 gives: one port; the address counted for `per_ip`, from the
  socket or, with `behind_proxy`, from `CF-Connecting-IP` or
  `X-Forwarded-For`; addresses kept in memory only, never logged or
  written. The director refuses a player with 2615's `Refusal` (`Busy`
  and the rest) on its wire. 2636's `run_world` refuses with `Busy` and
  closes.
- **The country table:** DB-IP's *IP to Country Lite*, a free monthly
  CSV of address ranges with country codes, IPv4 and IPv6, under CC BY
  4.0 as last known (credit "IP Geolocation by DB-IP", with a link).
  **Not checked on this commit:** check the licence and the file's form
  on the day. If the licence is no longer a permissive one with
  attribution only, stop and ask Nick (`ask-nick`) before using another
  source. GeoLite2 is not an option without Nick: its own licence
  agreement and its account. The file is server data, never shipped in a
  game, and never committed to this repository (tests use a tiny table of
  our own).
- **Either order with 2636:** if 2636 is done, `run_world` checks too,
  and a refused connection gets the world wire's `Refused(Region)` before
  the close; if not, nothing to do here for worlds (2636 then calls this
  ticket's `CountryGate` the same way).
- `grep -rnw` over `tickets/open` for `CountryGate`, `allowed_countries`,
  `Region`: none.

**Who uses it**: any game on `shuyi-server` whose owner offers it in some
countries only: an online world with chat (delve), a game with a prize
or a sale that some countries' rules forbid, or a game kept to the
regions its owner can support.

Amended 2026-12-22 (audit): the gate checks the address `http::counted`
returns, not the proxy header's first, which a client writes itself.

## Nick input

None.

## Scope

**In:** in `crates/server`, behind a feature `countries` (off by
default: rule 13).

- **`CountryGate`**: built from a CSV of `start,end,country` rows and an
  allow list of ISO 3166-1 alpha-2 codes. It keeps only the allowed
  countries' ranges, merged and sorted (two `Vec`s, IPv4 as `u32`, IPv6
  as `u128`), so the table for one country is small. `allows(IpAddr) ->
  bool` is a binary search. An address in no range is refused. A loopback
  or private address is allowed only with `allow_local: true` (the dev
  config's default, never production's).
- **`ServerConfig`** (2616) gains `countries: Option<CountriesConfig {
  allow: Vec<String>, table: PathBuf, allow_local: bool }>`. `None`, the
  default, checks nothing.
- **When:** right after the request head of `/play`, before the
  connection joins the director or the world. The address is the one
  `http::counted` returns (`crates/server/src/http.rs`): the socket's
  own, or, from the trusted proxy, the one its header names, which for
  `X-Forwarded-For` is the right-most; the ones before it are whatever
  the client wrote. `conn::route` calls `counted` once for each `/play`
  and gives the result to the gate always, and to `Slot::count_as` only
  when the socket is the proxy's, as today (another socket was counted
  when it was admitted). Nothing else reads the header. A refused
  connection is upgraded, sent its kind's refusal, and closed: for rooms,
  2615's `Refusal` gains `Region`; for worlds, see the either-order
  clause above. So the game can show a reason, which a browser can't read
  from a failed upgrade. `/healthz` and `/stats` are not checked (2619's
  watch reaches them from anywhere).
- **Reloading:** the table is read at start and on SIGHUP (2640's
  reload of the certificate). A table that doesn't parse keeps the old one and logs one
  line. A start with no readable table refuses to start when `countries`
  is set: a server that would admit everyone by mistake never runs.
- **Nothing kept:** the country is looked up and dropped. `/stats` gains
  a count of refusals by region, a number only, and logs count them a
  minute. Never the address, never the country of a person.
- **Size:** the parser takes the CSV, at most 64 MiB, row by row. Memory
  with the US alone is measured and written in the crate's docs.
- **Tests:** a fixture table of our own (`crates/server/tests/countries.csv`,
  a few made-up ranges with two country codes), the binary search at
  range edges, IPv4 and IPv6, a proxy header, a refused connection
  seeing `Region`, and a bad table at start and at reload.
- **Docs:** `crates/server/README.md`'s *Countries* section: what it
  does, what it can't (VPNs), the file's source and its credit line.

**Out (do not do):**
- Fetching the file monthly on the host (3609's systemd timer).
- Delve's notices and its refusal screen (3607).
- A paid lookup service or a vendor's API (costs money, Nick's).
- Checking a provider account's country (OAuth gives none).

`CountriesConfig` is `#[non_exhaustive]`. `Refusal::Region` is additive:
`shuyi_net::room::wire::Refusal` is `#[non_exhaustive]`
(`crates/net/src/room/wire.rs`, line 173, on this commit).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. Read `crates/server` (2616, 2640) whole: the request head, `per_ip`,
   the config, SIGHUP, and 2615's `Refusal`.
2. Check DB-IP Lite's licence and CSV form on the day; write both, dated,
   in the completion notes.
3. `CountryGate`: parsing, keeping the allowed ranges, the search.
4. The config, the check on `/play`, `Refusal::Region`, reloading.
5. Tests with the fixture; the README section.

## Acceptance criteria

- [ ] With `allow: ["US"]` and the fixture, an address in a US range is
      admitted, one in the other code's range is refused with `Region`,
      and one in no range is refused.
- [ ] The first and last address of a range are inside it; one past
      either end is not (IPv4 and IPv6).
- [ ] With `behind_proxy` and `X-Forwarded-For`, a request through the
      proxy with `<allowed>, <refused>` is refused and one with
      `<refused>, <allowed>` is admitted; from a socket that isn't the
      proxy's, the header changes nothing.
- [ ] A start with `countries` set and no readable table fails with the
      reason; a bad table at SIGHUP keeps the old one.
- [ ] No log line and no file holds an address or a country of a
      connection (a test captures the log); `/stats` shows only a count.
- [ ] The server builds without the `countries` feature, and `cargo deny
      check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `CountryGate`'s parser and search (edges, merges, IPv6).
- Property (proptest): for random ranges and addresses, `allows` agrees
  with a linear scan; random CSV bytes never panic.
- Integration: a refused and an admitted client over sockets, directly
  and through a proxy header with two addresses in each order.

## Completion notes
