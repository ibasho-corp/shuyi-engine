# Costly pictures, and a frame shown small

Three rarer cases of `shuyi-screen`'s *Sprites or a painted picture*.

## A big picture changed in place

A big picture changed in place writes through `pixels_mut` (or
`palette_mut`) only in a frame that changes it: every borrow moves the
picture's revision, and while the picture is drawn every frame at one
size, the window uploads it again only when the revision moved. (A
picture left out for a frame is uploaded anew when it comes back.) A one-bit target dithers an RGBA or indexed picture as
it draws it; a one-bit picture shows as it is. Tests read the view; the
snapshot lists the picture as one line with its revision and a hash of
its pixels, so a test sees that it changed without reading it.

## A picture that is costly to make

A picture that is costly to make isn't made just to compare it: tag it
with the bytes it was made from, and ask for the picture of those
bytes. `buf.pictures_mut().tagged_or_insert_with(MINIMAP, &made_from,
|| paint(..))` returns the table's picture when its tag is `made_from`
and runs the closure only otherwise (an empty tag always runs it). The
tag (`Painted::tag`) is copied with the picture, isn't in the snapshot,
and holds the inputs themselves, not a hash of them.

## A frame shown small

To show a whole frame the game builds (a picture-in-picture of the
level, a replay's thumbnail, a live preview) inside a window of the
screen, make it a backdrop at half size:
`buf.set_backdrop_scaled(Rc::new(scene), window, (0.0, 0.0),
BackdropScale::Half)`. Mark the window's cells see-through
(`Cell::see_through`); a scene twice the window's size then shows
whole, its cells, glyphs and sprites each at half size, nearest pixel.
`set_backdrop` takes a whole zoom (1 to 4) instead. A frame has one
backdrop, and its scene's own backdrop isn't drawn. The one-bit target
draws a half-size backdrop at 1:1, from the same origin.
