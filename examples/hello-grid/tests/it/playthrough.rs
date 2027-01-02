//! The game played by keys from its title to the end of a stage: Play,
//! the scene read, the stage walked to the goal, the end screen and back
//! to the title; caught by the foe; and leaving the stage.

use hello_grid::Hello;
use hello_grid::map::MOVE;
use hello_grid::rules::{Outcome, Side, TRIP_PERCENT};
use hello_grid::screens::stage::TRIP_FRAMES;
use hello_grid::screens::{End, Leave, StageScreen, Talk, Title};
use hello_grid::settings::MapLook;
use hello_grid::tools::Start;
use shuyi::assets::dialogue::{DialogueTable, NoDirective, parse_dlg};
use shuyi::core::prelude::{Pos, Sides, SimRng};
use shuyi::platform::script::{Script, Step};
use shuyi::prelude::grid::MapUnit;
use shuyi::prelude::test::Harness;
use shuyi::prelude::{Game, GameHooks};

use crate::{
    arrows, play_out, stage, title, title_on, to_the_foe, to_the_goal, walk_by_pointer, walk_to,
};

#[test]
fn the_title_opens_the_stage_with_its_scene_read_over_it() {
    let mut h = title(1);
    assert_eq!(h.screens(), ["title"]);
    let snapshot = h.snapshot();
    assert!(snapshot.contains("Hello, Grid"), "{snapshot}");
    assert!(
        snapshot.contains("arrows choose · Enter pick"),
        "{snapshot}"
    );
    h.keys("Enter");
    assert_eq!(h.screens(), ["title", "stage", "talk"]);
    // It types out, then waits for Confirm, which goes on to the next line.
    h.wait(5.0);
    let talk = h.screen::<Talk>().unwrap();
    assert!(talk.text.is_revealed());
    let first = talk.player.current().text.clone().unwrap();
    assert!(first.starts_with("A small grid"), "{first}");
    assert_eq!(talk.speaker(h.ctx()), None);
    // Over the stage, which shows under the text box.
    let snapshot = h.snapshot();
    assert!(snapshot.contains("A small grid"), "{snapshot}");
    assert!(snapshot.contains("Turn 1"), "{snapshot}");
    // The text box covers the stage's help: its key cells are the wait
    // corner's, in the palette's `key`.
    assert!(snapshot.contains("= fg:key bg:"), "{snapshot}");
    h.keys("Enter");
    let talk = h.screen::<Talk>().unwrap();
    assert!(!talk.text.is_revealed());
    assert_eq!(talk.speaker(h.ctx()).as_deref(), Some("Guide"));
    // Confirm reveals the page, then goes on, to the scene's end.
    for _ in 0..3 {
        h.keys("Enter Enter");
    }
    assert_eq!(h.screens(), ["title", "stage"]);
}

#[test]
fn quit_on_the_title_quits() {
    let mut h = title_on("desktop", 1);
    h.keys("Down Down Down");
    assert_eq!(h.screen::<Title>().map(|t| t.focus), Some(3));
    assert!(!h.quit_requested());
    h.keys("Enter");
    assert!(h.quit_requested());
}

/// On the web the player leaves by closing the tab: the title offers no
/// Quit, and nothing quits it.
#[test]
fn the_title_on_the_web_has_no_quit() {
    let mut h = title_on("web", 1);
    let labels = |h: &Harness<Hello>| -> Vec<String> {
        let view = h.screen::<Title>().unwrap().view(h.ctx());
        let items = view.menu.items.iter();
        items.map(|i| h.ctx().label(&i.label)).collect()
    };
    assert_eq!(labels(&h), ["Play", "Options", "Profiles"]);
    assert!(!h.snapshot().contains("Quit"), "{}", h.snapshot());
    // The menu goes round from Profiles to Play; Cancel does nothing.
    h.keys("Up Enter");
    assert_eq!(h.screens(), ["title", "profiles"]);
    h.keys("Backspace Backspace Backspace Up Up Up Up Up Up Backspace");
    assert_eq!(h.screens(), ["title"]);
    assert!(!h.quit_requested());
    let desktop = title_on("desktop", 1);
    assert_eq!(labels(&desktop).last().map(String::as_str), Some("Quit"));
}

#[test]
fn a_long_line_is_read_a_page_at_a_time() {
    // A line of 200 characters: two pages of the box's three lines of 42.
    let long = "word ".repeat(40);
    let source = format!(
        "@scene long
> {long}
> Short.
@end
"
    );
    let (parsed, errors) = parse_dlg::<NoDirective>("long.dlg", &source);
    assert!(errors.is_empty(), "{errors:?}");
    let mut ctx = hello_grid::ctx(0);
    ctx.game.dialogue = DialogueTable::new(
        parsed
            .into_iter()
            .map(|p| (p.scene.id.clone(), p.scene))
            .collect(),
    );
    let talk = Talk::new(&ctx, "long");
    let mut h = Harness::new(Game::new(ctx, Box::new(talk), GameHooks::default()));
    let line = |h: &Harness<hello_grid::Hello>| {
        let talk = h.screen::<Talk>().unwrap();
        let text = talk.player.current().text.unwrap_or_default();
        (text.into_owned(), talk.text.clone())
    };
    let (first, page) = line(&h);
    assert!(!page.is_revealed());
    // Confirm shows the whole page, still the first.
    h.keys("Enter");
    let (text, shown) = line(&h);
    assert_eq!(text, first);
    assert!(shown.is_revealed());
    assert_eq!(shown.page_lines(), page.page_lines());
    // Confirm again: the line's next page, typing out.
    h.keys("Enter");
    let (text, next) = line(&h);
    assert_eq!(text, first);
    assert!(!next.is_revealed());
    assert_ne!(next.page_lines(), page.page_lines());
    // Shown whole, then on to the next line.
    h.keys("Enter Enter");
    assert_eq!(line(&h).0, "Short.");
}

#[test]
fn cancel_skips_the_scene() {
    let mut h = title(1);
    h.keys("Enter Backspace");
    assert_eq!(h.screens(), ["title", "stage"]);
}

#[test]
fn the_stage_is_played_by_keys_to_the_goal_and_the_end_says_so() {
    let mut h = title(7);
    h.keys("Enter Backspace");
    let start = stage(&h);
    let goal = start.stage.goal();
    assert_eq!(start.stage.hero(), Pos::new(1, 8));
    assert_eq!(start.stage.foe(), Pos::new(9, 7));
    assert_eq!(goal, Pos::new(10, 1));
    // The map shows both pieces, and the cursor on yours.
    let scene = start.scene(StageScreen::view_tiles(h.ctx()));
    assert_eq!(scene.cursor_tile(), Some(Pos::new(1, 8)));
    assert_eq!(
        scene.unit_at(Pos::new(9, 7)).map(MapUnit::text).as_deref(),
        Some("& (9,7)")
    );
    let turns = play_out(&mut h, to_the_goal);
    assert_eq!(h.screens(), ["title", "end"]);
    let end = h.screen::<End>().unwrap();
    assert_eq!(end.outcome, Outcome::Won { turn: turns });
    let view = end.view(h.ctx());
    assert_eq!(
        view.headline,
        format!("You reached the goal on turn {turns}!")
    );
    assert!(view.won);
    assert!(h.snapshot().contains(&view.headline));
    // Back to the title.
    h.keys("Down Enter");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn walking_into_the_foe_gets_you_caught_and_play_again_starts_anew() {
    let mut h = title(3);
    h.keys("Enter Backspace");
    play_out(&mut h, to_the_foe);
    let end = h.screen::<End>().unwrap();
    let Outcome::Caught { turn } = end.outcome else {
        panic!("{:?}", end.outcome);
    };
    let view = end.view(h.ctx());
    assert_eq!(view.headline, format!("The foe caught you on turn {turn}."));
    assert!(!view.won);
    // Play again: a new stage, its scene again, on the next seed.
    h.keys("Enter");
    assert_eq!(h.screens(), ["title", "stage", "talk"]);
    h.keys("Backspace");
    let again = stage(&h);
    assert_eq!(again.stage.turn(), 1);
    assert_eq!(again.stage.side_to_move(), Side::Hero);
    assert!(again.commands.is_empty(), "{:?}", again.commands);
    assert_eq!(h.ctx().game.seed, 5);
}

#[test]
fn a_picked_up_piece_shows_its_reach_and_the_path_follows_the_cursor() {
    let mut h = title(1);
    h.keys("Enter Backspace");
    let help = stage(&h).view(h.ctx()).help;
    assert_eq!(
        help.plain(),
        "arrows move · Enter pick up · Backspace leave"
    );
    // Confirm on an empty tile does nothing.
    h.keys("Right Enter");
    assert!(stage(&h).selected.is_none());
    h.keys("Left Enter");
    let s = stage(&h);
    let (reach, path) = s.selected.clone().unwrap();
    assert_eq!(path, [Pos::new(1, 8)]);
    assert!(reach.contains(Pos::new(4, 7)));
    let scene = s.scene(StageScreen::view_tiles(h.ctx()));
    let reach_tiles: Vec<Pos> = reach.tiles().iter().collect();
    let mut tinted = scene.tinted(MOVE);
    tinted.sort_by_key(|p| (p.y, p.x));
    assert_eq!(tinted, reach_tiles);
    assert_eq!(scene.path, [Pos::new(1, 8)]);
    let help = s.view(h.ctx()).help;
    assert_eq!(
        help.plain(),
        "arrows steer · Enter walk · Backspace put down"
    );
    h.keys("Up Right");
    assert_eq!(
        stage(&h).selected.as_ref().unwrap().1,
        [Pos::new(1, 8), Pos::new(1, 7), Pos::new(2, 7)]
    );
    // Confirm off the reach keeps it picked up; Cancel puts it down.
    h.keys("Up Up Enter");
    assert!(stage(&h).selected.is_some());
    let found = &stage(&h).commands;
    assert!(found.is_empty(), "{found:?}");
    h.keys("Backspace");
    assert!(stage(&h).selected.is_none());
    assert_eq!(h.screens(), ["title", "stage"]);
}

/// A seed whose foe doesn't trip on its first step.
fn steady() -> u64 {
    (0..1000)
        .find(|&seed| SimRng::new(seed).roll_percent() >= TRIP_PERCENT)
        .unwrap_or_else(|| panic!("no steady seed"))
}

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

#[test]
fn the_path_is_the_one_steered_whichever_way_round() {
    for (keys, path) in [
        (
            "Up Right Right Right",
            [p(1, 8), p(1, 7), p(2, 7), p(3, 7), p(4, 7)],
        ),
        (
            "Right Up Right Right",
            [p(1, 8), p(2, 8), p(2, 7), p(3, 7), p(4, 7)],
        ),
    ] {
        let mut h = title(1);
        h.keys("Enter Backspace Enter");
        h.keys(keys);
        assert_eq!(stage(&h).selected.as_ref().unwrap().1, path, "{keys}");
    }
}

#[test]
fn a_walk_is_shown_a_tile_at_a_time_then_the_foes_step() {
    let mut h = title(steady());
    h.keys("Enter Backspace Enter Up Right Right Right Enter");
    let s = stage(&h);
    // The rules moved your piece at once; the map shows it setting off,
    // and the foe where it stands.
    assert_eq!(s.stage.hero(), p(4, 7));
    let walk = s.walk.clone().unwrap();
    assert_eq!(walk.side, Side::Hero);
    assert_eq!(walk.path, [p(1, 8), p(1, 7), p(2, 7), p(3, 7), p(4, 7)]);
    let shown = |h: &Harness<_>, side| {
        let s = stage(h);
        let scene = s.scene(StageScreen::view_tiles(h.ctx()));
        scene.unit(side).map(|u| u.pos)
    };
    assert_eq!(shown(&h, Side::Hero), Some(p(1, 8)));
    assert_eq!(shown(&h, Side::Foe), Some(p(9, 7)));
    let scene = s.scene(StageScreen::view_tiles(h.ctx()));
    assert!(scene.cursor.is_none());
    assert!(s.view(h.ctx()).help.is_empty());
    // Eight tiles a second: two tiles on a quarter of a second later.
    h.wait(0.25);
    assert_eq!(shown(&h, Side::Hero), Some(p(2, 7)));
    // Keys do nothing while it walks.
    h.keys("Backspace");
    assert!(!stage(&h).leaving);
    // Then the foe's step is shown, your piece on its new tile.
    let mut foe = None;
    for _ in 0..120 {
        h.wait(1.0 / 60.0);
        foe = stage(&h).walk.clone().filter(|w| w.side == Side::Foe);
        if foe.is_some() {
            break;
        }
    }
    let foe = foe.unwrap_or_else(|| panic!("the foe never walked"));
    assert_eq!(foe.path, [p(9, 7), stage(&h).stage.foe()]);
    assert_eq!(shown(&h, Side::Hero), Some(p(4, 7)));
    h.wait(1.0);
    let s = stage(&h);
    assert!(s.walk.is_none());
    assert_eq!(s.stage.side_to_move(), Side::Hero);
    assert_eq!(s.commands.len(), 2);
    assert_eq!(shown(&h, Side::Foe), Some(s.stage.foe()));
    let scene = s.scene(StageScreen::view_tiles(h.ctx()));
    assert_eq!(scene.cursor_tile(), Some(p(4, 7)));
}

#[test]
fn leaving_the_stage_asks_first() {
    let mut h = title(1);
    h.keys("Enter Backspace Backspace");
    // Asked on a screen of its own, over the stage.
    assert_eq!(h.screens(), ["title", "stage", "leave"]);
    assert!(stage(&h).leaving);
    let view = Leave::view(h.ctx());
    assert_eq!(view.question, "Leave the stage?");
    assert_eq!(view.answers.plain(), "Enter yes / Backspace no");
    let snapshot = h.snapshot();
    assert!(snapshot.contains("Leave the stage?"), "{snapshot}");
    assert!(snapshot.contains("Turn 1"), "the stage shows: {snapshot}");
    assert!(!snapshot.contains("pick up"), "not its help: {snapshot}");
    // Its answers' keys, the only key cells on the panel, in `key`.
    assert!(snapshot.contains("= fg:key bg:panel"), "{snapshot}");
    let s = stage(&h);
    assert_eq!(s.scene(StageScreen::view_tiles(h.ctx())).cursor, None);
    // The cursor waits meanwhile.
    h.keys("Up");
    assert_eq!(stage(&h).cursor.pos, Pos::new(1, 8));
    // No: back on the stage, which reads the answer.
    h.keys("Backspace Up");
    assert_eq!(h.screens(), ["title", "stage"]);
    assert!(!stage(&h).leaving);
    assert_eq!(stage(&h).cursor.pos, Pos::new(1, 7));
    // Yes: the stage leaves in the same frame, back at the title.
    h.keys("Escape");
    assert_eq!(h.top_screen(), "leave");
    h.keys("Enter");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn the_foes_trip_is_said_until_your_next_move() {
    // A seed whose foe trips on its first step.
    let tripped = |seed: u64| {
        let mut h = title(seed);
        h.keys("Enter Backspace");
        walk_to(&mut h, Pos::new(2, 7));
        h
    };
    let seed = (0..1000)
        .find(|&seed| stage(&tripped(seed)).tripped)
        .unwrap();
    let mut h = tripped(seed);
    let s = stage(&h);
    assert_eq!(s.stage.foe(), Pos::new(9, 7));
    assert_eq!(s.view(h.ctx()).message, "The foe tripped!");
    assert_eq!(s.view(h.ctx()).turn, "Turn 2");
    // Your next move: said no more, unless it trips again.
    walk_to(&mut h, Pos::new(3, 7));
    let s = stage(&h);
    let said = s.view(h.ctx()).message;
    assert_eq!(said == "The foe tripped!", s.tripped, "{said}");
    assert_eq!(s.stage.foe() == Pos::new(9, 7), s.tripped);
}

/// A script's click on the title's Play opens the stage as Confirm does
/// (ticket 3472), and the stage is then played to its end by clicks.
#[test]
fn a_script_clicks_play_and_the_stage_is_won_or_lost_by_pointer_alone() {
    let play = Step::ClickText {
        text: "Play".to_owned(),
        right: false,
        double: false,
    };
    let (mut by_script, mut by_keys) = (title(7), title(7));
    let settle = Step::Wait(0.1);
    Script::new(vec![play, settle.clone()]).play(&mut by_script);
    Script::new(vec![Step::Act("Confirm".to_owned()), settle]).play(&mut by_keys);
    assert_eq!(by_script.screens(), by_keys.screens());
    assert_eq!(by_script.screens(), ["title", "stage", "talk"]);
    let mut h = by_script;
    Script::new(vec![Step::Act("Cancel".to_owned())]).play(&mut h);
    assert_eq!(h.screens(), ["title", "stage"]);
    for _ in 0..30 {
        if h.top_screen() != "stage" {
            break;
        }
        let to = to_the_goal(&stage(&h).stage);
        walk_by_pointer(&mut h, to);
    }
    assert_eq!(h.top_screen(), "end");
}

#[test]
fn a_tripped_foe_has_a_word_over_its_tile_until_its_time_is_up() {
    for look in [MapLook::Glyphs, MapLook::Tiles] {
        // Your first walk, up to the foe's turn.
        let walked = |seed: u64| {
            let mut h = Start {
                seed,
                look,
                ..Start::default()
            }
            .harness();
            h.keys("Enter Backspace");
            let hero = stage(&h).stage.hero();
            h.keys(&arrows(stage(&h).cursor.pos, hero));
            h.keys("Enter");
            h.keys(&arrows(hero, Pos::new(2, 7)));
            h.keys("Enter");
            for _ in 0..600 {
                if stage(&h).walk.is_none() {
                    break;
                }
                h.frame(&[], 1.0 / 60.0);
            }
            h
        };
        let seed = (0..1000)
            .find(|&seed| stage(&walked(seed)).tripped)
            .unwrap();
        floats_over_the_foe(walked(seed), seed);
    }
}

/// The word over a tripped foe: read from the scene, on the screen, and
/// gone when its time is up.
fn floats_over_the_foe(mut h: Harness<Hello>, seed: u64) {
    let words = |h: &Harness<Hello>| {
        let scene = hello_grid::tools::scene(h).unwrap_or_else(|e| panic!("{e}"));
        scene.data.get("floating").cloned()
    };
    let s = stage(&h);
    let word = &s.floating.view(h.ctx(), s.frame)[0];
    let Some(tile) = s.tile_px(h.ctx(), s.stage.foe()) else {
        panic!("the foe isn't shown");
    };
    assert_eq!(
        (word.text.as_str(), word.x),
        ("Oops!", tile.x + tile.w / 2),
        "seed {seed}"
    );
    assert!(word.y <= tile.y, "{} {}", word.y, tile.y);
    assert!(words(&h).is_some_and(|w| w.to_string().contains("Oops!")));
    assert!(h.snapshot().contains("Oops!"));
    for _ in 0..=TRIP_FRAMES {
        h.frame(&[], 1.0 / 60.0);
    }
    assert_eq!(words(&h), None);
    assert!(!h.snapshot().contains("Oops!"));
}
