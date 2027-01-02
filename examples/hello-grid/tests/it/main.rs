//! Hello, Grid played through the engine's test Harness, by its bots and
//! through its tools: the playthrough to the win, the bots over its
//! `TurnRules`, a playtest of them and an autobalance of its stage, the
//! tool contract's operations,
//! the same seed and commands giving the same game, its options and key
//! rebinding, its settings kept, its profiles, its files, its look on a one-bit screen, its pack, pictures
//! of its frames, its gallery of states, a sleep and a wake, a key held as the window loses focus,
//! its palette reloading, its stage's layout in the debug view, the
//! files a web page lays over its own, its writer's dialogue preview, and
//! its stage played with the pointer.

mod autobalance;
mod balance;
mod bots;
mod contract;
mod controls;
mod debug_view;
mod determinism;
mod files;
mod focus;
mod gallery;
mod lockstep;
mod onebit;
mod options;
mod pack;
mod page;
mod parses;
mod playtest;
mod playthrough;
mod pointer;
mod preview;
mod profiles;
mod reload;
mod settings;
mod snapshot;
mod suspend;

use hello_grid::Hello;
use hello_grid::rules::Stage;
use hello_grid::screens::StageScreen;
use hello_grid::tools::Start;
use shuyi::core::prelude::{Pos, TurnRules, flow_field};
use shuyi::prelude::test::Harness;
use shuyi_cli::prelude::engine_profiles;

/// The game at its title, its first stage seeded with `seed`, run as the
/// engine's target `id` (`desktop`, `web`).
pub fn title_on(id: &str, seed: u64) -> Harness<Hello> {
    let profiles = engine_profiles().unwrap_or_else(|e| panic!("{e:?}"));
    title(seed).as_target(&profiles[id].profile)
}

/// The game at its title, its first stage seeded with `seed`.
pub fn title(seed: u64) -> Harness<Hello> {
    Start {
        seed,
        ..Start::default()
    }
    .harness()
}

/// The stage screen `h` shows.
pub fn stage(h: &Harness<Hello>) -> &StageScreen {
    h.screen::<StageScreen>()
        .unwrap_or_else(|| panic!("no stage: {:?}", h.screens()))
}

/// The arrow keys that take the cursor from `from` to `to`: across, then
/// down or up.
pub fn arrows(from: Pos, to: Pos) -> String {
    let across = if to.x > from.x { "Right" } else { "Left" };
    let down = if to.y > from.y { "Down" } else { "Up" };
    let steps =
        |n: i32, key: &'static str| vec![key; usize::try_from(n.unsigned_abs()).unwrap_or(0)];
    let mut keys = steps(to.x - from.x, across);
    keys.extend(steps(to.y - from.y, down));
    keys.join(" ")
}

/// The tile of your reach nearest `to`, counting steps over the tiles
/// `cost` lets you walk.
fn nearest(stage: &Stage, to: Pos, cost: impl Fn(Pos) -> Option<u32>) -> Pos {
    let map = stage.map();
    let far = flow_field(map.width(), map.height(), [to], cost);
    let distance = |pos: Pos| far.get(pos).copied().flatten().unwrap_or(u32::MAX);
    let reach = stage.reach().tiles();
    reach
        .iter()
        .min_by_key(|&pos| distance(pos))
        .unwrap_or(stage.hero())
}

/// Where to walk this turn to head for the goal: the tile of your reach
/// nearest it, round the foe and the tiles beside it.
pub fn to_the_goal(stage: &Stage) -> Pos {
    let (foe, goal) = (stage.foe(), stage.goal());
    nearest(stage, goal, |pos| {
        let clear = Pos::manhattan(pos, foe) > 1 || pos == goal;
        (stage.walkable(pos) && clear).then_some(1)
    })
}

/// Where to walk this turn to meet the foe: the tile of your reach
/// nearest it.
pub fn to_the_foe(stage: &Stage) -> Pos {
    nearest(stage, stage.foe(), |pos| stage.walkable(pos).then_some(1))
}

/// Plays one turn on the stage by keys: the cursor to your piece, Confirm,
/// the cursor to `to`, Confirm, and time for both pieces to walk.
pub fn walk_to(h: &mut Harness<Hello>, to: Pos) {
    let s = stage(h);
    let (cursor, hero) = (s.cursor.pos, s.stage.hero());
    h.keys(&arrows(cursor, hero));
    h.keys("Enter");
    h.keys(&arrows(hero, to));
    h.keys("Enter");
    h.wait(1.0);
}

/// Clicks `tile` on the stage `h` shows: the centre pixel of its
/// [`tile_px`](StageScreen::tile_px) in the skin of the player's look
/// (`map::GLYPHS`, or the game's `sprite_skin()`).
pub fn click_tile(h: &mut Harness<Hello>, tile: Pos) {
    let px = stage(h).tile_px(h.ctx(), tile);
    let px = px.unwrap_or_else(|| panic!("{tile:?} isn't shown"));
    h.click(px.x + px.w / 2, px.y + px.h / 2);
}

/// Plays one turn on the stage with the pointer: a click on your piece,
/// a click on `to`, and time for both pieces to walk.
pub fn walk_by_pointer(h: &mut Harness<Hello>, to: Pos) {
    let hero = stage(h).stage.hero();
    click_tile(h, hero);
    click_tile(h, to);
    h.wait(1.0);
}

/// Plays the stage `h` shows to its end, each turn walking to where
/// `choose` says; returns the turns played.
pub fn play_out(h: &mut Harness<Hello>, choose: impl Fn(&Stage) -> Pos) -> u32 {
    for turn in 1..=30 {
        if h.top_screen() != "stage" {
            return turn - 1;
        }
        let s = &stage(h).stage;
        assert!(s.outcome().is_none());
        let to = choose(s);
        walk_to(h, to);
    }
    panic!("no end after 30 turns: {:?}", h.screens());
}
