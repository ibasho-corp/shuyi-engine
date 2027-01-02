use super::*;
use crate::frame::console::{Factor, place};

/// 800 × 512 pixels.
const OWN: ConsoleSpec = ConsoleSpec::text(100, 32);

/// The windows of the table below, and one of no size.
const WINDOWS: [(u32, u32); 7] = [
    (1280, 800),
    (1366, 768),
    (1920, 1080),
    (3840, 1080),
    (800, 1280),
    (640, 400),
    (0, 0),
];

#[test]
fn an_800_by_512_console_grows_to_the_common_windows() {
    use ScaleMode::{Fit, Integer};
    // The window, the mode, the console's cells, its size in the window and
    // its place there.
    let rows = [
        ((1280, 800), Integer, (160, 50), (1280, 800), (0, 0)),
        ((1366, 768), Integer, (170, 48), (1360, 768), (3, 0)),
        ((1920, 1080), Integer, (120, 33), (1920, 1056), (0, 12)),
        // The most columns.
        ((3840, 1080), Integer, (200, 33), (3200, 1056), (320, 12)),
        // The most rows.
        ((800, 1280), Integer, (100, 64), (800, 1024), (0, 128)),
        // Too small for it at 1×.
        ((640, 400), Integer, (100, 32), (800, 512), (-80, -56)),
        ((1280, 800), Fit, (102, 32), (1275, 800), (2, 0)),
        // The whole scale, which fills enough of it.
        ((1920, 1080), Fit, (120, 33), (1920, 1056), (0, 12)),
    ];
    for (window, mode, (cols, rows), size, at) in rows {
        let grown = expand(OWN, Aspect::expand(200, 64), mode, window);
        assert_eq!(grown, OWN.sized(cols, rows), "{window:?} {mode:?}");
        let placed = place(mode, frame_of(grown), window);
        assert_eq!((placed.w, placed.h), size, "{window:?} {mode:?}");
        assert_eq!((placed.x, placed.y), at, "{window:?} {mode:?}");
    }
}

#[test]
fn keep_is_the_default_and_never_grows() {
    assert_eq!(Aspect::default(), Aspect::Keep);
    for window in WINDOWS {
        for mode in ScaleMode::ALL {
            assert_eq!(expand(OWN, Aspect::Keep, mode, window), OWN, "{window:?}");
        }
    }
}

#[test]
fn a_grown_side_stays_within_the_pixels_drawn() {
    let small = ConsoleSpec::text(40, 20);
    let any = Aspect::expand(u16::MAX, u16::MAX);
    let grown = expand(small, any, ScaleMode::Fit, (8000, 400));
    assert_eq!(grown, small.sized(512, 20));
    // A console bigger than that keeps its own size.
    let big = ConsoleSpec::text(600, 300);
    assert_eq!(expand(big, any, ScaleMode::Fit, (9000, 4800)), big);
}

#[test]
fn a_window_that_gives_no_scale_gives_the_own_console() {
    let any = Aspect::expand(u16::MAX, u16::MAX);
    for window in [(0, 0), (0, 900), (900, 0)] {
        for mode in ScaleMode::ALL {
            assert_eq!(expand(OWN, any, mode, window), OWN, "{window:?}");
        }
    }
    // High enough for more rows, and too narrow for 1×.
    let narrow = (799, 2000);
    assert_eq!(expand(OWN, any, ScaleMode::Integer, narrow), OWN);
    assert_eq!(expand(OWN, any, ScaleMode::Fit, narrow).rows, 125);
}

#[test]
fn a_bound_below_the_own_console_is_the_own_console() {
    let wide = expand(OWN, Aspect::expand(150, 1), ScaleMode::Integer, (1600, 900));
    assert_eq!(wide, OWN.sized(150, 32));
    let tall = expand(OWN, Aspect::expand(0, 50), ScaleMode::Integer, (1500, 800));
    assert_eq!(tall, OWN.sized(100, 50));
}

/// Whether two factors are the same fraction.
fn same(a: Factor, b: Factor) -> bool {
    u64::from(a.num) * u64::from(b.den) == u64::from(b.num) * u64::from(a.den)
}

proptest::proptest! {
    #[test]
    fn a_console_grows_as_far_as_its_scale_and_its_bounds_let_it(
        cells in (1u16..=200, 1u16..=200),
        cell in (1u16..=32, 1u16..=32),
        window in (0u32..=8000, 0u32..=8000),
        max in (proptest::prelude::any::<u16>(), proptest::prelude::any::<u16>()),
        near in proptest::prelude::any::<bool>(),
        fit in proptest::prelude::any::<bool>(),
    ) {
        let own = ConsoleSpec { cols: cells.0, rows: cells.1, cell_w: cell.0, cell_h: cell.1 };
        // Half the time a bound the windows reach.
        let max = if near { (max.0 % 400, max.1 % 400) } else { max };
        let mode = if fit { ScaleMode::Fit } else { ScaleMode::Integer };
        let grown = expand(own, Aspect::expand(max.0, max.1), mode, window);
        proptest::prop_assert_eq!(grown.cell_px(), own.cell_px());

        let (before, after) = (
            place(mode, frame_of(own), window).scale,
            place(mode, frame_of(grown), window).scale,
        );
        proptest::prop_assert!(same(before, after), "{:?} then {:?}", before, after);

        let by = scale(mode, frame_of(own), window);
        let sides = [
            (own.cols, grown.cols, max.0, cell.0, window.0),
            (own.rows, grown.rows, max.1, cell.1, window.1),
        ];
        for (own, grown, max, cell, window) in sides {
            proptest::prop_assert!(own <= grown && grown <= max.max(own));
            let px = |cells: u16| u64::from(cells) * u64::from(cell);
            let drawn = u64::from(MAX_DRAW_PX);
            proptest::prop_assert!(px(grown) <= drawn || grown == own);
            if by.num == 0 {
                proptest::prop_assert_eq!(grown, own);
                continue;
            }
            let bounded = grown >= max || px(grown + 1) > drawn;
            let next = px(grown + 1) * u64::from(by.num);
            proptest::prop_assert!(bounded || next > u64::from(window) * u64::from(by.den));
        }
    }
}
