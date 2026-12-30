# ADR-0278: A web game's saves move from localStorage to IndexedDB, once, when they outgrow it

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3387 (this), 3033 (our own `storage.js`), 3043 (the
  web's lifecycle), 4332 (a second copy of the game), 2607 (cloud saves)
- **Extends:** ADR-0060 §2 (two more facts, `storage_used` and `storage_quota`)
- **Governs:** `crates/cli/web/storage.js`, `crates/app/src/storage/web.rs`,
  `crates/app/src/storage/local_storage.rs`

## Context

`Storage` is synchronous: a screen reads and writes in its own frame. On the
web it was `localStorage`, which is synchronous too, holds about 5 MB for a
whole site, and may be cleared by the browser when the disk runs low. An idle
game with weeks in one save, or a builder with a large map, needs more room
and a promise. IndexedDB has the room, up to the site's quota, but answers
later, never inside the call.

## Decision

1. **Small saves stay in `localStorage`.** A write there is on disk when it
   returns, which IndexedDB can't say, so a game that fits changes nothing.
2. **A game moves whole, once.** When a value is over 1 MB (`LIMIT` in
   `storage.js`) or `localStorage` answers that it is full, Rust asks the
   plugin to move every key of the game's prefix, and writes again. It never
   moves back. Other games of the same site stay where they are.
3. **Where the saves are is on disk with them.** The database is
   `shuyi-saves`, its one object store `saves`, its keys and values those
   `localStorage` had. The key `<prefix>.moved`, which no game may write, says
   that the prefix's saves are there. The move is one transaction, the marker
   in it. The old keys leave `localStorage` only once it is complete, and the
   marker is then written there too. This layout is players' data: a change to
   it reads the old one.
4. **The page reads the database before the game starts**, into a cache the
   plugin answers reads from. It waits five seconds at most.
5. **A write starts its transaction inside the call.** While one runs, later
   writes wait and go together in the next, and `pagehide` or a hidden page
   starts what waits at once. A transaction that fails is logged, its keys
   wait for the next write, and that write answers the error.
6. **Saves that can't be read are an error, never "no saves".** A page that
   finds the marker in `localStorage` and no saves in its cache (IndexedDB
   didn't open, or another tab moved them since) answers an error to each read
   and write, so a game doesn't start over and write over them.
7. **The browser is asked to keep the storage** (`navigator.storage.persist()`)
   at the first write, once for the site: the key `shuyi.asked-to-keep` holds
   the answer. `GameData::PERSIST_STORAGE` turns it off.

## Consequences

- A write to a moved game returns before it is on disk. A browser killed in
  that moment keeps the saves as the last transaction left them, whole.
- Every start opens the database, also of a game that never moved, and holds
  a moved game's saves in memory. Games that share a site (itch.io's do) read
  each other's moved saves too, as the page doesn't know its game's prefix.
- Two tabs of a moved game each have a cache of their own, so one doesn't see
  what the other writes until it is loaded again. 4332 stops the older one.
- The page's cases run in a real browser: `tools/web-check/js-tests`.

## Alternatives considered

- **IndexedDB for every game** — each save would lose `localStorage`'s
  promise for room most games don't need.
- **Only the large value moves** — a game's saves in two places can disagree
  after a crash, where one transaction can't.
- **An asynchronous `Storage`** — every screen of every game would change,
  for the one platform that needs it.
- **The Origin Private File System** — its synchronous access works only in a
  worker.
