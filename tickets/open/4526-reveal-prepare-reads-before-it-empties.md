---
id: "4526"
title: "shuyi reveal prepare reads every source before it empties the old kit, and a failed prepare can be run again"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/reveal/kit.rs", "crates/cli/src/reveal/tests.rs"]
---

# 4526 — `shuyi reveal prepare` reads its sources before it empties the old kit

## Context

`shuyi reveal prepare` (ADR-0116) copies the approved captures, their
encodes and the receipts into a kit and seals it with a digest the
developer publishes. `prepare` (`crates/cli/src/reveal/kit.rs`:407) checks
the game's name and the store's address, then calls `ready` (:419), which
removes the earlier kit and makes empty `captures/` and `receipts/`
folders (:305-324). Only then does it copy the captures, hash the
artifacts, read `SHA256SUMS` and load the salts (:422-437). Read from the
code on 2026-12-22, not run. One mistyped path in `shuyi.ron`'s `reveal`
part gives:

1. **The next run is refused, on a first use too.** The failed run leaves
   two empty folders and no `reveal.ron`. `emptiable`
   (`contract/paths.rs`:137) finds a folder that isn't empty and isn't
   proven, so `prepare` answers "holds files and no kit: name an empty
   folder". The maker mends the path and stays blocked until they delete
   the folder by hand.
2. **The earlier kit is gone with no new one in its place.** The default
   folder is `dist/reveal`, which a new game's `.gitignore` leaves out of
   git. ADR-0116 tells the developer to keep an archive copy, and a
   `prepare` that works replaces the old kit by design, so the loss is a
   kit not archived yet.

A smaller fault in the same function: `keep` (:248) compares names by
exact case. `a/Shot.png` and `b/shot.png` are both taken. On Windows and
macOS the second copy writes over the first, `prepare` reports success,
and the kit fails its own `reveal verify`.

**Last fixed:** 4077 (done) fixed this class for `bake --audio`:
`ready_audio` (`contract/bake.rs`:467) reads its sources first and writes
its marker straight after emptying. It moved `reveal` onto `readied`, the
shared check of the folder, but kept `reveal`'s old order. ADR-0253 says
nothing is removed until the arguments are checked.

## Nick input

None.

## Scope

**In:**
- `prepare` in this order: the folder is judged (`emptiable`, removing
  nothing), every source is read, hashed and named, and only then is the
  folder emptied and the files copied.
- An empty `reveal.ron` is written straight after the folder is emptied,
  as `bake --audio` writes its marker. It is the proof that lets the next
  `prepare` empty a kit that stopped half-way (a full disk, a kill), and
  `reveal verify` already fails such a kit: it has no seal and no manifest
  that reads.
- Two names that differ only in letter case are refused, naming both
  sources.
- A source inside the kit's own folder is refused: `prepare` would delete
  it before it copied it.

**Out (do not do):**
- Building the new kit in a sibling folder and renaming it. It needs a
  parent folder that can be written, an entry in `REMOVES_FOLDERS` and a
  rename Windows may refuse, and the order above covers the mistakes a
  maker makes. A disk that fills in the middle of the copy still loses the
  earlier kit; the next run works.
- The manifest's format, the digest and the kit's files: a kit made from
  the same sources is byte for byte today's.
- `reveal commit` and the salts file (4525 does it).

## Implementation steps

1. Split `ready` in two: `fit(root, dir)`, which calls `emptiable` and
   makes today's messages, and `ready`, which calls `readied`, makes the
   folder and writes the empty `MANIFEST` first, then the two folders.
   `prepare` calls `fit` where it calls `ready` now, so an unfit folder is
   still the first error (an existing test expects it before a doubled
   name).
2. `keep` becomes a plan and copies nothing: it checks the name (lower
   case in `taken`, the name as written in the `Kept`), checks that the
   source isn't under `dir` (`web::is_under` on `web::resolved` paths),
   hashes the source, and returns the `Kept` with its source path.
   `captures_of` and `builds_of` collect those.
3. The salts load moves up with them.
4. After `ready`, copy each planned file and hash the copy. A hash that
   isn't the planned one is an error: the source changed while the kit was
   made.
5. The rest of `prepare` stays as it is.

## Acceptance criteria

- [ ] For each kind of source in turn (a capture, an encode, an artifact,
      `sums`, a receipt, the salts): with a good kit there, a missing
      source fails `prepare`, the old kit still verifies with its old
      digest, and after mending the source `prepare` works. The same loop
      from no kit leaves no folder behind on the failure.
- [ ] A folder holding only an empty `reveal.ron` and `captures/` is
      prepared again, and `reveal verify` fails it before that.
- [ ] `a/Shot.png` and `b/shot.png` are refused on every system, and the
      message names both.
- [ ] A capture inside the kit's folder is refused and still there after.
- [ ] `the_committed_kit_is_what_prepare_writes` passes unchanged.
- [ ] Guard: the table test above, over every kind of source, is named in
      the completion notes' `Guard:` line.
- [ ] The completion notes have a `Behaviour:` line (`shuyi-cli`: the two
      new refusals, and a failed `prepare` keeps the earlier kit).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, in `reveal/tests.rs`: the table over the sources, from a good kit
  and from none; the half-made kit; the two names; the source in the kit.

## Completion notes

*(Filled in by the session that completes the ticket.)*
