//! The text box's glyph look, on the engine's own palette.

use super::*;
use crate::dialogue::{SkipView, TextBox, TextView, WaitView};
use crate::frame::Cell;
use crate::frame::color::tests::engine_palette;
use crate::text::LineSpacing;
use crate::widgets::menu::MenuItemView;
use core::fmt::Write as _;
use shuyi_assets::font::{CellWidths, FontAtlasDef};

/// A 40-cell box on rows 10 to 16, its text from (3, 12).
const PLACE: BoxPlace = BoxPlace {
    frame: Rect::new(0, 10, 40, 7),
    text_x: 3,
    text_y: 12,
    narration: NarrationAlign::Centered,
};

fn text(lines: &[&str]) -> TextView {
    let lines: Vec<String> = lines.iter().map(|&l| l.to_owned()).collect();
    TextView {
        narration: false,
        spacing: LineSpacing::default(),
        shown: lines.iter().map(|l| l.chars().count()).sum(),
        lines,
        choices: None,
        skip: None,
        waiting: None,
    }
}

fn replies(labels: &[&str], focus: usize) -> MenuView {
    let item = |(i, &label): (usize, &&str)| MenuItemView {
        label: label.into(),
        picture: None,
        suffix: None,
        note: None,
        enabled: true,
        focused: i == focus,
    };
    MenuView::new(labels.iter().enumerate().map(item).collect())
}

fn painted(view: &TextView, speaker: Option<&str>) -> (GlyphBuffer, Palette) {
    let mut c = crate::toy::ctx();
    c.palette = engine_palette();
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
    paint(&c, &mut buf, PLACE, view, speaker);
    (buf, c.palette)
}

/// `len` cells of row `y` from column `x`.
fn cells(buf: &GlyphBuffer, y: i32, x: i32, len: i32) -> String {
    (x..x + len)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect()
}

#[test]
fn the_box_has_the_speakers_name_on_its_border_and_the_text_inside() {
    let (buf, p) = painted(&text(&["Hello there."]), Some("Mei"));
    assert_eq!(buf.row_text(9), "x".repeat(40), "above the box");
    assert!(
        buf.row_text(10).starts_with("┌── Mei ──"),
        "{}",
        buf.row_text(10)
    );
    assert!(buf.row_text(16).starts_with('└'));
    assert!(buf.row_text(12).starts_with("│  Hello there."));
    let at = |x, y| *buf.get(x, y).unwrap();
    assert_eq!(at(4, 10).fg, p.engine(EngineColor::Highlight));
    assert_eq!(at(0, 10).fg, p.engine(EngineColor::Border));
    assert_eq!(at(3, 12).fg, p.engine(EngineColor::Text));
    assert_eq!(at(3, 12).bg, p.engine(EngineColor::Panel));
    // No speaker: no name.
    let (buf, _) = painted(&text(&["Hi."]), None);
    assert!(buf.row_text(10).starts_with("┌───────"));
}

#[test]
fn only_the_revealed_text_shows() {
    let mut view = text(&["abc", "defg"]);
    view.shown = 5;
    let (buf, _) = painted(&view, None);
    assert!(buf.row_text(12).starts_with("│  abc "));
    assert!(buf.row_text(13).starts_with("│  de "));
}

#[test]
fn narration_is_dim_and_centred_and_one_line_sits_in_the_middle() {
    let mut view = text(&["It rains."]);
    view.narration = true;
    let (buf, p) = painted(&view, None);
    // 9 characters in 40 cells: from column 15, on the middle row.
    assert_eq!(buf.row_text(12).trim_matches(['│', ' ']), "");
    assert_eq!(cells(&buf, 13, 15, 9), "It rains.");
    assert_eq!(buf.get(15, 13).unwrap().fg, p.engine(EngineColor::TextDim));
    // Two lines fill from the top.
    let mut view = text(&["It rains.", "Hard."]);
    view.narration = true;
    let (buf, _) = painted(&view, None);
    assert_eq!(cells(&buf, 12, 15, 9), "It rains.");
    assert_eq!(cells(&buf, 13, 17, 5), "Hard.");
}

#[test]
fn the_replies_grow_the_box_upward_under_the_line_they_answer() {
    let mut view = text(&["Ready?"]);
    view.choices = Some(replies(&["Yes.", "No.", "Later."], 1));
    // The line, a blank row and three replies end on the ▼'s row (15).
    assert_eq!(box_rect(PLACE, &view), (Rect::new(0, 9, 40, 8), 11));
    let (buf, p) = painted(&view, Some("Guide"));
    assert!(buf.row_text(9).starts_with("┌── Guide"));
    assert!(buf.row_text(11).starts_with("│  Ready?"));
    let found = buf.row_text(12);
    assert!(found.trim_matches(['│', ' ']).is_empty(), "{found:?}");
    assert!(buf.row_text(13).starts_with("│    Yes."));
    assert!(buf.row_text(14).starts_with("│  > No."));
    assert!(buf.row_text(15).starts_with("│    Later."));
    assert_eq!(buf.get(5, 14).unwrap().fg, p.engine(EngineColor::Highlight));
    assert_eq!(buf.get(5, 13).unwrap().fg, p.engine(EngineColor::Text));
    // Narration above replies isn't centred down a row.
    view.narration = true;
    let (buf, _) = painted(&view, None);
    assert!(buf.row_text(11).contains("Ready?"));
    // Replies with no line: no blank row; few enough fit the box as it is.
    let mut view = text(&[]);
    view.choices = Some(replies(&["Yes.", "No."], 0));
    assert_eq!(box_rect(PLACE, &view), (PLACE.frame, 12));
    view.choices = Some(replies(&["a", "b", "c", "d", "e"], 0));
    assert_eq!(box_rect(PLACE, &view), (Rect::new(0, 9, 40, 8), 11));
    // Without replies the box is as placed.
    assert_eq!(box_rect(PLACE, &text(&["x"])), (PLACE.frame, 12));
}

#[test]
fn the_skip_question_shows_instead_of_the_text() {
    let mut view = text(&["Hello."]);
    view.skip = Some(SkipView {
        question: "Skip scene?".to_owned(),
        answers: "f yes / d no".into(),
    });
    view.choices = Some(replies(&["a"], 0));
    let (buf, p) = painted(&view, None);
    assert!(buf.row_text(12).starts_with("│  Skip scene?"));
    assert!(buf.row_text(13).starts_with("│  f yes / d no"));
    assert_eq!(buf.get(3, 13).unwrap().fg, p.engine(EngineColor::TextDim));
    assert!(!buf.row_text(12).contains("Hello"));
}

#[test]
fn a_waiting_page_names_the_key_the_log_and_blinks() {
    let mut view = text(&["Hi."]);
    view.waiting = Some(WaitView {
        key: "f".into(),
        log_hint: Some("l log".into()),
        marker: true,
    });
    let (buf, p) = painted(&view, None);
    // On the box's last row inside: the hint, three cells, the key, the ▼.
    let last = buf.row_text(15);
    assert!(last.ends_with("l log   f ▼  │"), "{last}");
    assert_eq!(
        buf.get(36, 15).unwrap().fg,
        p.engine(EngineColor::Highlight)
    );
    assert_eq!(buf.get(34, 15).unwrap().fg, p.engine(EngineColor::TextDim));
    view.waiting = Some(WaitView {
        key: "f".into(),
        log_hint: None,
        marker: false,
    });
    let (buf, _) = painted(&view, None);
    assert!(
        buf.row_text(15).ends_with("  f    │"),
        "{}",
        buf.row_text(15)
    );
}

/// [`PLACE`] with narration from the left, built in a `const` item as
/// games build theirs.
const LEFT: BoxPlace =
    BoxPlace::new(Rect::new(0, 10, 40, 7), 3, 12).with_narration(NarrationAlign::Left);

#[test]
fn a_new_place_is_the_literal_with_narration_centred() {
    assert_eq!(BoxPlace::new(Rect::new(0, 10, 40, 7), 3, 12), PLACE);
    assert_eq!(
        BoxPlace::new(Rect::new(0, 13, 40, 7), 2, 15),
        crate::toy::TALK_BOX
    );
    assert_eq!(
        LEFT,
        BoxPlace {
            narration: NarrationAlign::Left,
            ..PLACE
        }
    );
}

#[test]
fn left_narration_starts_at_text_x_and_a_lone_line_sits_on_the_first_row() {
    let left = LEFT;
    let paint = |lines: &[&str]| {
        let mut view = text(lines);
        view.narration = true;
        let mut c = crate::toy::ctx();
        c.palette = engine_palette();
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
        paint(&c, &mut buf, left, &view, None);
        (buf, c.palette)
    };
    let (buf, p) = paint(&["It rains."]);
    assert_eq!(cells(&buf, 12, 3, 9), "It rains.");
    assert_eq!(buf.get(3, 12).unwrap().fg, p.engine(EngineColor::TextDim));
    assert_eq!(buf.row_text(13).trim_matches(['│', ' ']), "");
    let (buf, _) = paint(&["One.", "Two.", "Three."]);
    assert_eq!(cells(&buf, 12, 3, 4), "One.");
    assert_eq!(cells(&buf, 13, 3, 4), "Two.");
    assert_eq!(cells(&buf, 14, 3, 6), "Three.");
}

#[test]
fn the_games_hook_frames_the_text_box_and_plates_its_speaker() {
    let c = crate::toy::framed();
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
    paint(&c, &mut buf, PLACE, &text(&["Hello."]), Some("Ann"));
    let kind = crate::toy::kind_tile(PanelKind::TextBox);
    assert_eq!(crate::toy::framed_tiles(&buf), [kind].into());
    // The name keeps its place, three cells in, on its plate: the plate's
    // caps (a pixel each) either side of the name's three cells.
    assert_eq!(cells(&buf, 10, 3, 5), " Ann ");
    let cell_w = i32::from(buf.spec().cell_w);
    let plate = Rect::new(
        4 * cell_w - 1,
        10 * i32::from(buf.spec().cell_h),
        3 * cell_w + 2,
        4,
    );
    let dests: Vec<Rect> = buf
        .items()
        .iter()
        .filter_map(|item| match item {
            crate::frame::Item::Sprite(s) => Some(s.dest),
            _ => None,
        })
        .collect();
    assert!(
        dests.iter().any(|d| d.x == plate.x && d.y == plate.y),
        "{dests:?}"
    );
    // No speaker, no plate: only the frame.
    let mut alone = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
    paint(&c, &mut alone, PLACE, &text(&["Hello."]), None);
    assert!(alone.items().len() < buf.items().len());
}

#[test]
fn the_text_prints_on_the_background_the_hook_gives() {
    let mut c = crate::toy::ctx();
    let game = core::mem::take(&mut c.game);
    c.game = game.with_panel_look(crate::toy::recolored);
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
    let mut view = text(&["Hello.", "Again."]);
    view.choices = Some(replies(&["Yes", "No"], 0));
    paint(&c, &mut buf, PLACE, &view, Some("Ann"));
    let (frame, _) = box_rect(PLACE, &view);
    for y in frame.y..frame.y + frame.h {
        for x in frame.x..frame.x + frame.w {
            let bg = buf.get(x, y).unwrap().bg;
            assert_eq!(bg, crate::toy::RECOLORED, "({x}, {y})");
        }
    }
}

/// Spaced lines have empty rows between them, and the replies follow the
/// last of them.
#[test]
fn spaced_lines_have_an_empty_row_between_them() {
    let mut view = text(&["one", "two", "three"]);
    view.spacing = LineSpacing::new(1);
    let place = BoxPlace::new(Rect::new(0, 10, 40, 9), 3, 12);
    let mut c = crate::toy::ctx();
    c.palette = engine_palette();
    let black = c.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
    paint(&c, &mut buf, place, &view, None);
    let rows: Vec<String> = (12..17).map(|y| cells(&buf, y, 3, 5)).collect();
    assert_eq!(rows, ["one  ", "     ", "two  ", "     ", "three"]);
    view.choices = Some(replies(&["yes"], 0));
    let (frame, text_y) = box_rect(place, &view);
    // Five rows of text, the gap and the reply end on the ▼'s row.
    assert_eq!((text_y, frame.y), (11, 9));
    let mut buf = GlyphBuffer::new(40, 20, Cell::new('x', black, black));
    paint(&c, &mut buf, place, &view, None);
    assert_eq!(cells(&buf, 17, 3, 5), "> yes");
}

/// The box in each of two wide sets, with no rows between the lines and
/// with one.
#[test]
fn a_text_box_in_each_wide_set_at_each_spacing() {
    let mut atlas = FontAtlasDef::default();
    for (name, cell) in [("round", 2), ("square", 4)] {
        let glyphs = "静かな広間".chars().map(|c| (c, cell));
        atlas.wide_sets.insert(name.to_owned(), glyphs.collect());
    }
    let place = BoxPlace::new(Rect::new(0, 0, 16, 7), 2, 1);
    let mut c = crate::toy::ctx();
    c.palette = engine_palette();
    let mut shots = String::new();
    for set in ["round", "square"] {
        for spacing in [0, 1] {
            let widths = CellWidths::of(&atlas).in_lang(Some(set), false);
            let mut page = TextBox::new("静かな広間静かな広間静かな広間", 10, 5, &widths);
            page.set_line_spacing(LineSpacing::new(spacing));
            page.reveal();
            let mut view = TextView::new(page.page_lines().to_vec(), page.shown());
            view.spacing = page.line_spacing();
            let black = c.palette.engine(EngineColor::Background);
            let mut buf = GlyphBuffer::new(16, 7, Cell::new(' ', black, black)).with_widths(widths);
            paint(&c, &mut buf, place, &view, None);
            let drawn = atlas.wide_cell(buf.widths().wide_font(), '静');
            let _ = writeln!(shots, "{set} (cell {drawn:?}), spacing {spacing}");
            for y in 0..7 {
                let _ = writeln!(shots, "{}", buf.row_text(y));
            }
        }
    }
    insta::assert_snapshot!(shots);
}
