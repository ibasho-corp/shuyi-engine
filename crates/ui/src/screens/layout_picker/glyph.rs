//! The glyph look of the layout picker: paints a [`LayoutPickerView`] as
//! one panel per layout, each with a small keyboard (the keys' places are
//! this skin's) and a legend. Everything about the look lives here; nothing
//! here decides what the screen shows. Another look is another `paint` of
//! the same view.
//!
//! It is laid out for a 100 × 32 console and fits another (`Places`): the
//! panels are as wide as the console at most, a narrower one with its
//! legend under its keyboard, or with no keyboard where it has no room for
//! both. Panels that don't fit one under the other scroll with the focus,
//! and a `▲` or a `▼` on their right border says more are hidden above or
//! below. Under a title plate that reaches past the first panel's top row,
//! the panels start lower
//! ([`TitlePlate::rows_above`](crate::frame::draw::TitlePlate::rows_above)),
//! unless the first would not fit.
//!
//! It records each layout's panel shown as a hit area under the default widget
//! key, the key of the screen's menu, its item the layout's place in
//! [`LayoutPickerView::layouts`]: hover focuses a panel and a click picks
//! its layout. The Back mark is in the top left corner
//! ([`paint_back_mark`]). A game's own painter records the same.

use shuyi_assets::keymap::Key;

use super::view::{KeyRole, LayoutPickerView, LayoutView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::frame::hit::WidgetKey;
use crate::prelude::*;
use crate::screens::{
    clear_of_plate, paint_back_mark, paint_scroll_marks, print_centered, print_centered_styled,
};
use crate::widgets::list::{Scroll, window_for};
use core::ops::Range;

/// Row of the title.
const TITLE_ROW: i32 = 1;
/// Top row of the first panel.
const FIRST_PANEL_ROW: i32 = 3;
/// Panel size in cells, border included, on a console wide enough.
const PANEL_W: i32 = 76;
const PANEL_H: i32 = 13;
/// Blank rows between panels.
const PANEL_GAP: i32 = 1;

/// Offsets inside a panel: the keyboard's left edge, its three rows, and
/// the legend's column and first row.
const KEYS_X: i32 = 3;
const TOP_ROW_Y: i32 = 4;
const HOME_ROW_Y: i32 = 5;
const SPACE_ROW_Y: i32 = 7;
const LEGEND_X: i32 = 50;
const LEGEND_Y: i32 = 2;
/// Rows of a panel that aren't its legend's, where the legend stands
/// alone: the border and a blank row, above and below it.
const LEGEND_FRAME_H: i32 = 4;
/// Row of a legend under the keyboard: a blank row after the space bar.
const LEGEND_UNDER_Y: i32 = SPACE_ROW_Y + 2;
/// Width of the key column in the legend.
const LEGEND_KEY_W: usize = 12;

/// Width of one key cap, `[w]`.
const CAP_W: i32 = 3;
/// The two letter rows drawn, left to right as on a QWERTY keyboard. What
/// each key does comes from the view ([`LayoutView::role`]), not from here.
// check-keys: keyboard picture
const TOP_ROW: [Key; 10] = [
    Key::Q,
    Key::W,
    Key::E,
    Key::R,
    Key::T,
    Key::Y,
    Key::U,
    Key::I,
    Key::O,
    Key::P,
];
// check-keys: keyboard picture
const HOME_ROW: [Key; 10] = [
    Key::A,
    Key::S,
    Key::D,
    Key::F,
    Key::G,
    Key::H,
    Key::J,
    Key::K,
    Key::L,
    Key::Semicolon,
];
/// The arrow-key cluster's caps: the top one, then the bottom row.
// check-keys: keyboard picture
const UP_CAP: (Key, &str) = (Key::Up, "↑");
// check-keys: keyboard picture
const LOWER_ARROW_CAPS: [(Key, &str); 3] = [(Key::Left, "←"), (Key::Down, "↓"), (Key::Right, "→")];
/// The space bar's key.
// check-keys: keyboard picture
const SPACE_BAR: Key = Key::Space;
/// Left edge of the arrow-key cluster, right of the letter rows.
const ARROWS_X: i32 = KEYS_X + 10 * CAP_W + 4;
/// The space bar: left edge (under `d`) and width.
const SPACE_X: i32 = KEYS_X + 1 + 2 * CAP_W;
const SPACE_W: usize = 19;

/// The narrowest panel the keyboard fits: up to its arrow cluster, and the
/// border.
const KEYS_PANEL_W: i32 = ARROWS_X + 3 * CAP_W + 1;

/// Where the parts of the screen go on a console.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Places {
    /// The panel of each layout shown, top to bottom.
    panels: Vec<Rect>,
    /// Which layouts those are.
    shown: Range<usize>,
    /// The legend's first cell, from a panel's top-left corner.
    legend: (i32, i32),
    /// Whether a panel shows the keyboard.
    keys: bool,
}

impl Places {
    /// Where `view`'s parts go on `buf`: every panel as tall as the one
    /// with the longest legend, between the title and the help line, the
    /// first no higher than row `top`, where its title's plate is whole.
    fn new(view: &LayoutPickerView, buf: &GlyphBuffer, top: i32) -> Self {
        let w = PANEL_W.min(i32::from(buf.width()));
        // The blank row under the title, and the help line, stay free.
        let room = (i32::from(buf.height()) - 1 - FIRST_PANEL_ROW).max(0);
        let lines = view.layouts.iter().map(|l| l.legend.len()).max();
        let lines = i32::try_from(lines.unwrap_or(0)).unwrap_or(i32::MAX);
        let under = LEGEND_UNDER_Y + lines + 1;
        let (h, legend, keys) = if w == PANEL_W {
            (PANEL_H, (LEGEND_X, LEGEND_Y), true)
        } else if w >= KEYS_PANEL_W && under <= room {
            (under, (KEYS_X, LEGEND_UNDER_Y), true)
        } else {
            (lines + LEGEND_FRAME_H, (KEYS_X, LEGEND_Y), false)
        };
        // One panel shows at the least, cut short where it must be.
        let h = h.min(room);
        let first = FIRST_PANEL_ROW.max(top.min(i32::from(buf.height()) - 1 - h));
        let room = (i32::from(buf.height()) - 1 - first).max(0);
        let step = usize::try_from(h + PANEL_GAP).unwrap_or(1);
        let focus = view.layouts.iter().position(|l| l.focused);
        let heights = vec![step; view.layouts.len()];
        let rows = usize::try_from(room + PANEL_GAP).unwrap_or(0);
        let shown = window_for(&heights, focus.unwrap_or(0), rows, Scroll::KeepInView, 0);
        let x = (i32::from(buf.width()) - w) / 2;
        let y = |i: i32| first + i * (h + PANEL_GAP);
        let panels = (0..).zip(shown.clone());
        let panels = panels.map(|(i, _)| Rect::new(x, y(i), w, h)).collect();
        Self {
            panels,
            shown,
            legend,
            keys,
        }
    }
}

/// The colour a key cap's label gets for `role`.
fn role_colour(role: KeyRole) -> EngineColor {
    match role {
        KeyRole::Movement => EngineColor::Accent,
        KeyRole::Bound => EngineColor::Highlight,
        KeyRole::Unbound => EngineColor::TextDim,
    }
}

/// Paints `view` over the whole of `buf`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &LayoutPickerView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let black = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(EngineColor::Text), black));
    print_centered(
        buf,
        TITLE_ROW,
        &view.title,
        c(EngineColor::Highlight),
        black,
    );
    // The first panel shown may be the focused one or not.
    let above = [true, false].map(|focused| {
        let look = panel_look(ctx, focused);
        clear_of_plate(FIRST_PANEL_ROW, look.plate.as_ref(), buf.spec(), i32::MAX)
    });
    let places = Places::new(view, buf, above[0].max(above[1]));
    let layouts = view.layouts.iter().enumerate().skip(places.shown.start);
    for (&rect, (i, layout)) in places.panels.iter().zip(layouts) {
        paint_panel(ctx, buf, layout, rect, &places);
        let item = u32::try_from(i).unwrap_or(u32::MAX);
        buf.hit_cells(rect, WidgetKey::default(), item);
    }
    if let Some((first, last)) = places.panels.first().zip(places.panels.last()) {
        // On the panels' right border, inside the first and the last.
        let rows = (first.y + 1, last.y + last.h - 2);
        let colors = (c(EngineColor::Border), black);
        let (x, len) = (last.x + last.w - 1, view.layouts.len());
        paint_scroll_marks(buf, x, rows, &places.shown, len, colors);
    }
    if let Some(back) = &view.back {
        let on = (PanelKind::LayoutPicker, black);
        paint_back_mark(ctx, back, buf, (0, 0), on, &ctx.widget_look());
    }
    let bottom = i32::from(buf.height()) - 1;
    let colors = ctx.palette.text_colors_on(c(EngineColor::TextDim), black);
    print_centered_styled(buf, bottom, &view.help, colors);
}

/// The look of a layout's panel, the `focused` one's or another's, as the
/// game gives it back.
fn panel_look<G: GameData>(ctx: &Ctx<G>, focused: bool) -> PanelLook {
    let c = |e| ctx.palette.engine(e);
    let (style, border, title) = if focused {
        (BoxStyle::Double, EngineColor::Focus, EngineColor::Highlight)
    } else {
        (BoxStyle::Single, EngineColor::Border, EngineColor::Text)
    };
    let look = PanelLook::new(style, c(EngineColor::Text), c(EngineColor::Panel))
        .with_border(c(border))
        .with_title(c(title));
    ctx.panel_look(PanelKind::LayoutPicker, look)
}

/// Paints `layout`'s panel on `rect`, its parts where `places` says: a
/// double border and an arrow for the focused one.
fn paint_panel<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    layout: &LayoutView,
    rect: Rect,
    places: &Places,
) {
    let c = |e| ctx.palette.engine(e);
    let title = if layout.focused {
        // check-text: not a data name (the view's own)
        format!("► {}", layout.name)
    } else {
        // check-text: not a data name (the view's own)
        layout.name.clone()
    };
    let look = panel_look(ctx, layout.focused);
    buf.panel(rect, &look, Some(&title));
    // What the box shows prints on the background the game gave it.
    let bg = look.bg;
    if layout.focused {
        // The title as the panel sets it: a space each side, two cells in.
        let w = (buf.text_cells(&title) + 2).min(rect.w - 4);
        let cells = Rect::new(rect.x + 2, rect.y, w, 1);
        ctx.focus_row(buf, &FocusRow::new(PanelKind::LayoutPicker, cells, bg));
    }

    if places.keys {
        paint_keys(ctx, buf, layout, (rect.x, rect.y), bg);
    }
    let (x, y) = (rect.x + places.legend.0, rect.y + places.legend.1);
    let what_x = x + i32::try_from(LEGEND_KEY_W).unwrap_or(0);
    let (right, bottom) = (rect.x + rect.w - 1, rect.y + rect.h - 1);
    for (row, line) in (y..).zip(&layout.legend) {
        let fg = if line.movement {
            c(EngineColor::Accent)
        } else {
            c(EngineColor::Highlight)
        };
        // A panel cut short has no room for its last lines.
        let room = |from: i32| {
            let room = if row < bottom { right - from } else { 0 };
            usize::try_from(room).unwrap_or(0)
        };
        let keys = buf.cut_text((x, row), &line.keys, room(x));
        buf.print(x, row, &keys, fg, bg);
        let what = buf.cut_text((what_x, row), &line.what, room(what_x));
        buf.print(what_x, row, &what, c(EngineColor::Text), bg);
    }
}

/// Paints the small keyboard of `layout` in the panel whose top-left
/// corner is `(x, y)`, on `bg`, the panel's.
fn paint_keys<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    layout: &LayoutView,
    (x, y): (i32, i32),
    bg: Rgb,
) {
    let c = |e| ctx.palette.engine(e);
    let cap_fg = |key| c(role_colour(layout.role(key)));
    let dim = c(EngineColor::TextDim);
    let mut cap = |cx: i32, cy: i32, key: Key, glyph: &str| {
        buf.print(cx, cy, "[", dim, bg);
        buf.print(cx + 1, cy, glyph, cap_fg(key), bg);
        buf.print(cx + 2, cy, "]", dim, bg);
    };
    for (col, key) in (0..).zip(TOP_ROW) {
        cap(x + KEYS_X + col * CAP_W, y + TOP_ROW_Y, key, key.name());
    }
    for (col, key) in (0..).zip(HOME_ROW) {
        cap(
            x + KEYS_X + 1 + col * CAP_W,
            y + HOME_ROW_Y,
            key,
            key.name(),
        );
    }
    let (up, up_glyph) = UP_CAP;
    cap(x + ARROWS_X + CAP_W, y + TOP_ROW_Y, up, up_glyph);
    for (col, (key, glyph)) in (0..).zip(LOWER_ARROW_CAPS) {
        cap(x + ARROWS_X + col * CAP_W, y + HOME_ROW_Y, key, glyph);
    }
    let space = format!("[{:^w$}]", SPACE_BAR.name(), w = SPACE_W - 2);
    buf.print(x + SPACE_X, y + SPACE_ROW_Y, &space, dim, bg);
    let name_x = x + SPACE_X + (i32::try_from(SPACE_W).unwrap_or(0) - 5) / 2;
    buf.print(
        name_x,
        y + SPACE_ROW_Y,
        SPACE_BAR.name(),
        cap_fg(SPACE_BAR),
        bg,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::console::ConsoleSpec;
    use crate::screens::layout_picker::LayoutPickerScreen;
    use crate::screens::layout_picker::view::{KeyCapView, LegendRow};
    use crate::toy::{self, ToyCtx, ctx};

    /// The console the skin is laid out for.
    const PC: ConsoleSpec = ConsoleSpec::text(100, 32);

    fn painted(c: &ToyCtx, view: &LayoutPickerView) -> GlyphBuffer {
        let stale = Cell::new(
            'x',
            c.palette.engine(EngineColor::Warning),
            c.palette.engine(EngineColor::Warning),
        );
        let mut buf = GlyphBuffer::with_spec(PC, stale);
        paint(c, view, &mut buf);
        buf
    }

    /// The column `word` starts at in `row` (in cells, not bytes).
    fn col(row: &str, word: &str) -> usize {
        row[..row.find(word).unwrap()].chars().count()
    }

    /// A one-key legend and two layouts, the second focused.
    fn view(role_of_q: KeyRole, role_of_f: KeyRole) -> LayoutPickerView {
        let layout = |name: &str, focused| LayoutView {
            layout: toy::RIGHT_HANDED,
            name: name.to_owned(),
            focused,
            legend: vec![
                LegendRow {
                    keys: "arrows".to_owned(),
                    what: "move".to_owned(),
                    movement: true,
                },
                LegendRow {
                    keys: "f".to_owned(),
                    what: "select".to_owned(),
                    movement: false,
                },
            ],
            keys: vec![
                KeyCapView {
                    key: Key::Q,
                    role: role_of_q,
                },
                KeyCapView {
                    key: Key::F,
                    role: role_of_f,
                },
            ],
        };
        LayoutPickerView {
            back: None,
            title: "Pick".to_owned(),
            layouts: vec![layout("First", false), layout("Second", true)],
            help: "help".into(),
        }
    }

    const LEFT: i32 = (PC.cols as i32 - PANEL_W) / 2;
    const SECOND: i32 = FIRST_PANEL_ROW + PANEL_H + PANEL_GAP;

    #[test]
    fn two_panels_stack_under_the_centred_title_with_help_at_the_bottom() {
        let c = ctx();
        let buf = painted(&c, &view(KeyRole::Bound, KeyRole::Bound));
        assert_eq!(buf.row_text(TITLE_ROW).trim(), "Pick");
        let first = buf.row_text(FIRST_PANEL_ROW);
        let second = buf.row_text(SECOND);
        assert_eq!(first.find('┌'), Some(usize::try_from(LEFT).unwrap()));
        assert!(first.contains("┌─ First ─"), "{first}");
        // The focused panel: double border and an arrow before its name.
        assert!(second.contains("╔═ ► Second ═"), "{second}");
        assert!(buf.row_text(FIRST_PANEL_ROW + PANEL_H - 1).contains('└'));
        assert!(buf.row_text(SECOND + PANEL_H - 1).contains('╚'));
        assert_eq!(buf.row_text(i32::from(PC.rows) - 1).trim(), "help");
        // The gap between the panels is blank.
        let found = buf.row_text(FIRST_PANEL_ROW + PANEL_H);
        assert!(found.trim().is_empty(), "{found:?}");
    }

    #[test]
    fn the_caps_sit_where_the_keyboard_has_them_and_take_their_role_colour() {
        let c = ctx();
        let buf = painted(&c, &view(KeyRole::Movement, KeyRole::Unbound));
        let at = |x, y| *buf.get(x, y).unwrap();
        // `q` is the first cap of the top row, `f` the fourth of the home
        // row (indented half a cap).
        let (qx, qy) = (LEFT + KEYS_X, FIRST_PANEL_ROW + TOP_ROW_Y);
        let q_row = buf.row_text(qy);
        assert_eq!(col(&q_row, "[q]"), usize::try_from(qx).unwrap());
        assert_eq!(at(qx + 1, qy).fg, c.palette.engine(EngineColor::Accent));
        let (fx, fy) = (LEFT + KEYS_X + 1 + 3 * CAP_W, FIRST_PANEL_ROW + HOME_ROW_Y);
        assert_eq!(at(fx + 1, fy).glyph, 'f');
        assert_eq!(at(fx + 1, fy).fg, c.palette.engine(EngineColor::TextDim));
        // The brackets are dim whatever the key does.
        assert_eq!(at(qx, qy).fg, c.palette.engine(EngineColor::TextDim));
        // A key the view doesn't list is unbound.
        let (wx, wy) = (LEFT + KEYS_X + CAP_W, FIRST_PANEL_ROW + TOP_ROW_Y);
        assert_eq!(at(wx + 1, wy).glyph, 'w');
        assert_eq!(at(wx + 1, wy).fg, c.palette.engine(EngineColor::TextDim));
        // The arrow cluster's caps and the space bar.
        let arrows = buf.row_text(FIRST_PANEL_ROW + HOME_ROW_Y);
        assert!(arrows.contains("[←][↓][→]"), "{arrows}");
        assert!(buf.row_text(FIRST_PANEL_ROW + TOP_ROW_Y).contains("[↑]"));
        assert!(
            buf.row_text(FIRST_PANEL_ROW + SPACE_ROW_Y)
                .contains("[      Space      ]")
        );
    }

    #[test]
    fn the_legend_is_two_columns_and_the_movement_keys_are_set_apart() {
        let c = ctx();
        let buf = painted(&c, &view(KeyRole::Bound, KeyRole::Bound));
        let (x, y) = (LEFT + LEGEND_X, FIRST_PANEL_ROW + LEGEND_Y);
        let first = buf.row_text(y);
        assert_eq!(col(&first, "arrows"), usize::try_from(x).unwrap());
        assert_eq!(
            col(&first, "move"),
            usize::try_from(x).unwrap() + LEGEND_KEY_W
        );
        let at = |x, y| buf.get(x, y).unwrap().fg;
        assert_eq!(at(x, y), c.palette.engine(EngineColor::Accent));
        assert_eq!(at(x, y + 1), c.palette.engine(EngineColor::Highlight));
        let what_x = x + i32::try_from(LEGEND_KEY_W).unwrap();
        assert_eq!(at(what_x, y), c.palette.engine(EngineColor::Text));
    }

    #[test]
    fn it_paints_the_real_screen_over_the_whole_buffer() {
        let c = ctx();
        let screen = LayoutPickerScreen::new(&c, &toy::LEGEND);
        let stale = Cell::new(
            'x',
            c.palette.engine(EngineColor::Warning),
            c.palette.engine(EngineColor::Warning),
        );
        let buf = painted(&c, &screen.view(&c));
        let left = (0..i32::from(PC.rows))
            .flat_map(|y| (0..i32::from(PC.cols)).map(move |x| (x, y)))
            .filter(|&(x, y)| buf.get(x, y) == Some(&stale))
            .count();
        assert_eq!(left, 0);
    }

    #[test]
    fn roles_have_their_colours() {
        assert_eq!(role_colour(KeyRole::Movement), EngineColor::Accent);
        assert_eq!(role_colour(KeyRole::Bound), EngineColor::Highlight);
        assert_eq!(role_colour(KeyRole::Unbound), EngineColor::TextDim);
    }

    #[test]
    fn the_focused_layouts_title_is_handed_to_the_game() {
        let c = toy::marked();
        let mut v = view(KeyRole::Bound, KeyRole::Unbound);
        let name = v.layouts.iter().find(|l| l.focused).map(|l| l.name.clone());
        let title = (PanelKind::LayoutPicker, format!(" ► {} ", name.unwrap()));
        assert_eq!(toy::marked_text(&painted(&c, &v)), [title]);
        // A title too long for the border: the row stops at its last line.
        for layout in &mut v.layouts {
            layout.name = "Long".repeat(30);
        }
        let rows = toy::marked_rows(&painted(&c, &v));
        let x = (i32::from(PC.cols) - PANEL_W) / 2;
        assert_eq!(rows.len(), 1);
        let row = rows[0].1;
        assert_eq!((row.x, row.w), (x + 2, PANEL_W - 4));
    }

    #[test]
    fn the_games_hook_frames_each_layouts_panel_by_its_kind() {
        let c = toy::framed();
        let buf = painted(&c, &view(KeyRole::Bound, KeyRole::Unbound));
        let kind = toy::kind_tile(PanelKind::LayoutPicker);
        assert_eq!(toy::framed_tiles(&buf), [kind].into());
    }

    /// Where the focused panel is whole on a console of `cols` × `rows`:
    /// `v`'s panels shown, the rows its focused legend's first and last
    /// lines are on, and the frame.
    fn fitted(v: &LayoutPickerView, cols: u16, rows: u16) -> (Places, GlyphBuffer) {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        let spec = ConsoleSpec::text(cols, rows);
        let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
        buf.watch_lost_text(true);
        paint(&c, v, &mut buf);
        assert_eq!(buf.lost_text(), [], "{cols} x {rows}");
        (Places::new(v, &buf, FIRST_PANEL_ROW), buf)
    }

    /// The toy's picker, its ten legend lines on each panel: on a smaller
    /// console the focused layout's panel is whole, the ones with no room
    /// are marked, and only a panel shown can be clicked.
    #[test]
    fn a_smaller_console_shows_the_focused_panel_whole() {
        let c = ctx();
        let screen = LayoutPickerScreen::change(&c, &toy::LEGEND);
        for (cols, rows, keys) in [(40, 20, false), (48, 24, true), (80, 24, true)] {
            for focus in 0..2 {
                let mut v = screen.view(&c);
                for (i, layout) in v.layouts.iter_mut().enumerate() {
                    layout.focused = i == focus;
                }
                let (places, buf) = fitted(&v, cols, rows);
                assert_eq!(places.shown, focus..focus + 1, "{cols} x {rows}");
                assert_eq!(places.keys, keys, "{cols} x {rows}");
                let text: String = (0..i32::from(rows)).map(|y| buf.row_text(y)).collect();
                assert!(text.contains("Space"), "{text}");
                assert_eq!(
                    (text.contains('▼'), text.contains('▲')),
                    (focus == 0, focus == 1)
                );
                let hit = |i| buf.hit_center(WidgetKey::default(), i).is_some();
                assert_eq!((hit(0), hit(1)), (focus == 0, focus == 1));
            }
        }
    }

    /// A panel taller than the console is cut short inside its border, the
    /// lines with no room noted.
    #[test]
    fn a_legend_too_long_for_the_console_stays_in_its_panel() {
        let c = ctx();
        let v = LayoutPickerScreen::change(&c, &toy::LEGEND).view(&c);
        let black = c.palette.engine(EngineColor::Background);
        let spec = ConsoleSpec::text(40, 12);
        let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
        buf.watch_lost_text(true);
        paint(&c, &v, &mut buf);
        assert_ne!(buf.lost_text(), []);
        let bottom = buf.row_text(10);
        assert!(
            bottom.starts_with('╚') || bottom.starts_with('└'),
            "{bottom}"
        );
        assert!(buf.row_text(11).contains("back"), "{}", buf.row_text(11));
    }

    /// The toy's picker at `cols` × `rows`, the layout `focus` focused, and
    /// its frame, watched for lost text.
    fn small(focus: usize, cols: u16, rows: u16) -> (LayoutPickerView, GlyphBuffer) {
        let c = ctx();
        let mut v = LayoutPickerScreen::change(&c, &toy::LEGEND).view(&c);
        for (i, layout) in v.layouts.iter_mut().enumerate() {
            layout.focused = i == focus;
        }
        let buf = watched(&v, cols, rows);
        (v, buf)
    }

    fn watched(v: &LayoutPickerView, cols: u16, rows: u16) -> GlyphBuffer {
        let c = ctx();
        let black = c.palette.engine(EngineColor::Background);
        let spec = ConsoleSpec::text(cols, rows);
        let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
        buf.watch_lost_text(true);
        paint(&c, v, &mut buf);
        buf
    }

    /// On 48 × 24 the legend starts a blank row under the space bar, and
    /// the panel fills the rows to the help line, its marks inside it.
    #[test]
    fn a_panel_with_its_legend_under_the_keys_is_laid_out_in_these_cells() {
        let (v, buf) = small(1, 48, 24);
        let places = Places::new(&v, &buf, FIRST_PANEL_ROW);
        assert_eq!(places.panels, [Rect::new(0, 3, 48, 20)]);
        assert!(buf.row_text(3).starts_with('╔') && buf.row_text(3).ends_with('╗'));
        assert!(buf.row_text(10).contains("Space"), "{}", buf.row_text(10));
        assert_eq!(buf.row_text(11).trim_matches(['║', ' ']), "");
        // Each line's keys from column 3, and what they do from 15.
        let what = |y| buf.row_text(y).chars().skip(15).collect::<String>();
        assert!(what(12).starts_with("move "), "{}", buf.row_text(12));
        assert!(what(21).starts_with("rewind "), "{}", buf.row_text(21));
        assert!(buf.row_text(22).starts_with('╚') && buf.row_text(22).ends_with('╝'));
        let mark = |buf: &GlyphBuffer, y| buf.get(47, y).map(|cell| cell.glyph);
        assert_eq!(mark(&buf, 4), Some('▲'));
        assert_eq!(mark(&buf, 21), Some('║'));
        let (_, buf) = small(0, 48, 24);
        assert_eq!((mark(&buf, 4), mark(&buf, 21)), (Some('║'), Some('▼')));
    }

    /// The keyboard is 46 cells with its margin: a panel of 47 has it
    /// inside its border, and one of 46 leaves it out.
    #[test]
    fn the_keyboard_needs_a_panel_of_47_cells() {
        let (v, buf) = small(0, 47, 24);
        assert!(Places::new(&v, &buf, FIRST_PANEL_ROW).keys);
        // The right arrow's cap, then the border.
        assert!(buf.row_text(8).ends_with("[→]║"), "{}", buf.row_text(8));
        let (v, buf) = small(0, 46, 24);
        assert!(!Places::new(&v, &buf, FIRST_PANEL_ROW).keys);
    }

    /// A legend's text goes up to the border and no further, and a line
    /// with no row left is noted whole where it would be.
    #[test]
    fn a_legend_stops_at_its_panels_border() {
        let c = ctx();
        let mut v = LayoutPickerScreen::change(&c, &toy::LEGEND).view(&c);
        for layout in &mut v.layouts {
            layout.legend[0].what = "w".repeat(24);
            layout.legend[1].what = "w".repeat(25);
        }
        let buf = watched(&v, 40, 20);
        let row = |buf: &GlyphBuffer, y| buf.row_text(y);
        assert!(row(&buf, 5).ends_with(&format!(" {}║", "w".repeat(24))));
        assert!(row(&buf, 6).ends_with(&format!(" {}…║", "w".repeat(23))));
        let lost: Vec<_> = buf.lost_text().iter().map(|l| (l.x, l.y)).collect();
        assert_eq!(lost, [(15, 6)]);

        // Rows 3 to 10: five lines show, then the border.
        let (_, buf) = small(0, 40, 12);
        assert!(row(&buf, 9).starts_with("║  s           next unit "));
        assert_eq!(row(&buf, 10), format!("╚{}╝", "═".repeat(38)));
        let lost: Vec<_> = buf.lost_text().iter().map(|l| (l.x, l.y)).collect();
        let expected: Vec<_> = (10..15).flat_map(|y| [(3, y), (15, y)]).collect();
        assert_eq!(lost, expected);
    }
}
