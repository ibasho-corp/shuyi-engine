//! How long an outlined paragraph takes to add (tickets 4121 and 4128),
//! timed on the library as it ships: a unit test's build checks each
//! sprite's place over every item, which would swamp the time. Timed in a
//! font without an outline page (eight outline sprites a glyph) and in
//! the same font with one (one a glyph).

use std::io::Write;
use std::time::{Duration, Instant};

use shuyi_assets::font::{Face, FontId, FontTable, Glyph, ProportionalFont};
use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
use shuyi_ui::frame::text::{Shadow, TextStyle};
use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};

/// How many times [`median_add`] adds the paragraph.
const RUNS: usize = 100;

/// A font of `A`, `V`, `B`, `j`, `?` and a space on one 32 × 8 page,
/// two pixels apart from `(1, 1)`, lines 8 pixels apart, with an outline
/// page if `outlined`; `None` if the table refuses it.
fn fonts(outlined: bool) -> Option<(FontTable, FontId)> {
    let mut font = ProportionalFont::new(8);
    font.baseline = 6;
    font.pages = vec!["speed_0.png".into()];
    if outlined {
        font.outline_pages = vec!["speed_0_outline.png".into()];
    }
    for (c, x) in [('A', 1), ('V', 7), ('B', 13), ('j', 19), ('?', 25)] {
        font.glyphs.insert(
            c,
            Glyph::new(
                0,
                ImageRect {
                    x,
                    y: 1,
                    w: 4,
                    h: 6,
                },
                5,
            ),
        );
    }
    font.glyphs.insert(
        ' ',
        Glyph::new(
            0,
            ImageRect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
            2,
        ),
    );
    let size = ImageInfo::new(32, 8);
    let images = ImageTable::new(
        [
            ("fonts/speed_0.png", size),
            ("fonts/speed_0_outline.png", size),
        ]
        .into(),
    );
    let mut fonts = FontTable::new();
    let id = fonts.insert("fonts/speed", font, &images).ok()?;
    Some((fonts, id))
}

/// A paragraph of 434 characters in the font's glyphs.
fn paragraph() -> String {
    let words = ["AV", "Bj", "VAB", "jj?", "BAVA", "?"];
    let mut text = String::new();
    for word in words.iter().cycle() {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word);
        if text.len() >= 434 {
            break;
        }
    }
    text.truncate(434);
    text
}

/// The median of [`RUNS`] times `add_text` takes to add [`paragraph`] in
/// `face`, outlined and shadowed and wrapped at 200 pixels, to a blank
/// buffer.
fn median_add(face: &Face, id: FontId) -> Duration {
    let text = paragraph();
    let black = Rgb::new(0, 0, 0);
    let mut style = TextStyle::new(id);
    style.color = Some(Rgb::new(250, 210, 90));
    style.outline = Some(black);
    style.shadow = Some(Shadow::new(black, 1, 1));
    style.max_width = Some(200);
    let mut times = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let mut buf = GlyphBuffer::new(30, 20, Cell::new(' ', black, black));
        let start = Instant::now();
        let run = buf.add_text(face, &text, (4, 4), &style);
        times.push(start.elapsed());
        assert!(run.is_some());
    }
    times.sort_unstable();
    times[RUNS / 2]
}

/// The measure the ticket's notes give: run it by hand, built for
/// release, `cargo test -p shuyi-ui --release --test it text_speed --
/// --ignored --nocapture`.
#[test]
#[ignore = "a measure, not a check: run it by hand, built for release"]
fn an_outlined_paragraph_adds_in() {
    assert_eq!(paragraph().chars().count(), 434);
    for (outlined, called) in [(false, "eight passes"), (true, "an outline page")] {
        let (fonts, id) = fonts(outlined).unwrap();
        let face = fonts.get(id).unwrap();
        assert_eq!(face.font.page_problems(0, 32, 8), Vec::<String>::new());
        // `--nocapture` shows it; the test asserts nothing more.
        writeln!(
            std::io::stdout(),
            "add_text, 434 characters outlined, {called}: {:?}, the median of {RUNS}",
            median_add(face, id)
        )
        .unwrap();
    }
}
