//! The textures of the pictures a skin paints at run time (ADR-0078),
//! without a window: one per [`PaintedId`], made the first frame the
//! picture is drawn and updated only in a frame whose revision differs from
//! the one uploaded (made again when its size changed). An update uploads
//! only what was written since ([`Painted::written_since`]) where the
//! picture can say, and else all of it. An upload takes RGBA: an RGBA
//! picture's own pixels, any other's expanded ([`Painted::rgba_bytes`]: an
//! indexed picture through its palette). A texture is dropped at the end of
//! a frame whose table lacks its picture, or once it wasn't drawn for
//! [`UNDRAWN_FRAMES`]. Test builds count the uploads.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use shuyi_ui::frame::console::ConsoleSpec;
use shuyi_ui::frame::painted::{Painted, PaintedId, PaintedTable};
use shuyi_ui::frame::{GlyphBuffer, PxRect};

/// How many frames in a row a picture still in the frame's table may go
/// undrawn and keep its texture: a second at 60 frames a second, longer than
/// a blink. *Tunable.*
const UNDRAWN_FRAMES: u64 = 60;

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
    /// The size and the glyphs' scale of the buffer last drawn.
    shape: Option<(ConsoleSpec, u8)>,
    /// The last RGBA made for an upload, its room kept for the next.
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
            shape: None,
            rgba: Vec::new(),
            #[cfg(test)]
            uploads: 0,
        }
    }

    /// `buf` is about to be drawn. One of another shape is another buffer
    /// than the last (the player picked another text size), whose table
    /// counts its pictures' revisions anew: no texture is that table's, so
    /// all are dropped.
    pub(crate) fn start_frame(&mut self, buf: &GlyphBuffer) {
        let shape = Some((buf.spec(), buf.glyph_scale()));
        if self.shape != shape {
            self.shape = shape;
            self.textures.clear();
        }
    }

    /// The texture of `picture`, the frame's picture `id`: the one there
    /// if it was made from `picture`'s revision and size. If only the
    /// revision differs, that one updated: with `update_part`, given the
    /// rectangle written since and its pixels, or with `update`, given the
    /// whole picture's. Else one made with `make`, given the whole
    /// picture's. All pixels are RGBA, row after row.
    pub(crate) fn texture(
        &mut self,
        id: PaintedId,
        picture: &Painted,
        make: impl FnOnce(&[u8]) -> T,
        update: impl FnOnce(&T, &[u8]),
        update_part: impl FnOnce(&T, PxRect, &mut Vec<u8>),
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
                    // All of it is lent as it is, not copied as a part.
                    let all = PxRect::new(0, 0, size.0.into(), size.1.into());
                    let part = picture.written_since(old.revision);
                    if old.size != size {
                        old.texture = make(picture.rgba_bytes(&mut self.rgba));
                    } else if let Some(part) = part.filter(|&part| part != all) {
                        copy_part(picture, part, &mut self.rgba);
                        update_part(&old.texture, part, &mut self.rgba);
                    } else {
                        update(&old.texture, picture.rgba_bytes(&mut self.rgba));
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
                let uploaded = Uploaded {
                    revision,
                    size,
                    drawn,
                    texture: make(picture.rgba_bytes(&mut self.rgba)),
                };
                &room.insert(uploaded).texture
            }
        }
    }

    /// Ends a frame whose pictures are `pictures`: drops the textures of
    /// those it lacks, and of those not drawn for more than
    /// [`UNDRAWN_FRAMES`]. A picture put in again never has the revision of
    /// one taken out, so one that stays is uploaded again only if it
    /// changed.
    pub(crate) fn end_frame(&mut self, pictures: &PaintedTable) {
        let frame = self.frame;
        self.textures.retain(|&id, held| {
            frame.wrapping_sub(held.drawn) <= UNDRAWN_FRAMES && pictures.get(id).is_some()
        });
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

/// Writes the pixels in `part` of `picture`, an RGBA one, into `out` (its
/// old bytes gone), row after row.
fn copy_part(picture: &Painted, part: PxRect, out: &mut Vec<u8>) {
    // In the picture, so none is negative.
    let px = |v: i32| usize::try_from(v).unwrap_or(0);
    let (left, row) = (px(part.x) * 4, px(part.w) * 4);
    out.clear();
    let rows = picture.pixels().chunks_exact(picture.stride().max(1));
    for from in rows.skip(px(part.y)).take(px(part.h)) {
        out.extend_from_slice(&from[left..left + row]);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use proptest::prelude::*;
    use shuyi_assets::atlas::AtlasBuilder;
    use shuyi_assets::image::Image;
    use shuyi_ui::frame::painted::PaintedSprite;
    use shuyi_ui::frame::transition::TransitionLook;
    use shuyi_ui::frame::{Layer, Rgb, atlas};
    use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
    use shuyi_ui::{FrameInput, Game, GameHooks, IdleMotion, Screen, Transition};

    use super::*;

    const PLASMA: PaintedId = PaintedId::new("plasma");

    /// A texture in the tests: its bytes, as RGBA.
    struct Fake(RefCell<Vec<u8>>);

    /// A window in the tests.
    struct Window {
        textures: PaintedTextures<Fake>,
        /// How many textures were made.
        made: u32,
        /// Where the bytes handed to each upload were, and how many.
        handed: Vec<(*const u8, usize)>,
    }

    impl Window {
        fn new() -> Self {
            Self {
                textures: PaintedTextures::new(),
                made: 0,
                handed: Vec::new(),
            }
        }

        /// Draws picture `id` of `table`, whose texture must then show it,
        /// and doesn't end the frame.
        fn draw(&mut self, table: &PaintedTable, id: PaintedId) {
            let picture = table.get(id).unwrap();
            let (count, handed) = (&mut self.made, RefCell::new(&mut self.handed));
            let hand = |rgba: &[u8]| handed.borrow_mut().push((rgba.as_ptr(), rgba.len()));
            let make = |rgba: &[u8]| {
                *count += 1;
                hand(rgba);
                Fake(RefCell::new(rgba.to_vec()))
            };
            let update = |t: &Fake, rgba: &[u8]| {
                hand(rgba);
                t.0.borrow_mut().copy_from_slice(rgba);
            };
            let update_part = |t: &Fake, part: PxRect, rgba: &mut Vec<u8>| {
                hand(rgba);
                let px = |v: i32| usize::try_from(v).unwrap();
                let (stride, row) = (usize::from(picture.size().0) * 4, px(part.w) * 4);
                assert_eq!(rgba.len(), row * px(part.h));
                for (y, from) in rgba.chunks_exact(row).enumerate() {
                    let at = (px(part.y) + y) * stride + px(part.x) * 4;
                    t.0.borrow_mut()[at..at + row].copy_from_slice(from);
                }
            };
            let texture = self
                .textures
                .texture(id, picture, make, update, update_part);
            let mut shown = Vec::new();
            picture.rgba_into(&mut shown);
            assert!(*texture.0.borrow() == shown, "{id} shows other pixels");
        }

        /// A frame that shows [`PLASMA`]; the texture's first byte.
        fn show(&mut self, table: &PaintedTable) -> u8 {
            self.draw(table, PLASMA);
            self.textures.end_frame(table);
            table.get(PLASMA).unwrap().rgba_at(0, 0)[0]
        }

        /// `frames` frames that show no picture.
        fn hide(&mut self, table: &PaintedTable, frames: u64) {
            for _ in 0..frames {
                self.textures.end_frame(table);
            }
        }

        fn uploads(&self) -> u64 {
            assert_eq!(self.handed.len() as u64, self.textures.uploads());
            self.textures.uploads()
        }

        /// How many bytes each upload was handed.
        fn bytes(&self) -> Vec<usize> {
            self.handed.iter().map(|&(_, bytes)| bytes).collect()
        }
    }

    /// A table with `picture` as [`PLASMA`].
    fn table_of(picture: Painted) -> PaintedTable {
        let mut table = PaintedTable::default();
        table.insert(PLASMA, picture);
        table
    }

    #[test]
    fn ten_frames_with_three_changes_upload_three_times() {
        let mut window = Window::new();
        let mut table = table_of(Painted::rgba(64, 48));
        for n in 0..10_u8 {
            // Painted in frames 0 (its first), 4 and 7 only.
            if [0, 4, 7].contains(&n) {
                table.get_mut(PLASMA).unwrap().pixels_mut()[0] = n;
            }
            window.show(&table);
        }
        // Made once, updated twice.
        assert_eq!((window.uploads(), window.made), (3, 1));
    }

    #[test]
    fn a_palette_change_is_one_upload_through_the_palette() {
        let mut window = Window::new();
        let mut table = table_of(Painted::indexed(2, 1, &[Rgb::new(1, 2, 3)]));
        window.show(&table);
        window.show(&table);
        table.get_mut(PLASMA).unwrap().palette_mut()[0] = Rgb::new(200, 0, 0);
        assert_eq!(window.show(&table), 200);
        assert_eq!(window.bytes(), [8, 8]);
    }

    #[test]
    fn a_new_size_is_made_again_and_a_picture_out_of_the_table_is_dropped() {
        let mut window = Window::new();
        let mut table = table_of(Painted::rgba(4, 4));
        window.show(&table);
        table.insert(PLASMA, Painted::rgba(8, 4));
        window.show(&table);
        assert_eq!((window.uploads(), window.made), (2, 2));
        // Out of the table, it goes at the end of that frame.
        table.remove(PLASMA);
        window.hide(&table, 1);
        assert_eq!(window.textures.len(), 0);
        table.insert(PLASMA, Painted::rgba(8, 4));
        window.show(&table);
        assert_eq!((window.uploads(), window.made), (3, 3));
    }

    #[test]
    fn a_picture_hidden_for_sixty_frames_keeps_its_texture() {
        let mut window = Window::new();
        let mut table = table_of(Painted::rgba(4, 4));
        window.show(&table);
        for hidden in [1, UNDRAWN_FRAMES] {
            window.hide(&table, hidden);
            window.show(&table);
            assert_eq!(window.uploads(), 1, "hidden for {hidden}");
        }
        // Written while hidden: updated, with what was written.
        window.hide(&table, 1);
        let picture = table.get_mut(PLASMA).unwrap();
        assert!(picture.write_rect(PxRect::new(1, 1, 1, 1), &[9; 4]));
        window.show(&table);
        assert_eq!((window.bytes(), window.made), (vec![64, 4], 1));
        window.hide(&table, UNDRAWN_FRAMES + 1);
        assert_eq!(window.textures.len(), 0);
        window.show(&table);
        assert_eq!((window.uploads(), window.made), (3, 2));
    }

    #[test]
    fn an_rgba_picture_is_uploaded_from_its_own_pixels() {
        let mut window = Window::new();
        let mut table = table_of(Painted::rgba(4, 4));
        window.show(&table);
        // Updated whole, by either way to write it all.
        _ = table.get_mut(PLASMA).unwrap().pixels_mut();
        window.show(&table);
        let all = PxRect::new(0, 0, 4, 4);
        assert!(table.get_mut(PLASMA).unwrap().write_rect(all, &[7; 64]));
        window.show(&table);
        let own = table.get(PLASMA).unwrap().pixels().as_ptr();
        assert_eq!(window.handed, [(own, 64); 3]);
    }

    #[test]
    fn an_inserted_sprite_uploads_its_pixels_not_its_page() {
        const SPRITE: usize = 16 * 16 * 4;
        const PAGE: usize = 128 * 128 * 4;
        let mut builder = AtlasBuilder::new("hud", 128).with_padding(0);
        let sprite = |byte| Image::filled(16, 16, [byte; 4]);
        builder.add("coin", &sprite(1)).unwrap();
        let mut hud = builder.build().unwrap();
        let page = atlas::page_id(&hud.pages()[0]);
        let mut table = PaintedTable::default();
        atlas::show(&hud, &mut table);
        let mut window = Window::new();
        let mut frame = |table: &PaintedTable| {
            window.draw(table, page);
            window.textures.end_frame(table);
            window.bytes().last().copied()
        };
        assert_eq!(frame(&table), Some(PAGE));
        let add = |hud: &mut _, table: &mut _, name, byte| {
            atlas::insert(hud, table, name, &sprite(byte)).unwrap().rect
        };
        add(&mut hud, &mut table, "gem", 2);
        assert_eq!(frame(&table), Some(SPRITE));
        // Each frame's own, not all since the page was made.
        add(&mut hud, &mut table, "key", 3);
        assert_eq!(frame(&table), Some(SPRITE));
        // Two between frames: the rectangle around both.
        let a = add(&mut hud, &mut table, "map", 4);
        let b = add(&mut hud, &mut table, "orb", 5);
        assert_eq!((a.y, b.x), (b.y, a.x + 16));
        assert_eq!(frame(&table), Some(2 * SPRITE));
        // Written whole too since the last frame: whole.
        _ = table.get_mut(page).unwrap().pixels_mut();
        add(&mut hud, &mut table, "rod", 6);
        assert_eq!(frame(&table), Some(PAGE));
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
        let mut window = Window::new();
        let mut draw = |game: &Game<Toy>| {
            window.textures.start_frame(game.buffer());
            (window.show(game.buffer().pictures()), window.uploads())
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
            let mut window = Window::new();
            let mut table = PaintedTable::default();
            for (byte, uploads) in [(1, 1), (2, 2)] {
                table.remove(PLASMA);
                put(&mut table, filled(byte));
                assert_eq!((window.show(&table), window.uploads()), (byte, uploads));
            }
        }
        // The fifth way in: a sub-buffer's picture, with its items.
        let mut window = Window::new();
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
            let shown = window.show(buf.pictures());
            assert_eq!((shown, window.uploads()), (byte, uploads));
        }
    }

    #[test]
    fn a_buffer_of_another_shape_keeps_no_texture() {
        let grey = Rgb::new(9, 9, 9);
        let blank = shuyi_ui::frame::Cell::new(' ', grey, grey);
        // The second's revisions are its own: 1 names other pixels than in
        // the first, and a part written since it is of its own picture.
        let mut window = Window::new();
        for (cols, scale, byte) in [(4, 1, 1), (5, 1, 2), (5, 2, 3)] {
            let mut buf = GlyphBuffer::new(cols, 2, blank).with_glyph_scale(scale);
            let picture = buf.pictures_mut().insert(PLASMA, filled(byte));
            if byte > 1 {
                picture.write_rect(PxRect::new(0, 0, 1, 1), &[byte; 4]);
            }
            window.textures.start_frame(&buf);
            assert_eq!(window.show(buf.pictures()), byte);
        }
        assert_eq!(window.made, 3);
    }

    /// What happens to one of two pictures between two frames, or a frame.
    #[derive(Debug, Clone)]
    enum Step {
        /// A rectangle of it is written, if it lies in it.
        Rect(usize, PxRect, u8),
        Pixels(usize, u8),
        Remove(usize),
        /// One of a side is put in, a rectangle of it written before.
        Insert(usize, u16, PxRect, u8),
        /// It is put in again as a copy of itself, a rectangle written.
        Copy(usize, PxRect, u8),
        /// The table becomes a copy of itself, in its memory or in another's.
        Clone(bool),
        /// The pictures shown, for this many frames.
        Frames([bool; 2], u64),
    }

    fn step() -> impl Strategy<Value = Step> {
        let id = 0..2_usize;
        let rect = (0..6, 0..6, 1..5, 1..5).prop_map(|(x, y, w, h)| PxRect::new(x, y, w, h));
        let byte = any::<u8>();
        let frames = prop_oneof![9 => 1..3_u64, 1 => 59..63_u64];
        prop_oneof![
            6 => (id.clone(), rect.clone(), byte).prop_map(|(i, r, b)| Step::Rect(i, r, b)),
            1 => (id.clone(), byte).prop_map(|(i, b)| Step::Pixels(i, b)),
            1 => id.clone().prop_map(Step::Remove),
            1 => (id.clone(), 6..8_u16, rect.clone(), byte)
                .prop_map(|(i, side, r, b)| Step::Insert(i, side, r, b)),
            1 => (id, rect, byte).prop_map(|(i, r, b)| Step::Copy(i, r, b)),
            1 => any::<bool>().prop_map(Step::Clone),
            6 => (any::<[bool; 2]>(), frames).prop_map(|(shown, n)| Step::Frames(shown, n)),
        ]
    }

    proptest! {
        /// After any changes, a texture shows its picture ([`Window::draw`]
        /// checks it), and one that stays is that of a picture of the table.
        #[test]
        fn a_texture_always_shows_its_picture(
            steps in proptest::collection::vec(step(), 1..60),
        ) {
            let ids = [PLASMA, PaintedId::new("map")];
            let fill = |picture: &mut Painted, rect: PxRect, byte: u8| {
                let bytes = usize::try_from(rect.w * rect.h * 4).unwrap();
                picture.write_rect(rect, &vec![byte; bytes]);
            };
            let mut window = Window::new();
            let mut table = PaintedTable::default();
            for step in steps {
                match step {
                    Step::Rect(i, rect, byte) => {
                        if let Some(picture) = table.get_mut(ids[i]) {
                            fill(picture, rect, byte);
                        }
                    }
                    Step::Pixels(i, byte) => {
                        if let Some(picture) = table.get_mut(ids[i]) {
                            picture.pixels_mut()[usize::from(byte) % 64] = byte;
                        }
                    }
                    Step::Remove(i) => _ = table.remove(ids[i]),
                    Step::Insert(i, side, rect, byte) => {
                        let mut picture = Painted::rgba(side, side);
                        fill(&mut picture, rect, byte);
                        table.insert(ids[i], picture);
                    }
                    Step::Copy(i, rect, byte) => {
                        if let Some(mut picture) = table.get(ids[i]).cloned() {
                            fill(&mut picture, rect, byte);
                            table.update(ids[i], picture);
                        }
                    }
                    Step::Clone(true) => {
                        let mut other = table.clone();
                        other.clone_from(&table);
                        table = other;
                    }
                    Step::Clone(false) => table = table.clone(),
                    Step::Frames(shown, frames) => {
                        for _ in 0..frames {
                            for (&id, _) in ids.iter().zip(shown).filter(|&(_, shown)| shown) {
                                if table.get(id).is_some() {
                                    window.draw(&table, id);
                                }
                            }
                            window.textures.end_frame(&table);
                            prop_assert!(window.textures.len() <= table.len());
                        }
                    }
                }
            }
        }
    }
}
