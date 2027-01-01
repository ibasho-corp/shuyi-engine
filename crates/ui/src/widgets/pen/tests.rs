//! The pen: one painter of a crop panel in both looks, each method's cells,
//! and that nothing it prints leaves the panel.

use proptest::prelude::*;

use super::*;
use crate::frame::color::tests::engine_palette;
use crate::platform_facts::ScreenColor;
use crate::toy::{RECOLORED, Toy, ToyCtx, ctx, marked_text, recolored};
use shuyi_assets::font::CellWidths;

type Pen<'a> = PanelPen<'a, Toy>;
type Role = PenRole<EngineColor>;

/// A character that takes two cells in [`blank`]'s buffers.
const WIDE: char = '水';

/// The toy on a screen with colors, or on a black and white one.
fn on(screen: ScreenColor) -> ToyCtx {
    let mut c = ctx();
    c.palette = engine_palette();
    c.platform.screen = screen;
    c
}

const BOTH: [ScreenColor; 2] = [ScreenColor::Color, ScreenColor::OneBit];

fn blank(c: &ToyCtx, w: u16, h: u16) -> GlyphBuffer {
    let color = |e| c.palette.engine(e);
    let cell = Cell::new(
        '.',
        color(EngineColor::Accent),
        color(EngineColor::Background),
    );
    GlyphBuffer::new(w, h, cell).with_widths(CellWidths::wide([WIDE]))
}

/// A 12 by 5 panel at `(1, 1)` of a 14 by 7 buffer, `paint`ed: 8 by 3 to
/// paint in, column 0 the buffer's 3 and row 0 its 2.
fn painted(c: &ToyCtx, paint: impl FnOnce(&mut Pen<'_>)) -> GlyphBuffer {
    let mut buf = blank(c, 14, 7);
    paint(&mut PanelPen::open(
        c,
        &mut buf,
        Rect::new(1, 1, 12, 5),
        None,
    ));
    buf
}

/// The panel's row `y`, from border to border.
fn panel_row(buf: &GlyphBuffer, y: i32) -> String {
    buf.text_at(1, y + 2, 12)
}

/// The cell at column `x` of the panel's row `y`.
fn cell(buf: &GlyphBuffer, x: i32, y: i32) -> Cell {
    *buf.get(x + 3, y + 2).unwrap()
}

/// One bed of the proof's field.
struct Bed {
    crop: &'static str,
    days: u32,
    frozen: bool,
}

/// The proof: a field's beds, the one at `focus` in focus, and the water
/// left. It names no color, no lines and no screen.
fn paint_field(c: &ToyCtx, buf: &mut GlyphBuffer, beds: &[Bed], focus: i32) {
    let screen = buf.bounds();
    let mut pen = PanelPen::open(c, buf, screen, Some("North field"));
    let (w, h) = pen.size();
    for (y, bed) in (0..).zip(beds) {
        let line = |pen: &mut Pen<'_>| {
            let role = if bed.frozen {
                PenRole::Off
            } else {
                PenRole::Text
            };
            let days = pen.right(w, y, PenRole::Highlight, &format!("{} d", bed.days));
            pen.cut(0, y, days - 1, role, bed.crop);
        };
        if y == focus {
            pen.focus_row(y, !bed.frozen, line);
        } else {
            line(&mut pen);
        }
    }
    pen.rule(h - 2);
    let x = pen.text(0, h - 1, PenRole::Hint, "Water ");
    pen.meter(x, h - 1, w - x, 7, 10);
}

#[test]
fn one_painter_of_a_field_in_both_looks_snapshot() {
    let bed = |crop, days, frozen| Bed { crop, days, frozen };
    let beds = [
        bed("Turnips", 2, false),
        bed("Giant pumpkins", 11, false),
        bed("Melons", 30, true),
    ];
    for (screen, name) in BOTH.into_iter().zip(["a_field_glyph", "a_field_one_bit"]) {
        let c = on(screen);
        let mut buf = blank(&c, 20, 7);
        paint_field(&c, &mut buf, &beds, 1);
        insta::assert_snapshot!(name, buf.to_snapshot(&c.palette));
    }
}

#[test]
fn a_role_is_the_looks_color() {
    let palette = engine_palette();
    let roles: [Role; 6] = [
        PenRole::Text,
        PenRole::Highlight,
        PenRole::Hint,
        PenRole::Warning,
        PenRole::Off,
        PenRole::Game(EngineColor::Accent),
    ];
    let colors = |look: WidgetLook| roles.map(|role| look.color(&palette, role));
    let glyph = [
        EngineColor::Text,
        EngineColor::Highlight,
        EngineColor::TextDim,
        EngineColor::Warning,
        EngineColor::TextDim,
        EngineColor::Accent,
    ];
    assert_eq!(colors(WidgetLook::GLYPH), glyph.map(|e| palette.engine(e)));
    let text = EngineColor::Text;
    let one_bit = [text, text, text, text, EngineColor::TextDim, text];
    assert_eq!(
        colors(WidgetLook::ONE_BIT),
        one_bit.map(|e| palette.engine(e))
    );
    // Each role is its own: a look may change one alone.
    let mut look = WidgetLook::ONE_BIT;
    look.hint = EngineColor::Bright;
    look.off = EngineColor::Warning;
    look.game_colors = true;
    let changed = [
        text,
        text,
        EngineColor::Bright,
        text,
        EngineColor::Warning,
        EngineColor::Accent,
    ];
    assert_eq!(colors(look), changed.map(|e| palette.engine(e)));
}

#[test]
fn a_pen_opens_a_games_panel_in_the_screens_look() {
    for (screen, corner) in BOTH.into_iter().zip(['┌', '╔']) {
        let c = on(screen);
        let mut buf = blank(&c, 14, 7);
        let rect = Rect::new(1, 1, 12, 5);
        let pen = PanelPen::open(&c, &mut buf, rect, Some("Barn"));
        assert_eq!(pen.size(), (8, 3));
        assert_eq!(pen.rect(2, 1, 3, 2), Rect::new(5, 3, 3, 2));
        let top: String = (1..9).map(|x| buf.get(x, 1).unwrap().glyph).collect();
        assert!(top.starts_with(corner) && top.contains(" Barn "), "{top}");
        assert_eq!(buf.get(0, 1).unwrap().glyph, '.');
    }
}

#[test]
fn a_panel_with_no_room_has_no_cells_to_paint_in() {
    let c = on(ScreenColor::Color);
    let mut buf = blank(&c, 14, 7);
    let mut size = |w, h| PanelPen::open(&c, &mut buf, Rect::new(0, 0, w, h), None).size();
    assert_eq!(
        (size(5, 3), size(4, 2), size(1, 0)),
        ((1, 1), (0, 0), (0, 0))
    );
}

/// The frames a game names are its color skin's; the one its hook picks for
/// a kind of box is its own choice (ADR-0289 §5).
#[test]
fn a_games_panel_wears_the_frames_the_engines_boxes_do() {
    let sprites = |c: &ToyCtx| painted(c, |_| {}).sprites().len();
    for screen in BOTH {
        let mut c = on(screen);
        assert_eq!(sprites(&c), 0);
        let frame = c.game.whole_card_frame(4, 2);
        c.game.frames.insert("panel".into(), frame);
        c.game.frames.insert("focus".into(), frame);
        assert_eq!(sprites(&c) > 0, screen == ScreenColor::Color);

        let mut c = crate::toy::framed();
        c.platform.screen = screen;
        let tiles = crate::toy::framed_tiles(&painted(&c, |_| {}));
        let own = crate::toy::kind_tile(PanelKind::Game);
        assert_eq!(tiles.into_iter().collect::<Vec<_>>(), [own]);
    }
}

#[test]
fn a_pen_opened_in_a_look_keeps_it_and_its_kind() {
    let mut c = crate::toy::framed();
    c.palette = engine_palette();
    let mut look = WidgetLook::ONE_BIT;
    look.hint = EngineColor::Warning;
    let mut buf = blank(&c, 14, 7);
    let rect = Rect::new(1, 1, 12, 5);
    let mut pen = PanelPen::open_in(&c, &look, PanelKind::Question, &mut buf, rect, None);
    pen.text(0, 0, PenRole::Hint, "Seeds");
    assert_eq!(cell(&buf, 0, 0).fg, c.palette.engine(EngineColor::Warning));
    let tiles = crate::toy::framed_tiles(&buf);
    let question = crate::toy::kind_tile(PanelKind::Question);
    assert_eq!(tiles.into_iter().collect::<Vec<_>>(), [question]);
}

#[test]
fn text_is_printed_in_its_role_and_returns_the_column_after() {
    for screen in BOTH {
        let c = on(screen);
        let mut after = [0; 3];
        let buf = painted(&c, |pen| {
            after = [
                pen.text(1, 0, PenRole::Highlight, "Hoe"),
                pen.text(2, 1, PenRole::Text, "a水b"),
                pen.text(0, 2, PenRole::Text, ""),
            ];
        });
        assert_eq!(after, [4, 6, 0]);
        assert_eq!(panel_row(&buf, 0)[3..].trim_matches(['│', '║', ' ']), "Hoe");
        let hoe = cell(&buf, 1, 0);
        let look = c.widget_look();
        assert_eq!(hoe.glyph, 'H');
        assert_eq!(hoe.fg, c.palette.engine(look.highlight));
        assert_eq!(hoe.bg, c.palette.engine(EngineColor::Panel));
        assert_eq!(cell(&buf, 5, 1).glyph, 'b');
    }
}

/// Cut by the panel at each side, a wide character whole or not at all, and
/// noted as lost for whoever watches.
#[test]
fn text_stops_at_the_free_columns() {
    let c = on(ScreenColor::Color);
    let shown = |x, y, text: &str| {
        let mut buf = blank(&c, 14, 7);
        buf.watch_lost_text(true);
        let rect = Rect::new(1, 1, 12, 5);
        let after = PanelPen::open(&c, &mut buf, rect, None).text(x, y, PenRole::Text, text);
        let lost: Vec<_> = buf.lost_text().iter().map(|l| (l.x, l.y)).collect();
        (panel_row(&buf, 0), after, lost)
    };
    let line = |s: &str| format!("│ {s} │");
    assert_eq!(shown(0, 0, "12345678"), (line("12345678"), 8, vec![]));
    assert_eq!(
        shown(0, 0, "123456789"),
        (line("12345678"), 9, vec![(3, 2)])
    );
    assert_eq!(shown(-2, 0, "123456"), (line("3456    "), 4, vec![(1, 2)]));
    // Half a wide character would show at each side.
    assert_eq!(shown(-1, 0, "水ab").0, line(" ab     "));
    assert_eq!(shown(6, 0, "a水").0, line("      a "));
    let none = line("        ");
    for y in [-1, 3, i32::MIN, i32::MAX] {
        assert_eq!(shown(0, y, "ab").0, none, "{y}");
        assert_eq!(shown(0, y, "ab").2.len(), 1, "{y}");
    }
    assert_eq!(shown(i32::MAX, 0, "ab").0, none);
    assert_eq!(shown(i32::MAX, 0, "ab").1, i32::MAX);
    assert_eq!(shown(i32::MIN, 0, "ab").0, none);
}

#[test]
fn a_cut_text_ends_in_an_ellipsis_within_its_cells_and_the_panel() {
    let c = on(ScreenColor::OneBit);
    let mut after = Vec::new();
    let buf = painted(&c, |pen| {
        after.push(pen.cut(0, 0, 5, PenRole::Text, "Pumpkin"));
        after.push(pen.cut(6, 0, 9, PenRole::Text, "Pie"));
        after.push(pen.cut(1, 1, i32::MAX, PenRole::Text, "Pumpkins"));
        after.push(pen.cut(1, 2, 7, PenRole::Warning, "Melon"));
    });
    assert_eq!(after, [5, 8, 8, 6]);
    assert_eq!(panel_row(&buf, 0), "║ Pump… P… ║");
    assert_eq!(panel_row(&buf, 1), "║  Pumpki… ║");
    assert_eq!(panel_row(&buf, 2), "║  Melon   ║");
    let none = painted(&c, |pen| {
        pen.cut(0, 0, 0, PenRole::Text, "Pie");
        pen.cut(0, 1, -4, PenRole::Text, "Pie");
        pen.cut(9, 2, 4, PenRole::Text, "Pie");
    });
    assert_eq!(none, painted(&c, |_| {}));
}

#[test]
fn a_text_on_the_right_ends_before_its_column() {
    let c = on(ScreenColor::Color);
    let mut starts = Vec::new();
    let buf = painted(&c, |pen| {
        starts.push(pen.right(8, 0, PenRole::Text, "120"));
        starts.push(pen.right(4, 0, PenRole::Text, "7"));
        starts.push(pen.right(99, 1, PenRole::Text, "x水"));
        starts.push(pen.right(4, 2, PenRole::Text, "12345"));
    });
    assert_eq!(starts, [5, 3, 5, 0]);
    assert_eq!(panel_row(&buf, 0), "│    7 120 │");
    assert_eq!(
        (cell(&buf, 5, 1).glyph, cell(&buf, 6, 1).glyph),
        ('x', WIDE)
    );
    assert_eq!(panel_row(&buf, 2), "│ 123…     │");
    let none = painted(&c, |pen| {
        pen.right(0, 0, PenRole::Text, "120");
        pen.right(-3, 1, PenRole::Text, "120");
    });
    assert_eq!(none, painted(&c, |_| {}));
}

/// A mark before what can't be chosen, where the look has one: only before
/// the text's own first cell.
#[test]
fn text_that_is_off_has_the_looks_mark() {
    let rows = |screen| {
        let c = on(screen);
        let buf = painted(&c, |pen| {
            pen.text(0, 0, PenRole::Off, "Hoe");
            pen.right(8, 0, PenRole::Off, "3");
            pen.text(-1, 1, PenRole::Off, "Hoe");
            pen.text(0, 2, PenRole::Off, "");
            pen.text(9, 2, PenRole::Off, "Hoe");
        });
        assert_eq!(cell(&buf, 0, 0).fg, c.palette.engine(EngineColor::TextDim));
        [0, 1, 2].map(|y| panel_row(&buf, y))
    };
    let glyph = ["│ Hoe    3 │", "│ oe       │", "│          │"];
    assert_eq!(rows(ScreenColor::Color), glyph);
    let one_bit = ["║×Hoe   ×3 ║", "║ oe       ║", "║          ║"];
    assert_eq!(rows(ScreenColor::OneBit), one_bit);
}

#[test]
fn a_meter_is_in_two_roles_and_stays_inside() {
    for screen in BOTH {
        let c = on(screen);
        let buf = painted(&c, |pen| {
            pen.meter(1, 0, 4, 1, 4);
            let roles = (PenRole::Warning, PenRole::Game(EngineColor::Accent));
            pen.meter_in(roles, 0, 1, 2, 1, 2);
            // Four of its eight cells are inside: half full still.
            pen.meter(4, 2, 8, 5, 10);
            pen.meter(0, 3, 8, 5, 10);
            pen.meter(0, -1, 8, 5, 10);
        });
        let inside = |y| {
            panel_row(&buf, y)
                .chars()
                .skip(2)
                .take(8)
                .collect::<String>()
        };
        assert_eq!([0, 1, 2].map(inside), [" █░░░   ", "█░      ", "    ██░░"]);
        let look = c.widget_look();
        let fg = |x, y| cell(&buf, x, y).fg;
        let color = |role| look.color(&c.palette, role);
        assert_eq!(fg(1, 0), color(Role::Text));
        assert_eq!(fg(2, 0), color(Role::Hint));
        assert_eq!(fg(0, 1), color(Role::Warning));
        assert_eq!(fg(1, 1), color(Role::Game(EngineColor::Accent)));
        assert_eq!(cell(&buf, 1, 0).bg, c.palette.engine(EngineColor::Panel));
    }
}

/// It joins single lines alone: not double ones, nor a picture.
#[test]
fn a_rule_crosses_the_panel_and_joins_single_lines() {
    let c = on(ScreenColor::Color);
    let ruled = |c: &ToyCtx| painted(c, |pen| pen.rule(1));
    let buf = ruled(&c);
    assert_eq!(panel_row(&buf, 1), "├──────────┤");
    assert_eq!(panel_row(&buf, 0), "│          │");
    let line = c.palette.engine(c.widget_look().rule);
    assert_eq!(cell(&buf, 0, 1).fg, line);
    assert_eq!(
        panel_row(&ruled(&on(ScreenColor::OneBit)), 1),
        "║──────────║"
    );
    let framed = ruled(&crate::toy::framed());
    assert_eq!(panel_row(&framed, 1), " ────────── ");
    for y in [-1, 3] {
        assert_eq!(painted(&c, |pen| pen.rule(y)), painted(&c, |_| {}));
    }
    // A panel that is all border has nowhere to cross.
    let thin = |rule| {
        let mut buf = blank(&c, 14, 7);
        let mut pen = PanelPen::open(&c, &mut buf, Rect::new(1, 1, 2, 5), None);
        if rule {
            pen.rule(1);
        }
        buf
    };
    assert_eq!(thin(true), thin(false));
    // One far past the frame's edge has nothing to show.
    let mut far = blank(&c, 14, 7);
    PanelPen::open(&c, &mut far, Rect::new(i32::MAX - 5, 0, 10, 3), None).rule(0);
    assert_eq!(far, blank(&c, 14, 7));
}

#[test]
fn a_focused_row_is_a_bar_with_its_text_in_one_color() {
    for screen in BOTH {
        let c = on(screen);
        let buf = painted(&c, |pen| {
            pen.focus_row(1, true, |pen| {
                pen.text(0, 1, PenRole::Warning, "Hoe");
                pen.meter(4, 1, 2, 1, 2);
                pen.text(0, 0, PenRole::Text, "Above");
                pen.meter(6, 0, 1, 1, 1);
            });
            pen.text(6, 1, PenRole::Warning, "x");
        });
        let (bar, bg) = (
            c.palette.engine(EngineColor::Focus),
            c.palette.engine(EngineColor::Panel),
        );
        assert_eq!(cell(&buf, 0, 1), Cell::new('H', bg, bar));
        assert_eq!(cell(&buf, 4, 1), Cell::new('█', bg, bar));
        assert_eq!(cell(&buf, 5, 1), Cell::new('░', bg, bar));
        // From border to border, and no further.
        let bars = |y| {
            (-2..10)
                .map(|x| cell(&buf, x, y).bg == bar)
                .collect::<Vec<_>>()
        };
        let mut whole = vec![true; 12];
        (whole[0], whole[11]) = (false, false);
        assert_eq!(bars(1), whole);
        assert_eq!(bars(0), [false; 12]);
        // Another row, and the row once it is done, have their own colors.
        let color = |role: Role| c.widget_look().color(&c.palette, role);
        assert_eq!(cell(&buf, 0, 0).fg, color(PenRole::Text));
        assert_eq!(cell(&buf, 6, 1).fg, color(PenRole::Warning));
    }
}

#[test]
fn a_focused_row_that_cant_be_chosen_says_so_in_both_looks() {
    let rows = |screen, enabled| {
        let c = on(screen);
        let buf = painted(&c, |pen| {
            pen.focus_row(0, enabled, |pen| {
                pen.text(0, 0, PenRole::Text, "Hoe");
            });
        });
        let name = c.palette.name_of(cell(&buf, 5, 0).bg).unwrap().to_owned();
        (panel_row(&buf, 0), name)
    };
    let said = |line: &str, bar: &str| (line.to_owned(), bar.to_owned());
    assert_eq!(
        rows(ScreenColor::Color, true),
        said("│ Hoe      │", "focus")
    );
    assert_eq!(
        rows(ScreenColor::Color, false),
        said("│ Hoe      │", "border")
    );
    assert_eq!(
        rows(ScreenColor::OneBit, true),
        said("║ Hoe      ║", "focus")
    );
    assert_eq!(
        rows(ScreenColor::OneBit, false),
        said("║×Hoe      ║", "focus")
    );
}

/// The game's hook gets the finished row: its cells, its kind and its text.
#[test]
fn the_games_focus_row_sees_the_text_on_the_bar() {
    let mut c = crate::toy::marked();
    c.game = core::mem::take(&mut c.game).with_panel_look(recolored);
    let paint = |pen: &mut Pen<'_>| {
        pen.focus_row(1, true, |pen| {
            pen.text(0, 1, PenRole::Text, "Hoe");
        });
        pen.focus_row(3, true, |_| panic!("a row outside the panel"));
    };
    let buf = painted(&c, paint);
    let text = " Hoe      ".to_owned();
    assert_eq!(marked_text(&buf), [(PanelKind::Game, text)]);
    // The bar's text is in the background the game gave the panel.
    assert_eq!(cell(&buf, 0, 1).fg, RECOLORED);
    assert_eq!(cell(&buf, 0, 0).bg, RECOLORED);
}

#[test]
fn the_games_focus_row_is_told_the_panel_and_whether_it_is_enabled() {
    fn told(_: &ToyCtx, buf: &mut GlyphBuffer, row: &FocusRow) {
        let glyph = if row.enabled { 'y' } else { 'n' };
        let black = Rgb::new(0, 0, 0);
        buf.set(row.cells.x, row.cells.y, Cell::new(glyph, black, row.bg));
    }
    let mut c = on(ScreenColor::Color);
    c.game = core::mem::take(&mut c.game).with_focus_row(told);
    let buf = painted(&c, |pen| {
        pen.focus_row(0, true, |_| {});
        pen.focus_row(1, false, |_| {});
    });
    let panel = c.palette.engine(EngineColor::Panel);
    let first = |y| (cell(&buf, -1, y).glyph, cell(&buf, -1, y).bg);
    assert_eq!([first(0), first(1)], [('y', panel), ('n', panel)]);
}

#[test]
fn the_buffer_is_the_way_out() {
    let c = on(ScreenColor::Color);
    let buf = painted(&c, |pen| {
        let at = pen.rect(-3, -2, 1, 1);
        let star = Cell::new('*', RECOLORED, RECOLORED);
        pen.buffer().set(at.x, at.y, star);
    });
    assert_eq!(buf.get(0, 0).unwrap().glyph, '*');
}

/// One call of the pen's.
#[derive(Debug, Clone)]
enum Call {
    Text(i32, i32, Role, String),
    Cut(i32, i32, i32, Role, String),
    Right(i32, i32, Role, String),
    Meter(i32, i32, i32, u32, u32),
    Rule(i32),
}

fn call(pen: &mut Pen<'_>, call: &Call) {
    match call {
        Call::Text(x, y, role, text) => {
            pen.text(*x, *y, *role, text);
        }
        Call::Cut(x, y, w, role, text) => {
            pen.cut(*x, *y, *w, *role, text);
        }
        Call::Right(x, y, role, text) => {
            pen.right(*x, *y, *role, text);
        }
        Call::Meter(x, y, w, filled, of) => pen.meter(*x, *y, *w, *filled, *of),
        Call::Rule(y) => pen.rule(*y),
    }
}

/// Near the panel most of the time, and anywhere at all.
fn place() -> impl Strategy<Value = i32> {
    prop_oneof![8 => -6..24_i32, 1 => any::<i32>()]
}

fn calls() -> impl Strategy<Value = Call> {
    let role = || {
        prop_oneof![
            Just(Role::Text),
            Just(Role::Off),
            Just(Role::Game(EngineColor::Bright)),
        ]
    };
    let text = || "[a-c水 ]{0,14}";
    prop_oneof![
        (place(), place(), role(), text()).prop_map(|(x, y, r, t)| Call::Text(x, y, r, t)),
        (place(), place(), place(), role(), text())
            .prop_map(|(x, y, w, r, t)| Call::Cut(x, y, w, r, t)),
        (place(), place(), role(), text()).prop_map(|(x, y, r, t)| Call::Right(x, y, r, t)),
        (place(), place(), place(), any::<u32>(), any::<u32>())
            .prop_map(|(x, y, w, f, o)| Call::Meter(x, y, w, f, o)),
        place().prop_map(Call::Rule),
    ]
}

proptest! {
    /// For any panel, on the buffer or past its edge, only its cells change,
    /// and of its border only the ends of a rule's row.
    #[test]
    fn nothing_the_pen_prints_leaves_the_panel(
        (x, y, w, h) in (-4..12_i32, -4..8_i32, -1..16_i32, -1..8_i32),
        one_bit: bool,
        focus in proptest::option::of((-2..8_i32, any::<bool>())),
        calls in proptest::collection::vec(calls(), 1..5),
    ) {
        let c = on(BOTH[usize::from(one_bit)]);
        let panel = Rect::new(x, y, w, h);
        let mut before = blank(&c, 16, 9);
        PanelPen::open(&c, &mut before, panel, None);
        let mut after = blank(&c, 16, 9);
        let mut pen = PanelPen::open(&c, &mut after, panel, None);
        let all = |pen: &mut Pen<'_>| calls.iter().for_each(|one| call(pen, one));
        match focus {
            Some((row, enabled)) => pen.focus_row(row, enabled, all),
            None => all(&mut pen),
        }
        let inside = Rect::new(x + 1, y + 1, w - 2, h - 2);
        let ruled = |at: i32| calls.iter().any(|one| matches!(one, Call::Rule(r) if *r == at));
        for (cy, cx) in (0..9).flat_map(|cy| (0..16).map(move |cx| (cy, cx))) {
            let end = inside.contains(inside.x, cy) && (cx == x || cx == x + w - 1);
            if inside.contains(cx, cy) || (end && ruled(cy - inside.y)) {
                continue;
            }
            prop_assert_eq!(before.get(cx, cy), after.get(cx, cy), "({}, {})", cx, cy);
        }
    }
}
