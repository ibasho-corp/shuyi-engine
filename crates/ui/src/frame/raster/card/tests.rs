use alloc::collections::BTreeSet;

use insta::assert_snapshot;

use super::*;
use crate::frame::color::tests::engine_palette;
use crate::frame::gizmo::GizmoShape;
use crate::frame::glyph_buffer::Item;
use crate::frame::painted::{PaintedKind, PaintedTable};
use crate::frame::raster::MISSING_COLOR;

/// Every kind of thing a frame draws, as [`kinds`] names them.
const ALL: [&str; 27] = [
    "Item::Rect",
    "Item::Sprite",
    "Item::Painted",
    "Item::Gizmo",
    "GizmoShape::Rect",
    "GizmoShape::Line",
    "GizmoShape::Cross",
    "GizmoShape::Circle",
    "GizmoShape::Label",
    "PaintedKind::Rgba",
    "PaintedKind::Indexed",
    "PaintedKind::OneBit",
    "PaintedKind::Missing",
    "Layer::Under",
    "Layer::Over",
    "Paint::Image",
    "Paint::Solid",
    "Paint::Dimmed",
    "Paint::Shaded",
    "Paint::Tinted",
    "Blend::Alpha",
    "Blend::Add",
    "Blend::Multiply",
    "Masking::Free",
    "Masking::Marks",
    "Masking::Inside",
    "Masking::Edge",
];

/// What `item` is: its `Item` variant, its `Layer`, a sprite's `Paint`, a
/// sprite's or a rectangle's `Blend`, and a painted picture's kind in `pictures` (or that it is missing). Every
/// `match` here has no `_` arm, so a new variant doesn't compile until it
/// is named here; then [`ALL`] names it, and the card shows it.
fn kinds(item: &Item, pictures: &PaintedTable) -> Vec<&'static str> {
    let layer = match item.layer() {
        Layer::Under => "Layer::Under",
        Layer::Over => "Layer::Over",
    };
    let blend = |blend| match blend {
        Blend::Alpha => "Blend::Alpha",
        Blend::Add => "Blend::Add",
        Blend::Multiply => "Blend::Multiply",
    };
    match item {
        Item::Rect(rect) => vec!["Item::Rect", layer, blend(rect.blend)],
        Item::Sprite(sprite) => {
            let paint = match sprite.paint {
                Paint::Image => "Paint::Image",
                Paint::Solid(_) => "Paint::Solid",
                Paint::Dimmed => "Paint::Dimmed",
                Paint::Shaded(_) => "Paint::Shaded",
                Paint::Tinted(_) => "Paint::Tinted",
            };
            let blend = blend(sprite.blend);
            let masking = match sprite.masking {
                Masking::Free => "Masking::Free",
                Masking::Marks(_) => "Masking::Marks",
                Masking::Inside(_) => "Masking::Inside",
                Masking::Edge(..) => "Masking::Edge",
            };
            vec!["Item::Sprite", layer, paint, blend, masking]
        }
        Item::Painted(painted) => {
            let kind = match pictures.get(painted.picture).map(Painted::kind) {
                Some(PaintedKind::Rgba) => "PaintedKind::Rgba",
                Some(PaintedKind::Indexed) => "PaintedKind::Indexed",
                Some(PaintedKind::OneBit) => "PaintedKind::OneBit",
                None => "PaintedKind::Missing",
            };
            vec!["Item::Painted", layer, kind]
        }
        Item::Gizmo(gizmo) => {
            let shape = match gizmo.shape {
                GizmoShape::Rect { .. } => "GizmoShape::Rect",
                GizmoShape::Line { .. } => "GizmoShape::Line",
                GizmoShape::Cross { .. } => "GizmoShape::Cross",
                GizmoShape::Circle { .. } => "GizmoShape::Circle",
                GizmoShape::Label { .. } => "GizmoShape::Label",
            };
            vec!["Item::Gizmo", layer, shape]
        }
    }
}

/// The card's items, and its backdrop scene's.
fn items(card: &RenderCard) -> Vec<Item> {
    let mut items = card.buffer.items().to_vec();
    if let Some(backdrop) = card.buffer.backdrop() {
        items.extend_from_slice(backdrop.scene().items());
    }
    items
}

/// The card's sprites, and its backdrop scene's.
fn sprites(card: &RenderCard) -> Vec<Sprite> {
    let sprite = |item: Item| match item {
        Item::Sprite(sprite) => Some(sprite),
        Item::Rect(_) | Item::Painted(_) | Item::Gizmo(_) => None,
    };
    items(card).into_iter().filter_map(sprite).collect()
}

#[test]
fn every_item_paint_and_layer_is_on_the_card() {
    let card = build();
    let mut count = BTreeMap::new();
    let pictures = card.buffer.pictures();
    for kind in items(&card).iter().flat_map(|item| kinds(item, pictures)) {
        *count.entry(kind).or_insert(0) += 1;
    }
    let shown: BTreeSet<_> = count.keys().copied().collect();
    assert_eq!(shown, ALL.into_iter().collect(), "{count:?}");
    for (kind, n) in &count {
        assert!(*n >= 2, "{kind} is on the card {n} times, not twice");
    }
}

#[test]
fn the_card_fits_320_by_240() {
    let card = build();
    let bounds = card.buffer.pixel_bounds();
    assert_eq!((bounds.w, bounds.h), (256, 224));
    assert!(bounds.w <= 320 && bounds.h <= 240);
}

#[test]
fn its_sprites_take_every_setting() {
    let card = build();
    let sprites = sprites(&card);
    let values = |f: fn(&Sprite) -> u8| sprites.iter().map(f).collect::<BTreeSet<_>>();
    assert_eq!(values(|s| s.opacity), BTreeSet::from([0, 128, 255]));
    assert_eq!(values(|s| s.brightness), BTreeSet::from([102, 255]));
    assert!(sprites.iter().any(|s| s.flip_x));
    assert!(sprites.iter().any(|s| s.flip_x && s.clip != s.dest));
    assert!(sprites.iter().filter(|s| s.clip != s.dest).count() >= 3);
    let missing = card.table.id(MISSING_PATH).unwrap();
    assert!(!card.images.contains_key(&missing));
    assert!(sprites.iter().any(|s| s.image == missing));
    let test_card = card.table.id(TEST_CARD_PATH).unwrap();
    assert!(card.images.contains_key(&test_card));
}

#[test]
fn it_holds_runs_a_backend_must_part() {
    // An added rectangle between two added sprites, and sprites in two
    // masks in turn, no mark between them.
    let card = build();
    let over: Vec<Item> = items(&card)
        .into_iter()
        .filter(|item| item.layer() == Layer::Over)
        .collect();
    let added = |item: &Item| match item {
        Item::Sprite(sprite) => sprite.blend == Blend::Add,
        _ => false,
    };
    assert!(over.windows(3).any(|run| {
        let between = matches!(&run[1], Item::Rect(rect) if rect.blend == Blend::Add);
        added(&run[0]) && between && added(&run[2])
    }));
    let inside = |item: &Item| match item {
        Item::Sprite(sprite) => match sprite.masking {
            Masking::Inside(mask) => Some(mask.index()),
            _ => None,
        },
        _ => None,
    };
    let in_turn = [Some(0), Some(1), Some(0), Some(1)];
    assert!(
        over.windows(4)
            .any(|run| run.iter().map(inside).eq(in_turn))
    );
    // Each bar shows in its own mask, gold.
    let image = card.painter().render(&card.buffer, 1);
    let gold = Some([250, 200, 60, 255]);
    for (x, y) in [(46, 203), (94, 203), (46, 211), (94, 211)] {
        let shown = (y..y + 5).any(|y| (x..x + 32).any(|x| image.pixel(x, y) == gold));
        assert!(shown, "no gold from ({x}, {y})");
    }
}

#[test]
fn its_cells_take_every_setting() {
    let card = build();
    let buf = &card.buffer;
    let cells: Vec<Cell> = (0..i32::from(ROWS))
        .flat_map(|y| (0..i32::from(COLUMNS)).map(move |x| (x, y)))
        .filter_map(|(x, y)| buf.get(x, y).copied())
        .collect();
    let solid = || cells.iter().filter(|c| !c.see_through);
    let backgrounds: BTreeSet<_> = solid().map(|c| c.bg).collect();
    assert!(backgrounds.len() >= 6, "{backgrounds:?}");
    let glyphs = || cells.iter().filter(|c| c.glyph != ' ');
    assert!(glyphs().map(|c| c.fg).collect::<BTreeSet<_>>().len() >= 4);
    assert!(glyphs().any(|c| card.atlas.glyph_rect(c.glyph).is_none()));
    assert!(cells.iter().any(|c| c.see_through && c.glyph != ' '));
    assert!(solid().any(|c| c.bg == card.clear && c.glyph != ' '));
}

#[test]
fn its_gizmos_take_every_colour_and_their_labels_their_cells() {
    let card = build();
    let gizmos = card.buffer.gizmos();
    let lines = gizmos
        .iter()
        .filter(|g| matches!(g.shape, GizmoShape::Line { .. }));
    let colours: BTreeSet<_> = lines.map(|g| g.color).collect();
    assert_eq!(colours.len(), 5, "{colours:?}");
    let labels: Vec<_> = gizmos
        .iter()
        .filter_map(|g| match g.shape {
            GizmoShape::Label { at, .. } => Some((at, g.clip)),
            _ => None,
        })
        .collect();
    assert_eq!(
        labels,
        [
            ((192, 180), Rect::new(192, 176, 16, 16)),
            ((232, 180), Rect::new(232, 176, 16, 16))
        ]
    );
    // Each label's glyphs are in those cells.
    assert_eq!(card.buffer.get(24, 11).map(|c| c.glyph), Some('#'));
    assert_eq!(card.buffer.get(30, 11).map(|c| c.glyph), Some('|'));
}

#[test]
fn its_backdrop_is_zoomed_and_offset_by_half_a_scene_pixel() {
    let card = build();
    let backdrop = card.buffer.backdrop().unwrap();
    assert_eq!(backdrop.zoom(), 2);
    assert_eq!(backdrop.origin_px(), (0.5, 0.5));
    // At the window's scale 3, half a scene pixel is 3 window pixels.
    assert_eq!(backdrop.scene_offset(3), (-3, -3));
}

#[test]
fn the_painter_shows_what_is_missing_in_the_missing_colour() {
    let card = build();
    let image = card.painter().render(&card.buffer, 1);
    assert_eq!((image.width, image.height), (256, 224));
    let Rgb { r, g, b } = MISSING_COLOR;
    // The missing picture, the seventh of the first row of sprites.
    assert_eq!(image.pixel(140, 40), Some([r, g, b, 255]));
    // The fallback glyph, a checkerboard, in cell (0, 1).
    assert_eq!(image.pixel(2, 18), Some([r, g, b, 255]));
    let [cr, cg, cb] = [CLEAR.r, CLEAR.g, CLEAR.b];
    assert_eq!(image.pixel(1, 18), Some([cr, cg, cb, 255]));
}

#[test]
fn a_wide_glyph_is_painted_over_its_two_cells() {
    let card = build();
    let buf = &card.buffer;
    assert!(buf.get(11, 11).unwrap().is_continuation());
    assert!(buf.get(23, 11).is_some_and(|c| !c.is_continuation()));
    let image = card.painter().render(buf, 1);
    let Rgb { r, g, b } = FOREGROUNDS[1];
    // Row 11 is y 176 on: the wide glyph from cell 10 (x 80), its bar
    // down at its x 5 and its right side at its x 14, in cell 11.
    assert_eq!(image.pixel(85, 179), Some([r, g, b, 255]));
    assert_eq!(image.pixel(94, 179), Some([r, g, b, 255]));
    let [cr, cg, cb] = [CLEAR.r, CLEAR.g, CLEAR.b];
    assert_eq!(image.pixel(90, 179), Some([cr, cg, cb, 255]));
    // Without its continuation, in cell 22: the fallback.
    let Rgb { r, g, b } = MISSING_COLOR;
    assert_eq!(image.pixel(177, 179), Some([r, g, b, 255]));
}

#[test]
fn it_holds_an_atlas_sprite_and_an_inserted_one() {
    let card = build();
    let pictures = card.buffer.pictures();
    let page = pictures.get(PaintedId::new("card/atlas#0")).unwrap();
    // Shown, then written again by the insert.
    assert_eq!(page.revision(), 2);
    let on_page: Vec<Rect> = items(&card)
        .into_iter()
        .filter_map(|item| match item {
            Item::Painted(p) if p.picture.name() == "card/atlas#0" => Some(p.src),
            _ => None,
        })
        .collect();
    assert_eq!(on_page, [Rect::new(1, 1, 8, 8), Rect::new(10, 1, 6, 8)]);
    // The painter draws the inserted sprite's pixels: its ring's corner.
    let picture = card.painter().render(&card.buffer, 1);
    assert_eq!(picture.pixel(48 + 2, 158 + 15), Some([60, 200, 250, 255]));
}

#[test]
fn it_draws_a_text_run_with_an_outline_and_a_shadow() {
    let card = build();
    let runs = card.buffer.texts();
    assert_eq!(runs.len(), 1);
    let run = &runs[0];
    assert_eq!(run.text, RUN_TEXT);
    assert!(run.style.outline.is_some() && run.style.shadow.is_some());
    assert!(!run.cut);
    // Six glyphs of 8 from x 66, the outline a pixel round, the shadow 2
    // right and 1 down.
    assert_eq!(run.rect, Rect::new(65, 157, 52, 19));
    let atlas = card.table.id(FONT_ATLAS_PATH).unwrap();
    assert_eq!(card.images.get(&atlas), Some(&card.atlas_image));
    // Its pixels: the glyphs, the outline and the shadow each show.
    let image = card.painter().render(&card.buffer, 1);
    let mut colours = BTreeSet::new();
    for y in 157..176 {
        for x in 65..117 {
            colours.insert(image.pixel(x, y).unwrap());
        }
    }
    for Rgb { r, g, b } in [FOREGROUNDS[1], FOREGROUNDS[4], BACKGROUNDS[1]] {
        assert!(colours.contains(&[r, g, b, 255]), "{colours:?}");
    }
    // The `#`'s ink in gold, the outline left of it in black.
    let Rgb { r, g, b } = FOREGROUNDS[1];
    assert_eq!(image.pixel(66 + 3, 158 + 5), Some([r, g, b, 255]));
    let Rgb { r, g, b } = FOREGROUNDS[4];
    assert_eq!(image.pixel(66, 158 + 5), Some([r, g, b, 255]));
}

#[test]
fn the_card_is_the_same_every_time() {
    assert_eq!(build(), build());
    let card = build();
    let painter = card.painter();
    assert_eq!(
        painter.render(&card.buffer, 3),
        painter.render(&card.buffer, 3)
    );
}

/// The atlas's picture, a row of text per pixel row: `#` where a glyph's
/// pixel is set, `.` where it is see-through. Its cells: the space, `#`,
/// `o`, `-`, `|`, the fallback, the two of the wide glyph and the bold
/// face's `o`.
const ATLAS: &str = "\
...................................##...................................
...................................##...................................
.........######....................##.....#.#.#..##############.........
.........######..######............##....#.#.#...#...#........#..#######
.........######..#....#............##.....#.#.#..#...#........#..#######
.........######..#....#............##....#.#.#...#...#........#..##...##
.........######..#....#............##.....#.#.#..#...#........#..##...##
.........######..#....#.########...##....#.#.#...##############..##...##
.........######..#....#.########...##.....#.#.#..#...#........#..##...##
.........######..#....#............##....#.#.#...#...#........#..##...##
.........######..#....#............##.....#.#.#..#...#........#..##...##
.........######..#....#............##....#.#.#...#...#........#..#######
.........######..######............##.....#.#.#..#...#........#..#######
.........######....................##....#.#.#...##############.........
...................................##...................................
...................................##...................................
";

#[test]
fn the_atlas_is_boxes_and_bars() {
    let card = build();
    let image = &card.atlas_image;
    let mut text = String::new();
    for y in 0..image.height {
        for x in 0..image.width {
            let [r, g, b, a] = image.pixel(x, y).unwrap();
            text.push(match [r, g, b, a] {
                [255, 255, 255, 255] => '#',
                [0, 0, 0, 0] => '.',
                _ => '?',
            });
        }
        text.push('\n');
    }
    assert_eq!(text, ATLAS);
    let at = |glyph| card.atlas.glyph_rect(glyph).map(|r| (r.x, r.y));
    assert_eq!(at(' '), Some((0, 0)));
    assert_eq!(at(FALLBACK_GLYPH), Some((40, 0)));
    let bold = card.atlas.bold_rect('o').map(|r| (r.x, r.y));
    assert_eq!(bold, Some((64, 0)));
}

#[test]
fn the_card_is_as_its_snapshot_says() {
    // Every cell, item and backdrop of the card, so a change to what it
    // shows is seen in review.
    assert_snapshot!(build().buffer.to_snapshot(&engine_palette()));
}

#[test]
fn a_cap_from_the_bold_face_is_drawn_once_unlike_two_strikes() {
    let mut card = build();
    let buf = &card.buffer;
    // The cap of `o` in row 1: its glyph's top-left pixel, moved.
    let x = (26..COLUMNS).find(|&x| buf.get(i32::from(x), 1).is_some_and(|c| c.glyph == 'o'));
    let x = i32::from(x.unwrap());
    let style = buf.glyph_style(x, 1);
    assert!(style.bold);
    let (left, top) = (x * 8 + i32::from(style.dx), 16 + i32::from(style.dy));
    let fg = FOREGROUNDS[1];
    let lit = |image: &Image, dx: i32, dy: i32| {
        let at = |v: i32| u32::try_from(v).unwrap();
        image.pixel(at(left + dx), at(top + dy)) == Some([fg.r, fg.g, fg.b, 255])
    };
    // The bold face's outline is 2 px thick down too: row 4 is inked
    // across, which `o` struck twice, 1 px apart, never is.
    let bold = card.painter().render(buf, 1);
    assert!(lit(&bold, 4, 4) && lit(&bold, 2, 6) && lit(&bold, 7, 6));
    card.atlas.bold.clear();
    let struck = card.painter().render(&card.buffer, 1);
    assert!(!lit(&struck, 4, 4) && lit(&struck, 4, 3) && lit(&struck, 2, 6) && lit(&struck, 7, 6));
}

#[test]
fn the_half_card_shows_the_whole_card_at_half_size() {
    let half = build_half();
    let backdrop = half.buffer.backdrop().unwrap();
    assert_eq!(backdrop.scale(), BackdropScale::Half);
    assert_eq!(backdrop.zoom(), 1);
    assert_eq!(backdrop.clip(), HALF_WINDOW);
    // The scene is the card without its backdrop, and it has every kind
    // of thing the card has.
    let mut whole = build().buffer;
    whole.clear_backdrop();
    assert_eq!(backdrop.scene(), &whole);
    let painter = half.painter();
    let card = painter.render(&whole, 1);
    let window = backdrop.clip_px();
    let (left, top) = (window.x.unsigned_abs(), window.y.unsigned_abs());
    assert_eq!((window.w, window.h), (128, 112));
    // At scale 1 the window keeps every second pixel of every second row
    // of the card; at scale 2 it is the card, pixel for pixel. The
    // see-through glyph at cell (9, 4) is drawn over it.
    let glyph = (9 * 8..10 * 8, 4 * 16..5 * 16);
    for (scale, step) in [(1, 2), (2, 1)] {
        let image = painter.render(&half.buffer, scale);
        for y in 0..112 * scale {
            for x in 0..128 * scale {
                let (cx, cy) = (left * scale + x, top * scale + y);
                if glyph.0.contains(&(cx / scale)) && glyph.1.contains(&(cy / scale)) {
                    continue;
                }
                assert_eq!(
                    image.pixel(cx, cy),
                    card.pixel(x * step, y * step),
                    "window pixel ({x}, {y}) at scale {scale}"
                );
            }
        }
        // Outside the window, the frame's own cells.
        let Rgb { r, g, b } = BACKGROUNDS[0];
        let outside = image.pixel(left * scale - 1, top * scale);
        assert_eq!(outside, Some([r, g, b, 255]));
    }
}

#[test]
fn its_sorted_sprites_are_kept_in_their_keys_order() {
    let card = build();
    // Each keyed item's key and foot, in draw order: the sprites', and the
    // two atlas sprites'.
    let keyed: Vec<(SortKey, i32, bool)> = items(&card)
        .into_iter()
        .filter_map(|item| match item {
            Item::Sprite(s) => Some((s.sort, s.foot(), false)),
            Item::Painted(p) => Some((p.sort, p.foot(), true)),
            Item::Rect(_) | Item::Gizmo(_) => None,
        })
        .filter(|(sort, ..)| !sort.is_default())
        .collect();
    assert_eq!(keyed.len(), 20);
    assert!(keyed.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert!(keyed.iter().all(|(sort, foot, _)| sort.y == *foot));
    assert_eq!(keyed.iter().filter(|(sort, ..)| sort.z == 1).count(), 2);
    // Two are atlas sprites, among the others, not after them all.
    let atlas: Vec<usize> = (0..keyed.len()).filter(|&i| keyed[i].2).collect();
    assert_eq!(atlas.len(), 2);
    assert!(atlas.iter().all(|&i| i < 17), "{atlas:?}");
    let sprites: Vec<Sprite> = sprites(&card)
        .into_iter()
        .filter(|s| !s.sort.is_default())
        .collect();
    // Some keyed by a base's foot: the foot isn't always the bottom of
    // `dest`.
    assert!(sprites.iter().any(|s| s.foot() != s.dest.y + s.dest.h - 1));
}

#[test]
fn the_large_card_is_its_frame_at_the_first_size_drawn_twice_as_big() {
    let large = build_large();
    assert_eq!(large.buffer.glyph_scale(), 2);
    assert_eq!(large.buffer.pixel_bounds(), build().buffer.pixel_bounds());
    // The first row: each glyph on each background, 16 cells.
    for (x, bg) in (0..16).zip(BACKGROUNDS.iter().flat_map(|bg| [bg; 4])) {
        let cell = large.buffer.get(x, 0).unwrap();
        let i = nth(x);
        assert_eq!((cell.glyph, cell.bg), (GLYPHS[i % 4], *bg), "{x}");
        assert_eq!(cell.fg, FOREGROUNDS[i % 5], "{x}");
    }
    let painter = large.painter();
    // Every pixel is a pixel of the same frame at the font's own size: the
    // caps' boxes, the second strike, the run's outline and shadow too.
    for scale in 1..=3_u8 {
        let first = ConsoleSpec::text(16, 7);
        let by = u16::from(scale);
        let spec = ConsoleSpec {
            cell_w: first.cell_w * by,
            cell_h: first.cell_h * by,
            ..first
        };
        let small = large_frame(first, 1, &large.table);
        let big = large_frame(spec, scale, &large.table);
        assert!(!big.texts()[0].cut);
        let expected = painter.render(&small, scale.into());
        assert!(painter.render(&big, 1) == expected, "at scale {scale}");
        if scale == 2 {
            assert_eq!(big, large.buffer);
        }
    }
}
