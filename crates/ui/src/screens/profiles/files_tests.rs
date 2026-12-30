//! The saves as files: export, import, the place line and the folder.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::Cell;
use crate::player_files::{FileRequest, Folder, Offered};
use crate::storage::bundle::read_bundle;
use crate::toy::{Action, Toy, ToyCtx, ctx};

use Action::{Confirm, CursorDown, CursorUp, EndTurn, Info, ZoomMap};

type ProfilesScreen = super::ProfilesScreen<Toy>;
type FrameInput = crate::screen::FrameInput<Action>;

const FOLDER: &str = "C:/Users/odo/Documents/My Games/farm";

/// The toy on a desktop: its saves in a folder, `Player 1` (in use) and
/// `Odo Kai`.
fn desktop() -> ToyCtx {
    let mut c = ctx();
    c.platform = c
        .platform
        .clone()
        .with_storage_place(StoragePlace::Folder(FOLDER.to_owned()));
    c.add_profile("Odo Kai").unwrap_or_else(|e| panic!("{e}"));
    c
}

fn press(s: &mut ProfilesScreen, c: &mut ToyCtx, actions: &[Action]) -> String {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    format!("{:?}", s.update(c, &input))
}

/// The one file offered since the last call.
fn offered(c: &mut ToyCtx) -> Option<(String, String)> {
    let mut requests = c.take_file_requests().into_iter();
    let request = requests.next()?;
    assert_eq!(requests.next(), None);
    match request {
        FileRequest::Offer { name, text } => Some((name, text)),
        other => panic!("{other:?}"),
    }
}

fn import_screen(c: &mut ToyCtx) -> Box<dyn Screen<Toy>> {
    Box::new(ProfilesScreen::new(c))
}

fn everything(c: &ToyCtx) -> ProfilesScreen {
    ProfilesScreen::new(c)
        .exporting("my-game")
        .importing(import_screen)
        .with_place()
}

fn declared(s: &ProfilesScreen) -> Vec<Action> {
    let actions = Screen::actions(s).unwrap_or_default();
    let ours = [Info, EndTurn, ZoomMap];
    actions.into_iter().filter(|a| ours.contains(a)).collect()
}

#[test]
fn the_actions_are_declared_only_when_set_and_where_the_platform_has_files() {
    let c = desktop();
    assert_eq!(declared(&ProfilesScreen::new(&c)), []);
    assert_eq!(declared(&ProfilesScreen::new(&c).exporting("g")), [Info]);
    assert_eq!(
        declared(&ProfilesScreen::new(&c).importing(import_screen)),
        [EndTurn]
    );
    assert_eq!(declared(&ProfilesScreen::new(&c).with_place()), [ZoomMap]);
    assert_eq!(declared(&everything(&c)), [Info, EndTurn, ZoomMap]);
    // The browser has files but no folder; a console has neither.
    let mut web = ctx();
    web.platform = web
        .platform
        .clone()
        .with_storage_place(StoragePlace::Browser {
            prefix: "g/".to_owned(),
        });
    assert_eq!(declared(&everything(&web)), [Info, EndTurn]);
    assert_eq!(everything(&web).view(&web).place, None);
    let none = ctx();
    assert_eq!(declared(&everything(&none)), []);
    assert_eq!(everything(&none).view(&none).place, None);
}

#[test]
fn export_offers_the_focused_profiles_entries_and_no_others() {
    let mut c = desktop();
    let odo = c.profiles().all()[1].id;
    for (key, value) in [("p1-garden", "mine"), ("p2-garden", "theirs")] {
        c.storage
            .computer_mut()
            .write(key, value)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let mut s = ProfilesScreen::new(&c)
        .exporting("my-game")
        .stamped_by(|_| Made::new("farm 1.0", ContentHash(7)));
    press(&mut s, &mut c, &[CursorDown, Info]);
    let (name, text) = offered(&mut c).unwrap_or_else(|| panic!("a file"));
    assert_eq!(name, format!("my-game-odo-kai-{}.ron", odo.get()));
    let bundle = read_bundle(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        bundle.entries.get("garden").map(String::as_str),
        Some("theirs")
    );
    assert!(
        bundle
            .entries
            .keys()
            .all(|k| !k.starts_with('p') || k == "profiles")
    );
    assert_eq!(bundle.made, Made::new("farm 1.0", ContentHash(7)));
    // The add row has nothing to export.
    press(&mut s, &mut c, &[CursorDown, Info]);
    assert_eq!(offered(&mut c), None);
}

#[test]
fn an_export_with_no_stamp_names_the_prefix() {
    let mut c = desktop();
    let mut s = ProfilesScreen::new(&c).exporting("my-game");
    press(&mut s, &mut c, &[Info]);
    let (_, text) = offered(&mut c).unwrap_or_else(|| panic!("a file"));
    let bundle = read_bundle(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bundle.made, Made::new("my-game", ContentHash::default()));
}

#[test]
fn the_screen_says_where_the_file_went_until_the_cursor_moves() {
    let mut c = desktop();
    let mut s = everything(&c);
    press(&mut s, &mut c, &[Info]);
    s.heard(&Offered::Written("C:/x/a (2).ron".to_owned()));
    let said = s.view(&c).message.unwrap_or_default();
    assert_eq!(said, "Saved as a (2).ron in the exports folder.");
    // The folder then opened is the one the file is in.
    offered(&mut c);
    press(&mut s, &mut c, &[ZoomMap]);
    assert_eq!(
        c.take_file_requests(),
        [FileRequest::OpenFolder(Folder::Exports)]
    );
    press(&mut s, &mut c, &[CursorDown]);
    assert_eq!(s.view(&c).message, None);
    press(&mut s, &mut c, &[ZoomMap]);
    assert_eq!(
        c.take_file_requests(),
        [FileRequest::OpenFolder(Folder::Storage)]
    );
    press(&mut s, &mut c, &[CursorUp, Info]);
    let (name, _) = offered(&mut c).unwrap_or_else(|| panic!("a file"));
    s.heard(&Offered::Downloaded);
    assert_eq!(s.view(&c).message, Some(format!("Downloaded {name}.")));
    s.heard(&Offered::Failed("late".to_owned()));
    assert_eq!(s.exported(), Some(&Exported::Downloaded(name)));
    press(&mut s, &mut c, &[Info]);
    s.heard(&Offered::Failed("no".to_owned()));
    assert_eq!(
        s.view(&c).message.as_deref(),
        Some("The file couldn't be saved.")
    );
}

#[test]
fn a_click_on_another_row_forgets_where_the_last_export_went() {
    let mut c = desktop();
    let mut s = everything(&c);
    let spec = ConsoleSpec::text(100, 32);
    let black = c.palette.engine(EngineColor::Background);
    let click = |s: &mut ProfilesScreen, c: &mut ToyCtx, y: i32| {
        let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
        s.draw(c, &mut buf);
        let (cw, ch) = spec.cell_px();
        let at = (40 * cw + cw / 2, y * ch + ch / 2);
        let mut pointer = PointerInput::at(at.0, at.1);
        pointer.released = true;
        pointer.clicked = buf.hit_at(at.0, at.1);
        assert!(pointer.clicked.is_some(), "a row at {y}");
        let input = FrameInput::new(vec![], 0.0, vec![]).with_pointer(Some(pointer));
        s.update(c, &input);
    };
    press(&mut s, &mut c, &[Info]);
    s.heard(&Offered::Downloaded);
    // The focused row (row 7): the cursor hasn't moved. Its menu opens.
    click(&mut s, &mut c, 7);
    assert!(s.exported().is_some());
    press(&mut s, &mut c, &[Action::Cancel]);
    click(&mut s, &mut c, 8);
    assert_eq!(s.exported(), None);
}

#[test]
fn a_deleted_profile_takes_its_export_notice_with_it() {
    let mut c = desktop();
    let mut s = everything(&c);
    press(&mut s, &mut c, &[CursorDown, Info]);
    s.heard(&Offered::Downloaded);
    assert!(s.exported().is_some());
    // Odo's menu, down to Delete, and Yes.
    press(&mut s, &mut c, &[Confirm]);
    press(&mut s, &mut c, &[CursorDown, CursorDown, Confirm]);
    press(&mut s, &mut c, &[Action::CursorLeft, Confirm]);
    assert_eq!(c.profiles().all().len(), 1);
    assert_eq!(s.exported(), None);
}

#[test]
fn import_opens_the_games_screen_from_a_profile_and_the_add_row() {
    let mut c = desktop();
    let mut s = everything(&c);
    assert!(press(&mut s, &mut c, &[EndTurn]).starts_with("Push"));
    assert!(press(&mut s, &mut c, &[CursorUp, EndTurn]).starts_with("Push"));
    assert_eq!(s.focused(&c), RowKind::Add);
}

#[test]
fn the_folder_is_opened_only_where_one_is_shown() {
    let mut c = desktop();
    let mut s = ProfilesScreen::new(&c).exporting("g");
    press(&mut s, &mut c, &[ZoomMap]);
    assert_eq!(c.take_file_requests(), []);
}

#[test]
fn the_actions_do_nothing_while_a_menu_is_open() {
    let mut c = desktop();
    let mut s = everything(&c);
    press(&mut s, &mut c, &[Confirm]);
    let plain = ProfilesScreen::new(&c);
    assert_eq!(press(&mut s, &mut c, &[Info, EndTurn, ZoomMap]), "None");
    assert_eq!(c.take_file_requests(), []);
    assert_eq!(s.help(&c).plain(), {
        let mut plain = plain;
        press(&mut plain, &mut c, &[Confirm]);
        plain.help(&c).plain()
    });
}

#[test]
fn the_help_line_names_what_does_something_on_the_row() {
    let mut c = desktop();
    let mut s = everything(&c);
    assert_eq!(
        s.help(&c).plain(),
        "arrows move · f choose · d back · e export · Space import · q folder"
    );
    press(&mut s, &mut c, &[CursorUp]);
    assert_eq!(
        s.help(&c).plain(),
        "arrows move · f add · d back · Space import · q folder"
    );
}

/// `s` painted on a 100 × 32 console.
fn painted(s: &ProfilesScreen, c: &ToyCtx) -> String {
    let black = c.palette.engine(EngineColor::Background);
    let spec = ConsoleSpec::text(100, 32);
    let mut buf = GlyphBuffer::with_spec(spec, Cell::new(' ', black, black));
    s.draw(c, &mut buf);
    buf.to_snapshot(&c.palette)
}

#[test]
fn place_line_snapshot() {
    let mut c = desktop();
    let mut s = everything(&c);
    press(&mut s, &mut c, &[Info]);
    s.heard(&Offered::Written(format!("{FOLDER}/exports/x.ron")));
    let view = s.view(&c);
    assert_eq!(view.place, Some(PlaceView::new("Saves:", FOLDER)));
    insta::assert_snapshot!(painted(&s, &c));
}

#[test]
fn a_system_hook_reaches_the_screen_to_tell_it_where_the_file_went() {
    let mut c = desktop();
    let mut s = everything(&c);
    press(&mut s, &mut c, &[Info]);
    let screen: &mut dyn Screen<Toy> = &mut s;
    let reached = screen
        .as_any_mut()
        .and_then(|any| any.downcast_mut::<ProfilesScreen>());
    let reached = reached.unwrap_or_else(|| panic!("the screen itself"));
    reached.heard(&Offered::Downloaded);
    assert!(matches!(s.exported(), Some(Exported::Downloaded(_))));
}
