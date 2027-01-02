//! No engine box has its title plate cut by the screen (ticket 3293), a
//! walk over every [`PanelKind`]: the screens the engine places are
//! painted in looks whose plates reach further and further up, and the
//! boxes a caller places are painted where
//! [`TitlePlate::rows_above`] says they may go.

use alloc::collections::BTreeSet;
use shuyi_assets::image::{ImageRect, Picture};

use crate::dialogue::TextView;
use crate::dialogue::text_box::glyph::{self as text_box, BoxPlace};
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::draw::{PanelKind, PanelLook, TitlePlate};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect, Sprite};
use crate::frame::slice::{Borders, NineSlice};
use crate::prelude::*;
use crate::profiles::{MAX_PROFILES, ProfileId};
use crate::screens::key_bindings::{self, KeyBindingsScreen};
use crate::screens::layout_picker::{self, LayoutPickerScreen};
use crate::screens::options::{self, OptionsView, ValueView};
use crate::screens::profiles::{self, ActionsView, ProfilesScreen, RowKind};
use crate::toy::{self, Toy, ToyCtx, grid};
use crate::widgets::menu::glyph::{self as menu, MenuFrame};
use crate::widgets::name_entry::glyph::{paint_grid_in, paint_typing_in};
use crate::widgets::name_entry::{GridView, TypingView};
use crate::widgets::{AnswerView, AskView, Menu, MenuItem, PanelPen, ask};

const PC: ConsoleSpec = ConsoleSpec::text(100, 32);
/// The plate's picture, 8 by 4 pixels with a 1-pixel rim: a corner of the
/// toy's map tiles, an image no frame is cut from, so its sprites are the
/// plates'.
const TILE: ImageRect = ImageRect {
    x: 0,
    y: 0,
    w: 8,
    h: 4,
};
/// How many rows the plates reach above their titles: one, two, past
/// every panel's resting row, and past a box in the middle of the screen.
const REACHES: [u16; 4] = [1, 2, 7, 14];

/// The plate reaching `rows` rows of [`PC`] above its title: at zoom 8, two
/// picture pixels a row.
fn plate(toy: &Toy, rows: u16) -> TitlePlate {
    let picture = Picture {
        image: toy.images.id(grid::TILES).unwrap(),
        rect: TILE,
    };
    let slice = NineSlice::new(picture, Borders::uniform(1)).with_zoom(8);
    TitlePlate::new(slice).with_text_top(2 * rows)
}

/// Every kind of box framed, its title on a plate reaching `ROWS` rows.
fn plated<const ROWS: u16>(toy: &Toy, kind: PanelKind, look: PanelLook) -> PanelLook {
    let framed = look.with_frame(Some(toy.card_frame(kind)));
    framed.with_plate(Some(plate(toy, ROWS)))
}

/// The engine's lines kept, so a box's border can be read, the title on a
/// plate reaching `ROWS` rows.
fn lined<const ROWS: u16>(toy: &Toy, _: PanelKind, look: PanelLook) -> PanelLook {
    look.with_plate(Some(plate(toy, ROWS)))
}

/// The toy's context with [`lined`] hook `hook`.
fn lined_context(hook: toy::PanelLookHook) -> ToyCtx {
    let mut c = toy::ctx();
    let game = core::mem::take(&mut c.game);
    c.game = game.with_panel_look(hook);
    c
}

/// The first row of `buf` that has `part`.
#[track_caller]
fn row_of(buf: &GlyphBuffer, part: &str) -> i32 {
    (0..i32::from(buf.height()))
        .find(|&y| buf.row_text(y).contains(part))
        .unwrap_or_else(|| panic!("no {part:?}:\n{}", rows_text(buf)))
}

fn rows_text(buf: &GlyphBuffer) -> String {
    let rows = (0..i32::from(buf.height())).map(|y| buf.row_text(y));
    rows.collect::<Vec<_>>().join("\n")
}

/// The toy's context with [`plated`] for `rows` of [`REACHES`].
fn context(rows: u16) -> ToyCtx {
    let mut c = toy::ctx();
    let game = core::mem::take(&mut c.game);
    let hook = match rows {
        1 => plated::<1>,
        2 => plated::<2>,
        7 => plated::<7>,
        _ => plated::<14>,
    };
    c.game = game.with_panel_look(hook);
    assert_eq!(plate(&c.game, rows).rows_above(PC), rows);
    c
}

fn blank(c: &ToyCtx) -> GlyphBuffer {
    let black = c.palette.engine(EngineColor::Background);
    GlyphBuffer::with_spec(PC, Cell::new(' ', black, black))
}

/// The plate's sprites in `buf`.
fn plates(buf: &GlyphBuffer) -> Vec<Sprite> {
    let of_tiles = |s: &Sprite| s.image.path() == grid::TILES;
    buf.sprites().into_iter().filter(of_tiles).collect()
}

/// Fails unless the plate behind each of `titles`, reaching `rows` rows,
/// lies whole on the screen. The extent is computed from the title's row,
/// as [`GlyphBuffer::title_plate`] lays it out, not read from the sprites
/// drawn (a slice wholly off the screen leaves none), and each of the nine
/// slices is there, uncut.
#[track_caller]
fn whole(c: &ToyCtx, buf: &GlyphBuffer, rows: u16, titles: &[&str]) {
    whole_over(c, buf, rows, titles, false);
}

/// [`whole`]; `covered`, with another plate whose title a box painted
/// over: it is drawn, uncut, beside those named.
#[track_caller]
fn whole_over(c: &ToyCtx, buf: &GlyphBuffer, rows: u16, titles: &[&str], covered: bool) {
    let plate = plate(&c.game, rows);
    let zoom = i32::try_from(plate.slice.scale()).unwrap();
    let height = i32::try_from(TILE.h).unwrap() * zoom;
    let screen = buf.pixel_bounds();
    let drawn = plates(buf);
    for s in &drawn {
        assert_eq!(s.clip, s.dest, "{rows} rows: a slice cut");
    }
    let mut found = 0;
    for title in titles {
        let shown = format!(" {title} ");
        // The title's cells: its row, and its columns, a space each side.
        let (row, col) = (0..i32::from(PC.rows))
            .find_map(|y| {
                let text = buf.row_text(y);
                let at = text.find(&shown)?;
                Some((y, i32::try_from(text[..at].chars().count()).unwrap()))
            })
            .unwrap_or_else(|| panic!("no title {title:?} on the screen, {rows} rows"));
        let len = i32::try_from(title.chars().count()).unwrap();
        // The plate's caps reach a zoomed pixel past the title each side.
        let cell_w = i32::from(PC.cell_w);
        let left = (col + 1) * cell_w - zoom;
        let right = (col + 1 + len) * cell_w + zoom;
        let top = row * i32::from(PC.cell_h) - i32::from(plate.text_top) * zoom;
        let bottom = top + height;
        assert!(
            top >= screen.y && bottom <= screen.y + screen.h,
            "{title:?} on row {row}, {rows} rows: {top}..{bottom}"
        );
        let band = |at: i32, from: u32, len: u32| match u32::try_from(at).unwrap() - from {
            0 => 0,
            n if n + 1 == len => 2,
            _ => 1,
        };
        let mut slices = BTreeSet::new();
        for s in drawn
            .iter()
            .filter(|s| s.dest.y >= top && s.dest.y + s.dest.h <= bottom)
            .filter(|s| s.dest.x >= left && s.dest.x + s.dest.w <= right)
        {
            slices.insert((band(s.src.x, TILE.x, TILE.w), band(s.src.y, TILE.y, TILE.h)));
            found += 1;
        }
        assert_eq!(slices.len(), 9, "{title:?}, {rows} rows: {slices:?}");
    }
    assert!(
        covered || found == drawn.len(),
        "{rows} rows: a plate by no title"
    );
}

/// As many rows as scroll: the Options panel rises as high as it goes.
fn options_view() -> OptionsView {
    let rows = (0..28)
        .map(|i| options::RowView {
            key: "options.row.text_speed",
            label: format!("Row {i}"),
            value: ValueView::None,
            focused: i == 27,
            starts_group: i == 12,
        })
        .collect();
    OptionsView {
        back: None,
        box_marks: None,
        title: "Options".to_owned(),
        rows,
        message: Some("Defaults restored".to_owned()),
        question: None,
        leaving: None,
        help: "help".into(),
    }
}

fn check_options(c: &ToyCtx, rows: u16) {
    let mut buf = blank(c);
    options::glyph::paint(c, &options_view(), &mut buf);
    whole(c, &buf, rows, &["Options"]);
}

fn check_key_bindings(c: &ToyCtx, rows: u16) {
    let view = KeyBindingsScreen::new(c, &toy::KEY_ROWS).view(c);
    let mut buf = blank(c);
    key_bindings::glyph::paint(c, &view, &mut buf);
    whole(c, &buf, rows, &[&view.title]);
}

fn check_layout_picker(c: &ToyCtx, rows: u16) {
    let mut view = LayoutPickerScreen::change(c, &toy::LEGEND).view(c);
    for focus in 0..view.layouts.len() {
        for (i, layout) in view.layouts.iter_mut().enumerate() {
            layout.focused = i == focus;
        }
        let mut buf = blank(c);
        layout_picker::glyph::paint(c, &view, &mut buf);
        let titles: Vec<String> = view
            .layouts
            .iter()
            .map(|l| {
                if l.focused {
                    format!("► {}", l.name)
                } else {
                    l.name.clone()
                }
            })
            .filter(|t| (0..i32::from(PC.rows)).any(|y| buf.row_text(y).contains(t)))
            .collect();
        let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
        assert!(
            titles.iter().any(|t| t.starts_with('►')),
            "{rows}: {titles:?}"
        );
        whole(c, &buf, rows, &titles);
    }
}

/// The screen with the most profiles there can be, then with each box it
/// opens over them: the actions', and the name boxes.
fn check_profiles(c: &ToyCtx, rows: u16) {
    let mut view = ProfilesScreen::new(c).view(c);
    let mut all: Vec<profiles::RowView> = (0..MAX_PROFILES)
        .map(|i| profiles::RowView {
            kind: RowKind::Profile(ProfileId::FIRST),
            label: format!("Player {i}"),
            current: i == 0,
            focused: i == 0,
            enabled: true,
        })
        .collect();
    all.extend(view.rows.pop());
    view.rows = all;
    view.message = Some("There can be at most 8 profiles.".to_owned());
    let mut buf = blank(c);
    profiles::glyph::paint(c, &view, &mut buf);
    whole(c, &buf, rows, &[&view.title]);

    view.actions = Some(ActionsView {
        title: "Mei".to_owned(),
        menu: Menu::new(vec![MenuItem::keyed("profile.action.rename")]).view(),
    });
    let mut buf = blank(c);
    profiles::glyph::paint(c, &view, &mut buf);
    whole(c, &buf, rows, &[&view.title, "Mei"]);
}

/// The dialogue's box, on one page and grown upward by its replies.
fn check_text_box(c: &ToyCtx, rows: u16) {
    let top = i32::from(rows);
    let mut text = TextView::new(vec!["Hello".to_owned()], 5);
    let place = |y| BoxPlace::new(Rect::new(10, y, 60, 6), 12, y + 1);
    for replies in [false, true] {
        if replies {
            let item = |k| MenuItem::keyed(k);
            let menu = Menu::new(vec![
                item("options.row.text_speed"),
                item("options.row.text_speed"),
                item("options.row.text_speed"),
                item("options.row.text_speed"),
            ]);
            text.choices = Some(menu.view());
        }
        // The frame that puts the box as drawn on row `top`.
        let grown = top + 10 - text_box::box_rect(place(top + 10), &text).0.y;
        let at = place(top + grown);
        assert_eq!(text_box::box_rect(at, &text).0.y, top);
        let mut buf = blank(c);
        text_box::paint(c, &mut buf, at, &text, Some("Mei"));
        whole(c, &buf, rows, &["Mei"]);
    }
}

fn check_question(c: &ToyCtx, rows: u16) {
    let view = AskView {
        text: "Delete Mei?".to_owned(),
        answers: vec![AnswerView {
            answer: (),
            label: "Yes".to_owned(),
            focused: true,
        }],
        keys: None,
        widget: crate::frame::hit::WidgetKey::default(),
    };
    let mut buf = blank(c);
    ask::glyph::paint_in(c, &view, &mut buf);
    assert_eq!(plates(&buf), [], "a question has no title, {rows}");
}

fn check_name_entry(c: &ToyCtx, rows: u16) {
    let at = Rect::new(20, i32::from(rows), 46, 9);
    let typing = TypingView::new("Your name", "Mei", "Type it");
    let mut buf = blank(c);
    paint_typing_in(c, &mut buf, at, &typing);
    whole(c, &buf, rows, &["Your name"]);
    let grid = GridView::new("Your name", "Mei", vec![vec!["a".to_owned()]], (0, 0));
    let mut buf = blank(c);
    paint_grid_in(c, &mut buf, at, &grid);
    whole(c, &buf, rows, &["Your name"]);
    // The profiles screen places both itself, in the middle.
    let mut view = ProfilesScreen::new(c).view(c);
    view.typing = Some(typing);
    let mut buf = blank(c);
    profiles::glyph::paint(c, &view, &mut buf);
    whole_boxed(c, &buf, rows, &view.title);
    view.typing = None;
    view.grid = Some(grid);
    let mut buf = blank(c);
    profiles::glyph::paint(c, &view, &mut buf);
    whole_boxed(c, &buf, rows, &view.title);
}

/// The name box over the profiles panel: both plates, the panel's title
/// perhaps under the box.
#[track_caller]
fn whole_boxed(c: &ToyCtx, buf: &GlyphBuffer, rows: u16, panel: &str) {
    let shown = format!(" {panel} ");
    if (0..i32::from(PC.rows)).any(|y| buf.row_text(y).contains(&shown)) {
        whole(c, buf, rows, &[panel, "Your name"]);
    } else {
        whole_over(c, buf, rows, &["Your name"], true);
    }
}

/// A menu has no title unless its caller gives it one.
fn check_menu(c: &ToyCtx, rows: u16) {
    let view = Menu::new(vec![MenuItem::keyed("options.row.text_speed")]).view();
    let mut buf = blank(c);
    menu::paint(c, &view, &mut buf, 5, 0);
    assert_eq!(plates(&buf), [], "a menu has no title, {rows}");
    let frame = MenuFrame::new().with_title("Shop");
    let look = c.widget_look();
    let mut buf = blank(c);
    menu::paint_in(c, &view, &mut buf, (5, i32::from(rows)), &look, &frame);
    whole(c, &buf, rows, &["Shop"]);
}

fn check_game_panel(c: &ToyCtx, rows: u16) {
    let mut buf = blank(c);
    let at = Rect::new(5, i32::from(rows), 30, 6);
    PanelPen::open(c, &mut buf, at, Some("Shop"));
    whole(c, &buf, rows, &["Shop"]);
}

/// The kind after `kind`. A new kind of box doesn't compile until it is
/// here and in [`no_engine_box_has_its_title_plate_cut_by_the_screen`].
fn after(kind: PanelKind) -> Option<PanelKind> {
    use PanelKind as K;
    match kind {
        K::Options => Some(K::KeyBindings),
        K::KeyBindings => Some(K::LayoutPicker),
        K::LayoutPicker => Some(K::Profiles),
        K::Profiles => Some(K::TextBox),
        K::TextBox => Some(K::Question),
        K::Question => Some(K::NameEntry),
        K::NameEntry => Some(K::Menu),
        K::Menu => Some(K::Game),
        K::Game => None,
    }
}

#[test]
fn no_engine_box_has_its_title_plate_cut_by_the_screen() {
    use PanelKind as K;
    let mut kind = Some(K::Options);
    while let Some(k) = kind {
        let check: fn(&ToyCtx, u16) = match k {
            K::Options => check_options,
            K::KeyBindings => check_key_bindings,
            K::LayoutPicker => check_layout_picker,
            K::Profiles => check_profiles,
            K::TextBox => check_text_box,
            K::Question => check_question,
            K::NameEntry => check_name_entry,
            K::Menu => check_menu,
            K::Game => check_game_panel,
        };
        for rows in REACHES {
            check(&context(rows), rows);
        }
        kind = after(k);
    }
}

/// Where the parts of Key bindings stand under a tall plate, on a console
/// so narrow that the switch takes two rows and an action two: the panel
/// comes down, its bottom staying put, no further than leaves the switch,
/// the columns' headings and one action on it.
#[test]
fn key_bindings_under_a_tall_plate_places_its_parts_lower() {
    let narrow = ConsoleSpec::text(40, 20);
    // The title's row, and what is under it there: 4 rows down (a reach of
    // 5), and as far as it goes (a reach of 31).
    let cases: [(toy::PanelLookHook, i32); 2] = [(lined::<5>, 5), (lined::<31>, 10)];
    for (hook, top) in cases {
        let c = lined_context(hook);
        let view = KeyBindingsScreen::new(&c, &toy::KEY_ROWS).view(&c);
        let switch = view.switch.as_ref().unwrap();
        let black = c.palette.engine(EngineColor::Background);
        let mut buf = GlyphBuffer::with_spec(narrow, Cell::new(' ', black, black));
        key_bindings::glyph::paint(&c, &view, &mut buf);
        let first = view.rows().next().unwrap();
        assert_eq!(row_of(&buf, &view.title), top, "{}", rows_text(&buf));
        assert_eq!(row_of(&buf, &switch.keyboard), top + 1);
        assert_eq!(row_of(&buf, &switch.controller), top + 2);
        assert_eq!(
            row_of(&buf, &view.columns[0]),
            top + 3,
            "{}",
            rows_text(&buf)
        );
        // The panel's bottom border, and no row of it lower.
        assert_eq!(row_of(&buf, "└"), 16, "{}", rows_text(&buf));
        let label = row_of(&buf, &first.label);
        assert!(
            label > top + 3 && label < 15,
            "{label}\n{}",
            rows_text(&buf)
        );
        if top == 10 {
            // One action is all there is room for.
            assert_eq!(label, top + 4, "{}", rows_text(&buf));
        }
    }
}

/// Where the parts of Profiles stand under a plate taller than the console
/// has room for: the panel stops over the message's rows, and the place
/// line's, and a box in the middle stops over the help line.
#[test]
fn profiles_under_a_tall_plate_stops_over_the_rows_below_it() {
    let c = lined_context(lined::<31>);
    let mut view = ProfilesScreen::new(&c).view(&c);
    let add = view.rows.pop().unwrap();
    view.rows = (0..MAX_PROFILES)
        .map(|i| profiles::RowView {
            kind: RowKind::Profile(ProfileId::FIRST),
            label: format!("Player {i}"),
            current: false,
            focused: i == 0,
            enabled: true,
        })
        .chain([add])
        .collect();
    view.message = Some("Too many.".to_owned());
    // The panel is 14 rows, the help line row 31.
    let paint = |view: &profiles::ProfilesView| {
        let mut buf = blank(&c);
        profiles::glyph::paint(&c, view, &mut buf);
        buf
    };
    let buf = paint(&view);
    assert_eq!(row_of(&buf, &view.title), 15, "{}", rows_text(&buf));
    assert_eq!(row_of(&buf, "└"), 28);
    assert_eq!(row_of(&buf, "Too many."), 30);

    view.place = Some(profiles::PlaceView {
        label: "Saves".to_owned(),
        path: "C:/x".to_owned(),
    });
    let buf = paint(&view);
    assert_eq!(row_of(&buf, &view.title), 13, "{}", rows_text(&buf));
    assert_eq!(row_of(&buf, "Too many."), 28);
    assert_eq!(row_of(&buf, "Saves C:/x"), 29);

    view.actions = Some(ActionsView {
        title: "Mei".to_owned(),
        menu: Menu::new(vec![MenuItem::keyed("profile.action.rename")]).view(),
    });
    let buf = paint(&view);
    // A box of 5 rows, its last over the help line.
    assert_eq!(row_of(&buf, " Mei "), 26, "{}", rows_text(&buf));
    assert_eq!(row_of(&buf, "╚"), 30);
    assert_eq!(row_of(&buf, "choose"), 31);
}
