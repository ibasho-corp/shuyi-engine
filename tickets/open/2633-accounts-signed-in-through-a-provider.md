---
id: "2633"
title: "Accounts signed in through a provider, sans-IO: sign-in tickets, accounts keyed by a hash of the provider's id, sessions, bans and deleting an account"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2631"]
nick_input: none
completed:
---

# 2633 — Accounts signed in through a provider

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's players
  sign in through **GitHub or Discord** (OAuth), "just so we don't have
  to care about security". The server keeps no password and no email:
  per account, a keyed hash of the provider's user id, the character,
  mutes and blocks, and when it was last seen. A player can delete their
  account.
- This ticket is the pure half: what the server remembers about
  accounts and sign-ins, and the rules for them. 2634 is the I/O half in
  `shuyi-server` (the HTTPS routes, the code exchange with the provider,
  the hashing and the random tokens).
- 1148 (parked) plans "accounts, a matchmaking queue, Glicko-2 ratings
  and verified results". Its accounts become these: 1148 is amended to
  build its ratings on 2633's `AccountId` instead of its own.
- `grep -rnw` over `tickets/open` for `AccountId`, `Accounts`,
  `SignIn`, `Session`: 1148 (parked, amended as above), 2606 (parked:
  consent records, which name no account type) and this ticket's set.

**Who uses it**: any online game that keeps something per player on its
server: a shared world (delve), an online card game's collection, a
leaderboard that wants one entry per person (3054, parked), a slow
strategy game where you come back tomorrow.

Amended 2026-12-22 (audit): a ban now also stops a new sign-in and
outlasts a `delete`, the next id is saved, and one connection holds one
pending sign-in.

## Nick input

None. (Nick registers the OAuth apps in 3609.)

## Scope

**In:** `shuyi_net::account`, pure: no I/O, no clock (the time is passed
in as unix seconds), no randomness of its own (tokens and tickets are
made by the caller, 2634), no crypto (the caller hashes).

- **`Provider`**: `GitHub`, `Discord` (`#[non_exhaustive]`, so a game or
  a later ticket adds one).
- **`ProviderKey([u8; 32])`**: what the store keeps instead of the
  provider's user id: the caller computes a keyed hash of
  `(provider, user id)` with the server's secret (2634). The store never
  sees the id itself.
- **`AccountId(u64)`**, handed out in order, never reused: the next id
  is part of the saved bytes, so deleting the newest account and loading
  the table again doesn't give its id out twice.
- **`Accounts`**, the table:
  - `Account { id, provider: Provider, key: ProviderKey, created: u64,
    last_seen: u64, banned: Option<Ban>, sessions: Vec<Session> }`
    (`#[non_exhaustive]`);
  - `Session { token_hash: [u8; 32], expires: u64 }`; `session_days`
    (default 90) in `AccountsConfig`, renewed on each sign-in with the
    token (a rolling expiry); at most `sessions_max` (default 4) per
    account, the oldest dropped;
  - `find_or_create(provider, key, now) -> Result<(AccountId, Created),
    Banned>`: a banned player who signs in again through the provider is
    refused here, as `by_session` refuses their old token;
  - `by_session(token_hash, now) -> Result<AccountId, SessionError>`
    (`Unknown`, `Expired`, `Banned`);
  - `add_session`, `revoke_session`, `revoke_all`;
  - `ban(id, reason_key, until: Option<u64>)`, `unban(id)`;
  - `delete(id, now) -> Result<Deleted, Banned>`: removes the account,
    its key and every session; the caller removes what else it kept for
    that id (the world's player, 2636; the chat lists, 2635). A deleted
    account that signs in again is a new account with a new id. **While
    a ban runs** it changes nothing and answers `Banned`: the row stays,
    so a deletion never lifts a ban. Only an operator can ask for it
    then, since a banned player can't sign in; the caller may still
    remove the character and the chat lists. A ban with no end keeps the
    row until `unban`. The module's docs say so, and say that a player
    who deletes their account before being banned comes back as a new
    one.
- **`SignIns`**, sign-ins under way:
  - `begin(ticket: [u8; 16], waiting: PeerId, provider, verifier: [u8;
    32], now)`: a client asked to sign in; the ticket is the OAuth
    `state`, the verifier PKCE's code verifier (RFC 7636);
  - `take(ticket, now) -> Option<Pending>`: the provider came back;
    a ticket is taken at most once and expires after `ticket_secs`
    (default 600);
  - at most `pending_max` (default 64) at once; the oldest is dropped. A
    `PeerId` has at most one: a second `begin` replaces its first, so
    one connection can't push out everyone else's.
- **Saving:** `Accounts` serializes with 2631's byte form, with a version
  byte, so 2637 can write it. `SignIns` is never saved.
- **`accounts.ron` is not a thing:** no account data in any text file a
  person reads by accident; the store's bytes are written by 2637 only.

**Out (do not do):**
- HTTPS, the provider's endpoints, hashing, random tokens (2634).
- Writing to disk (2637).
- Passwords, email addresses, a password reset (Nick's decision).
- Ratings, a matchmaking queue (1148, parked).
- Chat mutes and blocks (2635 keeps those per `AccountId`).

`Account`, `AccountsConfig`, `Session` and `SessionError` are
`#[non_exhaustive]`; `AccountId` and `ProviderKey` are listed in
`tools/exhaustive.ron` as `plain`.

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. Read 2631's `world` module for the byte form and the layout of a
   sans-IO module in `shuyi-net`.
2. `account.rs`: the types, `Accounts`, `SignIns`, the config.
3. Tests, then the module's docs with a worked sign-in from `begin` to
   `by_session`.

## Acceptance criteria

- [ ] A sign-in's ticket can be taken once; a second `take` and a take
      after 600 seconds both give `None`. After 65 `begin`s from one
      peer, another peer's earlier ticket can still be taken.
- [ ] The same provider and key give the same `AccountId`; another
      provider with the same key bytes gives another account.
- [ ] A session works until `expires`, is renewed by use, and gives
      `Expired` after; a fifth session drops the oldest.
- [ ] A banned account's sessions, a `find_or_create` with its provider
      and key, and a `delete` all give `Banned` until `until`, then work
      again; `unban` ends it at once.
- [ ] After a `delete` that answers `Deleted`, nothing of the account is
      in the saved bytes (a test searches them for the key and the token
      hashes), and the same key signs in as a new id, after a save and a
      load too.
- [ ] Saved and loaded `Accounts` are equal; a newer version byte is an
      error, not a panic.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `account/tests.rs` (every case above).
- Property (proptest): random sequences of create, session, ban, delete
  and save-load keep the table consistent (no session points at a
  deleted account; ids never repeat; no key under a running ban gets a
  session).

## Completion notes
