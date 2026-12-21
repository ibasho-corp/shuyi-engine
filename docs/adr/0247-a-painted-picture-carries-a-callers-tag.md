# ADR-0247: A painted picture carries a caller's tag: bytes saying what it was made from, beside its pixels and copied with them

- **Status:** Accepted
- **Date:** 2026-12-20
- **Related tickets:** 4151 (this), game#1550 (the request), game#1552
  (the game drops its workaround)
- **Extends:** ADR-0078 §1–§3 (a picture carries a tag its maker sets, the table answers for a tag, and the tag comes along where a picture is copied)
- **Governs:** `crates/ui/src/frame/painted.rs`

## Context

ADR-0078 gave a `Painted` picture a revision, which counts writes: it
says *that* the picture changed, for the window's upload. Nothing says
*what* the picture shows. Two calls decide whether a picture is made:

- `PaintedTable::get_or_insert_with` makes one only when the table has
  none. It can't tell that the table's picture was made from older
  inputs.
- `PaintedTable::update` compares looks, so a skin makes its picture
  afresh each frame and pays an upload only when it differs. That needs
  the new pixels first, and making them is the cost a caller wants to
  skip.

So a caller whose picture is costly to make (the game's cloud shadows
over its battle map, game#1550; a platformer's minimap of the rooms
seen) had nowhere to keep "what this picture was made from" beside the
picture. Kept in the skin, the note stays behind when the buffer is
copied (`blit`, `set_backdrop`, `clone_from`, ADR-0078 §3): the picture
arrives in another table and the note doesn't. The game kept a 16-byte
label in one extra row of pixels it never drew, about 30 lines, with a
special case for a picture too narrow to hold it.

## Decision

1. **A `Painted` picture has a tag**: bytes of any length, empty when
   it has none, with no longest length. `Painted::tag()` reads it,
   `Painted::set_tag(&[u8])` copies one into the picture's own memory,
   and `Painted::tagged(self, &[u8])` is for the line that makes the
   picture. Setting a tag **doesn't move the revision**: no pixel
   changed, so nothing is uploaded.
2. **The table answers for a tag.**
   `PaintedTable::tagged_or_insert_with(id, tag, make)` returns the
   table's picture `id` when its tag equals `tag`. Otherwise it puts in
   the picture `make()` returns, tagged `tag` (a tag `make` set itself
   is replaced), as `insert` does, its revision past the old one's.
   `make` runs only then. **An empty tag matches nothing**: with an
   empty `tag`, or over a picture nobody tagged, `make` always runs, so
   an untagged picture is never taken for a tagged one.
3. **The tag comes along with the picture.** `clone` and `clone_from`
   copy it, and `insert` keeps the new picture's. `update` and `absorb`
   (what `blit`, a backdrop and the veil copy pictures with) give the
   table's picture the incoming tag also when the looks are equal and
   the table's pixels and revision are kept. Otherwise a picture made
   again from other inputs with the same pixels would keep its old tag
   in the frame's table, and be made again at every frame.
4. **The tag is not part of the look.** `fingerprint()` and the
   comparison `update` makes leave it out: no snapshot line changes,
   the tag is in no snapshot, `scene` or `frame-png` output, and
   `update` still skips an upload when only the tag differs. `Debug`
   shows ` tag=<n>B`, its length, only for a picture that has one.
5. **Equality includes it.** `Painted`'s `==` compares the tag with the
   rest: two pictures with equal pixels and different tags are
   different pictures, as they answer `tagged_or_insert_with`
   differently.

## Consequences

- A skin writes "is the table's picture the one for these inputs? If
  not, make it" in one call, and the answer holds in whatever buffer
  the picture was copied into.
- The public API grows by four methods and breaks nothing: `Painted`
  is `#[non_exhaustive]` with private fields.
- A picture costs one more empty `Vec` (three words); a tagged one, its
  tag's bytes, copied wherever the picture is.
- The caller must put every input in the tag. One left out shows an old
  picture with nothing to say so; the engine can't check it.
- A test of a tag reads `buf.pictures().get(id).map(Painted::tag)`, as
  the snapshot doesn't show it.

## Alternatives considered

- **A `u64` tag.** The caller would hash its inputs, and two inputs
  with one hash would show an old picture silently. Bytes hold the
  inputs themselves; a caller who wants a hash writes its eight bytes.
- **A generic tag (`Painted<T>`) or a `Box<dyn Any>`.** A type
  parameter on every table, buffer and painter for one caller's note,
  or a note that can't be compared or cloned without more traits.
- **The note kept in the skin.** It doesn't follow the picture into
  another buffer (the Context), which is what the game worked around.
- **The tag in the look** (in `fingerprint` and `update`'s comparison).
  Every tagged picture's snapshot line would change with its inputs'
  encoding, and a new tag over the same pixels would upload them again.
- **`make` sets the tag.** The caller would write the tag twice, once
  to ask and once to set, and a mismatch between the two would make the
  picture again at every frame.
- **A longest tag.** No reader needs a bound: the tag is compared and
  copied, never laid out.
