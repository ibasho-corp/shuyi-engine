---
id: "3387"
title: "Web saves that last: the page asks to keep its storage, reports its use, and moves to IndexedDB past localStorage"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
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
- Q6 [fact] Does CI have a headless browser for the 10 MB check? | default: no; a manual check | settled by agent: Scope, *Settled by the cold read*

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
  - CI has no headless browser for this: the 10 MB check is manual, and its result goes in the completion notes.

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

- [ ] A 10 MB value saves and loads on the web build (a manual browser check in the completion notes, or a headless one if CI has one).
- [ ] The keys move from `localStorage` once and only once (a test over a fake JS side).
- [ ] A forced quota error from `localStorage` moves the store to IndexedDB and the write succeeds.
- [ ] `persist()` is called at most once per profile, and never with the setting off.
- [ ] The `shuyi-cli` test that keeps the JS plugin and Rust in step passes with the new `VERSION`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: Rust over a fake JS side: the cache, the move and its marker,
  the fallback on a quota error.
- Integration: the plugin version test; a headless browser check if CI
  has one, else a manual check written in the completion notes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
