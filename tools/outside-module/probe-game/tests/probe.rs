//! The probe game in the Harness: the outside module's hooks, its state
//! read by a screen, its debug entry and the asset its format read.

use probe_game::{Greeter, basic, game};
use shuyi::prelude::Hook;
use shuyi::prelude::test::{FRAME_DT, Harness};
use shuyi::ui::debug::DebugMenuScreen;
use shuyi::ui::text::Label;
use shuyi_cli::basic::BasicTools;
use shuyi_cli::game::GameTools;
use shuyi_probe::{NAME, ProbeState, debug_label};

/// The labels of the debug menu on top.
fn menu_labels(h: &Harness<probe_game::Data>) -> Vec<String> {
    let menu = h
        .screen::<DebugMenuScreen<probe_game::Data>>()
        .expect("the debug menu is on top");
    menu.menu()
        .items()
        .iter()
        .map(|item| match &item.label {
            Label::Text(text) => text.clone(),
            key @ Label::Key { .. } => format!("{key:?}"),
        })
        .collect()
}

#[test]
fn the_game_lists_the_module_with_its_hooks_state_and_debug_entry() {
    let game = game();
    let [probe] = game.modules() else {
        panic!("one module: {:?}", game.modules());
    };
    assert_eq!(probe.name, NAME);
    assert_eq!(probe.hooks, [Hook::BeforeUpdate, Hook::DrawOver]);
    assert_eq!(probe.states, [std::any::type_name::<ProbeState>()]);
    // Its entry names the greeting its file gave it, which it captured.
    assert_eq!(probe.debug_entries, [debug_label("HELLO FROM OUTSIDE")]);
}

#[test]
fn the_asset_is_read_with_the_modules_format_and_its_import_settings() {
    let game = game();
    // `greeting.probe.meta` turns the module's `shout` step on.
    assert_eq!(game.ctx().game.own.greeting, "HELLO FROM OUTSIDE");
    let state = game.ctx().module_state::<ProbeState>().unwrap();
    assert_eq!(state.greeting, "HELLO FROM OUTSIDE");
}

#[test]
fn its_files_bake_with_the_modules_format_and_section() {
    let bake = BasicTools::new(basic())
        .bake(None)
        .unwrap_or_else(|e| panic!("{e}"));
    let baked = bake.bake.bake(&bake.formats, &bake.bundle, None);
    assert!(baked.is_ok(), "{:?}", baked.err());
}

#[test]
fn a_screen_reads_the_state_the_modules_hook_keeps() {
    let mut h = Harness::new(game());
    let before = h.ctx().module_state::<ProbeState>().unwrap().frames;
    for _ in 0..3 {
        h.frame(&[], FRAME_DT);
    }
    let seen = h.screen::<Greeter>().unwrap().seen.clone().unwrap();
    // The hook runs before the screen's update, so the screen reads the
    // count of the frame it is in.
    assert_eq!(seen.frames, before + 3);
    assert_eq!(h.ctx().module_state::<ProbeState>(), Some(&seen));
}

#[test]
fn the_debug_menu_lists_the_modules_entry_which_starts_the_count_over() {
    let mut h = Harness::new(game());
    for _ in 0..5 {
        h.frame(&[], FRAME_DT);
    }
    h.keys("F2");
    let before = h.ctx().module_state::<ProbeState>().unwrap().frames;
    assert_eq!(
        h.screens(),
        ["greeter", DebugMenuScreen::<probe_game::Data>::NAME]
    );
    let labels = menu_labels(&h);
    assert_eq!(
        labels.first().map(String::as_str),
        Some("Probe: count again (HELLO FROM OUTSIDE)"),
        "{labels:?}"
    );
    // Its entry is the first: Enter chooses it, and the count starts over.
    h.keys("Enter");
    let state = h.ctx().module_state::<ProbeState>().unwrap();
    assert_eq!(state.counted_again, 1);
    assert!(state.frames < before, "{} of {before}", state.frames);
    h.keys("Backspace");
    assert_eq!(h.screens(), ["greeter"]);
    h.keys("x");
    assert!(h.quit_requested());
    // The hook kept counting under the menu.
    assert!(h.ctx().module_state::<ProbeState>().unwrap().frames > 0);
}
