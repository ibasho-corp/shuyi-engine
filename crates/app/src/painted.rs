//! The textures of the pictures a skin paints at run time (ADR-0078),
//! without a window: one per [`PaintedId`], made the first frame the
//! picture is drawn, updated only in a frame whose revision differs from
//! the one uploaded (made again when its size changed), and dropped at the
//! end of a frame that didn't draw it. An upload takes the picture's
//! pixels as RGBA ([`Painted::rgba_into`]: an indexed picture through its
//! palette). Test builds count the uploads.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use shuyi_ui::frame::painted::{Painted, PaintedId};

/// A picture's texture and what it was made from.
struct Uploaded<T> {
    revision: u32,
    size: (u16, u16),
    /// The frame it was last drawn in ([`PaintedTextures::frame`]).
    drawn: u64,
    texture: T,
}

/// The painted pictures' textures (`T` is macroquad's `Texture2D` in the
/// renderer, anything in the tests).
pub(crate) struct PaintedTextures<T> {
    textures: HashMap<PaintedId, Uploaded<T>>,
    /// The frame being drawn, counted by [`end_frame`](Self::end_frame).
    frame: u64,
    /// The last upload's RGBA, its room kept for the next.
    rgba: Vec<u8>,
    /// How many times a texture was made or updated.
    #[cfg(test)]
    uploads: u64,
}

impl<T> PaintedTextures<T> {
    /// No textures.
    pub(crate) fn new() -> Self {
        Self {
            textures: HashMap::new(),
            frame: 0,
            rgba: Vec::new(),
            #[cfg(test)]
            uploads: 0,
        }
    }

    /// The texture of `picture`, the frame's picture `id`: the one there
    /// if it was made from `picture`'s revision and size; else updated
    /// with `update` if the size is the same, or made with `make`, each
    /// given the picture's pixels as RGBA.
    pub(crate) fn texture(
        &mut self,
        id: PaintedId,
        picture: &Painted,
        make: impl FnOnce(&[u8]) -> T,
        update: impl FnOnce(&T, &[u8]),
    ) -> &T {
        let (revision, size) = (picture.revision(), picture.size());
        let drawn = self.frame;
        match self.textures.entry(id) {
            Entry::Occupied(held) => {
                let old = held.into_mut();
                old.drawn = drawn;
                if (old.revision, old.size) != (revision, size) {
                    #[cfg(test)]
                    {
                        self.uploads += 1;
                    }
                    picture.rgba_into(&mut self.rgba);
                    if old.size == size {
                        update(&old.texture, &self.rgba);
                    } else {
                        old.texture = make(&self.rgba);
                    }
                    (old.revision, old.size) = (revision, size);
                }
                &old.texture
            }
            Entry::Vacant(room) => {
                #[cfg(test)]
                {
                    self.uploads += 1;
                }
                picture.rgba_into(&mut self.rgba);
                let uploaded = Uploaded {
                    revision,
                    size,
                    drawn,
                    texture: make(&self.rgba),
                };
                &room.insert(uploaded).texture
            }
        }
    }

    /// Drops the textures of the pictures not drawn since the last call:
    /// the frame no longer has them.
    pub(crate) fn end_frame(&mut self) {
        let frame = self.frame;
        self.textures.retain(|_, held| held.drawn == frame);
        self.frame = frame.wrapping_add(1);
    }

    /// How many textures it holds.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.textures.len()
    }

    /// How many times a texture was made or updated.
    #[cfg(test)]
    pub(crate) fn uploads(&self) -> u64 {
        self.uploads
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use shuyi_ui::frame::painted::{PaintedSprite, PaintedTable};
    use shuyi_ui::frame::transition::TransitionLook;
    use shuyi_ui::frame::{GlyphBuffer, Layer, PxRect, Rgb};
    use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
    use shuyi_ui::{FrameInput, Game, GameHooks, IdleMotion, Screen, Transition};

    use super::*;

    const PLASMA: PaintedId = PaintedId::new("plasma");

    /// A texture in the tests: the bytes it was made or updated from, as
    /// RGBA.
    struct Fake {
        rgba: std::cell::RefCell<Vec<u8>>,
    }

    /// Draws `picture` as the frame's `id` and ends the frame, counting
    /// in `makes` the textures made; the texture's bytes after.
    fn frame(
        textures: &mut PaintedTextures<Fake>,
        picture: &Painted,
        makes: &Cell<u32>,
    ) -> Vec<u8> {
        let make = |rgba: &[u8]| {
            makes.set(makes.get() + 1);
            Fake {
                rgba: std::cell::RefCell::new(rgba.to_vec()),
            }
        };
        let update = |t: &Fake, rgba: &[u8]| *t.rgba.borrow_mut() = rgba.to_vec();
        let bytes = textures
            .texture(PLASMA, picture, make, update)
            .rgba
            .borrow()
            .clone();
        textures.end_frame();
        bytes
    }

    #[test]
    fn ten_frames_with_three_changes_upload_three_times() {
        let mut textures = PaintedTextures::new();
        let made = Cell::new(0);
        let mut picture = Painted::rgba(64, 48);
        for n in 0..10_u8 {
            // Painted in frames 0 (its first), 4 and 7 only.
            if [0, 4, 7].contains(&n) {
                picture.pixels_mut()[0] = n;
            }
            let bytes = frame(&mut textures, &picture, &made);
            assert_eq!(bytes[0], picture.pixels()[0], "frame {n}");
        }
        assert_eq!(textures.uploads(), 3);
        // Made once, updated twice.
        assert_eq!(made.get(), 1);
    }

    #[test]
    fn a_palette_change_is_one_upload_through_the_palette() {
        let mut textures = PaintedTextures::new();
        let made = Cell::new(0);
        let mut picture = Painted::indexed(2, 1, &[Rgb::new(1, 2, 3)]);
        frame(&mut textures, &picture, &made);
        frame(&mut textures, &picture, &made);
        picture.palette_mut()[0] = Rgb::new(200, 0, 0);
        let bytes = frame(&mut textures, &picture, &made);
        assert_eq!(textures.uploads(), 2);
        assert_eq!(bytes, [200, 0, 0, 255, 200, 0, 0, 255]);
    }

    #[test]
    fn a_new_size_is_made_again_and_a_picture_not_drawn_is_dropped() {
        let mut textures = PaintedTextures::new();
        let made = Cell::new(0);
        frame(&mut textures, &Painted::rgba(4, 4), &made);
        // Another picture of the same revision but another size.
        frame(&mut textures, &Painted::rgba(8, 4), &made);
        assert_eq!((textures.uploads(), made.get()), (2, 2));
        // A frame without it drops its texture; it comes back made again.
        textures.end_frame();
        assert_eq!(textures.len(), 0);
        frame(&mut textures, &Painted::rgba(8, 4), &made);
        assert_eq!((textures.uploads(), made.get()), (3, 3));
    }

    /// A screen that shows the picture of a byte, made when the byte
    /// changes: how many it made, and the byte.
    struct Tagged(Rc<Cell<u32>>, Rc<Cell<u8>>);

    impl Screen<Toy> for Tagged {
        fn name(&self) -> &'static str {
            "tagged"
        }

        fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<Action>) -> Transition<Toy> {
            Transition::None
        }

        fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
            let (made, byte) = (&self.0, self.1.get());
            let grey = Rgb::new(9, 9, 9);
            buf.fill_rect(buf.bounds(), shuyi_ui::frame::Cell::new(' ', grey, grey));
            buf.pictures_mut()
                .tagged_or_insert_with(PLASMA, &[byte], || {
                    made.set(made.get() + 1);
                    filled(byte)
                });
            let whole = PxRect::new(0, 0, 2, 1);
            let dest = PxRect::new(0, 0, 16, 16);
            buf.add_painted(PaintedSprite::new(PLASMA, whole, dest, Layer::Over));
        }
    }

    /// A 2 × 1 picture of `byte`s, painted once.
    fn filled(byte: u8) -> Painted {
        let mut picture = Painted::rgba(2, 1);
        picture.pixels_mut().fill(byte);
        picture
    }

    #[test]
    fn a_fade_uploads_the_old_picture_and_the_new_one_once_each() {
        let (made, byte) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(1)));
        let mut ctx = toy::ctx();
        ctx.idle_motion = IdleMotion::On;
        let screen = Tagged(Rc::clone(&made), Rc::clone(&byte));
        let mut game = Game::new(ctx, Box::new(screen), GameHooks::default());
        let mut textures = PaintedTextures::new();
        let mut draw = |game: &Game<Toy>| {
            let pictures = game.buffer().pictures();
            let picture = pictures.get(PLASMA).unwrap();
            let bytes = frame(&mut textures, picture, &Cell::new(0));
            assert_eq!(bytes, picture.pixels());
            (bytes[0], textures.uploads())
        };
        assert_eq!(draw(&game), (1, 1));
        byte.set(2);
        let black = Rgb::new(0, 0, 0);
        game.ctx_mut()
            .transition_look(TransitionLook::fade(400, black));
        let mut shown = Vec::new();
        for _ in 0..30 {
            game.frame(&[], 1.0 / 60.0);
            shown.push(draw(&game));
        }
        assert_eq!(game.transition(), None);
        // The old one over the first half, then the new one.
        let first_half = shown.iter().filter(|s| s.0 == 1).count();
        assert!(first_half > 8, "{shown:?}");
        shown.dedup();
        assert_eq!(shown, [(1, 2), (2, 3)]);
        // Once for each byte, not once a frame.
        assert_eq!(made.get(), 2);
    }

    #[test]
    fn a_picture_taken_out_and_put_in_again_is_uploaded_again() {
        let puts: [fn(&mut PaintedTable, Painted); 4] = [
            |table, picture| _ = table.insert(PLASMA, picture),
            |table, picture| _ = table.update(PLASMA, picture),
            |table, picture| _ = table.get_or_insert_with(PLASMA, || picture),
            |table, picture| _ = table.tagged_or_insert_with(PLASMA, b"map", || picture),
        ];
        for put in puts {
            let mut textures = PaintedTextures::new();
            let mut table = PaintedTable::default();
            for (byte, uploads) in [(1, 1), (2, 2)] {
                table.remove(PLASMA);
                put(&mut table, filled(byte));
                let picture = table.get(PLASMA).unwrap();
                let bytes = frame(&mut textures, picture, &Cell::new(0));
                assert_eq!((bytes[0], textures.uploads()), (byte, uploads));
            }
        }
        // The fifth way in: a sub-buffer's picture, with its items.
        let mut textures = PaintedTextures::new();
        let grey = Rgb::new(9, 9, 9);
        let blank = shuyi_ui::frame::Cell::new(' ', grey, grey);
        let mut buf = GlyphBuffer::new(4, 2, blank);
        for (byte, uploads) in [(1, 1), (2, 2)] {
            buf.pictures_mut().remove(PLASMA);
            let mut part = GlyphBuffer::new(4, 2, blank);
            part.pictures_mut().insert(PLASMA, filled(byte));
            let whole = PxRect::new(0, 0, 2, 1);
            part.add_painted(PaintedSprite::new(PLASMA, whole, whole, Layer::Over));
            buf.blit(&part, 0, 0);
            let picture = buf.pictures().get(PLASMA).unwrap();
            let bytes = frame(&mut textures, picture, &Cell::new(0));
            assert_eq!((bytes[0], textures.uploads()), (byte, uploads));
        }
    }
}
