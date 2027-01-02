//! The glyph look of the profiles screen: a panel with the profiles, the
//! one in use marked, then the row that adds one (in the style of the
//! options screen); the menu of what can be done to a profile, the name
//! boxes and the questions in double-bordered boxes over it. Everything
//! about the look lives here; nothing here decides what the screen shows.
//! Another look is another `paint` of the same view
//! ([`ProfilesScreen::painted_by`](super::ProfilesScreen::painted_by)).
//!
//! It records the pointer's hit areas: each row (the panel's inner width)
//! as its place in [`ProfilesView::rows`], under the default widget key;
//! the menu of what can be done as the whole frame ([`Hit::OUTSIDE`]), its
//! box ([`Hit::AREA`]), then each item's row as the item's index, under the
//! menu's key ([`MenuView::widget`](crate::widgets::MenuView::widget));
//! a name box as the whole frame and its box under [`NAME_WIDGET`]; the
//! name grid and the questions under their own keys, as their painters
//! record them; the Back mark on the blank row under the title
//! ([`paint_back_mark`]). A game's own painter records the same.

use super::view::{ActionsView, PlaceView, ProfilesView, RowView};
use super::{NAME_WIDGET, RowKind};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, WidgetKey};
use crate::prelude::*;
use crate::screens::{
    clear_of_plate, help_rows, paint_back_mark, print_centered, print_centered_styled,
};
use crate::widgets::ask;
use crate::widgets::name_entry::glyph::{
    TYPING_HEIGHT, grid_height, look as name_entry_look, paint_grid_in, paint_typing_in,
};
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// The panel's top and width, in cells; it is centred on the buffer's
/// width (and no wider than it) and as tall as its rows ([`panel`]). Its
/// top is lower under a title plate that reaches past it ([`paint`]).
const PANEL_Y: i32 = 5;
/// Width of the panel.
const PANEL_W: i32 = 40;
/// Column of the row labels, from the panel's left edge.
const LABEL_DX: i32 = 4;
/// Column of the mark of the profile in use, from the panel's left edge.
const MARK_DX: i32 = 24;
/// Width of the name boxes (no wider than the buffer).
const NAME_BOX_W: i32 = 46;

/// Cells kept clear beside the place line, both ends together.
const PLACE_SIDES: usize = 4;

/// The place line on at most `width` cells: the label and the path, the
/// path losing characters from its start (`…` in their place) if they
/// don't fit.
fn place_line(place: &PlaceView, width: usize, widths: &CellWidths) -> String {
    let PlaceView { label, path } = place;
    let room = width.saturating_sub(text_width(label, widths) + 1);
    if text_width(path, widths) <= room {
        return format!("{label} {path}");
    }
    // From the path's end back, each character measured once, in the
    // cells the `…` leaves (one or two of them).
    let room = room.saturating_sub(widths.of_char('…'));
    let (mut start, mut used) = (path.len(), 0);
    for (i, c) in path.char_indices().rev() {
        used += widths.of_char(c);
        if used > room {
            break;
        }
        start = i;
    }
    format!("{label} …{}", &path[start..])
}

/// The panel for `rows` rows on `buf`: the border, a blank row above and
/// below them, and one between the profiles and the row that adds one.
fn panel(rows: usize, buf: &GlyphBuffer) -> Rect {
    let rows = i32::try_from(rows).unwrap_or(0);
    let width = i32::from(buf.width());
    let w = PANEL_W.min(width);
    Rect::new((width - w) / 2, PANEL_Y, w, rows + 5)
}

/// A box `w` wide (no wider than `buf`) and `h` tall in the middle of
/// `buf`, its top no higher than the buffer's, and lower where the plate
/// behind its title in `look` would be cut ([`clear_of_plate`]), as long
/// as the box stays over row `help_y`, the help line's.
fn middle(buf: &GlyphBuffer, (w, h): (i32, i32), look: &PanelLook, help_y: i32) -> Rect {
    let rect = Rect::centered_in(buf.bounds(), w.min(i32::from(buf.width())), h);
    let (plate, lowest) = (look.plate.as_ref(), help_y - h);
    let y = clear_of_plate(rect.y.max(0), plate, buf.spec(), lowest);
    Rect::new(rect.x, y, rect.w, rect.h)
}

/// The look of the profiles' panel, in `style` with its border in
/// `border`.
fn look<G: GameData>(ctx: &Ctx<G>, style: BoxStyle, border: EngineColor) -> PanelLook {
    let c = |e| ctx.palette.engine(e);
    PanelLook::new(style, c(EngineColor::Text), c(EngineColor::Panel))
        .with_border(c(border))
        .with_title(c(EngineColor::Highlight))
}

/// Paints `view` over the whole of `buf`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &ProfilesView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let black = c(EngineColor::Background);
    let (text, dim) = (c(EngineColor::Text), c(EngineColor::TextDim));
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    let look = look(ctx, BoxStyle::Single, EngineColor::Border);
    let look = ctx.panel_look(PanelKind::Profiles, look);
    let help = help_rows(&view.help, usize::from(buf.width()), buf.widths());
    let help_y = i32::from(buf.height()) - i32::try_from(help.len()).unwrap_or(1);
    // Under a plate the panel moves down, but keeps the message's rows and
    // the place line's over the help line.
    let mut panel = panel(view.rows.len(), buf);
    let below = if view.place.is_some() { 4 } else { 2 };
    let lowest = help_y - panel.h - below;
    panel.y = clear_of_plate(panel.y, look.plate.as_ref(), buf.spec(), lowest);
    buf.panel(panel, &look, Some(&view.title));
    // What the box shows prints on the background the game gave it.
    let bg = look.bg;

    let mut y = panel.y + 2;
    for (i, row) in (0..).zip(&view.rows) {
        if row.kind == RowKind::Add {
            // A blank row between the profiles and the row that adds one.
            y += 1;
        }
        paint_row(ctx, buf, (row, bg), &view.current_mark, panel.x, y);
        let width = Rect::new(panel.x + 1, y, panel.w - 2, 1);
        buf.hit_cells(width, WidgetKey::default(), i);
        y += 1;
    }

    if let Some(back) = &view.back {
        let on = (PanelKind::Profiles, bg);
        paint_back_mark(
            ctx,
            back,
            buf,
            (panel.x + 1, panel.y + 1),
            on,
            &ctx.widget_look(),
        );
    }

    if let Some(place) = &view.place {
        // Two rows over the help line, under any box that is open.
        let width = usize::from(buf.width()).saturating_sub(PLACE_SIDES);
        let line = place_line(place, width, buf.widths());
        print_centered(buf, help_y - 2, &line, dim, black);
    }

    if let Some(message) = &view.message {
        // One blank row under the panel.
        let y = panel.y + panel.h + 1;
        print_centered(buf, y, message, c(EngineColor::Highlight), black);
    }
    if let Some(actions) = &view.actions {
        paint_actions(ctx, buf, actions, help_y);
    }
    if let Some(grid) = &view.grid {
        let rect = middle(
            buf,
            (NAME_BOX_W, grid_height(grid)),
            &name_look(ctx),
            help_y,
        );
        hit_box(buf, rect, NAME_WIDGET);
        paint_grid_in(ctx, buf, rect, grid);
    }
    if let Some(typing) = &view.typing {
        let rect = middle(buf, (NAME_BOX_W, TYPING_HEIGHT), &name_look(ctx), help_y);
        hit_box(buf, rect, NAME_WIDGET);
        paint_typing_in(ctx, buf, rect, typing);
    }
    if let Some(question) = &view.leaving {
        ask::glyph::paint_in(ctx, question, buf);
    }
    if let Some(question) = &view.deleting {
        ask::glyph::paint_in(ctx, question, buf);
    }
    let colors = ctx.palette.text_colors_on(dim, black);
    for (y, row) in (help_y..).zip(&help) {
        print_centered_styled(buf, y, row, &colors);
    }
}

/// The look the name boxes are painted in ([`paint_typing_in`]).
fn name_look<G: GameData>(ctx: &Ctx<G>) -> PanelLook {
    ctx.panel_look(PanelKind::NameEntry, name_entry_look(&ctx.palette))
}

/// Records an open box at `rect` under `widget`, over all under it: the
/// whole frame, then the box.
fn hit_box(buf: &mut GlyphBuffer, rect: Rect, widget: WidgetKey) {
    buf.hit(buf.pixel_bounds(), widget, Hit::OUTSIDE);
    buf.hit_cells(rect, widget, Hit::AREA);
}

/// Paints `row` on console row `y` of the panel at column `x`: the focused
/// row's label is a highlight bar, the profile in use has `mark` beside
/// it, a row that does nothing is dim. It prints on `bg`, the panel's.
fn paint_row<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    (row, bg): (&RowView, Rgb),
    mark: &str,
    x: i32,
    y: i32,
) {
    let c = |e| ctx.palette.engine(e);
    let fg = if row.enabled {
        c(EngineColor::Text)
    } else {
        c(EngineColor::TextDim)
    };
    let label_x = x + LABEL_DX;
    if row.focused {
        buf.bar_label(label_x - 1, y, &row.label, bg, c(EngineColor::Focus));
        let cells = Rect::new(label_x - 1, y, buf.text_cells(&row.label) + 2, 1);
        let focus = FocusRow::new(PanelKind::Profiles, cells, bg).with_enabled(row.enabled);
        ctx.focus_row(buf, &focus);
    } else {
        buf.print(label_x, y, &row.label, fg, bg);
    }
    if row.current {
        buf.print(x + MARK_DX, y, mark, c(EngineColor::Highlight), bg);
    }
}

/// The menu of what can be done to a profile: a double-bordered box in
/// the middle with the profile's name in its top border and the items
/// under each other in the player's language, the focused one as a
/// highlight bar.
fn paint_actions<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    actions: &ActionsView,
    help_y: i32,
) {
    let c = |e| ctx.palette.engine(e);
    let text = c(EngineColor::Text);
    let items = &actions.menu.items;
    let labels: Vec<String> = items.iter().map(|i| ctx.label(&i.label)).collect();
    let widest = labels.iter().map(|l| buf.text_cells(l)).max();
    let w = widest.unwrap_or(0).max(buf.text_cells(&actions.title) + 2) + 6;
    let h = i32::try_from(items.len()).unwrap_or(0) + 4;
    let look = look(ctx, BoxStyle::Double, EngineColor::Focus);
    let look = ctx.panel_look(PanelKind::Profiles, look);
    let rect = middle(buf, (w, h), &look, help_y);
    buf.panel(rect, &look, Some(&actions.title));
    // What the box shows prints on the background the game gave it.
    let bg = look.bg;
    let widget = actions.menu.widget;
    hit_box(buf, rect, widget);
    for (i, ((item, label), y)) in (0..).zip(items.iter().zip(&labels).zip(rect.y + 2..)) {
        buf.hit_cells(Rect::new(rect.x + 1, y, rect.w - 2, 1), widget, i);
        if item.focused {
            let at = (PanelKind::Profiles, bg);
            ctx.focus_bar(buf, at, (rect.x + 2, y), label, (bg, c(EngineColor::Focus)));
        } else {
            buf.print(rect.x + 3, y, label, text, bg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::console::ConsoleSpec;
    use crate::profiles::ProfileId;
    use crate::screens::profiles::DeleteChoice;
    use crate::toy::{ToyCtx, ctx};
    use crate::widgets::{AnswerView, AskView, Menu, MenuItem};

    const PC: ConsoleSpec = ConsoleSpec::text(100, 32);
    /// The panel's left edge on [`PC`].
    const PANEL_X: i32 = 30;

    /// `view` as painted on [`PC`].
    fn painted(c: &ToyCtx, view: &ProfilesView) -> GlyphBuffer {
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(PC, Cell::new(' ', black, black));
        paint(c, view, &mut buf);
        buf
    }

    fn profile(label: &str, current: bool, focused: bool) -> RowView {
        RowView {
            kind: RowKind::Profile(ProfileId::FIRST),
            label: label.to_owned(),
            current,
            focused,
            enabled: true,
        }
    }

    fn view(rows: Vec<RowView>) -> ProfilesView {
        ProfilesView {
            back: None,
            title: "Profile".to_owned(),
            rows,
            current_mark: "in use".to_owned(),
            actions: None,
            typing: None,
            grid: None,
            leaving: None,
            deleting: None,
            message: None,
            help: "help".into(),
            place: None,
        }
    }

    #[test]
    fn the_profiles_then_a_blank_row_then_the_add_row_the_current_one_marked() {
        let c = ctx();
        let add = RowView {
            kind: RowKind::Add,
            label: "Add a profile".to_owned(),
            current: false,
            focused: false,
            enabled: false,
        };
        let v = view(vec![
            profile("Player 1", true, false),
            profile("Mei", false, true),
            add,
        ]);
        let buf = painted(&c, &v);
        assert!(buf.row_text(PANEL_Y).trim().starts_with("┌─ Profile ─"));
        let first = buf.row_text(PANEL_Y + 2);
        let first = first.trim();
        assert_eq!(first, format!("│   {:<20}in use{:>10}", "Player 1", "│"));
        assert!(buf.row_text(PANEL_Y + 3).trim().starts_with("│   Mei "));
        assert_eq!(
            buf.row_text(PANEL_Y + 4).trim(),
            buf.row_text(PANEL_Y + 1).trim()
        );
        assert!(
            buf.row_text(PANEL_Y + 5)
                .trim()
                .starts_with("│   Add a profile")
        );
        // The add row that does nothing is dim; the focused row is lit.
        let label_x = PANEL_X + LABEL_DX;
        let dim = c.palette.engine(EngineColor::TextDim);
        assert_eq!(buf.get(label_x, PANEL_Y + 5).map(|c| c.fg), Some(dim));
        let bar = c.palette.engine(EngineColor::Focus);
        assert_eq!(buf.get(label_x, PANEL_Y + 3).map(|c| c.bg), Some(bar));
        assert_eq!(
            buf.row_text(PANEL_Y + 6).trim(),
            buf.row_text(PANEL_Y + 1).trim()
        );
        assert!(buf.row_text(PANEL_Y + 7).trim().starts_with('└'));
        assert_eq!(buf.row_text(31).trim(), "help");
    }

    #[test]
    fn the_message_is_painted_one_blank_row_under_the_panel() {
        let c = ctx();
        let mut v = view(vec![profile("Player 1", true, true)]);
        v.message = Some("There can be at most 8 profiles.".to_owned());
        let buf = painted(&c, &v);
        let bottom = PANEL_Y + 5;
        assert!(buf.row_text(bottom).trim().starts_with('└'));
        assert_eq!(buf.row_text(bottom + 1).trim(), "");
        assert_eq!(
            buf.row_text(bottom + 2).trim(),
            "There can be at most 8 profiles."
        );
    }

    #[test]
    fn the_delete_question_is_the_question_widgets_box() {
        let c = ctx();
        let mut v = view(vec![profile("Player 1", true, true)]);
        let answer = |answer, label: &str, focused| AnswerView {
            answer,
            label: label.to_owned(),
            focused,
        };
        v.deleting = Some(AskView {
            text: "Delete Mei?".to_owned(),
            answers: vec![
                answer(DeleteChoice::Yes, "Yes", false),
                answer(DeleteChoice::No, "No", true),
            ],
            keys: None,
            widget: crate::frame::hit::WidgetKey::default(),
        });
        let buf = painted(&c, &v);
        let top = (i32::from(PC.rows) - ask::glyph::HEIGHT) / 2;
        assert!(buf.row_text(top + 2).trim().contains("║ Delete Mei?  ║"));
        assert!(buf.row_text(top + 3).trim().contains("║  Yes     No  ║"));
    }

    #[test]
    fn the_actions_are_a_box_titled_with_the_profile_the_focused_item_lit() {
        let c = ctx();
        let mut v = view(vec![profile("Player 1", true, true)]);
        let menu = Menu::new(vec![
            MenuItem::keyed("profile.action.rename"),
            MenuItem::keyed("profile.action.delete"),
        ]);
        v.actions = Some(ActionsView {
            title: "Mei".to_owned(),
            menu: menu.view(),
        });
        let buf = painted(&c, &v);
        let top = (i32::from(PC.rows) - 6) / 2;
        assert!(
            buf.row_text(top).trim().contains("╔═ Mei ═"),
            "{}",
            buf.row_text(top).trim()
        );
        assert!(buf.row_text(top + 2).trim().contains("║  Rename  ║"));
        assert!(buf.row_text(top + 3).trim().contains("║  Delete  ║"));
        let bar = c.palette.engine(EngineColor::Focus);
        let lit: String = (0..i32::from(PC.cols))
            .filter_map(|x| buf.get(x, top + 2))
            .filter(|cell| cell.bg == bar)
            .map(|cell| cell.glyph)
            .collect();
        assert_eq!(lit, " Rename ");
        // A name wider than the items widens the box.
        if let Some(actions) = &mut v.actions {
            actions.title = "Abcdefghijkl".to_owned();
        }
        let buf = painted(&c, &v);
        assert!(
            buf.row_text(top).trim().contains("╔═ Abcdefghijkl ═══╗"),
            "{}",
            buf.row_text(top).trim()
        );
    }

    #[test]
    fn the_focused_profile_is_handed_to_the_game() {
        let c = crate::toy::marked();
        let v = view(vec![
            profile("Mei", true, false),
            profile("Ann", false, true),
        ]);
        let buf = painted(&c, &v);
        let ann = (PanelKind::Profiles, " Ann ".to_owned());
        assert_eq!(crate::toy::marked_text(&buf), [ann]);
    }

    #[test]
    fn the_games_hook_frames_the_profiles_panel_by_its_kind() {
        let c = crate::toy::framed();
        let buf = painted(&c, &view(vec![profile("Mei", true, true)]));
        let kind = crate::toy::kind_tile(PanelKind::Profiles);
        assert_eq!(crate::toy::framed_tiles(&buf), [kind].into());
        // Its title is the panel's, as before.
        let top = panel(1, &buf).y;
        assert!(
            buf.row_text(top).trim().contains("Profile"),
            "{}",
            buf.row_text(top).trim()
        );
    }

    #[test]
    fn a_wide_ellipsis_leaves_the_line_in_its_cells() {
        let widths = CellWidths::wide(['…']);
        let place = PlaceView::new("Saves:", "abcdefghij".repeat(3));
        // 20 cells: the label and a space take 7, the `…` 2.
        let line = place_line(&place, 20, &widths);
        assert_eq!(line, "Saves: …jabcdefghij");
        assert_eq!(text_width(&line, &widths), 20);
    }

    #[test]
    fn a_box_over_the_folder_line_covers_it() {
        let c = ctx();
        let mut v = view(vec![profile("Mei", true, true)]);
        v.place = Some(PlaceView::new("Saves:", "C:/farm".repeat(20)));
        let items = (0..26).map(|_| MenuItem::keyed("profile.action.rename"));
        v.actions = Some(ActionsView {
            title: "Mei".to_owned(),
            menu: Menu::new(items.collect::<Vec<MenuItem<()>>>()).view(),
        });
        let line = painted(&c, &v).row_text(29);
        let line = line.trim();
        assert!(line.contains("║          ║"), "{line}");
    }

    #[test]
    fn a_long_folder_is_cut_from_the_left_to_fit() {
        let c = ctx();
        let mut v = view(vec![profile("Mei", true, true)]);
        let path = format!("C:/{}/farm", "deep".repeat(40));
        v.place = Some(PlaceView::new("Saves:", path));
        let buf = painted(&c, &v);
        let line = buf.row_text(29);
        let line = line.trim();
        assert!(line.starts_with("Saves: …"), "{line}");
        assert!(line.ends_with("/farm"), "{line}");
        assert_eq!(line.chars().count(), 96);
        v.place = Some(PlaceView::new("Saves:", "C:/farm"));
        assert_eq!(painted(&c, &v).row_text(29).trim(), "Saves: C:/farm");
    }
}
