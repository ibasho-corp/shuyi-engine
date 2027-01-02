//! The preview over the toy game's dialogue screen ([`toy::Talk`]), with
//! files handed in as a layer: what its view lists and plays.

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use core::cell::Cell as Seen;

use shuyi_assets::bundle::Layer;
use shuyi_assets::dialogue::{DialogueLimits, NoDirective, NoTokens, Tokens};
use shuyi_assets::keymap::{Chord, Key};

use super::*;
use crate::dialogue::{Plain, TextBox};
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::Cell;
use crate::game::Game;
use crate::module::Module;
use crate::toy::{self, Action, Toy, ToyCtx};

/// A scene that tests whether the scout is there, and one of narration.
const GATE: &str = "\
@scene gate
@left mentor neutral
@right scout happy
mentor (quietly): Is the road clear?
scout: Not since noon.
@if scout
scout: I'll keep watch.
@else
> Nobody keeps watch.
@endif
mentor: Then we go.
@end
@scene second
> Only narration.
@end
";

/// A file with a problem a check finds, its message carrying a fix.
const LONELY: &str = "@scene lonely\nmentor: Hello?\n@end\n";

/// The text box's limits: wide enough for every line here.
const LIMITS: DialogueLimits = DialogueLimits::new(34, 3).with_max_text(100);

/// The rules: anyone speaks, no tokens.
struct Rules;

impl SceneRules<NoDirective> for Rules {
    fn limits(&self) -> &DialogueLimits {
        &LIMITS
    }

    fn tokens(&self) -> &dyn Tokens {
        &NoTokens
    }
}

/// The toy's preview: its `Talk` plays, with one switch of its own, whose
/// value it notes as its screen is made; its own check finds a problem
/// in more than three scenes.
#[derive(Default)]
struct ToyPreview {
    /// The switch's value when the screen was last made.
    switched: Seen<Option<bool>>,
    /// How many screens it has made.
    plays: Seen<usize>,
}

impl PreviewGame<Toy> for ToyPreview {
    type Directive = NoDirective;
    type Rules = Rules;

    fn rules(&self, _: &ToyCtx) -> Rules {
        Rules
    }

    fn problems(&self, _: &ToyCtx, scenes: &[ParsedScene<NoDirective>]) -> Vec<ContentError> {
        let many = scenes.len() > 3;
        let error = ContentError::new("all", "too many scenes; keep three").at(1, None);
        if many { vec![error] } else { Vec::new() }
    }

    fn switches(&self, _: &ToyCtx) -> Vec<String> {
        vec!["hero named".to_owned()]
    }

    fn play(&self, ctx: &mut ToyCtx, play: &Play<'_, NoDirective>) -> Box<dyn PreviewScreen<Toy>> {
        self.switched.set(Some(play.switch(0)));
        self.plays.set(self.plays.get() + 1);
        let player = play.player(Plain);
        let text = player.current().text.unwrap_or_default();
        let text = TextBox::new(&text, 34, 3, ctx.widths());
        Box::new(toy::Talk { player, text })
    }
}

impl PreviewScreen<Toy> for toy::Talk {
    fn showing(&self) -> Showing {
        Showing::of(&self.player)
    }
}

type Preview = DialoguePreview<Toy, ToyPreview>;

/// The files as a folder's layer.
fn layer(files: &[(&str, &str)]) -> Layer {
    let files: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
        .collect();
    Layer::owned("folder".to_owned(), files).unwrap()
}

/// The toy game with the folder's module over `files`, the module (to
/// tell it of changes), and the preview.
fn preview(files: &[(&str, &str)]) -> (Game<Toy>, DialogueFolder, Layer, Preview) {
    let layer = layer(files);
    let folder = DialogueFolder::new(layer);
    let game = toy::game().with_module(folder.clone()).unwrap();
    let preview = Preview::new(game.ctx(), ToyPreview::default());
    (game, folder, layer, preview)
}

fn press(p: &mut Preview, ctx: &mut ToyCtx, actions: &[Action]) {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    let _ = p.update(ctx, &input);
}

/// Each action in turn, a frame each.
fn presses(p: &mut Preview, ctx: &mut ToyCtx, actions: &[Action]) {
    for &action in actions {
        press(p, ctx, &[action]);
    }
}

/// Types `text` in one frame.
fn typed(p: &mut Preview, ctx: &mut ToyCtx, text: &str) {
    let input = FrameInput::new(vec![], 0.0, vec![]).with_typing(vec![], text.chars().collect());
    let _ = p.update(ctx, &input);
}

/// The text the game's screen shows.
fn shown(p: &Preview) -> String {
    let talk = p
        .playing()
        .and_then(|s| s.as_any()?.downcast_ref::<toy::Talk>());
    let text = talk.and_then(|t| t.player.current().text.map(Cow::into_owned));
    text.unwrap_or_default()
}

/// Reads the page, then goes on to the next text box.
fn read_on(p: &mut Preview, ctx: &mut ToyCtx) {
    presses(p, ctx, &[Action::Confirm, Action::Confirm]);
}

/// Changes `path` in the folder to `text`, and tells the module, as a save
/// on disk does (a layer's bytes change only with `std`).
#[cfg(feature = "std")]
fn save(folder: &mut DialogueFolder, layer: Layer, ctx: &mut ToyCtx, path: &str, text: &str) {
    assert!(layer.replace(path, text.as_bytes().to_vec()));
    Module::<Toy>::reloaded(folder, ctx, &[path.to_owned()]);
}

#[test]
fn the_scenes_are_listed_by_file_in_file_order_a_file_with_problems_marked() {
    let (game, _, _, p) = preview(&[("b/gate.dlg", GATE), ("a.dlg", LONELY)]);
    let view = p.view(game.ctx());
    let rows: Vec<(&str, &str, bool)> = view
        .scenes
        .iter()
        .map(|s| (s.file.as_str(), s.id.as_str(), s.problems))
        .collect();
    assert_eq!(
        rows,
        [
            ("a.dlg", "lonely", true),
            ("b/gate.dlg", "gate", false),
            ("b/gate.dlg", "second", false),
        ]
    );
    assert_eq!(view.tab, Tab::Scenes);
    assert!(view.open);
    assert_eq!(view.tabs, ["Scenes", "Switches", "Lines", "Problems"]);
}

#[test]
fn a_folder_with_no_scenes_says_so() {
    let (game, _, _, p) = preview(&[("notes.txt", "not a scene")]);
    let view = p.view(game.ctx());
    assert_eq!(view.scenes, []);
    assert_eq!(
        view.note.as_deref(),
        Some("No scenes: save a .dlg file in the folder")
    );
}

#[test]
fn confirm_plays_a_scene_in_the_games_screen_from_its_first_text_box() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    let view = p.view(ctx);
    assert!(!view.open);
    let playing = view.playing.unwrap();
    assert_eq!((playing.scene.as_str(), playing.text_box), ("gate", 0));
    assert!(!playing.finished);
    assert_eq!(shown(&p), "Is the road clear?");
    assert!(view.scenes[0].picked);
    // The game's screen reads on with Confirm.
    read_on(&mut p, ctx);
    assert_eq!(shown(&p), "Not since noon.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 1);
}

#[test]
fn the_strip_shows_the_file_the_line_and_its_direction_until_switched_off() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    let strip = p.view(ctx).strip.unwrap();
    assert_eq!((strip.file.as_str(), strip.line), ("gate.dlg", 4));
    assert_eq!(strip.direction.as_deref(), Some("quietly"));
    assert_eq!(strip.help, ctx.text_with(HELP_PLAYING, &[]));
    read_on(&mut p, ctx);
    let strip = p.view(ctx).strip.unwrap();
    assert_eq!((strip.line, strip.direction), (5, None));
    // Off on the Switches tab, its last row.
    presses(&mut p, ctx, &[Action::Cancel, Action::CursorRight]);
    let last = p.view(ctx).switches.len() - 1;
    presses(&mut p, ctx, &vec![Action::CursorDown; last]);
    presses(&mut p, ctx, &[Action::Confirm, Action::Cancel]);
    let view = p.view(ctx);
    assert!(!view.open);
    assert_eq!(view.strip, None);
}

#[test]
fn cancel_shows_the_tabs_over_the_scene_and_cancel_again_goes_back_to_it() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    press(&mut p, ctx, &[Action::Cancel]);
    assert!(p.view(ctx).open);
    // The scene waits where it was.
    assert_eq!(shown(&p), "Not since noon.");
    press(&mut p, ctx, &[Action::Cancel]);
    assert!(!p.view(ctx).open);
    assert_eq!(shown(&p), "Not since noon.");
}

#[test]
fn a_switch_per_character_tested_all_there_at_first_then_the_games_and_the_strips() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    assert_eq!(p.view(ctx).note.as_deref(), None, "the Scenes tab has rows");
    press(&mut p, ctx, &[Action::Confirm]);
    presses(&mut p, ctx, &[Action::Cancel, Action::CursorRight]);
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Switches);
    let rows: Vec<(&str, &str, bool)> = view
        .switches
        .iter()
        .map(|s| (s.name.as_str(), s.value.as_str(), s.on))
        .collect();
    assert_eq!(
        rows,
        [
            ("scout", "Here", true),
            ("hero named", "Off", false),
            ("Strip: file, line, direction", "On", true),
        ]
    );
}

#[test]
fn a_character_switched_off_plays_the_else_part_again_from_the_same_text_box() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    read_on(&mut p, ctx);
    assert_eq!(shown(&p), "I'll keep watch.");
    // The scout goes: the same text box, the third, is now the @else line.
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorRight, Action::Confirm],
    );
    let view = p.view(ctx);
    assert_eq!(view.switch("scout").unwrap().value, "Gone");
    assert_eq!(view.playing.as_ref().unwrap().text_box, 2);
    assert_eq!(shown(&p), "Nobody keeps watch.");
    let lines: Vec<u32> = view.lines.iter().map(|l| l.line).collect();
    assert_eq!(lines, [4, 5, 9, 11]);
    assert_eq!(view.current_line().unwrap().words, "Nobody keeps watch.");
}

#[test]
fn a_switch_of_the_games_reaches_its_screen() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    assert_eq!(p.game().switched.get(), Some(false));
    presses(
        &mut p,
        ctx,
        &[
            Action::Cancel,
            Action::CursorRight,
            Action::CursorDown,
            Action::Confirm,
        ],
    );
    assert_eq!(p.view(ctx).switch("hero named").unwrap().value, "On");
    assert_eq!(p.game().switched.get(), Some(true), "played again");
}

#[test]
fn the_lines_tab_lists_the_text_boxes_and_plays_from_one() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorLeft, Action::CursorLeft],
    );
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Lines);
    let rows: Vec<(u32, Option<&str>, &str)> = view
        .lines
        .iter()
        .map(|l| (l.line, l.speaker.as_deref(), l.words.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            (4, Some("mentor"), "Is the road clear?"),
            (5, Some("scout"), "Not since noon."),
            (7, Some("scout"), "I'll keep watch."),
            (11, Some("mentor"), "Then we go."),
        ]
    );
    assert_eq!(view.go_to.label, "Go to line");
    // The fourth text box: the line box, then three down.
    presses(&mut p, ctx, &[Action::CursorDown; 4]);
    press(&mut p, ctx, &[Action::Confirm]);
    assert_eq!(shown(&p), "Then we go.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 3);
}

#[test]
fn a_typed_line_number_plays_the_text_box_it_falls_in() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorLeft, Action::CursorLeft],
    );
    press(&mut p, ctx, &[Action::Confirm]);
    assert!(p.view(ctx).go_to.typing);
    // Line 8 is the @else: in the text box of line 7.
    typed(&mut p, ctx, "8");
    assert_eq!(p.view(ctx).go_to.digits, "8");
    press(&mut p, ctx, &[Action::Confirm]);
    let view = p.view(ctx);
    assert!(!view.go_to.typing);
    assert!(!view.open);
    assert_eq!(view.playing.unwrap().text_box, 2);
    assert_eq!(shown(&p), "I'll keep watch.");
}

#[test]
fn the_cursor_steps_the_line_box_and_cancel_closes_it() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorLeft, Action::CursorLeft],
    );
    press(&mut p, ctx, &[Action::Confirm]);
    presses(&mut p, ctx, &[Action::CursorUp; 5]);
    press(&mut p, ctx, &[Action::CursorDown]);
    assert_eq!(p.view(ctx).go_to.digits, "4");
    press(&mut p, ctx, &[Action::Cancel]);
    let view = p.view(ctx);
    assert!(!view.go_to.typing);
    assert!(view.open, "the tabs stay");
}

#[test]
fn the_line_box_needs_a_scene() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    presses(
        &mut p,
        ctx,
        &[Action::CursorLeft, Action::CursorLeft, Action::Confirm],
    );
    let view = p.view(ctx);
    assert!(!view.go_to.typing);
    assert_eq!(view.note.as_deref(), Some("Pick a scene first"));
}

/// Reads on until the scene playing is over and the tabs show again.
fn read_to_the_end(p: &mut Preview, ctx: &mut ToyCtx) {
    for _ in 0..20 {
        if p.view(ctx).open {
            return;
        }
        press(p, ctx, &[Action::Confirm]);
    }
    panic!("the scene never ended");
}

#[test]
fn the_scene_over_brings_the_cursor_back_to_it() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    // The first scene, "gate"; during it the cursor moves to "second".
    press(&mut p, ctx, &[Action::Confirm]);
    press(&mut p, ctx, &[Action::Cancel]);
    press(&mut p, ctx, &[Action::CursorDown]);
    assert_eq!((p.view(ctx).tab, p.view(ctx).focus), (Tab::Scenes, 1));
    press(&mut p, ctx, &[Action::Cancel]);
    assert!(!p.view(ctx).open, "back to the scene");
    read_to_the_end(&mut p, ctx);
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Scenes);
    assert_eq!(view.focus, 0, "the cursor back on the scene just played");
}

#[test]
fn the_scene_over_shows_the_scenes_tab_on_it() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    // The second scene of the list, "second".
    press(&mut p, ctx, &[Action::CursorDown]);
    assert_eq!(p.view(ctx).focus, 1);
    press(&mut p, ctx, &[Action::Confirm]);
    assert_eq!(
        p.view(ctx).playing.map(|p| p.scene).as_deref(),
        Some("second")
    );
    read_to_the_end(&mut p, ctx);
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Scenes);
    assert_eq!(view.focus, 1, "the cursor on the scene just played");
    assert!(view.playing.as_ref().unwrap().finished);
    // Confirm plays it again.
    press(&mut p, ctx, &[Action::Confirm]);
    let view = p.view(ctx);
    assert!(!view.open);
    assert_eq!(view.playing.map(|p| p.scene).as_deref(), Some("second"));
    // The Lines tab still says the scene is over.
    read_to_the_end(&mut p, ctx);
    press(&mut p, ctx, &[Action::CursorRight, Action::CursorRight]);
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Lines);
    assert_eq!(view.current_line(), None);
    assert_eq!(
        view.note.as_deref(),
        Some("The scene is over: pick a line to play it again")
    );
}

#[test]
fn the_problems_have_their_file_line_message_and_fix() {
    let (game, _, _, p) = preview(&[("gate.dlg", GATE), ("lonely.dlg", LONELY)]);
    let view = p.view(game.ctx());
    let rows: Vec<(&str, Option<u32>, &str, Option<&str>)> = view
        .problems
        .iter()
        .map(|p| {
            (
                p.file.as_str(),
                p.line,
                p.message.as_str(),
                p.fix.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [(
            "lonely.dlg",
            Some(2),
            "\"mentor\" speaks but is not on screen",
            Some("place them with @left or @right first"),
        )]
    );
}

#[test]
fn the_games_own_checks_are_listed_too() {
    let more = "@scene c\n> C.\n@end\n@scene d\n> D.\n@end\n";
    let (game, _, _, mut p) = preview(&[("gate.dlg", GATE), ("more.dlg", more)]);
    p.tab = Tab::Problems;
    let view = p.view(game.ctx());
    let rows: Vec<(&str, &str, Option<&str>)> = view
        .problems
        .iter()
        .map(|p| (p.file.as_str(), p.message.as_str(), p.fix.as_deref()))
        .collect();
    assert_eq!(rows, [("all", "too many scenes", Some("keep three"))]);
    assert_eq!(view.note, None);
}

#[test]
#[cfg(feature = "std")]
fn a_changed_file_plays_again_from_the_same_text_box() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    let reworded = GATE.replace("Not since noon.", "Not since dawn.");
    save(&mut folder, layer, ctx, "gate.dlg", &reworded);
    press(&mut p, ctx, &[]);
    assert_eq!(shown(&p), "Not since dawn.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 1);
}

#[test]
#[cfg(feature = "std")]
fn a_scene_with_fewer_text_boxes_now_plays_from_its_start() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    for _ in 0..3 {
        read_on(&mut p, ctx);
    }
    let short = "@scene gate\n> Short now.\n@end\n";
    save(&mut folder, layer, ctx, "gate.dlg", short);
    press(&mut p, ctx, &[]);
    assert_eq!(shown(&p), "Short now.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 0);
}

#[test]
#[cfg(feature = "std")]
fn a_broken_file_keeps_its_last_good_scenes_and_lists_its_problems() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    let broken = GATE.replace("@endif\n", "");
    save(&mut folder, layer, ctx, "gate.dlg", &broken);
    press(&mut p, ctx, &[]);
    // The scene goes on as it was.
    assert_eq!(shown(&p), "Not since noon.");
    let view = p.view(ctx);
    assert!(view.scenes.iter().all(|s| s.problems));
    assert_eq!(view.scenes.len(), 2);
    let problem = &view.problems[0];
    assert_eq!(problem.file, "gate.dlg");
    assert!(problem.line.is_some(), "{problem:?}");
    // Mended: no problem left.
    save(&mut folder, layer, ctx, "gate.dlg", GATE);
    press(&mut p, ctx, &[]);
    assert_eq!(p.view(ctx).problems, []);
}

#[test]
#[cfg(feature = "std")]
fn a_change_to_a_file_that_isnt_a_scripts_reads_nothing_again() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE), ("a.ron", "()")]);
    let ctx = game.ctx_mut();
    let before = ctx.module_state::<DialogueFiles>().unwrap().version();
    save(&mut folder, layer, ctx, "a.ron", "(1)");
    assert_eq!(
        ctx.module_state::<DialogueFiles>().unwrap().version(),
        before
    );
    press(&mut p, ctx, &[]);
    assert_eq!(p.view(ctx).scenes.len(), 2);
}

#[test]
#[cfg(feature = "std")]
fn a_scene_taken_out_of_its_file_stops_playing() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    save(
        &mut folder,
        layer,
        ctx,
        "gate.dlg",
        "@scene other\n> O.\n@end\n",
    );
    press(&mut p, ctx, &[]);
    let view = p.view(ctx);
    assert!(view.open);
    assert_eq!(view.playing, None);
    assert!(p.playing().is_none());
}

#[test]
fn it_declares_the_cursor_confirm_cancel_and_the_games_screens_actions() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    let ui = [
        Action::CursorLeft,
        Action::CursorDown,
        Action::CursorUp,
        Action::CursorRight,
        Action::Confirm,
        Action::Cancel,
    ];
    let mut declared = p.actions().unwrap();
    declared.sort();
    let mut expected = ui.to_vec();
    expected.sort();
    assert_eq!(declared, expected);
    press(&mut p, ctx, &[Action::Confirm]);
    let mut declared = p.actions().unwrap();
    declared.sort();
    assert_eq!(
        declared, expected,
        "the toy's Talk reads Confirm and Cancel"
    );
}

#[test]
fn the_skin_paints_the_tabs_and_the_strip() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE), ("lonely.dlg", LONELY)]);
    let ctx = game.ctx_mut();
    let row = |buf: &GlyphBuffer, y: i32| -> String {
        (0..i32::from(buf.width()))
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect::<String>()
            .trim_end()
            .to_owned()
    };
    let colour = |e| ctx.palette.engine(e);
    let blank = Cell::new(
        ' ',
        colour(EngineColor::Text),
        colour(EngineColor::Background),
    );
    let mut buf = GlyphBuffer::new(40, 20, blank);
    p.draw(ctx, &mut buf);
    assert_eq!(row(&buf, 0), "  Scenes   Switches   Lines   Problems");
    assert_eq!(row(&buf, 2), "    gate.dlg: gate");
    assert_eq!(row(&buf, 3), "    gate.dlg: second");
    assert_eq!(row(&buf, 4), "  ! lonely.dlg: lonely");
    assert_eq!(row(&buf, 19).trim(), ctx.text_with(HELP, &[]));
    press(&mut p, ctx, &[Action::Confirm]);
    let mut buf = GlyphBuffer::new(40, 20, blank);
    p.draw(ctx, &mut buf);
    // The help at the right end, the file, line and direction at the left.
    let help = ctx.text_with(HELP_PLAYING, &[]);
    let strip = row(&buf, 0);
    assert!(strip.starts_with(" gate.dlg:4  (quietly) "), "{strip}");
    assert!(strip.ends_with(&format!(" {help}")), "{strip}");
    assert_eq!(strip.chars().count(), 39);
}

/// A scene whose `@if` block adds a text box: three with the scout there,
/// two without.
const WATCH: &str = "\
@scene watch
@left mentor neutral
@right scout happy
mentor: Dusk.
@if scout
scout: I'll keep watch.
@endif
mentor: Then we go.
@end
";

/// Types the text box's fixed `keys` (its delete, done and cancel) in one
/// frame.
fn fixed(p: &mut Preview, ctx: &mut ToyCtx, keys: &[Key]) {
    let chords = keys.iter().map(|&k| Chord::plain(k)).collect();
    let input = FrameInput::new(vec![], 0.0, vec![]).with_typing(chords, vec![]);
    let _ = p.update(ctx, &input);
}

/// From the scene playing, the line box open on the Lines tab.
fn line_box(p: &mut Preview, ctx: &mut ToyCtx) {
    presses(
        p,
        ctx,
        &[Action::Cancel, Action::CursorLeft, Action::CursorLeft],
    );
    press(p, ctx, &[Action::Confirm]);
    assert!(p.view(ctx).go_to.typing);
}

#[test]
fn the_screen_and_its_module_have_their_names_and_are_found_by_type() {
    let (game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    assert_eq!(p.name(), "dialogue_preview");
    let modules: Vec<&str> = game.modules().iter().map(|m| m.name).collect();
    assert_eq!(modules, ["dialogue_folder"]);
    assert!(p.as_any().is_some_and(<dyn Any>::is::<Preview>));
    assert!(p.as_any_mut().is_some_and(|a| a.is::<Preview>()));
    assert!(format!("{p:?}").starts_with("DialoguePreview {"));
}

#[test]
fn up_moves_the_focus_back_and_left_goes_round_to_the_last_tab() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    presses(&mut p, ctx, &[Action::CursorDown, Action::CursorUp]);
    assert_eq!(p.view(ctx).focus, 0);
    press(&mut p, ctx, &[Action::CursorDown]);
    assert_eq!(p.view(ctx).focus, 1);
    press(&mut p, ctx, &[Action::CursorLeft]);
    assert_eq!(p.view(ctx).tab, Tab::Problems);
    press(&mut p, ctx, &[Action::CursorLeft]);
    assert_eq!(p.view(ctx).tab, Tab::Lines);
}

#[test]
fn several_actions_in_one_frame_each_count_until_one_closes_the_tabs() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::CursorDown, Action::CursorDown]);
    assert_eq!(p.view(ctx).focus, 1, "two scenes: the second");
    press(
        &mut p,
        ctx,
        &[Action::CursorUp, Action::Confirm, Action::CursorDown],
    );
    let view = p.view(ctx);
    assert!(!view.open);
    assert_eq!(
        view.focus, 0,
        "the Down after the scene started isn't the tabs'"
    );
}

#[test]
fn cancel_with_nothing_playing_keeps_the_tabs() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Cancel]);
    assert!(p.view(ctx).open);
}

#[test]
fn only_the_scene_picked_is_marked() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    let picked: Vec<bool> = p.view(ctx).scenes.iter().map(|s| s.picked).collect();
    assert_eq!(picked, [true, false]);
}

#[test]
fn the_notes_say_what_an_empty_tab_lacks_and_nothing_while_a_scene_plays() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::CursorLeft]);
    assert_eq!(p.view(ctx).note.as_deref(), Some("No problems"));
    presses(&mut p, ctx, &[Action::CursorRight, Action::Confirm]);
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorLeft, Action::CursorLeft],
    );
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Lines);
    assert_eq!(view.note, None);
}

#[test]
fn a_switch_that_takes_the_text_box_away_plays_from_the_start() {
    let (mut game, _, _, mut p) = preview(&[("watch.dlg", WATCH)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    read_on(&mut p, ctx);
    assert_eq!(shown(&p), "Then we go.");
    // Two text boxes without the scout: the third is gone.
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorRight, Action::Confirm],
    );
    assert_eq!(shown(&p), "Dusk.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 0);
}

/// A game may put an action on a digit or on a key the line box edits with:
/// the box has it first.
#[test]
fn a_key_is_the_line_boxs_before_it_is_an_action() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    line_box(&mut p, ctx);
    let mut frame = |action, keys: &[Key], text: &str| {
        let chords = keys.iter().map(|&key| Chord::plain(key)).collect();
        let input =
            FrameInput::new(vec![action], 0.0, vec![]).with_typing(chords, text.chars().collect());
        let _ = p.update(ctx, &input);
        let go_to = p.view(ctx).go_to;
        (go_to.typing, go_to.digits)
    };
    let open = |digits: &str| (true, digits.to_owned());
    assert_eq!(frame(Action::CursorUp, &[], "5"), open("5"));
    assert_eq!(frame(Action::CursorDown, &[], "7"), open("57"));
    assert_eq!(frame(Action::Cancel, &[Key::Backspace], ""), open("5"));
    assert_eq!(frame(Action::Confirm, &[Key::Backspace], ""), open(""));
}

#[test]
fn the_line_box_takes_digits_only_six_at_most_and_deletes_the_last() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    line_box(&mut p, ctx);
    typed(&mut p, ctx, "1a2345678");
    assert_eq!(p.view(ctx).go_to.digits, "123456");
    fixed(&mut p, ctx, &[Key::Backspace]);
    assert_eq!(p.view(ctx).go_to.digits, "12345");
    fixed(&mut p, ctx, &[Key::Backspace; 6]);
    assert_eq!(p.view(ctx).go_to.digits, "");
    assert!(p.view(ctx).go_to.typing, "still open");
    typed(&mut p, ctx, "5");
    fixed(&mut p, ctx, &[Key::Enter]);
    let view = p.view(ctx);
    assert!(!view.go_to.typing);
    assert_eq!(view.playing.unwrap().text_box, 1);
}

#[test]
fn a_jump_leaves_the_lines_tab_on_the_text_box_it_played() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    line_box(&mut p, ctx);
    typed(&mut p, ctx, "11");
    press(&mut p, ctx, &[Action::Confirm]);
    press(&mut p, ctx, &[Action::Cancel]);
    let view = p.view(ctx);
    assert_eq!(view.tab, Tab::Lines);
    assert_eq!(view.focus, 4, "the line box, then the fourth text box");
}

#[test]
fn the_tabs_hide_the_scene_and_closed_show_it() {
    let (mut game, _, _, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    let boxed = |p: &Preview, ctx: &ToyCtx| {
        let colour = |e| ctx.palette.engine(e);
        let blank = Cell::new(
            ' ',
            colour(EngineColor::Text),
            colour(EngineColor::Background),
        );
        let mut buf = GlyphBuffer::new(40, 20, blank);
        p.draw(ctx, &mut buf);
        (0..20).any(|y| buf.get(0, y).is_some_and(|c| c.glyph == '┌'))
    };
    assert!(boxed(&p, ctx));
    press(&mut p, ctx, &[Action::Cancel]);
    assert!(!boxed(&p, ctx));
}

#[cfg(feature = "std")]
#[test]
fn a_change_to_another_file_leaves_the_scene_playing_as_it_was() {
    let (mut game, mut folder, layer, mut p) =
        preview(&[("gate.dlg", GATE), ("other.dlg", LONELY)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    let plays = p.game().plays.get();
    save(
        &mut folder,
        layer,
        ctx,
        "other.dlg",
        "@scene other\n> O.\n@end\n",
    );
    press(&mut p, ctx, &[]);
    assert_eq!(p.game().plays.get(), plays, "not made again");
    assert_eq!(p.view(ctx).scenes.len(), 3);
}

#[cfg(feature = "std")]
#[test]
fn a_scene_cut_to_the_text_box_it_was_on_plays_from_its_start() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    // One text box now: the second, where it was, is gone.
    save(
        &mut folder,
        layer,
        ctx,
        "gate.dlg",
        "@scene gate\n> One.\n@end\n",
    );
    press(&mut p, ctx, &[]);
    assert_eq!(shown(&p), "One.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 0);
}

#[cfg(feature = "std")]
#[test]
fn the_focus_stays_on_a_row_when_the_list_shrinks() {
    let (mut game, mut folder, layer, mut p) = preview(&[("gate.dlg", GATE), ("z.dlg", LONELY)]);
    let ctx = game.ctx_mut();
    presses(&mut p, ctx, &[Action::CursorDown, Action::CursorDown]);
    assert_eq!(p.view(ctx).focus, 2);
    save(
        &mut folder,
        layer,
        ctx,
        "gate.dlg",
        "@scene gate\n> One.\n@end\n",
    );
    press(&mut p, ctx, &[]);
    assert_eq!(p.view(ctx).focus, 1, "two scenes left");
}

/// A preview that keeps every default of the trait: no switches of its
/// own, no checks of its own.
struct Bare;

impl PreviewGame<Toy> for Bare {
    type Directive = NoDirective;
    type Rules = Rules;

    fn rules(&self, _: &ToyCtx) -> Rules {
        Rules
    }

    fn play(&self, ctx: &mut ToyCtx, play: &Play<'_, NoDirective>) -> Box<dyn PreviewScreen<Toy>> {
        ToyPreview::default().play(ctx, play)
    }
}

#[test]
fn a_game_with_no_switches_of_its_own_has_the_characters_and_the_strip() {
    let folder = DialogueFolder::new(layer(&[("gate.dlg", GATE)]));
    let mut game = toy::game().with_module(folder).unwrap();
    let ctx = game.ctx_mut();
    let mut p = DialoguePreview::new(ctx, Bare);
    let input = FrameInput::new(vec![Action::Confirm], 0.0, vec![]);
    let _ = p.update(ctx, &input);
    let names: Vec<String> = p.view(ctx).switches.into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["scout", "Strip: file, line, direction"]);
}

#[test]
#[cfg(feature = "std")]
fn a_dropped_scene_joins_the_folder_and_its_files_are_read_again() {
    let (mut game, _, layer, _) = preview(&[]);
    let version = |game: &Game<Toy>| {
        game.ctx()
            .module_state::<DialogueFiles>()
            .map(DialogueFiles::version)
    };
    assert_eq!(version(&game), Some(0));
    // Nothing of another kind is put in, and the files aren't read again.
    let other = drop_scenes(&mut game, [("notes.txt".to_owned(), b"no".to_vec())]);
    assert_eq!(other, Vec::<String>::new());
    assert_eq!(version(&game), Some(0));
    let files = [
        ("gate.dlg".to_owned(), GATE.as_bytes().to_vec()),
        ("notes.txt".to_owned(), b"no".to_vec()),
    ];
    assert_eq!(drop_scenes(&mut game, files), ["gate.dlg"]);
    assert_eq!(version(&game), Some(1));
    let read = game
        .ctx()
        .module_state::<DialogueFiles>()
        .map(|f| f.files().map(|(path, _)| path).collect::<Vec<_>>());
    assert_eq!(read, Some(vec!["gate.dlg"]));
    assert!(shuyi_assets::bundle::Bundle::new(vec![layer]).has("gate.dlg"));
    // A game without the module takes nothing.
    let mut plain = toy::game();
    let none = drop_scenes(
        &mut plain,
        [("gate.dlg".to_owned(), GATE.as_bytes().to_vec())],
    );
    assert_eq!(none, Vec::<String>::new());
}

/// A scene that tests the story's variables: one true-or-false, one number.
const FERRY: &str = "\
@var $paid false
@var $gold 0
@scene ferry
@left mentor neutral
mentor: The ferry waits.
@if $paid
mentor: Aboard.
@else
mentor: Pay first.
@endif
@if $gold > 1
mentor: Rich.
@endif
@end
";

#[test]
fn a_switch_per_true_or_false_variable_tested_at_its_default_plays_the_story_it_sets() {
    let (mut game, _, _, mut p) = preview(&[("ferry.dlg", FERRY)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    assert_eq!(shown(&p), "Pay first.");
    presses(&mut p, ctx, &[Action::Cancel, Action::CursorRight]);
    let view = p.view(ctx);
    assert_eq!(view.problems, []);
    let rows: Vec<(&str, &str, bool)> = view
        .switches
        .iter()
        .map(|s| (s.name.as_str(), s.value.as_str(), s.on))
        .collect();
    // `$gold` is a number: it plays at its default, with no switch.
    assert_eq!(
        rows,
        [
            ("$paid", "Off", false),
            ("hero named", "Off", false),
            ("Strip: file, line, direction", "On", true),
        ]
    );
    // Paid: the same text box, the second, is now the first part's.
    press(&mut p, ctx, &[Action::Confirm]);
    let view = p.view(ctx);
    assert_eq!(view.switch("$paid").unwrap().value, "On");
    assert_eq!(view.playing.as_ref().unwrap().text_box, 1);
    assert_eq!(shown(&p), "Aboard.");
    let lines: Vec<u32> = view.lines.iter().map(|l| l.line).collect();
    assert_eq!(lines, [5, 7]);
}

#[test]
#[cfg(feature = "std")]
fn a_changed_default_plays_the_scene_again_and_a_switch_that_no_longer_fits_goes() {
    let (mut game, mut folder, layer, mut p) = preview(&[("ferry.dlg", FERRY)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    read_on(&mut p, ctx);
    assert_eq!(shown(&p), "Pay first.");
    // Only the default changes: the scene plays again from the same box.
    let paid = FERRY.replace("@var $paid false", "@var $paid true");
    save(&mut folder, layer, ctx, "ferry.dlg", &paid);
    press(&mut p, ctx, &[]);
    assert_eq!(shown(&p), "Aboard.");
    assert_eq!(p.view(ctx).playing.unwrap().text_box, 1);
    // Switched off, then declared a number: the switch goes, and the
    // number plays at its default rather than as the switch left it.
    presses(
        &mut p,
        ctx,
        &[Action::Cancel, Action::CursorRight, Action::Confirm],
    );
    assert_eq!(p.view(ctx).switch("$paid").unwrap().value, "Off");
    let number = paid
        .replace("@var $paid true", "@var $paid 1")
        .replace("@if $paid\n", "@if $paid > 0\n");
    save(&mut folder, layer, ctx, "ferry.dlg", &number);
    press(&mut p, ctx, &[]);
    let view = p.view(ctx);
    assert!(view.switch("$paid").is_none());
    assert_eq!(view.problems, []);
    let lines: Vec<u32> = view.lines.iter().map(|l| l.line).collect();
    assert_eq!(lines, [5, 7]);
}

#[test]
#[cfg(feature = "std")]
fn a_broken_file_still_declares_its_last_good_variables_to_the_others() {
    let vars = "@var $paid false\n@var $gold 0\n";
    let scene = FERRY.replace(vars, "");
    let (mut game, mut folder, layer, mut p) =
        preview(&[("story.dlg", vars), ("ferry.dlg", &scene)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[]);
    assert_eq!(p.view(ctx).problems, []);
    // The declaring file breaks: only its own problem is listed.
    save(
        &mut folder,
        layer,
        ctx,
        "story.dlg",
        "@var $paid false\n@var $gold\n",
    );
    press(&mut p, ctx, &[]);
    let problems = p.view(ctx).problems;
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].file, "story.dlg");
}

#[test]
fn a_variable_tested_twice_has_one_switch_after_the_characters_and_it_switches() {
    let both = "\
@var $paid false
@scene both
@left mentor neutral
@right scout happy
mentor: Ready?
@if scout
scout: Here.
@endif
@if $paid
mentor: Aboard.
@endif
@if not $paid
mentor: Pay first.
@endif
@end
";
    let (mut game, _, _, mut p) = preview(&[("both.dlg", both)]);
    let ctx = game.ctx_mut();
    press(&mut p, ctx, &[Action::Confirm]);
    presses(&mut p, ctx, &[Action::Cancel, Action::CursorRight]);
    let rows = |p: &Preview, ctx: &ToyCtx| -> Vec<(String, bool)> {
        let view = p.view(ctx);
        view.switches
            .iter()
            .map(|s| (s.name.clone(), s.on))
            .collect()
    };
    let names: Vec<String> = rows(&p, ctx).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names[..2], ["scout".to_owned(), "$paid".to_owned()]);
    assert_eq!(names.len(), 4, "{names:?}");
    // The second row is the variable's: down once, then switch it.
    presses(&mut p, ctx, &[Action::CursorDown, Action::Confirm]);
    let now = rows(&p, ctx);
    assert_eq!(now[0], ("scout".to_owned(), true));
    assert_eq!(now[1], ("$paid".to_owned(), true));
    assert!(now[3].1, "the strip stays on");
}
