//! The menu on the sample game's actions.

use proptest::prelude::*;
use shuyi_assets::keymap::sample::Action;

use super::*;
use crate::audio::AudioConfig;
use crate::text::Arg;
use crate::toy;
use Action::{Cancel, Confirm, CursorDown, CursorLeft, CursorUp, Info};

/// A menu of items standing for their indexes, enabled as `enabled` says.
fn menu(enabled: &[bool]) -> Menu<usize> {
    Menu::new(
        enabled
            .iter()
            .enumerate()
            .map(|(i, &on)| {
                MenuItem::new(format!("item {i}"))
                    .with_value(i)
                    .with_enabled(on)
            })
            .collect(),
    )
}

/// The sound cues `actions` play on `m`, in order.
fn sounds<T: Clone>(m: &mut Menu<T>, actions: &[Action]) -> Vec<String> {
    let mut audio = AudioQueue::<()>::new(CUES);
    for &a in actions {
        m.handle_with_sound(a, &mut audio);
    }
    audio
        .take()
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

/// Menu sounds that aren't the default ones.
const CUES: AudioConfig = AudioConfig {
    move_cue: "tick",
    select_cue: "ding",
    cancel_cue: "dong",
    denied_cue: "buzz",
    cursor_cue: "step",
};

#[test]
fn move_select_and_cancel_sound() {
    let mut m = menu(&[true, true, true]);
    assert_eq!(sounds(&mut m, &[CursorDown]), ["tick"]);
    assert_eq!(sounds(&mut m, &[CursorUp, CursorUp]), ["tick"; 2]);
    assert_eq!(m.focus(), 2, "wrapped");
    assert_eq!(sounds(&mut m, &[Confirm]), ["ding"]);
    assert_eq!(sounds(&mut m, &[Cancel]), ["dong"]);
    assert_eq!(sounds(&mut m, &[CursorLeft, Info]), Vec::<String>::new());
}

#[test]
fn handle_with_sound_reports_the_same_events() {
    let mut m = menu(&[true, true]);
    let mut audio = AudioQueue::<()>::default();
    assert_eq!(m.handle_with_sound(CursorDown, &mut audio), None);
    assert_eq!(
        m.handle_with_sound(Confirm, &mut audio),
        Some(MenuEvent::Chosen(1))
    );
    assert_eq!(
        m.handle_with_sound(Cancel, &mut audio),
        Some(MenuEvent::Cancelled)
    );
}

#[test]
fn a_disabled_item_is_denied() {
    // Nothing is enabled, so a disabled item is focused.
    let mut m = menu(&[false, false]);
    assert_eq!(sounds(&mut m, &[Confirm]), ["buzz"]);
    // An empty menu has nothing to deny.
    let found = sounds(&mut Menu::<()>::new(vec![]), &[Confirm]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn doing_nothing_is_silent() {
    let mut m = menu(&[false, false]);
    let found = sounds(&mut m, &[CursorDown, CursorUp]);
    assert!(found.is_empty(), "{found:?}");
    // A single enabled item: the focus has nowhere to go.
    let mut m = menu(&[false, true, false]);
    assert_eq!(
        sounds(&mut m, &[CursorDown, CursorUp]),
        Vec::<String>::new()
    );
    assert_eq!(sounds(&mut m, &[Confirm]), ["ding"]);
}

#[test]
fn without_cancel_ignores_cancel() {
    let mut m = menu(&[true, true]).without_cancel();
    assert_eq!(m.handle(Cancel), None);
    assert_eq!(sounds(&mut m, &[Cancel]), Vec::<String>::new());
    assert_eq!(m.handle(Confirm), Some(MenuEvent::Chosen(0)));
}

fn focus_after<T: Clone>(m: &mut Menu<T>, actions: &[Action]) -> usize {
    for &a in actions {
        m.handle(a);
    }
    m.focus()
}

#[test]
fn down_and_up_wrap() {
    let mut m = menu(&[true, true, true]);
    assert_eq!(m.focus(), 0);
    assert_eq!(focus_after(&mut m, &[CursorDown]), 1);
    assert_eq!(focus_after(&mut m, &[CursorDown]), 2);
    assert_eq!(focus_after(&mut m, &[CursorDown]), 0);
    assert_eq!(focus_after(&mut m, &[CursorUp]), 2);
    assert_eq!(focus_after(&mut m, &[CursorUp]), 1);
}

#[test]
fn disabled_items_are_skipped() {
    let mut m = menu(&[false, true, false, true, false]);
    assert_eq!(m.focus(), 1, "starts on the first enabled item");
    assert_eq!(focus_after(&mut m, &[CursorDown]), 3);
    assert_eq!(focus_after(&mut m, &[CursorDown]), 1);
    assert_eq!(focus_after(&mut m, &[CursorUp]), 3);
    assert_eq!(focus_after(&mut m, &[CursorUp]), 1);
}

#[test]
fn focused_moves_to_an_enabled_item_only() {
    let m = menu(&[true, false, true]);
    assert_eq!(m.clone().focused(2).focus(), 2);
    assert_eq!(m.clone().focused(1).focus(), 0, "disabled");
    assert_eq!(m.focused(9).focus(), 0, "no such item");
}

#[test]
fn a_single_enabled_item_keeps_focus() {
    let mut m = menu(&[false, true, false]);
    assert_eq!(focus_after(&mut m, &[CursorDown, CursorUp, CursorDown]), 1);
}

#[test]
fn nothing_enabled_nothing_chosen() {
    let mut m = menu(&[false, false]);
    assert_eq!(m.focus(), 0);
    assert_eq!(m.handle(CursorDown), None);
    assert_eq!(m.focus(), 0);
    assert_eq!(m.handle(Confirm), None);
    assert_eq!(m.handle(Cancel), Some(MenuEvent::Cancelled));
}

#[test]
fn empty_menu_is_harmless() {
    let mut m = Menu::<()>::new(vec![]);
    for &a in <Action as ActionSet>::ALL {
        m.handle(a);
    }
    assert_eq!(m.handle(Confirm), None);
    assert_eq!(glyph::size(&toy::ctx(), &m.view()), (4, 2));
}

#[test]
fn a_browsing_menu_stops_on_disabled_items_but_never_chooses_them() {
    let mut m = menu(&[true, false, true]).browsing_disabled();
    assert_eq!(m.focus(), 0);
    m.handle(CursorDown);
    assert_eq!(m.focus(), 1, "stops on the disabled item");
    assert_eq!(m.handle(Confirm), None);
    let mut audio = AudioQueue::<()>::new(CUES);
    m.handle_with_sound(Confirm, &mut audio);
    assert_eq!(audio.take()[0].cue(), Some("buzz"), "the denied sound");
    m.handle(CursorDown);
    assert_eq!(m.focus(), 2);
    m.handle(CursorUp);
    assert_eq!(m.focus(), 1);
    // Focusing it by index works too; a plain menu refuses it.
    assert_eq!(
        menu(&[true, false]).browsing_disabled().focused(1).focus(),
        1
    );
    assert_eq!(menu(&[true, false]).focused(1).focus(), 0);
    // It still opens on the first enabled item.
    assert_eq!(menu(&[false, true]).browsing_disabled().focus(), 1);
}

#[test]
fn a_note_goes_to_the_view() {
    let m = Menu::new(vec![
        MenuItem::new("a").with_note("does a"),
        MenuItem::new("b"),
    ]);
    let view = m.view();
    assert_eq!(view.items[0].note.as_deref(), Some("does a"));
    assert_eq!(view.items[1].note, None);
}

#[test]
fn events() {
    let mut m = menu(&[true, true]);
    assert_eq!(m.handle(Confirm), Some(MenuEvent::Chosen(0)));
    assert_eq!(m.handle(CursorDown), None);
    assert_eq!(m.handle(Confirm), Some(MenuEvent::Chosen(1)));
    assert_eq!(m.handle(Cancel), Some(MenuEvent::Cancelled));
    assert_eq!(m.handle(CursorLeft), None);
    assert_eq!(m.handle(Info), None);
    assert_eq!(m.focus(), 1, "other actions don't move the focus");
}

#[test]
fn item_constructors() {
    assert_eq!(
        MenuItem::new("a"),
        MenuItem {
            value: (),
            label: Label::Text("a".into()),
            picture: None,
            enabled: true,
            suffix: None,
            note: None,
        }
    );
    assert!(!MenuItem::disabled("b").enabled);
    assert_eq!(
        MenuItem::disabled("b"),
        MenuItem::new("b").with_enabled(false)
    );
    assert_eq!(
        MenuItem::keyed("home.greeting").with_arg("name", 3).label,
        Label::key("home.greeting").with_arg("name", Arg::Int(3))
    );
    let m = Menu::new(vec![MenuItem::new("a"), MenuItem::disabled("bcd")]);
    assert_eq!(m.items()[1].label, Label::from("bcd"));
    assert_eq!(glyph::size(&toy::ctx(), &m.view()), (7, 4));
}

/// What a farming game's seed list stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seed {
    Turnip,
    Melon,
    Pumpkin,
}

/// A seed list whose melons are sold out.
fn seeds() -> Menu<Seed> {
    Menu::new(vec![
        MenuItem::new("Turnip").with_value(Seed::Turnip),
        MenuItem::new("Melon")
            .with_value(Seed::Melon)
            .with_enabled(false),
        MenuItem::new("Pumpkin").with_value(Seed::Pumpkin),
    ])
}

#[test]
fn confirm_gives_back_the_chosen_items_value() {
    let mut m = seeds();
    assert_eq!(m.handle(Confirm), Some(MenuEvent::Chosen(Seed::Turnip)));
    // The sold-out melon is skipped, and its value never chosen.
    m.handle(CursorDown);
    assert_eq!(m.focus(), 2);
    assert_eq!(m.handle(Confirm), Some(MenuEvent::Chosen(Seed::Pumpkin)));
    let mut m = seeds().browsing_disabled().focused(1);
    assert_eq!(m.value(1), Some(&Seed::Melon));
    assert_eq!(m.handle(Confirm), None);
    assert_eq!(m.value(3), None);
}

#[test]
fn the_view_keeps_a_keyed_label_and_the_skin_words_it() {
    let m = Menu::new(vec![
        MenuItem::keyed("home.greeting").with_arg("name", "Mei"),
        MenuItem::new("home.greeting"),
    ]);
    let view = m.view();
    assert_eq!(
        view.items[0].label,
        Label::key("home.greeting").with_arg("name", "Mei")
    );
    let mut c = toy::ctx();
    // As wide as "Hello, Mei" and "home.greeting", the longer.
    assert_eq!(glyph::size(&c, &view), (17, 4));
    c.lang = shuyi_assets::lang::LangCode::new(toy::DEBUG_LANG).unwrap();
    assert_eq!(c.label(&view.items[0].label), "HELLO, Mei");
}

/// `view` painted with `ctx` on a blank buffer one cell bigger each side.
fn painted(ctx: &toy::ToyCtx, view: &MenuView) -> String {
    use crate::frame::color::EngineColor;
    use crate::frame::glyph_buffer::{Cell, GlyphBuffer};

    let p = &ctx.palette;
    let blank = Cell::new(
        ' ',
        p.engine(EngineColor::Text),
        p.engine(EngineColor::Background),
    );
    let (w, h) = glyph::size(ctx, view);
    let mut buf = GlyphBuffer::new(
        u16::try_from(w + 2).unwrap(),
        u16::try_from(h + 2).unwrap(),
        blank,
    );
    glyph::paint(ctx, view, &mut buf, 1, 1);
    buf.to_snapshot(p)
}

#[test]
fn a_keyed_menu_snapshot_in_two_languages() {
    let m = Menu::new(vec![
        MenuItem::keyed("home.greeting").with_arg("name", "Mei"),
        MenuItem::keyed("keys.arrows"),
        // Stale in the debug language: English there too.
        MenuItem::keyed("menu.title"),
    ]);
    let mut c = toy::ctx();
    c.palette = crate::frame::color::tests::engine_palette();
    insta::assert_snapshot!("keyed_menu_english", painted(&c, &m.view()));
    c.lang = shuyi_assets::lang::LangCode::new(toy::DEBUG_LANG).unwrap();
    insta::assert_snapshot!("keyed_menu_debug_language", painted(&c, &m.view()));
}

#[test]
fn the_view_lists_the_items_and_the_focus() {
    let mut m = Menu::new(vec![
        MenuItem::new("Move"),
        MenuItem::disabled("Attack").with_suffix(" (no foe)", SuffixKind::Warning),
        MenuItem::new("Wait"),
    ]);
    let view = m.view();
    let shown: Vec<_> = view
        .items
        .iter()
        .map(|i| (i.label.clone(), i.enabled, i.focused))
        .collect();
    assert_eq!(
        shown,
        [
            ("Move".into(), true, true),
            ("Attack".into(), false, false),
            ("Wait".into(), true, false)
        ]
    );
    assert_eq!(
        view.items[1].suffix,
        Some((" (no foe)".to_owned(), SuffixKind::Warning))
    );
    assert_eq!(view.items[0].suffix, None);
    assert_eq!(view.focused().map(|i| &i.label), Some(&"Move".into()));
    // The focus follows the menu, and an empty menu has none.
    m.handle(CursorDown);
    assert_eq!(
        m.view().focused().map(|i| i.label.clone()),
        Some("Wait".into())
    );
    assert_eq!(Menu::<()>::new(vec![]).view().focused(), None);
}

/// A menu of `n` enabled items, `item 0` to `item n-1`.
fn long_menu(n: usize) -> Menu<usize> {
    menu(&vec![true; n])
}

#[test]
fn a_menu_that_shows_every_item_has_no_window() {
    let view = long_menu(3).view();
    assert_eq!((view.first_shown, view.shown), (0, 3));
    assert!(!view.more_above() && !view.more_below());
    assert_eq!(view.shown_items().len(), 3);
}

#[test]
fn a_scrolling_menu_shorter_than_its_box_shows_every_item() {
    let view = long_menu(3).showing(6, Scroll::KeepInView).view();
    assert_eq!((view.first_shown, view.shown), (0, 3));
    assert!(!view.more_below());
    // A box of no rows still shows the focus.
    let view = long_menu(3)
        .showing(0, Scroll::KeepInView)
        .focused(2)
        .view();
    assert_eq!((view.first_shown, view.shown), (2, 1));
    assert!(view.shown_items()[0].focused);
}

#[test]
fn a_long_menu_scrolls_to_keep_the_focus_in_its_box() {
    let mut m = long_menu(10).showing(4, Scroll::KeepInView);
    let window = |m: &Menu<usize>| {
        let v = m.view();
        (v.first_shown, v.shown, v.more_above(), v.more_below())
    };
    assert_eq!(window(&m), (0, 4, false, true));
    assert_eq!(focus_after(&mut m, &[CursorDown; 4]), 4);
    assert_eq!(window(&m), (1, 4, true, true), "by one past the edge");
    assert_eq!(focus_after(&mut m, &[CursorUp; 5]), 9, "wrapped");
    assert_eq!(window(&m), (6, 4, true, false));
    let shown: Vec<_> = m
        .view()
        .shown_items()
        .iter()
        .map(|i| i.label.clone())
        .collect();
    let words = ["item 6", "item 7", "item 8", "item 9"].map(Label::from);
    assert_eq!(shown, words);
    // The box is as tall as the rows it shows.
    assert_eq!(glyph::size(&toy::ctx(), &m.view()), (10, 6));
}

#[test]
fn a_centred_menu_keeps_the_focus_in_the_middle() {
    let m = long_menu(20).showing(5, Scroll::Centered).focused(10);
    let v = m.view();
    assert_eq!((v.first_shown, v.shown), (8, 5));
    assert!(v.shown_items()[2].focused);
}

#[test]
fn a_scrolled_menu_snapshot() {
    let m = long_menu(20).showing(6, Scroll::KeepInView).focused(12);
    let view = m.view();
    assert_eq!((view.first_shown, view.shown), (7, 6));
    let mut c = toy::ctx();
    c.palette = crate::frame::color::tests::engine_palette();
    insta::assert_snapshot!(painted(&c, &view));
}

proptest! {
    #[test]
    fn focus_always_lands_on_an_enabled_item(
        enabled in prop::collection::vec(any::<bool>(), 1..8),
        moves in prop::collection::vec(any::<bool>(), 0..20),
    ) {
        let mut m = menu(&enabled);
        for down in moves {
            m.handle(if down { CursorDown } else { CursorUp });
            prop_assert!(m.focus() < enabled.len());
            if enabled.iter().any(|&e| e) {
                prop_assert!(enabled[m.focus()]);
                prop_assert_eq!(m.handle(Confirm), Some(MenuEvent::Chosen(m.focus())));
            }
        }
    }

    #[test]
    fn down_then_up_returns(enabled in prop::collection::vec(any::<bool>(), 1..8)) {
        let mut m = menu(&enabled);
        let start = m.focus();
        m.handle(CursorDown);
        m.handle(CursorUp);
        prop_assert_eq!(m.focus(), start);
    }
}

/// A menu of pictures: a small one, a tall one (two rows), and none; with
/// a suffix, a disabled item and a note.
fn pictured(c: &toy::ToyCtx) -> Menu {
    use shuyi_assets::image::{ImageRect, Picture};
    let picture = |h| Picture {
        image: c.game.images.id(toy::grid::TILES).unwrap(),
        rect: ImageRect {
            x: 0,
            y: 0,
            w: 16,
            h,
        },
    };
    Menu::new(vec![
        MenuItem::new("Pick")
            .with_picture(picture(16))
            .with_suffix("(3)", SuffixKind::Aside),
        MenuItem::disabled("Rod").with_picture(picture(32)),
        MenuItem::new("Leave").with_note("Back out"),
    ])
}

#[test]
fn a_menu_with_pictures_snapshot() {
    let c = toy::ctx();
    let view = pictured(&c).view();
    assert!(view.items[0].picture.is_some() && view.items[2].picture.is_none());
    // Three rows of two, the note and its rule, the border.
    assert_eq!(glyph::size(&c, &view), (15, 10));
    insta::assert_snapshot!(painted(&c, &view));
}

#[test]
fn a_menu_with_pictures_is_clicked_on_either_row_and_scrolls_by_items() {
    use crate::frame::Rgb;
    use crate::frame::glyph_buffer::{Cell, GlyphBuffer};

    let c = toy::ctx();
    let mut menu = pictured(&c).showing(2, Scroll::KeepInView);
    let mut buf = GlyphBuffer::new(20, 12, Cell::new(' ', Rgb::new(1, 1, 1), Rgb::new(0, 0, 0)));
    glyph::paint(&c, &menu.view(), &mut buf, 0, 0);
    // The rows of the second item are the frame's rows 3 and 4.
    let rows: Vec<_> = buf.hits().iter().filter(|h| h.item == 1).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].rect.h, 32);
    assert_eq!(buf.sprites().len(), 2);
    // Fitted into seven rows of a box, the note takes two: two items of
    // two rows fit.
    let frame = glyph::MenuFrame::new().fitting(6);
    assert_eq!(glyph::size_in(&c, &pictured(&c).view(), &frame).1, 8);
    menu.handle(Action::CursorUp);
    assert_eq!(menu.view().first_shown, 1);
}

/// Rows three cells tall: the mark, the label and the suffix are all on the
/// middle one, the second row of each.
#[test]
fn a_row_with_a_tall_picture_writes_on_its_middle_row() {
    use crate::frame::Rgb;
    use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
    use crate::widgets::look::WidgetLook;
    use shuyi_assets::image::{ImageRect, Picture};

    let c = toy::ctx();
    let rect = ImageRect {
        x: 0,
        y: 0,
        w: 16,
        h: 48,
    };
    let picture = Picture {
        image: c.game.images.id(toy::grid::TILES).unwrap(),
        rect,
    };
    let item = |label: &str| {
        MenuItem::disabled(label)
            .with_picture(picture)
            .with_suffix("?", SuffixKind::Aside)
    };
    let menu = Menu::new(vec![item("Axe"), item("Rod")]);
    let blank = Cell::new(' ', Rgb::new(1, 1, 1), Rgb::new(0, 0, 0));
    let mut buf = GlyphBuffer::new(16, 10, blank);
    let frame = glyph::MenuFrame::new();
    let look = WidgetLook::ONE_BIT;
    glyph::paint_in(&c, &menu.view(), &mut buf, (0, 0), &look, &frame);
    let at = |x, y| buf.get(x, y).map(|cell| cell.glyph);
    for (row, first) in [(2, 'A'), (5, 'R')] {
        assert_eq!(at(1, row), Some('×'), "the mark, row {row}");
        assert_eq!(at(5, row), Some(first), "the label, row {row}");
        assert_eq!(at(9, row), Some('?'), "the suffix, row {row}");
    }
}

#[test]
fn a_menu_without_wrap_stops_at_its_ends() {
    // The ends are the first and the last item the focus may stop on.
    let items = vec![
        MenuItem::disabled("Hoe"),
        MenuItem::new("Can"),
        MenuItem::new("Seeds"),
        MenuItem::disabled("Net"),
    ];
    let mut m = Menu::new(items.clone()).without_wrap();
    m.handle(CursorUp);
    assert_eq!(m.focus(), 1);
    m.handle(CursorDown);
    m.handle(CursorDown);
    assert_eq!(m.focus(), 2);
    let mut all = Menu::new(items).browsing_disabled().without_wrap();
    for _ in 0..4 {
        all.handle(CursorDown);
    }
    assert_eq!(all.focus(), 3);
}

/// A scrolled menu with a suffix, a note and a disabled item focused or an
/// enabled one, without its screen's focus.
fn inactive(focus: usize) -> MenuView {
    let mut view = Menu::new(vec![
        MenuItem::new("Hoe"),
        MenuItem::new("Can")
            .with_suffix("(empty)", SuffixKind::Warning)
            .with_note("Waters a row"),
        MenuItem::disabled("Seeds").with_note("None left"),
        MenuItem::new("Net"),
    ])
    .browsing_disabled()
    .showing(3, Scroll::KeepInView)
    .focused(focus)
    .view();
    view.active = false;
    view
}

#[test]
fn an_inactive_menu_snapshot() {
    let mut c = toy::ctx();
    c.palette = crate::frame::color::tests::engine_palette();
    insta::assert_snapshot!(painted(&c, &inactive(1)));
}

#[test]
fn a_menu_looks_the_same_wherever_its_focus_is_while_inactive() {
    let c = toy::ctx();
    let mut active = inactive(1);
    active.active = true;
    assert_eq!(glyph::size(&c, &inactive(1)), glyph::size(&c, &active));
    assert_ne!(painted(&c, &inactive(1)), painted(&c, &active));
    assert_eq!(painted(&c, &inactive(1)), painted(&c, &inactive(2)));
    // The item the focus comes back to is still in the view.
    assert_eq!(inactive(2).focused().map(|i| i.enabled), Some(false));
}
