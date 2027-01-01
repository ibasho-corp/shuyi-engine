//! The render card (ADR-0052 §6): one fixed frame with every
//! kind of thing a frame draws, so a backend's window is held to the
//! raster for all of them, with no game behind it. `shuyi-app`'s
//! `render_card` example draws it in a window and compares the window
//! with [`RenderCard::painter`]'s picture, in CI's `render` job.
//!
//! The card holds:
//!
//! - cells: backgrounds in several colours, see-through cells, glyphs in
//!   several colours, and a glyph the atlas lacks (the fallback, in
//!   [`MISSING_COLOR`](super::MISSING_COLOR)); wide glyphs among narrow
//!   ones, each over its two cells, and one without its continuation
//!   (the fallback too);
//! - rectangles and sprites in both layers; sprites in every [`Paint`], at
//!   opacity 255 and 128, at brightness 255 and 102, mirrored, cut by
//!   their `clip`, and one whose image is missing;
//! - sprites tinted ([`Paint::Tinted`]), added to what is under them
//!   ([`Blend::Add`]) and multiplied by it ([`Blend::Multiply`]), and
//!   rectangles at half opacity, alone, added and multiplied (rows 12 and
//!   13, from x 132); and two
//!   masks: one made by overlapping sprites `Under`, with a sprite inside
//!   it and one on its edge `Over`, and one made at opacity 0 (rows 12
//!   and 13); the backdrop's scene has a mask of its own;
//! - runs of like items: an added rectangle between two added sprites,
//!   and sprites inside two masks in turn;
//! - twenty sprites added in a scrambled order, each keyed by its foot
//!   ([`Sprite::sorted_by_foot`]), so the lower on screen is
//!   in front, some standing on a `base`, two in a higher band over
//!   them all, and two drawn from a sprite atlas (painted pictures keyed
//!   as sprites are);
//! - painted pictures (ADR-0078) of every kind, RGBA (some pixels clear
//!   or half clear), indexed and one-bit (with a mask and without), in
//!   both layers, at brightness 102, cut by a `clip`, part of one, and one
//!   the frame's table lacks;
//! - a sprite atlas's pages among them (ADR-0157): a sprite packed into
//!   a page, and one inserted after the page was shown;
//! - two key caps: a box under each, the name's glyph moved
//!   off the grid and bold, one drawn from the atlas's bold face
//!   and one, which the face lacks, struck twice;
//! - a text run (ADR-0178 §6) in the atlas's own font, placed in pixels
//!   off the cell grid, with an outline and a shadow, and a glyph the
//!   font lacks (its fallback);
//! - a backdrop at zoom 2, its scene offset by half a scene pixel, with
//!   a painted picture of its own;
//! - the debug view's gizmos (ADR-0085) over everything: lines into all
//!   eight octants, rectangles' outlines (one cut by a `clip`), crosses,
//!   circles' outlines (one of radius 0) and labels in the cells.
//!
//! The half card ([`build_half`]) shows the whole card at
//! [half size](BackdropScale::Half) in a window of another frame: every
//! kind of thing above, drawn small.
//!
//! The large card ([`build_large`]) shows what a text size scales
//! ([`TextSize`]), at twice the font's size: cells, a wide glyph, key caps
//! and a text run.
//!
//! Its pictures are made in code: the [test card](super::test_card) and a
//! small font atlas of boxes and bars, and a wide glyph, and the painted
//! pictures' pixels. A new `Item`, `Paint`, `Layer` or `PaintedKind`
//! variant goes on the card in the change that adds it: the tests don't
//! compile until it does.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::ToString as _;

use shuyi_assets::font::{CellWidths, FALLBACK_GLYPH, FontAtlasDef, FontInk, FontTable, InkBox};
use shuyi_assets::image::{ImageId, ImageInfo, ImageTable};
use shuyi_assets::lighting::Light;

use super::{Image, Painter, test_card};
use crate::frame::color::Rgb;
use crate::frame::console::{ConsoleSpec, TextSize};
use crate::frame::gizmo::{GizmoItem, GizmoRole, GizmoShape, LabelText};
use crate::frame::glyph_buffer::{
    BackdropScale, Blend, Cell, GlyphBuffer, Layer, MaskId, Masking, Overlay, Paint, Rect, SortKey,
    Sprite,
};
use crate::frame::key_cap::{KeyCapStyle, KeyCaps};
use crate::frame::painted::{Painted, PaintedId, PaintedSprite};
use crate::frame::text::{Shadow, TextStyle};
use crate::text::StyledText;

/// The card's size in cells (8 × 16 pixels each): 256 × 224 pixels.
pub const COLUMNS: u16 = 32;
/// See [`COLUMNS`].
pub const ROWS: u16 = 14;

/// The test card's path in [`RenderCard::table`].
pub const TEST_CARD_PATH: &str = "card/test_card.png";
/// The font atlas's path in [`RenderCard::table`]: its picture is in
/// [`RenderCard::images`] too, for the text run drawn in it.
pub const FONT_ATLAS_PATH: &str = "card/font_atlas.png";
/// The text run's font, the atlas as a text font
/// ([`FontTable::insert_cells`]).
pub const CELLS_FONT: &str = "card/cells";
/// The text run's text: the atlas's glyphs, a space and one it lacks.
pub const RUN_TEXT: &str = "#o -|Z";
/// The path of the picture that is missing: in [`RenderCard::table`], not
/// in [`RenderCard::images`].
pub const MISSING_PATH: &str = "card/missing.png";

/// The console's background.
const CLEAR: Rgb = Rgb::new(20, 18, 28);
/// Cell backgrounds.
const BACKGROUNDS: [Rgb; 4] = [
    Rgb::new(40, 60, 120),
    Rgb::new(120, 40, 50),
    Rgb::new(30, 100, 60),
    Rgb::new(150, 140, 40),
];
/// Glyph colours.
const FOREGROUNDS: [Rgb; 5] = [
    Rgb::new(255, 255, 255),
    Rgb::new(250, 200, 60),
    Rgb::new(90, 220, 240),
    Rgb::new(240, 90, 200),
    Rgb::new(10, 10, 10),
];
/// The glyphs the atlas has, but the space.
const GLYPHS: [char; 4] = ['#', 'o', '-', '|'];
/// A glyph the atlas lacks.
const MISSING_GLYPH: char = 'Z';
/// The atlas's wide glyph: a box with a bar down left of its middle, so
/// its two halves differ.
const WIDE_GLYPH: char = '田';
/// What the bold face's `o` is drawn by in [`atlas`]: never in text.
const BOLD_O: char = '\u{f000}';
/// The sprites' gallery: two background colours, a cell each, in turn.
const STRIPES: [Rgb; 2] = [Rgb::new(70, 70, 80), Rgb::new(200, 190, 170)];

/// The painted RGBA picture.
pub const PAINTED_RGBA: PaintedId = PaintedId::new("card/rgba");
/// The painted indexed picture.
pub const PAINTED_INDEXED: PaintedId = PaintedId::new("card/indexed");
/// The painted one-bit picture with a mask.
pub const PAINTED_MASKED: PaintedId = PaintedId::new("card/masked");
/// The painted one-bit picture without a mask.
pub const PAINTED_ONE_BIT: PaintedId = PaintedId::new("card/one-bit");
/// The backdrop scene's painted picture.
pub const PAINTED_SCENE: PaintedId = PaintedId::new("card/scene");
/// A painted picture the frame's table lacks.
pub const PAINTED_MISSING: PaintedId = PaintedId::new("card/painted-missing");

/// One fixed frame with every kind of thing a frame draws, and what
/// paints it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RenderCard {
    /// The frame.
    pub buffer: GlyphBuffer,
    /// The font atlas: boxes and bars, the fallback glyph and a wide one.
    pub atlas: FontAtlasDef,
    /// The atlas's picture.
    pub atlas_image: Image,
    /// The pictures' table: the test card, the font atlas and the
    /// missing picture.
    pub table: ImageTable,
    /// The pictures there are: the test card and the font atlas.
    pub images: BTreeMap<ImageId, Image>,
    /// The console's background.
    pub clear: Rgb,
}

impl RenderCard {
    /// The raster's painter of the card's frame.
    pub fn painter(&self) -> Painter {
        Painter::new(
            self.atlas.clone(),
            self.atlas_image.clone(),
            self.images.clone(),
            self.clear,
        )
    }
}

/// The render card.
pub fn build() -> RenderCard {
    let table = ImageTable::new(BTreeMap::from([
        (
            TEST_CARD_PATH,
            ImageInfo::new(test_card::SIZE, test_card::SIZE),
        ),
        (
            MISSING_PATH,
            ImageInfo::new(test_card::SIZE, test_card::SIZE),
        ),
        (FONT_ATLAS_PATH, ImageInfo::new(ATLAS_SIZE.0, ATLAS_SIZE.1)),
    ]));
    let ids = table.id(TEST_CARD_PATH).zip(table.id(MISSING_PATH));
    let Some(((card, missing), cells)) = ids.zip(table.id(FONT_ATLAS_PATH)) else {
        unreachable!("the table names the three pictures");
    };
    let (atlas, atlas_image) = atlas();
    let card_image = Image {
        width: test_card::SIZE,
        height: test_card::SIZE,
        rgba: test_card::pixels(),
    };
    RenderCard {
        buffer: frame(card, missing, cells),
        images: BTreeMap::from([(card, card_image), (cells, atlas_image.clone())]),
        atlas,
        atlas_image,
        table,
        clear: CLEAR,
    }
}

/// The window of the half card ([`build_half`]), in cells: half the
/// card's size, so the whole card shows in it.
pub const HALF_WINDOW: Rect = Rect::new(8, 3, 16, 7);

/// The half card: a frame the card's size whose window
/// ([`HALF_WINDOW`]) shows the whole card at [`BackdropScale::Half`]
/// (the card without its own backdrop, which a scene's isn't drawn), with
/// the same atlas and pictures. Outside the window, plain cells; in it, a
/// see-through glyph over the scene.
pub fn build_half() -> RenderCard {
    let card = build();
    let mut scene = card.buffer.clone();
    scene.clear_backdrop();
    let mut buffer = GlyphBuffer::new(
        COLUMNS,
        ROWS,
        Cell::new(' ', FOREGROUNDS[0], BACKGROUNDS[0]),
    )
    .with_widths(CellWidths::of(&card.atlas));
    buffer.fill_rect(HALF_WINDOW, Cell::see_through(' ', FOREGROUNDS[0]));
    buffer.set(9, 4, Cell::see_through('#', FOREGROUNDS[1]));
    buffer.set_backdrop_scaled(Rc::new(scene), HALF_WINDOW, (0.0, 0.0), BackdropScale::Half);
    RenderCard { buffer, ..card }
}

/// The large card: a frame the card's size at a text size of 2
/// ([`GlyphBuffer::glyph_scale`]), with the same atlas and pictures: glyphs
/// on backgrounds, a wide one, the card's two key caps, one struck twice,
/// and its text run with an outline and a shadow.
pub fn build_large() -> RenderCard {
    let card = build();
    let size = TextSize::new("card.large", 2);
    let (spec, scale) = size.on(ConsoleSpec::text(COLUMNS, ROWS));
    let buffer = large_frame(spec, scale, &card.table);
    RenderCard { buffer, ..card }
}

/// The large card's frame, 16 cells wide or more and 7 high, on a `spec`
/// console whose glyphs are drawn at `scale`.
fn large_frame(spec: ConsoleSpec, scale: u8, table: &ImageTable) -> GlyphBuffer {
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', FOREGROUNDS[0], CLEAR))
        .with_glyph_scale(scale)
        .with_widths(CellWidths::of(&atlas().0));
    // Each background under every glyph, the glyphs' colours in turn.
    let cells = BACKGROUNDS.iter().flat_map(|bg| GLYPHS.map(|c| (c, *bg)));
    for ((x, (c, bg)), fg) in (0..).zip(cells).zip(FOREGROUNDS.iter().cycle()) {
        buf.set(x, 0, Cell::new(c, *fg, bg));
    }
    let wide = WIDE_GLYPH.to_string();
    buf.print(12, 2, &wide, FOREGROUNDS[2], BACKGROUNDS[1]);
    caps(&mut buf, (1, 2));
    if let Some(page) = table.id(FONT_ATLAS_PATH) {
        let px = i32::from(scale);
        text_run(&mut buf, page, (11 * px, 70 * px));
    }
    buf.seal();
    buf
}

/// A 72 × 16 atlas of nine 8 × 16 cells: the space, a box (`#`), a box's
/// outline (`o`), a bar across (`-`), a bar down (`|`), the fallback
/// glyph, a checkerboard, the wide glyph over the next two, and the bold
/// face's `o`, its outline 2 px thick and a column wider.
/// Glyph pixels are white, the rest see-through. Its capitals' ink is the
/// box's, and the bar down's columns its own; the bold face's capitals
/// reach a column further, and its bar down, which it lacks and strikes
/// twice, is a column wider.
fn atlas() -> (FontAtlasDef, Image) {
    const CELL: (u32, u32) = (8, 16);
    debug_assert_eq!(ATLAS_SIZE, (CELL.0 * 9, CELL.1));
    let order = [' ', '#', 'o', '-', '|', FALLBACK_GLYPH];
    let glyphs: BTreeMap<char, u32> = order.iter().copied().zip(0..).collect();
    let narrow = u32::try_from(order.len()).unwrap_or(0);
    let columns = narrow + 3;
    let (width, height) = (CELL.0 * columns, CELL.1);
    // Whether pixel `(x, y)` of glyph `glyph`'s cell (both cells of the
    // wide one) is set.
    let set = |glyph: char, x: u32, y: u32| match glyph {
        '#' => (1..7).contains(&x) && (2..14).contains(&y),
        'o' => {
            let (across, down) = ((1..7).contains(&x), (3..13).contains(&y));
            across && down && (x == 1 || x == 6 || y == 3 || y == 12)
        }
        '-' => (7..9).contains(&y),
        '|' => (3..5).contains(&x),
        FALLBACK_GLYPH => (1..7).contains(&x) && (2..14).contains(&y) && (x + y).is_multiple_of(2),
        BOLD_O => {
            let (across, down) = ((1..8).contains(&x), (3..13).contains(&y));
            across && down && (x <= 2 || x >= 6 || y <= 4 || y >= 11)
        }
        WIDE_GLYPH => {
            let (across, down) = ((1..15).contains(&x), (2..14).contains(&y));
            across && down && (x == 1 || x == 14 || x == 5 || y == 2 || y == 13 || y == 7)
        }
        _ => false,
    };
    let rgba = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let cell = x / CELL.0;
            let on = match order.get(cell as usize) {
                Some(&glyph) => set(glyph, x % CELL.0, y),
                None if cell < narrow + 2 => set(WIDE_GLYPH, x - narrow * CELL.0, y),
                None => set(BOLD_O, x % CELL.0, y),
            };
            [if on { 255 } else { 0 }; 4]
        })
        .collect();
    let mut def = FontAtlasDef::new(CELL.0, CELL.1, glyphs, columns);
    def.wide = BTreeMap::from([(WIDE_GLYPH, narrow)]);
    def.bold = BTreeMap::from([('o', narrow + 2)]);
    let mut ink = FontInk::new(InkBox::new(1, 2, 6, 13));
    ink.columns = BTreeMap::from([('|', [3, 4])]);
    def.ink = Some(ink);
    let mut bold_ink = FontInk::new(InkBox::new(1, 2, 7, 13));
    bold_ink.columns = BTreeMap::from([('|', [3, 5])]);
    def.bold_ink = Some(bold_ink);
    (
        def,
        Image {
            width,
            height,
            rgba,
        },
    )
}

/// The atlas's picture's size: nine cells of 8 × 16 ([`atlas`]).
const ATLAS_SIZE: (u32, u32) = (72, 16);

/// The card's frame, its sprites showing `card`, but one showing
/// `missing`, and its text run's the atlas's picture `font_page`.
fn frame(card: ImageId, missing: ImageId, font_page: ImageId) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(COLUMNS, ROWS, Cell::new(' ', FOREGROUNDS[0], CLEAR))
        .with_widths(CellWidths::of(&atlas().0));
    cells(&mut buf);
    caps(&mut buf, (26, 1));
    rects(&mut buf);
    sprites(&mut buf, card, missing);
    sorted(&mut buf, card);
    masks(&mut buf, card);
    blends(&mut buf, card);
    painted(&mut buf);
    atlas_sprites(&mut buf);
    text_run(&mut buf, font_page, (66, 158));
    backdrop(&mut buf, card);
    gizmos(&mut buf);
    // `sorted` adds its sprites out of key order, as a frame may.
    buf.seal();
    buf
}

/// The cells: a band of backgrounds and glyphs in every colour (row 0),
/// glyphs on the clear colour and the glyph the atlas lacks (row 1), the
/// sprites' gallery on stripes (rows 2 to 10, columns 0 to 19), glyphs
/// over the `Under` sprites (row 6), see-through cells where there is no
/// backdrop (row 11, columns 0 to 8), and wide glyphs among narrow ones
/// and one wide glyph without its continuation (row 11, from column 10).
fn cells(buf: &mut GlyphBuffer) {
    for x in 0..i32::from(COLUMNS) {
        let i = nth(x);
        let glyph = GLYPHS[i % GLYPHS.len()];
        let fg = FOREGROUNDS[i % FOREGROUNDS.len()];
        buf.set(x, 0, Cell::new(glyph, fg, BACKGROUNDS[i / 4 % 4]));
        let glyph = if i.is_multiple_of(3) {
            MISSING_GLYPH
        } else {
            glyph
        };
        buf.set(x, 1, Cell::new(glyph, fg, CLEAR));
    }
    for y in 2..11 {
        for x in 0..20 {
            let stripe = STRIPES[nth(x + y) % 2];
            buf.set(x, y, Cell::new(' ', FOREGROUNDS[0], stripe));
        }
    }
    for x in 0..8 {
        let i = nth(x);
        let stripe = STRIPES[nth(x + 6) % 2];
        buf.set(x, 6, Cell::new(GLYPHS[i % 4], FOREGROUNDS[i % 5], stripe));
    }
    for x in 0..8 {
        let glyph = if x % 2 == 0 { 'o' } else { ' ' };
        buf.set(x, 11, Cell::see_through(glyph, FOREGROUNDS[2]));
    }
    buf.set(8, 11, Cell::see_through(MISSING_GLYPH, FOREGROUNDS[1]));
    let wide = format!("{WIDE_GLYPH}#{WIDE_GLYPH}{WIDE_GLYPH}o");
    buf.print(10, 11, &wide, FOREGROUNDS[1], CLEAR);
    buf.print(
        18,
        11,
        &format!("{WIDE_GLYPH}|"),
        FOREGROUNDS[3],
        BACKGROUNDS[0],
    );
    buf.set(22, 11, Cell::new(WIDE_GLYPH, FOREGROUNDS[2], CLEAR));
}

/// Two key caps from cell `at`: `o`, drawn from the
/// bold face, and `|`, whose ink is narrower and which the face lacks,
/// struck twice; each a box with an edge, and the glyph moved off the
/// grid. The buffer draws no caps after.
fn caps(buf: &mut GlyphBuffer, at: (i32, i32)) {
    let style = KeyCapStyle::new().with_capitals(false);
    let colors = (Some(BACKGROUNDS[0]), Some(FOREGROUNDS[2]));
    let caps = KeyCaps::with_colors(style, colors, buf.widths(), buf.spec())
        .with_glyph_scale(buf.glyph_scale());
    buf.set_key_caps(Some(caps));
    let mut keys = StyledText::new();
    keys.push_key("o").push_plain(" ").push_key("|");
    buf.print_styled(at.0, at.1, &keys, |_| (FOREGROUNDS[1], Some(CLEAR)));
    buf.set_key_caps(None);
}

/// The rectangles: an `Under` bar through row 1's glyphs, `Over` squares
/// on row 0's, a one-pixel `Over` line, and an `Over` square on a sprite.
fn rects(buf: &mut GlyphBuffer) {
    let red = Rgb::new(230, 40, 40);
    buf.add_overlay(Overlay::new(Rect::new(0, 23, 256, 3), red, Layer::Under));
    for (i, color) in BACKGROUNDS.iter().enumerate() {
        let x = i32::try_from(i).unwrap_or(0) * 32 + 5;
        buf.add_overlay(Overlay::new(Rect::new(x, 6, 5, 3), *color, Layer::Over));
    }
    let white = Rgb::new(255, 255, 255);
    buf.add_overlay(Overlay::new(Rect::new(161, 33, 1, 140), white, Layer::Over));
    let green = Rgb::new(40, 220, 90);
    buf.add_overlay(Overlay::new(Rect::new(30, 40, 4, 7), green, Layer::Over));
}

/// The sprites' gallery, the test card each time:
///
/// - y 36: once each in the image's colours `Under` and `Over`, `Solid`,
///   `Dimmed`, `Shaded`, mirrored, and the missing picture;
/// - y 60: the same, at opacity 128 or brightness 102, or both;
/// - y 98: twice the size, `Under` row 6's glyphs, then cut by a `clip`
///   on odd pixels, mirrored and cut, and `Solid` and cut.
fn sprites(buf: &mut GlyphBuffer, card: ImageId, missing: ImageId) {
    let full = Rect::new(0, 0, 16, 16);
    let dusk = Paint::Shaded(Light::new(0.4, [0.7, 0.75, 1.0]));
    let gold = Paint::Solid(Rgb::new(250, 200, 60));
    let at = |x: i32, y: i32, size: i32| Rect::new(x, y, size, size);
    // (picture, paint, layer, flip_x, opacity, brightness)
    let small = [
        (card, Paint::Image, Layer::Under, false, 255, 255),
        (card, Paint::Image, Layer::Over, false, 255, 255),
        (card, gold, Layer::Over, false, 255, 255),
        (card, Paint::Dimmed, Layer::Over, false, 255, 255),
        (card, dusk, Layer::Over, false, 255, 255),
        (card, Paint::Image, Layer::Over, true, 255, 255),
        (missing, Paint::Image, Layer::Over, false, 255, 255),
    ];
    let faded = [
        (card, Paint::Image, Layer::Over, false, 128, 255),
        (card, gold, Layer::Over, false, 128, 255),
        (card, Paint::Image, Layer::Over, false, 255, 102),
        (card, gold, Layer::Over, false, 128, 102),
        (card, Paint::Dimmed, Layer::Over, false, 255, 102),
        (card, Paint::Image, Layer::Under, true, 128, 255),
        (card, dusk, Layer::Over, false, 128, 102),
    ];
    for (y, row) in [(36, small), (60, faded)] {
        for (x, (image, paint, layer, flip_x, opacity, brightness)) in (4..).step_by(22).zip(row) {
            let mut sprite = Sprite::new(image, full, at(x, y, 16), layer).painted(paint);
            sprite.flip_x = flip_x;
            sprite.opacity = opacity;
            sprite.brightness = brightness;
            buf.add_sprite(sprite);
        }
    }
    // Twice the size, from y 98: the glyphs of row 6 (y 96 to 112) over
    // the first, and the others cut on odd pixels.
    let big = |x: i32, layer| Sprite::new(card, full, at(x, 98, 32), layer);
    buf.add_sprite(big(4, Layer::Under));
    let mut cut = big(42, Layer::Over);
    cut.clip = Rect::new(47, 101, 21, 23);
    buf.add_sprite(cut);
    let mut cut = big(80, Layer::Over);
    cut.clip = Rect::new(85, 101, 21, 23);
    cut.flip_x = true;
    buf.add_sprite(cut);
    let mut cut = big(118, Layer::Under).painted(Paint::Solid(Rgb::new(90, 220, 240)));
    cut.clip = Rect::new(121, 105, 25, 15);
    buf.add_sprite(cut);
}

/// Blends and masks, in rows 12 and 13 (y 192 to 224), the
/// test card each time:
///
/// - x 4 and 26: added over a gold rectangle, once whole and once gold
///   at opacity 128;
/// - x 48 to 80: mask 0, two cards overlapping `Under`; a card stretched
///   over them `Over` inside the mask, and white added on its edge, a
///   console pixel wide;
/// - x 96 to 128: mask 1, a card at opacity 0, then a magenta inside it
///   and a cyan edge 2 console pixels wide.
fn masks(buf: &mut GlyphBuffer, card: ImageId) {
    let full = Rect::new(0, 0, 16, 16);
    let gold = Rgb::new(250, 200, 60);
    let at = |x: i32, y: i32, w: i32, h: i32| Rect::new(x, y, w, h);
    let mask = |n: u8| MaskId::new(n).unwrap_or_else(|| unreachable!("{n} is under 4"));
    buf.add_overlay(Overlay::new(
        at(4, 196, 40, 20),
        Rgb::new(120, 60, 30),
        Layer::Under,
    ));
    let added = Sprite::new(card, full, at(6, 198, 16, 16), Layer::Over).blended(Blend::Add);
    buf.add_sprite(added);
    let mut faint = Sprite::new(card, full, at(26, 198, 16, 16), Layer::Over)
        .painted(Paint::Solid(gold))
        .blended(Blend::Add);
    faint.opacity = 128;
    buf.add_sprite(faint);
    for rect in [at(48, 196, 16, 16), at(58, 204, 16, 16)] {
        let marks = Sprite::new(card, full, rect, Layer::Under).masked(Masking::Marks(mask(0)));
        buf.add_sprite(marks);
    }
    let inside =
        Sprite::new(card, full, at(46, 194, 32, 30), Layer::Over).masked(Masking::Inside(mask(0)));
    buf.add_sprite(inside);
    let edge = Sprite::new(card, full, at(46, 194, 32, 30), Layer::Over)
        .painted(Paint::Solid(Rgb::new(255, 255, 255)))
        .blended(Blend::Add)
        .masked(Masking::Edge(mask(0), 1));
    buf.add_sprite(edge);
    let mut unseen =
        Sprite::new(card, full, at(98, 196, 24, 24), Layer::Over).masked(Masking::Marks(mask(1)));
    unseen.opacity = 0;
    buf.add_sprite(unseen);
    let over = |paint, masking| {
        Sprite::new(card, full, at(94, 194, 32, 30), Layer::Over)
            .painted(paint)
            .masked(masking)
    };
    buf.add_sprite(over(
        Paint::Solid(Rgb::new(240, 90, 200)),
        Masking::Inside(mask(1)),
    ));
    buf.add_sprite(over(
        Paint::Solid(Rgb::new(90, 220, 240)),
        Masking::Edge(mask(1), 2),
    ));
    runs(buf, card, [mask(0), mask(1)]);
}

/// What a backend that draws a run of like items at once must part or
/// keep, the test card each time:
///
/// - from (122, 158), right of the text run, over a dark rectangle: a
///   green rectangle added between two added cards, over both;
/// - over what [`masks`] drew: a gold bar inside each of its two `masks`,
///   one after the other, twice, with nothing marked between them.
fn runs(buf: &mut GlyphBuffer, card: ImageId, masks: [MaskId; 2]) {
    let full = Rect::new(0, 0, 16, 16);
    let dark = Rgb::new(40, 30, 60);
    buf.add_overlay(Overlay::new(
        Rect::new(120, 157, 38, 18),
        dark,
        Layer::Under,
    ));
    let added = |x: i32| {
        Sprite::new(card, full, Rect::new(x, 158, 16, 16), Layer::Over).blended(Blend::Add)
    };
    buf.add_sprite(added(122));
    let green = Rgb::new(30, 90, 40);
    let between = Overlay::new(Rect::new(132, 162, 14, 8), green, Layer::Over);
    buf.add_overlay(between.blended(Blend::Add));
    buf.add_sprite(added(140));
    for y in [203, 211] {
        for (mask, x) in masks.into_iter().zip([46, 94]) {
            let bar = Sprite::new(card, full, Rect::new(x, y, 32, 5), Layer::Over)
                .painted(Paint::Solid(Rgb::new(250, 200, 60)))
                .masked(Masking::Inside(mask));
            buf.add_sprite(bar);
        }
    }
}

/// Tints and blends, in rows 12 and 13 from x 132 (y 192 to 224), over
/// a slate rectangle `Under`, the test card each time:
///
/// - x 134 and 152: tinted orange, and tinted sky blue at opacity 128 and
///   brightness 102;
/// - x 170 and 188: multiplied, and gold multiplied at opacity 128;
/// - x 206: tinted violet and added;
/// - x 226 to 252: white rectangles at opacity 128, laid over and added,
///   and a gold one multiplied at opacity 128 over both.
fn blends(buf: &mut GlyphBuffer, card: ImageId) {
    let full = Rect::new(0, 0, 16, 16);
    let at = |x: i32| Rect::new(x, 198, 16, 16);
    let slate = Rgb::new(90, 120, 160);
    buf.add_overlay(Overlay::new(
        Rect::new(132, 194, 122, 28),
        slate,
        Layer::Under,
    ));
    let sprite = |x: i32, paint, blend| {
        Sprite::new(card, full, at(x), Layer::Over)
            .painted(paint)
            .blended(blend)
    };
    buf.add_sprite(sprite(
        134,
        Paint::Tinted(Rgb::new(255, 160, 60)),
        Blend::Alpha,
    ));
    let mut faint = sprite(152, Paint::Tinted(Rgb::new(60, 200, 255)), Blend::Alpha);
    faint.opacity = 128;
    faint.brightness = 102;
    buf.add_sprite(faint);
    buf.add_sprite(sprite(170, Paint::Image, Blend::Multiply));
    let mut shadow = sprite(188, Paint::Solid(Rgb::new(250, 200, 60)), Blend::Multiply);
    shadow.opacity = 128;
    buf.add_sprite(shadow);
    buf.add_sprite(sprite(
        206,
        Paint::Tinted(Rgb::new(120, 60, 200)),
        Blend::Add,
    ));
    let white = Rgb::new(255, 255, 255);
    let half = |x: i32, y: i32| Overlay::new(Rect::new(x, y, 26, 10), white, Layer::Over);
    buf.add_overlay(half(226, 197).with_opacity(128));
    buf.add_overlay(half(226, 209).with_opacity(128).blended(Blend::Add));
    let gold = Overlay::new(
        Rect::new(240, 196, 12, 24),
        Rgb::new(250, 200, 60),
        Layer::Over,
    );
    buf.add_overlay(gold.with_opacity(128).blended(Blend::Multiply));
}

/// The sorted sprites (ADR-0196): twenty, `Over`, from y 77 to 95
/// between the gallery's rows, each a quarter of the test card twice its
/// size, 7 pixels apart so each overlaps its neighbours, their tops from
/// y 77 to 80. They are added in a scrambled order and keyed by their
/// feet: of two that overlap, the lower on screen is drawn in front. Every
/// third stands on a `base` 4 pixels above its bottom, so it is drawn as
/// if that much higher; two (the sixth and the seventeenth) are in band 1,
/// over all the rest. Every other one is `Solid`, so the order shows. Two
/// (the fifth and the eighth, its quarter at (8, 8)) are drawn from a sprite atlas
/// ([`SORTED_ATLAS_ID`], ADR-0157) holding the test card, keyed as the
/// others: a painted picture sorts among sprites (ADR-0245).
fn sorted(buf: &mut GlyphBuffer, card: ImageId) {
    use crate::frame::atlas::{show, sprite as atlas_sprite};
    use shuyi_assets::atlas::AtlasBuilder;
    const COUNT: i32 = 20;
    let mut builder = AtlasBuilder::new(SORTED_ATLAS_ID, 32).with_padding(1);
    let card_pixels = Image {
        width: test_card::SIZE,
        height: test_card::SIZE,
        rgba: test_card::pixels(),
    };
    let packed = builder.add("card/test", &card_pixels);
    let atlas = match packed.and_then(|()| builder.build()) {
        Ok(atlas) => atlas,
        Err(e) => unreachable!("the test card packs: {e}"),
    };
    show(&atlas, buf.pictures_mut());
    let paints = [
        Paint::Solid(Rgb::new(240, 90, 200)),
        Paint::Solid(Rgb::new(90, 220, 240)),
        Paint::Solid(Rgb::new(250, 200, 60)),
    ];
    // 7 and 20 share no factor: each sprite once, scrambled.
    for i in (0..COUNT).map(|n| n * 7 % COUNT) {
        let quarter = Rect::new(i % 2 * 8, i / 2 % 2 * 8, 8, 8);
        let dest = Rect::new(4 + i * 7, 77 + i * 5 % 4, 16, 16);
        let mut sprite = Sprite::new(card, quarter, dest, Layer::Over);
        let from_atlas = i == 4 || i == 7;
        if i % 2 == 1 && !from_atlas {
            sprite = sprite.painted(paints[nth(i / 2) % paints.len()]);
        }
        if i % 3 == 0 {
            sprite.base = Some(Rect::new(dest.x, dest.y + 4, 16, 8));
        }
        if i == 5 || i == 16 {
            sprite.sort = SortKey::band(1);
        }
        if from_atlas {
            // The same quarter of the same picture, from the atlas's page.
            let Some(mut painted) = atlas_sprite(&atlas, "card/test", dest, Layer::Over) else {
                unreachable!("the atlas holds the test card");
            };
            painted.src = Rect::new(painted.src.x + quarter.x, painted.src.y + quarter.y, 8, 8);
            buf.add_painted(painted.with_sort(sprite.sort).sorted_by_foot());
            continue;
        }
        buf.add_sprite(sprite.sorted_by_foot());
    }
}

/// The atlas two of the card's sorted sprites are drawn from
/// (between the gallery's rows): its page is the picture `card/sorted#0`.
pub const SORTED_ATLAS_ID: &str = "card/sorted";

/// An 8 × 8 RGBA picture: red across, green down, a blue checker, the
/// top-left pixels clear and the bottom row half clear.
fn rgba_picture() -> Painted {
    let mut picture = Painted::rgba(8, 8);
    for (i, pixel) in picture
        .pixels_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let (x, y) = (i % 8, i / 8);
        let alpha = match (x, y) {
            (0..2, 0..2) => 0,
            (_, 7) => 128,
            _ => 255,
        };
        let level = |v: usize| u8::try_from(v * 36).unwrap_or(u8::MAX);
        let blue = if (x + y) % 2 == 0 { 200 } else { 40 };
        pixel.copy_from_slice(&[level(x), level(y), blue, alpha]);
    }
    picture
}

/// An 8 × 8 indexed picture of three of its four colours in diagonal
/// bands, a pixel wide.
fn indexed_picture() -> Painted {
    let palette = [
        BACKGROUNDS[1],
        FOREGROUNDS[1],
        FOREGROUNDS[2],
        BACKGROUNDS[2],
    ];
    let mut picture = Painted::indexed(8, 8, &palette);
    for (i, pixel) in picture.pixels_mut().iter_mut().enumerate() {
        *pixel = u8::try_from((i % 8 + i / 8) % 3).unwrap_or(0);
    }
    picture
}

/// A one-bit picture `width` × 8: a white frame round a black one, a
/// white cross in it; with a mask, its corners and its middle column
/// left out.
fn one_bit_picture(width: u16, masked: bool) -> Painted {
    let mut picture = Painted::one_bit(width, 8);
    if masked {
        picture = picture.with_mask();
    }
    let stride = picture.stride();
    let w = usize::from(width);
    let white =
        |x: usize, y: usize| x == 0 || y == 0 || x == w - 1 || y == 7 || x == y || x + y == w - 1;
    let pixels = picture.pixels_mut();
    for y in 0..8 {
        for x in 0..w {
            if white(x, y) {
                pixels[y * stride + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    if let Some(mask) = picture.mask_mut() {
        for y in 0..8 {
            for x in 0..w {
                let corner = (x == 0 || x == w - 1) && (y == 0 || y == 7);
                if corner || x == w / 2 {
                    mask[y * stride + x / 8] &= !(0x80 >> (x % 8));
                }
            }
        }
    }
    picture
}

/// The painted pictures, from y 140 below the sprites' gallery, each
/// twice its size: the RGBA one `Under` and `Over` at brightness 102, the
/// indexed one whole and cut by a `clip` on odd pixels, the masked one,
/// the left half of the unmasked one, and one the table lacks, twice
/// (the second from y 158).
fn painted(buf: &mut GlyphBuffer) {
    let pictures = buf.pictures_mut();
    pictures.insert(PAINTED_RGBA, rgba_picture());
    pictures.insert(PAINTED_INDEXED, indexed_picture());
    pictures.insert(PAINTED_MASKED, one_bit_picture(8, true));
    pictures.insert(PAINTED_ONE_BIT, one_bit_picture(16, false));
    let eight = Rect::new(0, 0, 8, 8);
    let at = |x: i32| Rect::new(x, 140, 16, 16);
    let place = |id, x, layer| PaintedSprite::new(id, eight, at(x), layer);
    buf.add_painted(place(PAINTED_RGBA, 4, Layer::Under));
    let mut dim = place(PAINTED_RGBA, 26, Layer::Over);
    dim.brightness = 102;
    buf.add_painted(dim);
    buf.add_painted(place(PAINTED_INDEXED, 48, Layer::Over));
    let mut cut = place(PAINTED_INDEXED, 70, Layer::Under);
    cut.clip = Rect::new(73, 143, 9, 11);
    buf.add_painted(cut);
    buf.add_painted(place(PAINTED_MASKED, 92, Layer::Over));
    buf.add_painted(place(PAINTED_ONE_BIT, 114, Layer::Under));
    buf.add_painted(place(PAINTED_MISSING, 136, Layer::Over));
    let mut missing = place(PAINTED_MISSING, 4, Layer::Under);
    missing.dest.y = 158;
    missing.clip = missing.dest;
    buf.add_painted(missing);
}

/// The atlas whose sprites are on the card (ADR-0157): its pages are
/// pictures of the frame, `card/atlas#0` and on.
pub const ATLAS_ID: &str = "card/atlas";

/// A sprite atlas (ADR-0157), from y 158 beside the missing picture,
/// each sprite twice its size: one packed into the page, `Over`, and one
/// inserted after the page was shown, `Under`, which writes its page
/// again.
fn atlas_sprites(buf: &mut GlyphBuffer) {
    use crate::frame::atlas::{insert, show, sprite};
    use shuyi_assets::atlas::AtlasBuilder;
    let pattern = |w: u32, h: u32, tint: [u8; 3]| {
        let mut image = Image::filled(w, h, [0, 0, 0, 0]);
        let places = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
        for (pixel, (x, y)) in image.rgba.as_chunks_mut::<4>().0.iter_mut().zip(places) {
            // A ring, see-through inside, half clear in one corner.
            let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            let alpha = if x + y < 2 { 128 } else { 255 };
            if edge || (x + y) % 3 == 0 {
                pixel.copy_from_slice(&[tint[0], tint[1], tint[2], alpha]);
            }
        }
        image
    };
    let mut builder = AtlasBuilder::new(ATLAS_ID, 32).with_padding(1);
    let packed = builder.add("card/coin", &pattern(8, 8, [250, 200, 40]));
    let mut atlas = match packed.and_then(|()| builder.build()) {
        Ok(atlas) => atlas,
        Err(e) => unreachable!("the card's atlas packs: {e}"),
    };
    show(&atlas, buf.pictures_mut());
    if let Err(e) = insert(
        &mut atlas,
        buf.pictures_mut(),
        "card/gem",
        &pattern(6, 8, [60, 200, 250]),
    ) {
        unreachable!("the card's gem fits: {e}");
    }
    let places = [
        ("card/coin", Rect::new(26, 158, 16, 16), Layer::Over),
        ("card/gem", Rect::new(48, 158, 12, 16), Layer::Under),
    ];
    for (name, dest, layer) in places {
        if let Some(sprite) = sprite(&atlas, name, dest, layer) {
            buf.add_painted(sprite);
        }
    }
}

/// The text run (ADR-0178 §6): [`RUN_TEXT`] in the atlas as a text font
/// ([`FontTable::insert_cells`], its picture `cells`), from (66, 158)
/// beside the atlas's sprites, off the cell grid, gold with a black
/// outline and a red shadow 2 pixels right and 1 down. Its `Z`, which the
/// atlas lacks, is the fallback glyph.
fn text_run(buf: &mut GlyphBuffer, cells: ImageId, at: (i32, i32)) {
    let mut fonts = FontTable::new();
    let font = fonts.insert_cells(CELLS_FONT, &atlas().0, cells);
    let mut style = TextStyle::new(font);
    style.color = Some(FOREGROUNDS[1]);
    style.outline = Some(FOREGROUNDS[4]);
    style.shadow = Some(Shadow::new(BACKGROUNDS[1], 2, 1));
    let Some(face) = fonts.get(font) else {
        unreachable!("the table holds the font it gave");
    };
    buf.add_text(face, RUN_TEXT, at, &style);
}

/// The backdrop: a scene of 6 × 5 cells, zoom 2, behind cells 21 to 30
/// of rows 2 to 10, its scene pixel (0.5, 0.5) at the window's top-left.
/// The cells there are see-through, some with glyphs, but a few solid
/// ones: one in the clear colour, which hides the scene too.
fn backdrop(buf: &mut GlyphBuffer, card: ImageId) {
    let mut scene = GlyphBuffer::new(6, 5, Cell::new(' ', FOREGROUNDS[0], CLEAR));
    for y in 0..5 {
        for x in 0..6 {
            let i = nth(x + y * 6);
            if i % 5 == 4 {
                continue; // The clear colour.
            }
            let glyph = if i.is_multiple_of(2) {
                GLYPHS[i % 4]
            } else {
                ' '
            };
            let cell = Cell::new(glyph, FOREGROUNDS[i % 5], BACKGROUNDS[i % 4]);
            scene.set(x, y, cell);
        }
    }
    let full = Rect::new(0, 0, 16, 16);
    scene.add_sprite(Sprite::new(
        card,
        full,
        Rect::new(12, 20, 16, 16),
        Layer::Over,
    ));
    let line = Overlay::new(Rect::new(3, 45, 30, 2), Rgb::new(230, 40, 40), Layer::Under);
    scene.add_overlay(line);
    // A mask of the scene's own: the console's mask 0 isn't it.
    let mask = MaskId::new(0).unwrap_or_else(|| unreachable!("0 is under 4"));
    let marks = Sprite::new(card, full, Rect::new(2, 54, 12, 12), Layer::Under);
    scene.add_sprite(marks.masked(Masking::Marks(mask)));
    let edge = Sprite::new(card, full, Rect::new(0, 52, 16, 16), Layer::Over)
        .painted(Paint::Solid(Rgb::new(250, 200, 60)))
        .masked(Masking::Edge(mask, 1));
    scene.add_sprite(edge);
    // Its own picture, which `set_backdrop` copies into the frame's table.
    scene
        .pictures_mut()
        .insert(PAINTED_SCENE, one_bit_picture(16, true));
    let whole = Rect::new(0, 0, 16, 8);
    let painted = PaintedSprite::new(PAINTED_SCENE, whole, Rect::new(30, 4, 16, 8), Layer::Over);
    scene.add_painted(painted);
    let clip = Rect::new(21, 2, 10, 9);
    for y in clip.y..clip.y + clip.h {
        for x in clip.x..clip.x + clip.w {
            let i = nth(x + y);
            let glyph = if i.is_multiple_of(3) {
                GLYPHS[i % 4]
            } else {
                ' '
            };
            buf.set(x, y, Cell::see_through(glyph, FOREGROUNDS[i % 4]));
        }
    }
    buf.set(23, 4, Cell::new('o', FOREGROUNDS[1], BACKGROUNDS[1]));
    buf.set(24, 4, Cell::new('#', FOREGROUNDS[2], CLEAR));
    buf.set(27, 8, Cell::new(' ', FOREGROUNDS[0], BACKGROUNDS[3]));
    buf.set_backdrop(Rc::new(scene), clip, (0.5, 0.5), 2);
}

/// The gizmos, last, over everything: eight lines from (208, 96) into
/// each octant, over the backdrop; two rectangles' outlines, the second
/// cut by a `clip`; two crosses and three circles' outlines below and
/// above it, one of radius 0; and two labels in row 11's cells.
fn gizmos(buf: &mut GlyphBuffer) {
    let ends = [
        (238, 104),
        (216, 126),
        (200, 126),
        (178, 104),
        (178, 88),
        (200, 66),
        (216, 66),
        (238, 88),
    ];
    let mut add = |role, shape, color| buf.add_gizmo(GizmoItem::new("card", role, shape, color));
    for (i, to) in ends.into_iter().enumerate() {
        let line = GizmoShape::Line {
            from: (208, 96),
            to,
        };
        add(GizmoRole::Path, line, FOREGROUNDS[i % FOREGROUNDS.len()]);
    }
    let rect = |x, y, w, h| GizmoShape::Rect {
        rect: Rect::new(x, y, w, h),
    };
    add(GizmoRole::Bounds, rect(170, 36, 24, 14), FOREGROUNDS[0]);
    let circle = |center, radius| GizmoShape::Circle { center, radius };
    add(GizmoRole::Trigger, circle((226, 150), 10), FOREGROUNDS[2]);
    add(GizmoRole::Bone, circle((250, 20), 3), FOREGROUNDS[3]);
    add(GizmoRole::Bone, circle((164, 186), 0), FOREGROUNDS[4]);
    let cross = |at, size| GizmoShape::Cross { at, size };
    add(GizmoRole::Note, cross((186, 150), 4), FOREGROUNDS[1]);
    add(GizmoRole::Note, cross((200, 150), 1), FOREGROUNDS[0]);
    let mut cut = GizmoItem::new(
        "card",
        GizmoRole::Solid,
        rect(226, 40, 18, 10),
        FOREGROUNDS[1],
    );
    cut.clip = Rect::new(230, 38, 20, 6);
    buf.add_gizmo(cut);
    // A label's glyphs are in the cells, and its item draws nothing.
    for (column, text) in [(24, "#o"), (29, "-|")] {
        buf.print_fg(column, 11, text, FOREGROUNDS[2]);
        let label = GizmoShape::Label {
            at: (column * 8, 180),
            text: LabelText::new(text),
        };
        let mut item = GizmoItem::new("card", GizmoRole::Note, label, FOREGROUNDS[2]);
        item.clip = Rect::new(column * 8, 176, 16, 16);
        buf.add_gizmo(item);
    }
}

/// `v` as an index into a list of colours or glyphs (0 if negative).
fn nth(v: i32) -> usize {
    usize::try_from(v).unwrap_or(0)
}

#[cfg(test)]
mod tests;
