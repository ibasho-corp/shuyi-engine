//! The mouse's other buttons and the modifiers held on a click, through
//! the Harness (ticket 2415, ADR-0213): a right click acts as the action a
//! keymap binds `MouseRight` to, the key bindings screen names it and
//! takes it, and takes a bare Shift let go alone (ticket 2420), a click
//! keeps the actions held as it went down, and neither a mouse button nor
//! a modifier alone opens the first-key screen.

use shuyi_platform::SystemEvent;
use shuyi_platform::harness::Harness;
use shuyi_ui::input::{Chord, Key};
use shuyi_ui::screens::key_bindings::{KeyBindingsScreen, SlotView};
use shuyi_ui::toy::{self, Action, Toy};

use super::{first_launch, recorder};

/// The toy game at its lobby, the right-handed layout chosen.
fn lobby() -> Harness<Toy> {
    Harness::new(toy::lobby())
}

/// Binds `chord` to `action` in the layout in use, in its last slot.
pub fn bind(h: &mut Harness<Toy>, action: Action, chord: &str) {
    let ctx = h.ctx_mut();
    let Some(layout) = ctx.layout() else {
        panic!("no layout is chosen");
    };
    let mut bindings = ctx.layout_bindings(layout);
    let chord = Chord::parse(chord).unwrap_or_else(|e| panic!("{e}"));
    if let Err(e) = bindings.bind(action, 2, chord) {
        panic!("binding {chord}: {e:?}");
    }
    if let Err(e) = ctx.set_layout_bindings(layout, bindings) {
        panic!("saving key bindings: {e}");
    }
}

/// The names in the slots of the key bindings screen on top, by row.
fn slot_names(h: &Harness<Toy>) -> Vec<String> {
    let Some(screen) = h.screen::<KeyBindingsScreen<Toy>>() else {
        panic!("the key bindings screen isn't on top");
    };
    let view = screen.view(h.ctx());
    view.rows()
        .flat_map(|row| &row.slots)
        .filter_map(|slot| match slot {
            SlotView::Bound(name) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_right_click_cancels_when_the_keymap_binds_cancel_to_it() {
    let mut unbound = lobby();
    unbound.click_text("Key bindings").right_click(4, 4);
    assert_eq!(unbound.screens(), ["lobby", "key_bindings"], "unbound");

    let mut h = lobby();
    bind(&mut h, Action::Cancel, "MouseRight");
    h.click_text("Key bindings");
    assert_eq!(h.screens(), ["lobby", "key_bindings"]);
    h.right_click(4, 4);
    assert_eq!(h.screens(), ["lobby"]);
}

#[test]
fn the_key_bindings_screen_names_the_right_button_as_the_keymap_does() {
    let mut h = lobby();
    bind(&mut h, Action::Cancel, "MouseRight");
    h.click_text("Key bindings");
    let names = slot_names(&h);
    assert!(names.iter().any(|n| n == "MouseRight"), "{names:?}");
    assert_eq!(Key::MouseRight.name(), "MouseRight");
}

#[test]
fn the_key_bindings_screen_takes_a_right_click_into_a_slot() {
    let mut h = lobby();
    h.click_text("Key bindings");
    assert!(!slot_names(&h).contains(&"MouseRight".to_owned()));
    // Confirm on the focused slot captures, and the right click goes in
    // it: the pointer's move is ignored while capturing.
    h.keys("f").right_click(4, 4);
    assert_eq!(h.screens(), ["lobby", "key_bindings"]);
    let names = slot_names(&h);
    assert!(names.iter().any(|n| n == "MouseRight"), "{names:?}");
}

/// Shift goes down on the key bindings screen, capturing.
fn shift_down(h: &mut Harness<Toy>) {
    h.frame(
        &[shuyi_ui::RawInputEvent::Down(Chord::plain(Key::Shift))],
        0.016,
    );
}

/// Shift is let go.
fn shift_up(h: &mut Harness<Toy>) {
    h.frame(&[shuyi_ui::RawInputEvent::Up(Key::Shift)], 0.016);
}

#[test]
fn a_bare_shift_goes_in_a_slot_when_let_go_alone() {
    let mut h = lobby();
    h.click_text("Key bindings");
    assert!(!slot_names(&h).contains(&"Shift".to_owned()));
    h.keys("f");
    shift_down(&mut h);
    assert!(
        !slot_names(&h).contains(&"Shift".to_owned()),
        "still capturing while it is down"
    );
    shift_up(&mut h);
    let names = slot_names(&h);
    assert!(names.iter().any(|n| n == "Shift"), "{names:?}");
}

#[test]
fn shift_let_go_and_pressed_again_in_one_frame_still_waits_for_its_key() {
    let mut h = lobby();
    h.click_text("Key bindings");
    h.keys("f");
    shift_down(&mut h);
    h.frame(
        &[
            shuyi_ui::RawInputEvent::Up(Key::Shift),
            shuyi_ui::RawInputEvent::Down(Chord::plain(Key::Shift)),
        ],
        0.016,
    );
    assert!(
        !slot_names(&h).contains(&"Shift".to_owned()),
        "Shift is down again"
    );
    h.keys("Shift+z");
    shift_up(&mut h);
    let names = slot_names(&h);
    assert!(names.iter().any(|n| n == "Shift+z"), "{names:?}");
    assert!(!names.iter().any(|n| n == "Shift"), "{names:?}");
}

#[test]
fn shift_let_go_after_the_window_lost_focus_is_not_taken() {
    let mut h = lobby();
    h.click_text("Key bindings");
    h.keys("f");
    shift_down(&mut h);
    // A window without focus hears no release: Shift went up and down
    // again meanwhile, and this release is of a press never heard.
    h.system(SystemEvent::FocusLost)
        .system(SystemEvent::FocusGained);
    shift_up(&mut h);
    assert!(!slot_names(&h).contains(&"Shift".to_owned()));
}

#[test]
fn shift_down_then_a_key_then_shift_up_takes_the_shifted_key() {
    let mut h = lobby();
    h.click_text("Key bindings");
    h.keys("f");
    shift_down(&mut h);
    h.keys("Shift+z");
    shift_up(&mut h);
    let names = slot_names(&h);
    assert!(names.iter().any(|n| n == "Shift+z"), "{names:?}");
    assert!(!names.iter().any(|n| n == "Shift"), "{names:?}");
}

#[test]
fn a_shift_click_holds_the_action_shift_is_bound_to_and_a_plain_click_doesnt() {
    let (mut h, log) = recorder();
    bind(&mut h, Action::Info, "Shift");
    h.click_holding(3, 3, "Shift");
    let pressed = |log: &super::Log| {
        log.borrow()
            .iter()
            .rev()
            .find_map(|seen| seen.pointer.filter(|p| p.pressed))
            .unwrap_or_else(|| panic!("no press"))
    };
    let shifted = pressed(&log);
    assert!(shifted.held.contains(Action::Info));
    assert!(!shifted.held.contains(Action::Confirm));
    h.click(3, 3);
    let plain = pressed(&log);
    assert!(plain.held.is_empty(), "{plain:?}");
}

#[test]
fn a_modifier_let_go_after_the_press_in_the_same_frame_still_counts() {
    use shuyi_ui::RawInputEvent::{Down, PointerDown, PointerMoved, PointerUp, Up};
    let (mut h, log) = recorder();
    bind(&mut h, Action::Info, "Shift");
    let shift = Chord::plain(Key::Shift);
    h.frame(
        &[
            PointerMoved { x: 3, y: 3 },
            Down(shift),
            PointerDown,
            Up(Key::Shift),
        ],
        0.016,
    );
    h.frame(&[PointerUp], 0.016);
    let click = log
        .borrow()
        .iter()
        .rev()
        .find_map(|seen| seen.pointer.filter(|p| p.released))
        .unwrap_or_else(|| panic!("no release"));
    assert!(click.held.contains(Action::Info), "{click:?}");
    // A modifier that goes down after the press in its frame doesn't.
    h.frame(&[PointerDown, Down(shift)], 0.016);
    h.frame(&[Up(Key::Shift), PointerUp], 0.016);
    let late = log
        .borrow()
        .iter()
        .rev()
        .find_map(|seen| seen.pointer.filter(|p| p.released))
        .unwrap_or_else(|| panic!("no release"));
    assert!(late.held.is_empty(), "{late:?}");
}

#[test]
fn a_right_click_moves_the_pointer_to_where_it_clicks() {
    let (mut h, log) = recorder();
    h.right_click(7, 8);
    let at = log
        .borrow()
        .iter()
        .rev()
        .find_map(|seen| seen.pointer.map(|p| p.at));
    assert_eq!(at, Some((7, 8)));
    let chords: Vec<String> = log.borrow().iter().flat_map(|s| s.chords.clone()).collect();
    assert_eq!(chords, ["MouseRight"]);
}

#[test]
fn a_mouse_button_or_a_modifier_alone_never_opens_the_first_key_screen() {
    let mut h = first_launch();
    h.right_click(4, 4).keys("Shift Ctrl Alt MouseMiddle");
    assert_eq!(h.screens(), ["home"]);
    h.keys("f");
    assert_eq!(h.screens(), ["home", "picker"]);
}
