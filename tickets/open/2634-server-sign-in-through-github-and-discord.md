---
id: "2634"
title: "shuyi-server signs players in through GitHub and Discord: OAuth with PKCE, the HTTPS routes, the code exchange, and a fake provider for tests"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2633", "2616", "2640"]
nick_input: none
completed:
---

# 2634 — Sign-in through GitHub and Discord on shuyi-server

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve signs
  players in through GitHub or Discord, keeping no password and no
  email.
- 2633 keeps accounts, sessions and sign-ins as pure data. This ticket
  is the I/O in `shuyi-server` (2616): routes on the server's one port,
  the code exchange with the provider, the server's secret, hashing and
  random tokens.
- **The flow** (OAuth 2.0 authorization code with PKCE, RFC 6749 and RFC
  7636), the same on desktop and the web, with no redirect back into
  the game:
  1. The game, connected over its WebSocket, sends `SignIn { provider }`.
  2. The server makes a ticket (16 random bytes) and a PKCE verifier,
     calls `SignIns::begin`, and answers with a link,
     `https://<server>/auth/start?t=<ticket>`.
  3. The game opens the link in the player's browser (3356).
  4. `/auth/start` redirects to the provider's authorize page with
     `state=<ticket>`, the PKCE challenge, and the smallest scope
     (GitHub: none, which reads the public profile; Discord: `identify`).
  5. The provider sends the browser back to the redirect address with a
     `code`. The server exchanges it (with the client secret and the
     verifier), reads the user's id (GitHub `GET /user`, field `id`;
     Discord `GET /users/@me`, field `id`), and forgets the provider's
     token at once.
  6. It hashes `(provider, id)` with its secret into a `ProviderKey`,
     calls `Accounts::find_or_create`, makes a session token (32 random
     bytes), keeps its SHA-256, and sends the token to the waiting
     connection: `SignedIn { token, account, created }`. The browser
     page says, in the game's words from its config, that the player can
     go back to the game. When `find_or_create` answers `Banned`, no
     session is made and the waiting connection gets
     `SignInFailed(Banned)`.
  7. Next time, the game sends `Resume { token }` first.
- **The redirect address.** It is a setting, because an IP certificate
  (2618) may not be accepted by every provider as a redirect address
  (not checked on this commit; 3609 checks both providers on the day).
  So two ways back, both built and tested here:
  - `GET /auth/callback?code&state` on the server itself;
  - a static page on the game's GitHub Pages site (`auth.html`, written
    by 3607) that posts `code` and `state` to the server's
    `POST /auth/finish`; the server answers it with CORS for that one
    origin (`allowed_origin` in the config).
- What 2616 gives: one port, request heads read with `httparse`,
  `/play`, `/healthz`, `/stats`, anything else `404`; and 2640's rustls
  with `ring`, and `deny.toml` banning `webpki-roots` and `webpki-root-certs`
  (CDLA-Permissive-2.0, not allowed). So the outgoing HTTPS of the code
  exchange must verify the providers with the system's roots:
  `rustls-native-certs` (Apache-2.0 OR ISC OR MIT), never webpki-roots.
- `grep -rnw` over `tickets/open`: 2601 (parked) plans HTTP requests for
  *games* on the client; this is the server's own, and needs nothing of
  2601. `SignIn`, `Resume`, `SignedIn` are named by no other ticket.

**Who uses it**: any game on `shuyi-server` with accounts (2633's list).

## Nick input

None here. 3609 has Nick register the two OAuth apps and put their
client ids and secrets on the server.

## Scope

**In:** in `crates/server`, behind a cargo feature `accounts` (off by
default: rule 13, a server without accounts builds none of it).

- **`AuthConfig`** in `ServerConfig` (`#[non_exhaustive]`, `with_*`
  setters, read from the game's server RON):
  - `public_base` (the `https://…` the links start with);
  - per provider: `client_id`, and the **name of an environment
    variable** that holds the secret (never the secret in the file);
  - `redirect` (`ServerCallback` or `PagesPage { url, allowed_origin }`);
  - `secret_file`: 32 random bytes made on the first start (mode 0600 on
    Unix), the key of the `ProviderKey` hash; losing it loses every
    account, so 2637's backup copies it;
  - `signed_in_page`: a short text for the browser page (the game's
    words).
- **Routes:** `GET /auth/start`, `GET /auth/callback`, `POST
  /auth/finish` (a body of at most 1 KiB), with their limits: a ticket
  unknown or taken answers `400` and a plain page; per-address limits
  as 2616's.
- **The exchange:** an HTTPS client over the server's tokio and rustls.
  Pick one and say why in the completion notes: `hyper` 1 with
  `hyper-util` and `hyper-rustls` (MIT; Apache-2.0 OR ISC OR MIT), or
  `ureq` with default features off and native roots run on
  `spawn_blocking`. Either way: timeouts of 10 s, the provider's
  response at most 64 KiB, `cargo deny check` passing, and no
  webpki-roots. Each license is checked with `cargo deny check
  licenses` and named in the completion notes.
- **Hashing and tokens:** `sha2` and `hmac` (MIT OR Apache-2.0) for the
  token hash and the keyed `ProviderKey`; tokens and tickets from
  `getrandom` (MIT OR Apache-2.0). These stay in `shuyi-server`.
- **Wire messages:** `SignIn`, `SignInLink`, `SignedIn`, `Resume`,
  `Resumed`, `SignInFailed(reason)`, `SignOut`, `DeleteAccount`
  (answered `Deleted` after 2636 removes the player), in a
  `shuyi_net::account::wire` module (pure, so `WorldClient` users can
  speak it), with a version byte.
- **The fake provider for tests:** `shuyi_server::testing::FakeProvider`,
  a local HTTP server (plain, on 127.0.0.1) with an authorize page that
  redirects at once, a token endpoint that checks the verifier, and a
  user endpoint; `AuthConfig` can point a provider's three addresses at
  it (the addresses are settings with GitHub's and Discord's as
  defaults).
- **Logs:** a count line of sign-ins a minute; never a token, a code,
  an id, a key or an address.
- **Docs:** `crates/server/README.md`'s *Accounts* section: the flow,
  the settings, what is kept, and how a player deletes their account.

**Out (do not do):**
- Registering the OAuth apps, the secrets on the VM (3609, Nick).
- The game's sign-in screen and `auth.html` (3607); opening the link
  (3356).
- Emails, passwords, other providers (Steam, Google): `Provider` is
  `#[non_exhaustive]`, so a later ticket adds one.
- Keeping the provider's token or profile (name, avatar): never kept.
- Ratings, matchmaking (1148).

**Estimated size:** about 1,300 lines (code 700, tests 450, docs 150).

**Split:** past 1,000 lines, split off the Pages-page way back (`POST
/auth/finish`, CORS and its tests) into a new ticket that 3609 then
waits for; the server callback alone is enough to test with the fake
provider.

## Implementation steps

1. Read `crates/server` (2616) whole: the request head, the routes, the
   config, the tests.
2. `AuthConfig`, the secret file, the routes.
3. The exchange client and its limits.
4. The wire messages in `shuyi-net`, and their handling on a
   connection (a connection is signed in or not; 2636 seats only signed
   in players).
5. `FakeProvider` and the integration tests.
6. The README section; `cargo deny check`.

## Acceptance criteria

- [ ] Against `FakeProvider`, a test client signs in, gets a token,
      disconnects, and resumes with the token as the same account.
- [ ] A wrong PKCE verifier, a reused ticket and an expired ticket each
      fail the sign-in with a `400` page and `SignInFailed`, and create
      no account.
- [ ] A banned account that signs in again through `FakeProvider` gets
      `SignInFailed(Banned)`, and no session is added.
- [ ] Both ways back work: `/auth/callback`, and `/auth/finish` with the
      allowed origin; another origin gets no CORS header.
- [ ] The saved accounts' bytes hold no provider user id (a test
      searches them for the fake user's id).
- [ ] No log line holds a token, a code or an address (a test captures
      the log).
- [ ] `cargo deny check` passes, with no webpki-roots in the tree, and
      the server builds without the `accounts` feature.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the config's parsing and refusals (a secret written in the file
  instead of a variable name is refused), the routes' answers.
- Integration: `crates/server/tests/accounts.rs` with `FakeProvider`
  (every case above).

## Completion notes
