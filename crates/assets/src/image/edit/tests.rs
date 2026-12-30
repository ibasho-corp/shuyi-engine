use super::*;

use proptest::prelude::*;

/// A `w × h` picture whose pixel at `(x, y)` is `[x, y, 9, 255]`.
fn numbered(w: u32, h: u32) -> Image {
    let at = |n: u32| u8::try_from(n).unwrap();
    let places = (0..h).flat_map(|y| (0..w).map(move |x| [at(x), at(y), 9, 255]));
    of(w, h, &places.collect::<Vec<_>>())
}

fn of(width: u32, height: u32, pixels: &[[u8; 4]]) -> Image {
    Image {
        width,
        height,
        rgba: pixels.concat(),
    }
}

const fn rect(x: u32, y: u32, w: u32, h: u32) -> ImageRect {
    ImageRect { x, y, w, h }
}

const RED: [u8; 4] = [200, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 200, 255];
const CLEAR: [u8; 4] = [0; 4];

#[test]
fn a_crop_is_the_rectangles_pixels() {
    let sheet = numbered(4, 3);
    let cut = of(
        2,
        2,
        &[
            [1, 1, 9, 255],
            [2, 1, 9, 255],
            [1, 2, 9, 255],
            [2, 2, 9, 255],
        ],
    );
    assert_eq!(sheet.crop(rect(1, 1, 2, 2)), Some(cut));
    assert_eq!(
        sheet.crop(rect(4, 3, 0, 0)),
        Some(Image::filled(0, 0, CLEAR))
    );
    assert_eq!(sheet.crop(rect(3, 0, 2, 1)), None);
    assert_eq!(sheet.crop(rect(0, 2, 1, 2)), None);
    assert_eq!(sheet.crop(rect(u32::MAX, 0, 2, 1)), None);
}

#[test]
fn a_cell_counts_the_margin_and_the_spacing() {
    let sheet = numbered(8, 8);
    assert_eq!(sheet.cell((1, 2), (3, 2)), sheet.crop(rect(3, 4, 3, 2)));
    let grid = CellGrid::new((2, 3)).with_margin(1).with_spacing(2);
    assert_eq!(grid.size, (2, 3));
    assert_eq!((grid.margin, grid.spacing), (1, 2));
    assert_eq!(sheet.cell((0, 0), grid), sheet.crop(rect(1, 1, 2, 3)));
    assert_eq!(sheet.cell((1, 0), grid), sheet.crop(rect(5, 1, 2, 3)));
    // The second row's foot is at 9, past the sheet's 8.
    assert_eq!(sheet.cell((0, 1), grid), None);
    assert_eq!(sheet.cell((2, 0), grid), None);
    assert_eq!(sheet.cell((u32::MAX, 0), grid), None);
    let far = CellGrid::new((2, 2)).with_spacing(u32::MAX);
    assert_eq!(sheet.cell((0, 0), far), sheet.crop(rect(0, 0, 2, 2)));
    assert_eq!(sheet.cell((1, 1), far), None);
}

#[test]
fn a_blit_replaces_and_clips() {
    let mut on = Image::filled(3, 2, RED);
    let src = of(2, 2, &[BLUE, CLEAR, BLUE, BLUE]);
    on.blit(&src, (2, 0));
    assert_eq!(on, of(3, 2, &[RED, RED, BLUE, RED, RED, BLUE]));
    let mut on = Image::filled(3, 2, RED);
    on.blit(&src, (0, 1));
    assert_eq!(on, of(3, 2, &[RED, RED, RED, BLUE, CLEAR, RED]));
    // Wholly outside: nothing.
    for at in [(3, 0), (0, 2), (9, 9), (u32::MAX, u32::MAX)] {
        let mut on = Image::filled(3, 2, RED);
        on.blit(&src, at);
        assert_eq!(on, Image::filled(3, 2, RED), "{at:?}");
    }
}

#[test]
fn a_part_blit_copies_what_of_the_rectangle_is_in_both() {
    let src = numbered(3, 3);
    let mut on = Image::filled(4, 2, CLEAR);
    on.blit_part(&src, rect(1, 2, 5, 5), (1, 0));
    let row = [CLEAR, [1, 2, 9, 255], [2, 2, 9, 255], CLEAR];
    assert_eq!(on, of(4, 2, &[row, [CLEAR; 4]].concat()));
    let mut on = Image::filled(2, 2, RED);
    on.blit_part(&src, rect(3, 0, 1, 1), (0, 0));
    on.blit_part(&src, rect(0, 3, 1, 1), (0, 0));
    assert_eq!(on, Image::filled(2, 2, RED));
}

#[test]
fn a_picture_short_of_bytes_is_copied_as_far_as_it_goes() {
    let mut src = numbered(2, 2);
    src.rgba.truncate(8);
    let mut on = Image::filled(2, 2, RED);
    on.blit(&src, (0, 0));
    assert_eq!(on, of(2, 2, &[[0, 0, 9, 255], [1, 0, 9, 255], RED, RED]));
}

#[test]
fn over_blends_by_alpha_and_clips() {
    let half = [0, 0, 200, 128];
    let under = [[200, 0, 0, 255], CLEAR, [200, 0, 0, 100], [1, 2, 3, 0]];
    let mut on = of(2, 2, &under);
    on.over(&Image::filled(2, 2, half), (0, 0));
    // Over opaque: 128/255 of blue. Over clear: the top. Over a half-clear
    // red: alpha 128 + 100 × 127 / 255.
    let mixed = [[100, 0, 100, 255], half, [56, 0, 144, 178], half];
    assert_eq!(on, of(2, 2, &mixed));
    let mut on = of(2, 2, &under);
    on.over(&Image::filled(2, 2, CLEAR), (0, 0));
    assert_eq!(on, of(2, 2, &under));
    let mut on = Image::filled(2, 2, RED);
    on.over(&Image::filled(3, 3, BLUE), (1, 1));
    assert_eq!(on, of(2, 2, &[RED, RED, RED, BLUE]));
}

#[test]
fn a_flip_mirrors_one_way() {
    let sheet = of(2, 2, &[RED, BLUE, CLEAR, [1, 1, 1, 1]]);
    assert_eq!(sheet.flip_x(), of(2, 2, &[BLUE, RED, [1, 1, 1, 1], CLEAR]));
    assert_eq!(sheet.flip_y(), of(2, 2, &[CLEAR, [1, 1, 1, 1], RED, BLUE]));
    for empty in [Image::filled(0, 2, RED), Image::filled(2, 0, RED)] {
        assert_eq!(empty.flip_x(), empty);
        assert_eq!(empty.flip_y(), empty);
    }
}

#[test]
fn map_pixels_changes_each_pixel() {
    let mut image = of(2, 1, &[RED, CLEAR]);
    image.map_pixels(|[r, g, b, a]| [b, g, r, a.saturating_add(1)]);
    assert_eq!(image, of(2, 1, &[[0, 0, 200, 255], [0, 0, 0, 1]]));
}

#[test]
fn key_out_clears_one_colour_at_any_alpha() {
    let near = [200, 0, 1, 255];
    let mut image = of(3, 1, &[RED, [200, 0, 0, 7], near]);
    image.key_out([200, 0, 0]);
    assert_eq!(image, of(3, 1, &[CLEAR, CLEAR, near]));
}

#[test]
fn map_colours_swaps_and_keeps_alpha_and_clear_pixels() {
    let mut image = of(4, 1, &[RED, [0, 0, 200, 9], [200, 0, 0, 0], [1, 2, 3, 4]]);
    image.map_colours(&[
        ([200, 0, 0], [0, 0, 200]),
        ([0, 0, 200], [200, 0, 0]),
        ([200, 0, 0], [5, 5, 5]),
    ]);
    let swapped = [BLUE, [200, 0, 0, 9], [200, 0, 0, 0], [1, 2, 3, 4]];
    assert_eq!(image, of(4, 1, &swapped));
}

#[test]
fn a_tint_takes_the_pixels_brightness() {
    let greys = [
        [50, 50, 50, 9],
        [100, 100, 100, 255],
        [255; 4],
        [7, 7, 7, 0],
    ];
    let mut image = of(4, 1, &greys);
    image.tint_by_brightness([0, 100, 0]);
    // Green 100 is as bright as grey 58.7: grey `v` gives `v × 1000 / 587`,
    // at most 255.
    let green = [
        [0, 85, 0, 9],
        [0, 170, 0, 255],
        [0, 255, 0, 255],
        [7, 7, 7, 0],
    ];
    assert_eq!(image, of(4, 1, &green));
    let mut image = of(1, 1, &[RED]);
    image.tint_by_brightness([0, 0, 0]);
    assert_eq!(image, of(1, 1, &[[0, 0, 0, 255]]));
}

#[test]
fn brightness_weighs_red_green_and_blue() {
    assert_eq!(brightness([1, 0, 0]), 299);
    assert_eq!(brightness([0, 1, 0]), 587);
    assert_eq!(brightness([0, 0, 1]), 114);
    assert_eq!(brightness([255; 3]), 255_000);
}

#[test]
fn hsv_of_the_wheels_colours() {
    let hsv = |hue, saturation, value| Hsv {
        hue,
        saturation,
        value,
    };
    let known = [
        ([0, 0, 0], hsv(0, 0, 0)),
        ([90, 90, 90], hsv(0, 0, 90)),
        ([255, 0, 0], hsv(0, 255, 255)),
        ([255, 255, 0], hsv(6_000, 255, 255)),
        ([0, 255, 0], hsv(12_000, 255, 255)),
        ([0, 255, 255], hsv(18_000, 255, 255)),
        ([0, 0, 255], hsv(24_000, 255, 255)),
        ([255, 0, 255], hsv(30_000, 255, 255)),
        ([200, 150, 100], hsv(3_000, 128, 200)),
        ([100, 150, 200], hsv(21_000, 128, 200)),
        ([255, 0, 128], hsv(32_988, 255, 255)),
    ];
    for (rgb, expected) in known {
        assert_eq!(to_hsv(rgb), expected, "{rgb:?}");
        assert_eq!(from_hsv(expected), rgb, "{expected:?}");
    }
    // Round again from a full turn.
    assert_eq!(from_hsv(hsv(36_000, 255, 255)), [255, 0, 0]);
    assert_eq!(from_hsv(hsv(48_000, 255, 255)), [0, 255, 0]);
}

#[test]
fn a_hue_range_holds_its_ends_and_wraps_past_red() {
    assert!(within(10, (10, 20)) && within(20, (10, 20)));
    assert!(!within(9, (10, 20)) && !within(21, (10, 20)));
    assert!(within(10, (10, 10)));
    let wraps = (35_000, 100);
    assert!(within(35_000, wraps) && within(0, wraps) && within(100, wraps));
    assert!(!within(34_999, wraps) && !within(101, wraps));
}

#[test]
fn recolour_hues_changes_only_colours_in_the_range() {
    let green = [0, 200, 0, 9];
    let grey = [90, 90, 90, 255];
    let unseen = [0, 200, 0, 0];
    let mut image = of(4, 1, &[green, RED, grey, unseen]);
    // Every hue up to green, red's 0 with them: the grey has none.
    let mut saw = Vec::new();
    image.recolour_hues((0, 12_000), |c| {
        saw.push(c.hue);
        Hsv { hue: 24_000, ..c }
    });
    assert_eq!(saw, [12_000, 0]);
    assert_eq!(image, of(4, 1, &[[0, 0, 200, 9], BLUE, grey, unseen]));
}

#[test]
fn halve_weighs_the_colour_by_alpha() {
    let block = [[200, 0, 0, 255], [0, 100, 0, 255], CLEAR, [0, 0, 250, 0]];
    let half = of(2, 2, &block).halve();
    assert_eq!(half, of(1, 1, &[[100, 50, 0, 128]]));
    // Unequal alphas: 90 × 30 / 120 = 22.5, and alpha 120 / 4.
    let block = [[90, 0, 0, 30], [0, 0, 0, 90], CLEAR, CLEAR];
    assert_eq!(of(2, 2, &block).halve(), of(1, 1, &[[23, 0, 0, 30]]));
    // Alpha rounds to nearest: 1/4 to nothing, 2/4 to 1.
    let faint = [[9, 9, 9, 1], CLEAR, CLEAR, CLEAR];
    assert_eq!(mean(faint), CLEAR);
    let faint = [[9, 9, 9, 1], [9, 9, 9, 1], CLEAR, CLEAR];
    assert_eq!(mean(faint), [9, 9, 9, 1]);
}

#[test]
fn halve_takes_every_block_and_rounds_an_odd_side_up() {
    let pixels = [RED, RED, BLUE, RED, RED, BLUE, BLUE, BLUE, RED];
    let half = of(3, 3, &pixels).halve();
    let edge = [0, 0, 200, 128];
    let corner = [200, 0, 0, 64];
    assert_eq!(half, of(2, 2, &[RED, edge, edge, corner]));
    assert_eq!(Image::default().halve(), Image::default());
}

fn any_image() -> impl Strategy<Value = Image> {
    (0..6u32, 0..6u32).prop_flat_map(|(width, height)| {
        let bytes = width as usize * height as usize * 4;
        proptest::collection::vec(any::<u8>(), bytes).prop_map(move |rgba| Image {
            width,
            height,
            rgba,
        })
    })
}

proptest! {
    #[test]
    fn flipping_twice_is_the_picture(image in any_image()) {
        prop_assert_eq!(&image.flip_x().flip_x(), &image);
        prop_assert_eq!(&image.flip_y().flip_y(), &image);
    }

    #[test]
    fn a_crop_of_the_whole_picture_is_the_picture(image in any_image()) {
        let all = rect(0, 0, image.width, image.height);
        prop_assert_eq!(image.crop(all), Some(image));
    }

    #[test]
    fn keying_out_an_absent_colour_changes_nothing(image in any_image(), rgb: [u8; 3]) {
        prop_assume!(image.rgba.as_chunks::<4>().0.iter().all(|p| p[..3] != rgb));
        let mut keyed = image.clone();
        keyed.key_out(rgb);
        prop_assert_eq!(keyed, image);
    }

    #[test]
    fn every_colour_goes_to_hsv_and_back(rgb: [u8; 3]) {
        prop_assert_eq!(from_hsv(to_hsv(rgb)), rgb);
    }
}

#[test]
fn every_colour_of_a_fine_grid_goes_to_hsv_and_back() {
    let steps = || (0..=255u8).step_by(5).chain([1, 2, 253, 254]);
    for r in steps() {
        for g in steps() {
            for b in steps() {
                assert_eq!(from_hsv(to_hsv([r, g, b])), [r, g, b]);
            }
        }
    }
}
