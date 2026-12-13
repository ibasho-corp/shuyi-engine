//! The mouse's other buttons and the modifiers held on a click, through
//! the Harness (ticket 2415, ADR-0213): a right click acts as the action a
//! keymap binds `MouseRight` to, the key bindings screen names it and
//! takes it, a click keeps the actions held as it went down, and neither a
//! mouse button nor a modifier alone opens the first-key screen.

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
fn bind(h: &mut Harness<Toy>, action: Action, chord: &str) {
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

#[test]
fn a_bare_modifier_never_goes_in_a_slot_but_shifts_the_key_after_it() {
    let mut h = lobby();
    h.click_text("Key bindings");
    h.keys("f");
    h.frame(
        &[shuyi_ui::RawInputEvent::Down(Chord::plain(Key::Shift))],
        0.016,
    );
    assert!(
        !slot_names(&h).contains(&"Shift".to_owned()),
        "still capturing"
    );
    h.keys("Shift+z");
    let names = slot_names(&h);
    assert!(names.iter().any(|n| n == "Shift+z"), "{names:?}");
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
fn a_mouse_button_or_a_modifier_alone_never_opens_the_first_key_screen() {
    let mut h = first_launch();
    h.right_click(4, 4).keys("Shift Ctrl Alt MouseMiddle");
    assert_eq!(h.screens(), ["home"]);
    h.keys("f");
    assert_eq!(h.screens(), ["home", "picker"]);
}
