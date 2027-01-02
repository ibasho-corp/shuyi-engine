//! The pointer on the engine's other screens in the toy, through the
//! Harness (tickets 2409 and 2418): the options rows, the question asked
//! on leaving them, the layout picker, the Key bindings table and the
//! profiles screen, each clicked against the keys that do the same.

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::{ConsoleSpec, WidgetKey, grid_item};
use shuyi_ui::screens::BACK_WIDGET;
use shuyi_ui::screens::key_bindings::{
    CHOICES_WIDGET, KeyBindingsScreen, RESTORE_WIDGET, Side, SlotView,
};
use shuyi_ui::screens::options::{
    BOX_WIDGET, BoxMark, LEAVE_WIDGET, OptionsScreen, QUESTION_WIDGET, VOLUME_STEP,
};
use shuyi_ui::screens::profiles::ProfilesScreen;
use shuyi_ui::settings::SETTINGS_KEY;
use shuyi_ui::storage::Storage;
use shuyi_ui::toy::{self, Action, LEFT_HANDED, Toy};

/// The toy game at its lobby, the right-handed layout chosen.
fn lobby() -> Harness<Toy> {
    Harness::new(toy::lobby())
}

/// The centre pixel of the part in the frame of the hit area of
/// `widget`'s `item` in the frame shown, the last recorded (the one on
/// top): a box wider than the toy's small console runs off its sides.
fn centre_of(h: &Harness<Toy>, widget: WidgetKey, item: u32) -> (i32, i32) {
    let buffer = h.game().buffer();
    (buffer.hit_center(widget, item))
        .unwrap_or_else(|| panic!("no hit {widget:?} {item}: {:?}", buffer.hits()))
}

/// Clicks the centre of `widget`'s `item`.
fn click(h: &mut Harness<Toy>, widget: WidgetKey, item: u32) {
    let (x, y) = centre_of(h, widget, item);
    h.click(x, y);
}

/// Moves the pointer over the centre of `widget`'s `item`.
fn point(h: &mut Harness<Toy>, widget: WidgetKey, item: u32) {
    let (x, y) = centre_of(h, widget, item);
    h.point(x, y);
}

fn options(h: &Harness<Toy>) -> &OptionsScreen<Toy> {
    h.screen::<OptionsScreen<Toy>>()
        .unwrap_or_else(|| panic!("no options: {:?}", h.screens()))
}

/// The place of the row `key` among the options shown.
fn row_of(h: &Harness<Toy>, key: &str) -> usize {
    let view = options(h).view(h.ctx());
    view.rows
        .iter()
        .position(|r| r.key == key)
        .unwrap_or_else(|| panic!("no row {key}"))
}

/// The item of `part` of the options row `key`: the row, its `◄` or its
/// `►`.
fn option(h: &Harness<Toy>, key: &str, part: usize) -> u32 {
    grid_item(row_of(h, key), part)
}

/// The pixel a player aims at on `part` of the options row `key`: an
/// arrow's centre, and for the row itself its label. On the toy's small
/// console the focused value's `◄` is over the row's centre.
fn option_at(h: &Harness<Toy>, key: &str, part: usize) -> (i32, i32) {
    let buffer = h.game().buffer();
    let item = option(h, key, part);
    let (x, y) = centre_of(h, WidgetKey::default(), item);
    let rows = buffer.hits().iter().filter(|hit| hit.item == item);
    let left = rows.map(|hit| hit.rect.x).max().unwrap_or(x);
    let label = left + 3 * i32::from(buffer.spec().cell_w);
    (if part == 0 { label } else { x }, y)
}

/// Clicks `part` of the options row `key`.
fn click_option(h: &mut Harness<Toy>, key: &str, part: usize) {
    let (x, y) = option_at(h, key, part);
    h.click(x, y);
}

/// Moves the pointer over `part` of the options row `key`.
fn point_option(h: &mut Harness<Toy>, key: &str, part: usize) {
    let (x, y) = option_at(h, key, part);
    h.point(x, y);
}

/// The lobby's Options row clicked: the options screen.
fn options_clicked() -> Harness<Toy> {
    let mut h = lobby();
    h.click_text("Options");
    assert_eq!(h.screens(), ["lobby", "options"]);
    h
}

/// The options screen opened by keys, the focus moved to `key` by keys.
fn options_by_keys_on(key: &str) -> Harness<Toy> {
    let mut h = lobby();
    h.keys("f");
    for _ in 0..30 {
        if options(&h).focus(h.ctx()) == key {
            return h;
        }
        h.keys("Down");
    }
    panic!("no row {key}");
}

const THEME: &str = "options.row.theme";
const MUSIC: &str = "options.row.music_volume";
const LAYOUT: &str = "options.row.layout";

#[test]
fn a_click_on_the_colors_row_changes_it_as_enter_does() {
    let mut keys = options_by_keys_on(THEME);
    keys.clear_audio().keys("f");
    let mut clicked = options_clicked();
    point_option(&mut clicked, THEME, 0);
    assert_eq!(options(&clicked).focus(clicked.ctx()), THEME, "hover");
    clicked.clear_audio();
    click_option(&mut clicked, THEME, 0);
    assert_eq!(clicked.ctx().settings(), keys.ctx().settings());
    assert_ne!(
        clicked.ctx().settings().theme,
        lobby().ctx().settings().theme
    );
    assert_eq!(clicked.sounds(), keys.sounds());
}

/// A volume's `◄` and a choice's `►`. The options screen's own tests click
/// the volume's `►`.
#[test]
fn the_arrows_round_a_focused_value_step_it_as_left_and_right_do() {
    use shuyi_ui::audio::groups::MUSIC as GROUP;
    let mut h = options_clicked();
    let before = h.ctx().volume(GROUP);
    point_option(&mut h, MUSIC, 0);
    let mut keys = options_by_keys_on(MUSIC);
    keys.clear_audio().keys("Left");
    h.clear_audio();
    click_option(&mut h, MUSIC, 1);
    assert_eq!(h.ctx().volume(GROUP), before - VOLUME_STEP);
    assert_eq!(h.ctx().settings(), keys.ctx().settings());
    assert_eq!(h.sounds(), keys.sounds());
    assert!(options(&h).typing().is_none(), "no volume box");
    // The Colors row's `►`, as Right on it.
    point_option(&mut h, THEME, 0);
    keys.keys("Up Right");
    click_option(&mut h, THEME, 2);
    assert_eq!(h.ctx().settings(), keys.ctx().settings());
}

#[test]
fn leaving_with_a_change_and_clicking_keep_keeps_it() {
    let mut h = options_clicked();
    click_option(&mut h, THEME, 0);
    let theme = h.ctx().settings().theme;
    h.keys("d");
    assert!(options(&h).leaving().is_some());
    // A click beside the question goes back, and never reaches a row.
    h.click(1, 1);
    assert!(options(&h).leaving().is_none());
    assert_eq!(h.ctx().settings().theme, theme);
    assert_eq!(h.screens(), ["lobby", "options"]);
    h.keys("d");
    let keep = shuyi_ui::screens::options::LEAVE_WIDGET;
    point(&mut h, keep, 0);
    h.clear_audio();
    click(&mut h, keep, 0);
    assert_eq!(h.screens(), ["lobby"]);
    assert_eq!(h.sounds(), ["ui_select"]);
    assert!(matches!(h.ctx().storage.read(SETTINGS_KEY), Ok(Some(_))));
    assert_eq!(h.ctx().settings().theme, theme);
}

#[test]
fn a_still_pointer_never_takes_the_options_focus_back_from_the_keys() {
    let mut h = options_clicked();
    point_option(&mut h, THEME, 0);
    h.keys("Down");
    h.wait(0.5);
    assert_eq!(options(&h).focus(h.ctx()), MUSIC);
}

#[test]
fn the_layout_row_then_the_second_panel_picks_the_second_layout() {
    let mut keys = options_by_keys_on(LAYOUT);
    keys.keys("f Down f");
    let mut h = options_clicked();
    click_option(&mut h, LAYOUT, 0);
    assert_eq!(h.screens(), ["lobby", "options", "layout_picker"]);
    // One panel fits the toy's small console: the focused layout's.
    assert!(
        h.game()
            .buffer()
            .hit_center(WidgetKey::default(), 1)
            .is_none()
    );
    h.keys("Down");
    click(&mut h, WidgetKey::default(), 1);
    assert_eq!(h.screens(), ["lobby", "options"]);
    assert_eq!(h.ctx().layout(), Some(LEFT_HANDED));
    assert_eq!(h.ctx().layout(), keys.ctx().layout());
}

fn key_bindings(h: &Harness<Toy>) -> &KeyBindingsScreen<Toy> {
    h.screen::<KeyBindingsScreen<Toy>>()
        .unwrap_or_else(|| panic!("no key bindings: {:?}", h.screens()))
}

/// The lobby's Key bindings row clicked: the Key bindings screen.
fn key_bindings_clicked() -> Harness<Toy> {
    let mut h = lobby();
    h.click_text("Key bindings");
    assert_eq!(h.screens(), ["lobby", "key_bindings"]);
    h
}

#[test]
fn a_click_on_a_second_slot_then_a_key_puts_the_key_there() {
    // By keys: Confirm's row, the fifth; its second slot; Enter, then `g`.
    let mut keys = key_bindings_clicked();
    keys.keys("Down Down Down Down Right f g");
    let mut h = key_bindings_clicked();
    click(&mut h, WidgetKey::default(), grid_item(4, 1));
    assert_eq!(key_bindings(&h).focus(), Some((Action::Confirm, 1)));
    assert!(key_bindings(&h).is_capturing());
    h.keys("g");
    assert!(!key_bindings(&h).is_capturing());
    assert_eq!(key_bindings(&h).bindings(), key_bindings(&keys).bindings());
}

#[test]
fn a_click_on_the_controller_side_of_the_switch_shows_it() {
    let mut h = key_bindings_clicked();
    let rows = key_bindings(&h).view(h.ctx()).rows().count();
    click(&mut h, WidgetKey::default(), grid_item(rows + 1, 1));
    assert_eq!(key_bindings(&h).side(), Side::Controller);
    assert!(key_bindings(&h).is_on_switch());
    click(&mut h, WidgetKey::default(), grid_item(rows + 1, 0));
    assert_eq!(key_bindings(&h).side(), Side::Keyboard);
}

#[test]
fn a_pointer_on_a_row_without_slots_keeps_the_slot_chosen() {
    let mut h = key_bindings_clicked();
    h.keys("Right");
    let (first, _) = key_bindings(&h).focus().expect("the first action");
    let rows = key_bindings(&h).view(h.ctx()).rows().count();
    // Up to the switch and on to Restore defaults, which brings it into
    // view; a click on it, its question answered no, then up to the last
    // action.
    h.keys("Up Up");
    click(&mut h, WidgetKey::default(), grid_item(rows, 0));
    h.keys("Escape");
    assert!(!key_bindings(&h).is_asking_restore());
    h.keys("Up");
    assert_eq!(key_bindings(&h).focus().map(|(_, slot)| slot), Some(1));
    // Over the switch, then down to the first action.
    point(&mut h, WidgetKey::default(), grid_item(rows + 1, 0));
    assert!(key_bindings(&h).is_on_switch());
    h.keys("Down");
    assert_eq!(key_bindings(&h).focus(), Some((first, 1)));
}

/// A Harness started on the profiles screen: `Player 1` (in use), then
/// `names`.
fn profiles(names: &[&str]) -> Harness<Toy> {
    let mut ctx = toy::ctx();
    for name in names {
        ctx.add_profile(name).unwrap_or_else(|e| panic!("{e:?}"));
    }
    let screen = ProfilesScreen::new(&ctx);
    Harness::new(shuyi_ui::Game::new(ctx, Box::new(screen), toy::hooks()))
}

fn profiles_screen(h: &Harness<Toy>) -> &ProfilesScreen<Toy> {
    h.screen::<ProfilesScreen<Toy>>()
        .unwrap_or_else(|| panic!("no profiles: {:?}", h.screens()))
}

#[test]
fn a_profile_deleted_by_clicks_as_by_keys() {
    let mut keys = profiles(&["Mei"]);
    keys.keys("Down f Down Down f Left f");
    assert_eq!(keys.ctx().profiles().all().len(), 1);
    let mut h = profiles(&["Mei"]);
    click(&mut h, WidgetKey::default(), 1);
    let view = profiles_screen(&h).view(h.ctx());
    assert!(view.actions.is_some(), "its actions");
    h.click_text("Delete");
    assert!(profiles_screen(&h).view(h.ctx()).deleting.is_some());
    // The question is wider than the toy's console: Yes is in part off
    // its left side.
    click(&mut h, shuyi_ui::screens::profiles::DELETE_WIDGET, 0);
    assert_eq!(h.ctx().profiles().all(), keys.ctx().profiles().all());
    assert_eq!(h.sounds().last(), keys.sounds().last());
}

#[test]
fn with_a_box_open_a_click_outside_it_closes_it_and_reaches_no_row_under_it() {
    // The most profiles: the last rows are under the box.
    let mut h = profiles(&["Mei", "Odo", "Ana", "Bo", "Cy", "Di", "Ed"]);
    click(&mut h, WidgetKey::default(), 1);
    let open = profiles_screen(&h).view(h.ctx());
    assert!(open.actions.is_some());
    // The middle of Cy's row, the sixth, under the box's bottom border:
    // the box is on top there.
    let (x, y) = centre_of(&h, WidgetKey::default(), 5);
    let under = h.game().buffer().hit_at(x, y);
    assert_ne!(under.map(|hit| hit.widget), Some(WidgetKey::default()));
    h.click(x, y);
    assert_eq!(profiles_screen(&h).view(h.ctx()), open);
    // The corner of the screen, outside every box.
    h.click(1, 1);
    assert!(profiles_screen(&h).view(h.ctx()).actions.is_none());
    assert_eq!(h.screens(), ["profiles"]);
}

#[test]
fn with_the_choices_open_hover_moves_their_focus_and_a_click_takes_a_line() {
    let mut h = key_bindings_clicked();
    h.use_pad(shuyi_ui::input::PadKind::Xbox).pad("DpadDown");
    // After the controller, a slot clicked offers the choices.
    click(&mut h, WidgetKey::default(), grid_item(4, 0));
    assert_eq!(key_bindings(&h).choice(), Some(0));
    let choices = shuyi_ui::screens::key_bindings::CHOICES_WIDGET;
    point(&mut h, choices, 1);
    assert_eq!(key_bindings(&h).choice(), Some(1));
    // Clear empties the slot, as Confirm on it does.
    click(&mut h, choices, 1);
    assert_eq!(key_bindings(&h).choice(), None);
    let view = key_bindings(&h).view(h.ctx());
    let confirm = view
        .row(Action::Confirm)
        .unwrap_or_else(|| panic!("no row"));
    assert_eq!(
        confirm.slots[0],
        shuyi_ui::screens::key_bindings::SlotView::Empty
    );
}

#[test]
fn while_a_slot_waits_for_a_key_a_click_backs_out_and_touches_no_slot() {
    let mut h = key_bindings_clicked();
    let before = key_bindings(&h).bindings().clone();
    // On another slot, then where nothing is hit.
    for corner in [false, true] {
        click(&mut h, WidgetKey::default(), grid_item(4, 1));
        assert!(key_bindings(&h).is_capturing());
        h.clear_audio();
        if corner {
            h.click(1, 1);
        } else {
            click(&mut h, WidgetKey::default(), grid_item(2, 0));
        }
        assert!(!key_bindings(&h).is_capturing());
        assert_eq!(key_bindings(&h).choice(), None);
        assert_eq!(key_bindings(&h).focus(), Some((Action::Confirm, 1)));
        assert_eq!(h.sounds(), ["ui_cancel"]);
    }
    assert_eq!(key_bindings(&h).bindings(), &before);
}

#[test]
fn the_options_are_used_and_left_by_clicks_alone() {
    use shuyi_ui::audio::groups::MUSIC as GROUP;
    // Every row shows: a scrolled list's hidden rows are ticket 4198's.
    let mut ctx = toy::ctx();
    ctx.console = ConsoleSpec::text(100, 32);
    let lobby_screen = Box::new(toy::Lobby::new());
    let mut h = Harness::new(shuyi_ui::Game::new(ctx, lobby_screen, toy::hooks()));
    h.click_text("Options");
    click_option(&mut h, THEME, 0);
    assert_ne!(
        h.ctx().settings().theme,
        lobby().ctx().settings().theme,
        "a value changed"
    );
    // Restore defaults, answered Yes.
    click_option(&mut h, "options.row.restore_defaults", 0);
    assert!(options(&h).asking().is_some());
    click(&mut h, QUESTION_WIDGET, 0);
    assert_eq!(options(&h).asking(), None);
    assert_eq!(options(&h).message(), Some("options.message.restored"));
    // The volume box, stepped once and kept.
    let before = h.ctx().volume(GROUP);
    click_option(&mut h, MUSIC, 0);
    click(&mut h, BOX_WIDGET, BoxMark::Up.item());
    assert_eq!(h.ctx().volume(GROUP), before, "not until it is kept");
    click(&mut h, BOX_WIDGET, BoxMark::Done.item());
    assert_eq!(h.ctx().volume(GROUP), before + 1);
    // Out by the Back mark, keeping it.
    click(&mut h, BACK_WIDGET, 0);
    assert!(options(&h).leaving().is_some());
    click(&mut h, LEAVE_WIDGET, 0);
    assert_eq!(h.screens(), ["lobby"]);
    assert_eq!(h.ctx().volume(GROUP), before + 1);
}

#[test]
fn the_key_bindings_are_used_and_left_by_clicks_alone() {
    // Every row shows: a scrolled list's hidden rows are ticket 4198's.
    let mut ctx = toy::ctx();
    ctx.console = ConsoleSpec::text(100, 32);
    let screen = KeyBindingsScreen::new(&ctx, &toy::KEY_ROWS);
    let mut game = shuyi_ui::Game::new(ctx, Box::new(toy::Lobby::new()), toy::hooks());
    game.push(Box::new(screen));
    let mut h = Harness::new(game);
    let defaults = key_bindings(&h).bindings().clone();
    let confirm = grid_item(4, 0);
    // A filled slot's choices, then Clear.
    click(&mut h, WidgetKey::default(), confirm);
    assert_eq!(key_bindings(&h).choice(), Some(0));
    click(&mut h, CHOICES_WIDGET, 1);
    let view = key_bindings(&h).view(h.ctx());
    let slot = |view: &shuyi_ui::screens::key_bindings::KeyBindingsView<Action>| {
        view.row(Action::Confirm).map(|row| row.slots[0].clone())
    };
    assert_eq!(slot(&view), Some(SlotView::Empty));
    // Another's choices, closed by a click outside them.
    let before = key_bindings(&h).bindings().clone();
    click(&mut h, WidgetKey::default(), grid_item(3, 0));
    assert_eq!(key_bindings(&h).choice(), Some(0));
    h.click(1, 1);
    assert_eq!(key_bindings(&h).choice(), None);
    assert_eq!(key_bindings(&h).bindings(), &before);
    // The empty slot waits for a key; a click backs out.
    click(&mut h, WidgetKey::default(), confirm);
    assert!(key_bindings(&h).is_capturing());
    h.click(1, 1);
    assert!(!key_bindings(&h).is_capturing());
    // The Back mark is refused while an action that needs a key has none.
    click(&mut h, BACK_WIDGET, 0);
    assert_eq!(h.screens(), ["lobby", "key_bindings"]);
    assert!(key_bindings(&h).message().is_some());
    // Restore defaults: No, then Yes.
    let rows = view.rows().count();
    for (answer, restored) in [(1, false), (0, true)] {
        click(&mut h, WidgetKey::default(), grid_item(rows, 0));
        assert!(key_bindings(&h).is_asking_restore());
        click(&mut h, RESTORE_WIDGET, answer);
        assert!(!key_bindings(&h).is_asking_restore());
        assert_eq!(*key_bindings(&h).bindings() == defaults, restored);
    }
    click(&mut h, BACK_WIDGET, 0);
    assert_eq!(h.screens(), ["lobby"]);
}

#[test]
fn the_layout_picker_opened_from_the_options_closes_on_its_back_mark() {
    let mut h = options_clicked();
    let layout = h.ctx().layout();
    click_option(&mut h, LAYOUT, 0);
    h.clear_audio();
    click(&mut h, BACK_WIDGET, 0);
    assert_eq!(h.screens(), ["lobby", "options"]);
    assert_eq!(h.sounds(), ["ui_cancel"]);
    assert_eq!(h.ctx().layout(), layout);
}
