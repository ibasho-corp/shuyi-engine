//! The engine's profiles screen, opened from the title: a profile added
//! by typing its name is the one in use, with options of its own.

use hello_grid::Hello;
use shuyi::prelude::test::Harness;
use shuyi::ui::profiles::ProfileId;
use shuyi::ui::screens::profiles::{ProfilesScreen, RowKind};
use shuyi::ui::settings::TextSpeed;

use crate::title;

fn profiles(h: &Harness<Hello>) -> &ProfilesScreen<Hello> {
    h.screen::<ProfilesScreen<Hello>>()
        .unwrap_or_else(|| panic!("no profiles: {:?}", h.screens()))
}

fn names(h: &Harness<Hello>) -> Vec<String> {
    let all = h.ctx().profiles().all().iter();
    all.map(|p| p.name.clone()).collect()
}

#[test]
fn the_title_opens_the_profiles_screen_on_the_one_in_use() {
    let mut h = title(0);
    h.keys("Down Down Enter");
    assert_eq!(h.screens(), ["title", "profiles"]);
    let screen = profiles(&h);
    assert_eq!(screen.focused(h.ctx()), RowKind::Profile(ProfileId::FIRST));
    let snapshot = h.snapshot();
    for text in ["Profiles", "Player 1", "in use", "Add a profile"] {
        assert!(snapshot.contains(text), "{text}: {snapshot}");
    }
    h.keys("Backspace");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn a_profile_added_by_typing_is_in_use_with_its_own_options() {
    let mut h = title(0);
    // The row that adds one, then type a name.
    h.keys("Down Down Enter Down Enter");
    assert!(h.snapshot().contains("Profile name"), "{}", h.snapshot());
    h.type_text("Kai");
    assert_eq!(profiles(&h).typed(), Some("Kai"));
    h.keys("Enter");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(names(&h), ["Player 1", "Kai"]);
    let kai = h.ctx().profiles().current();
    assert_ne!(kai, ProfileId::FIRST);
    // Kai's text speed, kept on leaving the options, is Kai's alone.
    h.keys("Up Enter Right Backspace Left Left Enter");
    assert_eq!(h.ctx().settings().text_speed, TextSpeed::Fast);
    assert_eq!(h.screens(), ["title"]);
    h.keys("Down Enter Up Enter Enter");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(h.ctx().profiles().current(), ProfileId::FIRST);
    assert_eq!(h.ctx().settings().text_speed, TextSpeed::Normal);
}

/// The cell of the frame's text caret, and its glyph and the one before.
fn caret(h: &Harness<Hello>) -> Option<(char, char)> {
    let buffer = h.game().buffer();
    let (x, y) = buffer.text_caret()?;
    let glyph = |x| buffer.get(x, y).map_or(' ', |cell| cell.glyph);
    Some((glyph(x - 1), glyph(x)))
}

/// Ticket 2346: the typing box says it takes typed text (where a platform
/// turns its IME on) and where the caret is; the title and the grid don't.
#[test]
fn the_typing_box_takes_text_and_shows_where_the_grid_and_the_title_dont() {
    let mut h = title(0);
    h.steps(1);
    assert!(!h.typing(), "the title takes no text");
    h.keys("Down Down Enter Down Enter");
    assert!(h.typing(), "from the frame that opens it");
    h.type_text("Kai");
    assert!(h.typing());
    assert_eq!(caret(&h), Some(('i', '_')), "the cell after the name");
    h.keys("Enter");
    h.steps(1);
    assert_eq!(h.screens(), ["title"]);
    assert!(!h.typing(), "done: it takes no more");
    assert_eq!(caret(&h), None);
    // The grid a controller opens spells with the cursor: no typed text.
    h.keys("Enter");
    assert_eq!(h.screens(), ["title", "profiles"]);
    h.pad("DpadDown South");
    let view = profiles(&h).view(h.ctx());
    assert!(view.grid.is_some(), "{}", h.snapshot());
    h.steps(1);
    assert!(!h.typing(), "the grid takes no typed text");
}

/// Ticket 2346: an accented name is typed as it is; a letter the game's
/// font doesn't draw is refused.
#[test]
fn a_profile_named_zoe_is_added_by_typing_and_kana_the_font_lacks_are_refused() {
    let mut h = title(0);
    let drawn = h.ctx().game.font.drawn().collect();
    h.ctx_mut().font_chars = Some(drawn);
    h.keys("Down Down Enter Down Enter");
    h.type_text("ゆき");
    assert_eq!(profiles(&h).typed(), Some(""), "the atlas has no kana");
    h.type_text("Zoë");
    assert_eq!(profiles(&h).typed(), Some("Zoë"));
    h.keys("Enter");
    assert_eq!(names(&h), ["Player 1", "Zoë"]);
}

/// Ticket 3232: real keys move the caret, select and delete in the name
/// box, and the letters bound to actions are letters there.
#[test]
fn a_name_is_edited_in_its_middle_and_typed_over() {
    let mut h = title(0);
    h.keys("Down Down Enter Down Enter");
    h.type_text("Jon");
    h.keys("Left");
    h.type_text("h");
    assert_eq!(profiles(&h).typed(), Some("John"));
    assert_eq!(caret(&h), Some(('h', 'n')), "on the letter it is before");
    h.keys("Home Delete End");
    h.type_text("x");
    assert_eq!(profiles(&h).typed(), Some("ohnx"));
    h.keys("Shift+Home");
    h.type_text("Kai");
    h.keys("Enter");
    assert_eq!(names(&h), ["Player 1", "Kai"]);
}
