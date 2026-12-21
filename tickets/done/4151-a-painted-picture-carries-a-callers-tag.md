---
id: "4151"
title: "A painted picture carries a caller's tag saying what it was made from, kept beside its pixels and copied with it"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 4151 — A painted picture carries a caller's tag

## Context

A request from the game.

1. **The game ticket:** game#1550
   ([its file](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/done/1550-cloud-shadows-over-the-battle-map.md),
   done in `ibasho-corp/visions-of-shuyi#1097`). It is not a blocker.
   game#1552 deletes the game's workaround once this is at the game's
   pin.
2. **The job in one sentence:** make a picture from a few numbers while
   the game runs, and make it again only when those numbers change.
3. **The friction numbers** (the row of 2026-12-20 in the game's
   `docs/engine/friction.md`, area `drawing`): estimate 400 lines,
   measured 360, net +300, ratio 0.9×. Signals: workaround yes, third
   copy no, budget no. Outcome 2 (engine ergonomics), ship and follow
   up: "a painted picture can't say what it holds (only its size, kind
   and a revision that counts changes), so the game keeps a 16-byte
   label in one extra row of pixels to know when to remake it (about 30
   lines)".
4. **The generic shape:** a `Painted` picture
   ([ADR-0078](../../docs/adr/0078-pictures-a-skin-paints-at-run-time-kept-in-the-frames-buffer-with-a-revision-rgba-indexed-or-one-bit-and-dithered-at-paint-time.md))
   carries a **tag**: a few bytes the caller sets when it makes the
   picture and reads back from the frame's table. The tag is not part of
   the pixels, and it comes along wherever the picture is copied.
5. **A game that isn't tactics:** a platformer draws a minimap of the
   rooms the player has seen. It makes the picture from the level's id
   and the set of rooms seen, and makes it again only when a room is
   added. It would write the same code: "is the table's picture the one
   for these inputs? If not, make it."

**What the engine has today** (`crates/ui/src/frame/painted.rs`, read at
`origin/main` 1244908a7; the game pins 702605f1, where `Painted` has the
same fields):

- `Painted` holds a revision, a size, a kind, its pixels, a palette and
  a mask. It answers `size()`, `kind()`, `revision()`, `pixels()`,
  `palette()`, `mask()` and `fingerprint()`.
- `PaintedTable` has `get`, `get_mut`, `get_or_insert_with`, `insert`,
  `remove`, `iter`, `len`, `is_empty` and `update`.
- The revision counts writes. It says *that* a picture changed, for the
  window's upload. It can't say *what* the picture shows.
- `update` compares looks, so a skin may make its picture afresh each
  frame and pay an upload only when it differs. That needs the new
  pixels first, and making them is the cost a caller wants to skip.
- `get_or_insert_with` makes a picture only when the table has none. It
  can't tell that the table's picture was made from older inputs.

So a caller whose picture is costly to make has nowhere to keep "what
this picture was made from" beside the picture. It could keep it in the
skin, but the table lives in the frame's buffer, and a buffer is copied
(`blit`, `set_backdrop`, `clone_from`): the picture arrives in another
table and the skin's note doesn't.

**What the game does instead**
(`crates/ui/src/map_view/sprite/drift/made.rs` at the game's `main`
012e4c81): it makes the picture one row taller than the frame it shows
and writes a 16-byte label into the start of that row (`label`,
`label_of`). It never draws the row. It has a special case for a frame
narrower than 4 pixels, which can't hold the label and is made again at
every frame. Searched in the game at 012e4c81 with
`grep -rn -E "pictures_mut\(\)|Painted::(rgba|indexed|one_bit)" crates`:
`made.rs` is the game's only code that makes a `Painted` picture.

## Nick input

None.

## Open questions

- Q1 [technical] Is ADR-0078 edited, or does a new ADR record the tag? | default: a new ADR with an `Extends:` line naming ADR-0078 | settled by doc: `.claude/skills/write-adr/SKILL.md` (*What it changes*)
- Q2 [technical] Who sets the tag in `tagged_or_insert_with`: the method, or `make`? | default: the method, after `make` returns, so the caller writes the tag once | settled by agent: Scope, *The table's question*
- Q3 [technical] When `update` or `absorb` finds an equal look and another tag, how does the tag move? | default: with `set_tag`, so the revision and the pixels' memory stay | settled by agent: Scope, *The tag comes along with the picture*
- Q4 [fact] Does the copy of a buffer's pieces (`glyph_buffer/copy.rs`) need code of its own? | default: no | settled by doc: `crates/ui/src/frame/glyph_buffer/copy.rs:110` (it absorbs a picture only where the receiving table has none of that name, so the picture arrives by `clone`, tag and all)
- Q5 [technical] How does `Debug` show a tag? | default: ` tag=<n>B` after the fingerprint, only when the tag isn't empty | settled by agent: Scope, *The tag is not part of the look*
- Q6 [technical] Does the book's snippet change `plasma`, or add an anchor? | default: a new anchor and its test; `plasma` stays | settled by agent: Scope, *Docs*
- Q7 [technical] Is there a longest tag? | default: no | settled by agent: Scope, *The tag*

## Scope

**In:**
- **The tag.** `Painted` gains a tag: bytes of any length, empty when
  the picture has none, with no longest length. Bytes, not one `u64`, because a `u64` makes the
  caller hash its inputs, and two inputs with one hash would show an old
  picture with nothing to say so. The game's label is 16 bytes plus the
  picture's size.
  - `Painted::tag(&self) -> &[u8]`;
  - `Painted::set_tag(&mut self, tag: &[u8])`, which copies into the
    picture's own memory and **doesn't move the revision** (no pixel
    changed, so nothing is uploaded);
  - `#[must_use] Painted::tagged(self, tag: &[u8]) -> Self`, for the
    line that makes the picture.
- **The table's question.** `PaintedTable::tagged_or_insert_with(id,
  tag, make) -> &mut Painted`: the table's picture `id` when its tag
  equals `tag`; otherwise the picture `make()` returns, tagged `tag`,
  put in as `insert` puts one in (its revision past the old one's).
  `make` runs only in the second case, and the method sets the tag on
  what it returns: a tag `make` set itself is replaced. **An empty tag matches nothing:**
  with an empty `tag`, or over a picture that has none, `make` always
  runs. So a picture nobody tagged is never taken for a tagged one.
- **The tag comes along with the picture:**
  - `Clone::clone` and `clone_from` copy it (both are written by hand
    in `painted.rs`), and `clone_from` keeps the tag's memory when the
    two are as long;
  - `insert` keeps the new picture's tag;
  - `update` and `absorb` give the table's picture the incoming tag
    **also when the looks are equal** and the table's pixels and
    revision are kept, with `set_tag`. Both skip a picture of an equal
    look today (`update` replaces only one that differs, and `absorb`
    returns), so both get new code. Otherwise a picture made again with
    other inputs and the same pixels would keep an old tag, and be made
    again at every frame.
  - Where `absorb` is called: `GlyphBuffer::absorb_pictures`
    (`crates/ui/src/frame/glyph_buffer.rs`), which `blit`,
    `set_backdrop_scaled` and the veil (`glyph_buffer/veil.rs`) use;
    and `glyph_buffer/copy.rs`, only for a picture the receiving table
    has none of, where the tag arrives by `clone`.
- **The tag is not part of the look.** `same_look` and `fingerprint()`
  leave it out, so no snapshot line changes
  (`crates/ui/src/frame/snapshot.rs`, `painted_line`, prints the
  fingerprint) and `update` still skips an upload when only the tag
  differs. `Debug` shows a tag only when the picture has one, as
  ` tag=<n>B` (its length in bytes) after the fingerprint.
- **Equality.** `Painted` keeps its derived `PartialEq`, which then
  includes the tag: two pictures with equal pixels and different tags
  are different pictures.
- **Docs:** the module doc of `painted.rs`; the section on painted
  pictures in the book (`site/content/learn/book/frame-and-skins.md`,
  with a new anchor and its test in `site/snippets/src/frame.rs`: the
  minimap of the Context, and the `plasma` snippet stays as it is); a
  line in the `shuyi-screen` skill's *Sprites or a painted picture*;
  and a new ADR that extends ADR-0078 (the `write-adr` skill: an
  `Extends:` line, never an edit of the old ADR's decision).
- **The public API** grows and doesn't break. `Painted` is
  `#[non_exhaustive]` with private fields and `PaintedTable`'s field is
  private, so the new field and the four new methods are additive: no
  `Breaking:` line. Nothing in the game must change. game#1552 moves the
  game's pin past this ticket and deletes the label row.

**Out (do not do):**
- a tag on `PaintedSprite` (the item placed in the frame) or on a
  sprite from an image file;
- the tag in a snapshot, in `scene` or in `frame-png`'s output: it is
  the caller's note, and a test reads it with
  `buf.pictures().get(id).map(Painted::tag)`;
- more than one picture per id, or a cache of older pictures;
- making a picture again for the caller on a timer;
- the game's code (game#1552).

**Estimated size:** about 220 lines (code 70, tests 110, docs 40).

## Implementation steps

1. Read ADR-0078 and `crates/ui/src/frame/painted.rs` with its tests
   (`painted/tests.rs`).
2. Add the field `tag: Vec<u8>` to `Painted`, after `mask`. Set it empty
   in `blank`. Copy it in `clone` and `clone_from`.
3. Add `tag`, `set_tag` and `tagged`. `set_tag` uses `clear` and
   `extend_from_slice`, so it keeps the memory.
4. In `PaintedTable`, add `tagged_or_insert_with` (look with `get`
   first, then `insert(id, make().tagged(tag))`). Make `update` and
   `absorb` carry the tag when the looks are equal: each skips such a
   picture today, and must still `set_tag` a tag that differs.
5. Leave `same_look` and `fingerprint` as they are, and say in their
   docs that the tag is not in them. Add the tag to `Debug` when it
   isn't empty.
6. Write the tests below.
7. Write the ADR and update the docs named in the Scope. Run
   `cargo xtask api` and commit what it lists.
8. Run the gates (`run-gates`).

## Acceptance criteria

- [x] A picture made with `tagged(b"a")` answers `tag() == b"a"`, and
      one never tagged answers an empty tag.
- [x] `set_tag` leaves `revision()` and `fingerprint()` as they were.
- [x] `tagged_or_insert_with(id, b"a", make)` twice runs `make` once;
      then with `b"b"` it runs `make` again, and the picture's revision
      is past the old one's.
- [x] With an empty tag, `tagged_or_insert_with` runs `make` at every
      call. Over a picture put in with `insert` and no tag, it runs
      `make` for any tag.
- [x] A buffer with a tagged picture, blitted into another buffer,
      leaves the same tag in the receiving table. So do `set_backdrop`
      and `clone_from`.
- [x] `update` with a picture of the same look and another tag keeps
      the table's revision and takes the new tag.
- [x] No existing snapshot changes.
- [x] A new ADR extends ADR-0078 and is in the index.
- [x] `cargo xtask api` shows only additions.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/ui/src/frame/painted/tests.rs`): one test for each of
  criteria 1 to 4 and 6; `Painted::clone_from` onto a picture with a
  longer tag and onto one with a shorter tag; `Debug` with and without
  a tag.
- Property: none.
- Snapshot / integration: criterion 5 (`blit`, `set_backdrop` and a
  buffer's `clone_from`) through `GlyphBuffer`, in
  `crates/ui/src/frame/tests.rs` or the buffer's own tests; the book's
  snippet runs as a test.

## Completion notes

Done as scoped. `Painted` has a tag (`tag`, `set_tag`, `tagged`), and
`PaintedTable::tagged_or_insert_with` answers for one. `clone`,
`clone_from` and `insert` bring the tag; `update` and `absorb` give the
table's picture the incoming tag also when the looks are equal, its
revision and pixels kept. `same_look` and `fingerprint` leave the tag
out; `Debug` ends ` tag=<n>B` for a tagged picture. ADR-0247 extends
ADR-0078. The book's *A picture the skin paints* gains the minimap
(anchors `minimap` and `test_minimap`), the `shuyi-screen` skill a
paragraph, and the module doc of `painted.rs` an example.

Deviations:

- `insert`, `update` and `tagged_or_insert_with` share one private
  function, `put`, for "over another, at a revision past the old one's";
  `update` and `absorb` set the tag through a private `carry_tag`, which
  calls `set_tag` only when the tag differs. What they do is as scoped.
- The buffer tests (`blit`, `set_backdrop`, `clone_from`) are in
  `crates/ui/src/frame/painted/tests.rs`, beside the blit and backdrop
  tests already there, not in `frame/tests.rs`.
- The ADR's row in the index is written by the adr-index bot on `main`
  after the merge (`write-adr`, step 5): this PR adds the ADR's file
  only.
- `absorb` copies a picture that differs into the table's own
  picture (`clone_from`, at a revision past the old one's) and no
  longer goes through `update`: CI's mutants found its guard made no
  difference while both paths ended in `update`.
- The book's page cap in `tools/book-budget.ron` went from 4,500 to
  4,650 words for the tag's two paragraphs, with its reason on the row;
  the tag is written in italics in the book, as the revision is, so it
  has no glossary row.
- `cargo xtask api` listed the four new methods and changed no file, so
  there was nothing of its to commit.

Nothing in the game must change: every new item is an addition, and a
picture nobody tags reads, compares and prints as before. Searched the
game with `gh search code --repo ibasho-corp/visions-of-shuyi
'pictures_mut'` and `'Painted'`: `crates/ui/src/map_view/sprite/drift/made.rs`
is its only code that makes a painted picture, and it tags none.

Coordinated: no answers. Told the sessions of 4243, 2429, 2431 and 4245
which files this ticket writes; none wrote back about an overlap.

Game: game#1552
Follow-ups: none
