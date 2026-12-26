//! What a fill costs the heap (ticket 4118): once a frame's lists have
//! their room, clearing the whole buffer and filling a menu over 1,000
//! sprites allocate nothing, the sprites the menu's edges cut included.
//! It counts this thread's own calls (`global::thread_reading`): the test
//! harness's thread allocates beside it (ticket 3929).

use shuyi_alloc_count::global;
use shuyi_assets::image::{ImageId, ImageInfo, ImageTable};
use shuyi_ui::frame::{Cell, GlyphBuffer, Layer, Rect, Rgb, SortKey, Sprite};

/// This thread's calls to the heap since the last reading: only a build
/// that counts runs this test.
fn allocs() -> u32 {
    global::thread_reading()
        .unwrap_or_else(|| panic!("this build doesn't count"))
        .allocs
}

/// A 40 × 25 map of 1,000 tiles, each half a cell off the grid, so a fill
/// on the cells cuts the tiles on its edges in two or four.
fn draw_map(buf: &mut GlyphBuffer, image: ImageId) {
    for y in 0..25 {
        for x in 0..40 {
            let dest = Rect::new(x * 8 + 4, y * 16 + 8, 8, 16);
            buf.add_sprite(Sprite::new(
                image,
                Rect::new(0, 0, 8, 16),
                dest,
                Layer::Under,
            ));
        }
    }
}

#[test]
fn a_whole_clear_and_a_fill_over_1000_sprites_allocate_nothing() {
    let table = ImageTable::new([("tile.png", ImageInfo::new(8, 16))].into());
    let image = table.id("tile.png").unwrap_or_else(|| unreachable!());
    let blank = Cell::new(' ', Rgb::new(200, 200, 200), Rgb::new(0, 0, 0));
    let mut buf = GlyphBuffer::new(40, 25, blank);
    let menu = Rect::new(10, 5, 20, 12);
    let frame = |buf: &mut GlyphBuffer| {
        buf.fill_rect(buf.bounds(), blank);
        draw_map(buf, image);
        buf.fill_rect(menu, blank);
    };
    // The first frame gives the lists their room.
    frame(&mut buf);
    buf.fill_rect(buf.bounds(), blank);
    draw_map(&mut buf, image);
    assert_eq!(buf.items().len(), 1_000);
    allocs();
    buf.fill_rect(menu, blank);
    assert_eq!(allocs(), 0, "a fill over 1,000 sprites");
    // The menu's edges split the tiles they cross; those inside are gone.
    assert!(buf.items().len() > 1_000 - 20 * 12);
    buf.fill_rect(buf.bounds(), blank);
    assert_eq!(allocs(), 0, "a whole-buffer clear");
    assert_eq!(buf.items(), []);
}

/// What a fill costs in time, run by hand on an optimised build: the
/// medians of 100 fills of a menu row over a map of 3,686 sprites, and of
/// 100 steady frames of it (cleared, drawn, 14 menu rows filled).
/// `cargo test -p shuyi-ui --release --test fill timing -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, run by hand"]
fn timing() {
    use std::time::{Duration, Instant};

    let table = ImageTable::new([("tile.png", ImageInfo::new(8, 16))].into());
    let image = table.id("tile.png").unwrap_or_else(|| unreachable!());
    let blank = Cell::new(' ', Rgb::new(200, 200, 200), Rgb::new(0, 0, 0));
    let src = Rect::new(0, 0, 8, 16);
    // 3,600 tiles and 86 units standing on them, their heads a cell up.
    let scene = |buf: &mut GlyphBuffer| {
        for y in 0..36 {
            for x in 0..100 {
                let dest = Rect::new(x * 8, y * 16, 8, 16);
                buf.add_sprite(Sprite::new(image, src, dest, Layer::Under));
            }
        }
        for i in 0..86 {
            let (x, y) = ((i * 37) % 98 * 8, (i * 13) % 34 * 16 + 16);
            let mut unit = Sprite::new(image, src, Rect::new(x, y - 8, 16, 24), Layer::Over);
            unit.base = Some(Rect::new(x, y, 16, 16));
            buf.add_sprite(unit.with_sort(SortKey::band(1).with_y(y + 16)));
        }
    };
    let menu = |row: i32| Rect::new(60, 4 + row, 30, 1);
    let median = |mut times: Vec<Duration>| {
        times.sort_unstable();
        times[times.len() / 2]
    };
    let mut drawn = GlyphBuffer::new(100, 36, blank);
    scene(&mut drawn);
    assert_eq!(drawn.items().len(), 3_686);
    let mut fills = Vec::new();
    for _ in 0..100 {
        let mut buf = drawn.clone();
        let start = Instant::now();
        buf.fill_rect(menu(0), blank);
        fills.push(start.elapsed());
    }
    let mut buf = drawn.clone();
    let mut frames = Vec::new();
    for _ in 0..101 {
        let start = Instant::now();
        buf.fill_rect(buf.bounds(), blank);
        scene(&mut buf);
        for row in 0..14 {
            buf.fill_rect(menu(row), blank);
        }
        frames.push(start.elapsed());
    }
    // The first frame gives the lists their room.
    frames.remove(0);
    std::eprintln!(
        "one fill {:?}, steady frame {:?}",
        median(fills),
        median(frames)
    );
}
