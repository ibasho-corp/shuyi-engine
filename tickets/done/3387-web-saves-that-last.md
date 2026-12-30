---
id: "3387"
title: "Web saves that last: the page asks to keep its storage, reports its use, and moves to IndexedDB past localStorage"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3387 — Web saves that last

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game whose web
   build keeps weeks of play in one save. The request is this engine
   ticket.
2. **The job:** a web player's save isn't evicted by the browser, and a
   save larger than `localStorage` holds still saves.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `WebStorage` (`crates/app/src/storage/web.rs`,
   with the plugin `crates/cli/web/storage.js`, 3033) is `localStorage`
   only: about 5 MB a site, and best-effort, so the browser may clear it
   under storage pressure. 3033's Out and 3043's Out both leave
   IndexedDB to a ticket of its own; this is it. The `persist()` request
   sits inside parked 2607 (cloud sync), which waits on Nick's 3527, so
   no game gets it.
5. **An example from another genre:** a long web roguelite's profile
   and unlocks; a web city builder's large map save.

Amended 2026-12-22 (audit): the store respects 4332's mark for which copy
of the game owns the saves.

## Nick input

None.

## Open questions

- Q1 [fact] What is 3033's plugin pattern? | default: a `VERSION` in both files and a test comparing them | settled by doc: `tickets/done/3033-*`, `crates/cli/web/storage.js`
- Q2 [technical] (needs Q1) What size moves a value to IndexedDB? | default: over 1 MB, or a quota error | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) How does the loader await IndexedDB? | default: it reads the store before starting the wasm | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] What are the setting's and the facts' names? | default: `PERSIST_STORAGE`, `storage_used`, `storage_quota` | settled by agent: Scope, *Settled by the cold read*
- Q5 [technical] (needs Q3) How does an async write survive `pagehide`? | default: the transaction starts synchronously in the event | settled by agent: Scope, *Settled by the cold read*
- Q6 [fact] Does CI have a headless browser for the 10 MB check? | default: no; a manual check | settled by doc: it does, `tools/web-check/js-tests` (3598, `crates/cli/web/README.md`, *Checked in CI*)

## Scope

**In:**
- `storage.js` calls `navigator.storage.persist()` once, at the first
  write, where the browser has it. A `GameData` setting turns it off.
  The answer (granted, refused, not asked) is logged.
- `navigator.storage.estimate()`'s usage and quota go to the log and to
  `ctx.platform`'s facts (ADR-0060), read at start.
- An IndexedDB-backed store behind the same synchronous `Storage` trait
  (`crates/ui/src/storage.rs:37`), through an in-memory cache:
  - loaded before the first frame (the page's loader awaits it);
  - written through, asynchronously, in write order;
  - flushed inside the page's hide and close events.
- It is used once `localStorage` answers full, or a value passes a size
  limit set in the plugin. The keys move once, and a marker key records
  the move.
- The plugin's `VERSION` goes up by one in both files, as 3033's pattern
  does.
- **From 3043 (done):** `lifecycle.js` runs a frame of the game, its save
  included, inside `pagehide` and `visibilitychange`. It loads before
  `storage.js`, so a flush `storage.js` hangs on the same two events runs
  after that save and takes it along.
- **Either order with 2607:** if 2607 is done, its `persist()` request
  and `shuyi_storage_persisted` are there: keep them and add only the
  setting and `estimate()`; if not, this ticket adds the request, and
  2607 leaves it out.
- **Either order with 4332:** if 4332 is done, the IndexedDB store checks
  its mark (which copy of the game owns the saves) before it writes the
  cache and before each flush, and a copy that lost it writes nothing; if
  not, nothing to do (4332 adds the check to the store it finds).

- **Settled by the cold read:**
  - A value larger than 1 MB, or a quota error, moves the store to IndexedDB; the limit is a constant in `storage.js`.
  - The page's loader opens and reads the whole IndexedDB store into the cache before it starts the wasm, so the first frame's reads are synchronous.
  - The setting is `GameData::PERSIST_STORAGE: bool = true`; the facts are `storage_used` and `storage_quota`, in bytes, in `ctx.platform` (ADR-0060).
  - The flush starts its IndexedDB transaction synchronously inside the event, writing the cached values; a browser that kills the page mid-write keeps the last committed transaction.
  - The plugin's cases, the 10 MB one among them, run in CI's headless Chromium (`tools/web-check/js-tests`, 3598); a whole web build is checked by hand.

**Out (do not do):**
- Cloud sync (2607).
- Compression of saves.
- The Origin Private File System.

**Estimated size:** about 1,300 lines (code 600, tests 500, docs 200).

**Split:** past 1,000 lines, split off the IndexedDB store and the move
of the keys (steps 3–4) into a new ticket.

## Implementation steps

1. Read 3033's plugin pattern (`storage.js`, `web.rs`, the plugin
   version test), and 3043's lifecycle.
2. Add `persist()`, its setting, and `estimate()` to `storage.js` and
   `web.rs`, with the facts in `ctx.platform`.
3. Write the IndexedDB store with its cache, write-through and flush.
4. Write the one-time move from `localStorage`, with its marker.
5. Write the docs page "Web saves that last" in the book's saving
   chapter.

## Acceptance criteria

- [x] A 10 MB value saves and loads on the web build (a manual browser check in the completion notes, or a headless one if CI has one).
- [x] The keys move from `localStorage` once and only once (a test over a fake JS side).
- [x] A forced quota error from `localStorage` moves the store to IndexedDB and the write succeeds.
- [x] `persist()` is called at most once per profile, and never with the setting off.
- [x] The `shuyi-cli` test that keeps the JS plugin and Rust in step passes with the new `VERSION`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: Rust over a fake JS side: the cache, the move and its marker,
  the fallback on a quota error.
- Integration: the plugin version test; a headless browser check if CI
  has one, else a manual check written in the completion notes.

## Completion notes

- **`storage.js`** (version 2) keeps saves in `localStorage` until a value is
  over 1 MB or `localStorage` is full, then moves the game's keys to
  IndexedDB, once, in one transaction with a marker. Its cache is read before
  the game starts, writes start their transaction in the call, and the page's
  hide and close start what waits. The layout and the rules:
  [ADR-0278](../../docs/adr/0278-web-saves-move-to-indexeddb-when-they-outgrow-localstorage.md).
- **`LocalStorage::write`** (Rust) asks for the move and writes again.
- **`navigator.storage.persist()`** is asked at the first write, once for the
  site, and logged; `GameData::PERSIST_STORAGE = false` turns it off.
  `PlatformFacts::storage_used` and `storage_quota` hold
  `navigator.storage.estimate()`'s answer, also logged.
- **Tests:** the move, its triggers and its failures over the fake
  (`local_storage.rs`), and eleven cases of `storage.js` in a real browser
  (`tools/web-check/js-tests`): 10 MB written and loaded by the next page,
  the move once and only once, a forced quota error, a page closed before
  the old keys were cleared, a refused transaction told and tried again,
  IndexedDB missing or never answering, the persist question once, an
  estimate refused, and a start that throws after the last read.
- **An error the game's start throws** inside the estimate's promise (found
  by SonarCloud) goes to `console.error`, where the shell hears it: the page
  stayed on "Loading" before. No save was at risk.
- **By hand**, on Hello, Grid's release web build (at 8868937ee) with a
  throwaway 10 MB write in `main`, in the desktop app's browser: the first
  page wrote it, the next read back 10,485,760 bytes, equal, and the game ran.
  `localStorage` held only the marker, and the browser's answer to the persist
  question ("refused", on localhost) was logged and kept. A release build
  logs no `info` line of Rust's, so the storage's use shows in a debug build's
  log.

Deviations:
- **Saves this page can't read are an error**, not in the ticket: when
  IndexedDB doesn't open, or another tab moved the saves, a read answered "no
  save" would have let a game start over and write over them. The marker is
  therefore in `localStorage` too.
- Q6's settled fact was wrong: CI has had a headless browser since 2019 and
  JS tests since 3598, so the 10 MB check runs there as well as by hand.
- `PERSIST_STORAGE` is a constant of `GameData`, as the ticket settled, so a
  game on the short path (`BasicGame`), whose data is the engine's, always
  asks. No ticket: no game has asked to turn it off.
- Past the **Split:** point of 1,000 lines: the IndexedDB part was finished
  and tested before the count passed it, and the setting, the version and the
  error codes are shared by both halves.

Behaviour: shuyi-app: a web game's saves move to IndexedDB, once, when a value is over 1 MB or `localStorage` is full, where the write failed before; a build made before this one no longer sees them
Behaviour: shuyi-app: a web build asks the browser to keep the site's storage at its first write (Firefox asks the player), unless `GameData::PERSIST_STORAGE` is `false`
Behaviour: shuyi-app: the web's storage errors say "the browser's storage is full" and "the browser's storage failed" for "localStorage is full" and "localStorage failed"; "localStorage is turned off or blocked in this browser" stays
Behaviour: shuyi-app: the web shell's `index.html` starts the game through `shuyi_storage_ready`; a page of a game's own must do the same, or a moved game's first reads can answer an error
No break: the constant, the two facts and `with_storage_usage` are additions. The game's code was searched for `localStorage is`, `localStorage` and `shuyi_fetch_pack`: its one constant of an error's text (`REFUSED`, `crates/ui/tests/it/save.rs`) is the text that stays.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 3254, 2766, 2794, 3251, 3283 (each adds beside this one in `ctx.rs`, `saves-and-settings.md` or `book-budget.ron`; whoever lands second merges `main`)
Coordinated: 3205 (told, no overlap named)
Coordinated: 2314 and 4630 only wait, not told (one line each in `saves-and-settings.md`)
Follow-ups: 4743 (a flaky test of `shuyi-cli` met on the way, not of this change), 4745 (`pack-file.js` can lose an error the game's start throws)
