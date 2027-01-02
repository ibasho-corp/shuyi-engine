---
id: "4657"
title: "A painted picture taken out and put in again shows its new pixels"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4657 — A painted picture taken out and put in again shows its new pixels

## Context

Found by reading the code in 4629; not seen in a game. `shuyi-app`'s
`PaintedTextures::texture` (`crates/app/src/painted.rs`) uploads a picture
only when its revision or size differs from the uploaded one's. A picture
that a skin takes out (`PaintedTable::remove`) and puts in again before the
next frame is drawn starts its revisions over, so it can have the old
revision, the old size and other pixels. The window then keeps showing the
old pixels until the next write, while the raster shows the new ones.
`PaintedTable::insert` over a picture still there moves the revision past
the old one's and is right.

`Painted::clone_from` knows of this (`crates/ui/src/frame/painted.rs`), and
`App`'s compare of two frames reads the pixels
([ADR-0326](../../docs/adr/0326-a-repeated-frame-is-shown-from-a-texture.md)),
so only the upload trusts the revision.

## Nick input

None.

## Scope

**In:**
- A picture put in where one of that id was taken out never has a revision
  that one had: the table remembers the last revision of an id it let go.
- Every way a picture leaves and comes back: `remove`, `clone_from`'s
  `retain`, a buffer cleared, a picture copied in by `absorb`.

**Out (do not do):**
- Comparing pixels at the upload.

## Implementation steps

1. A failing test in `crates/app/src/painted.rs`: a table's picture drawn,
   removed, put in with other pixels, drawn.
2. Keep the let-go revisions in `PaintedTable`, and start a picture put in
   past its id's.
3. Look at each reader of `Painted::revision` (the one-bit renderers too).

## Acceptance criteria

- [ ] The test of step 1 passes for each way in the Scope.
- [ ] No snapshot changes but for a revision, each explained.
- [ ] The completion notes' `Guard:` names the test over every way a
      picture leaves and comes back.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the table's revisions; the upload.
- Property: over any inserts, removals and writes, an equal id, revision and
  size means equal pixels.

## Completion notes

*(Filled in by the session that completes the ticket.)*
