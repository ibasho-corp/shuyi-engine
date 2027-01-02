//! Trails played through the engine's Harness and its tools (the tool
//! contract): a round through actions only, its record replayed, the
//! rules under random input, the screens through the scene and the
//! state, its pictures, and the checks of its files and targets.

mod contract;
mod files;
mod focus;
mod online_screens;
mod playthrough;
mod props;
mod screens;
mod snapshot;
mod tools;

use std::fs;
use std::path::{Path, PathBuf};

use shuyi::core::prelude::{Dir, TickRecord};
use shuyi::prelude::UiAction;
use shuyi::prelude::test::Harness;
use shuyi_cli::prelude::BasicTools;
use trails::screens::Stage;
use trails::{Data, Own};

/// The game's tools.
fn tools() -> BasicTools<UiAction, Own> {
    trails::tools::tools()
}

/// The example's folder, which holds its `shuyi.ron`.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A fresh empty folder under the system temp folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trails-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// The game at its title, its first game seeded `seed`.
fn at_title(seed: u64) -> Harness<Data> {
    tools()
        .harness_seeded(seed)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The game open in `h`.
fn stage(h: &Harness<Data>) -> &Stage {
    h.screen::<Stage>()
        .unwrap_or_else(|| panic!("no game is open: {:?}", h.screens()))
}

/// The action that turns a rider `dir`.
fn action(dir: Dir) -> UiAction {
    match dir {
        Dir::Up => UiAction::Up,
        Dir::Down => UiAction::Down,
        Dir::Left => UiAction::Left,
        Dir::Right => UiAction::Right,
    }
}

/// One frame of 1/60 s: one step of the rules.
const FRAME: f32 = 1.0 / 60.0;

/// Rides the player's rider in `h` for at most `frames` frames, through
/// actions only, until the round is over: it keeps on while the cell
/// ahead is free, and turns to a free side when it isn't.
fn ride(h: &mut Harness<Data>, frames: u32) {
    for _ in 0..frames {
        let game = &stage(h).offline;
        if game.pause().is_some() {
            return;
        }
        let round = game.round();
        let turn = round.rider(0).filter(|r| r.riding).and_then(|rider| {
            let ahead = rider.pos.step(rider.heading);
            if round.is_free(ahead) || game.latched(0).is_some() {
                return None;
            }
            trails::bots::moves(rider.heading)[1..]
                .iter()
                .copied()
                .find(|&d| round.is_free(rider.pos.step(d)))
        });
        match turn {
            Some(dir) => {
                h.act(action(dir));
            }
            None => {
                h.wait(FRAME);
            }
        }
    }
}

/// Seed 1 played from the title through actions only: Confirm, then the
/// player rides ([`ride`]) until the first round is over. The Harness at
/// the end of the round, and its record.
fn playthrough() -> (Harness<Data>, TickRecord) {
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title", "arena"]);
    ride(&mut h, 60 * 200);
    assert!(stage(&h).between_rounds(), "the round never ended");
    let record = stage(&h).record().clone();
    (h, record)
}
