//! `check` on a game whose data load fills tables of rows (ticket 3848).

use serde::{Deserialize, Serialize};
use shuyi_assets::ron::Ron;
use shuyi_assets::table::{Row, RowRef, Table, TableSet};
use shuyi_assets::{ContentError, Formats};

use super::*;
use crate::contract::check::{CheckInput, check, text};

/// A row of the game's own table, which names another.
#[derive(Debug, Serialize, Deserialize)]
struct Seed {
    id: String,
    grows_into: RowRef<Seed>,
}

impl Row for Seed {
    const NAME: &str = "seed";

    fn id(&self) -> &str {
        &self.id
    }
}

/// The game's own data load, which loads its tables: `BasicGame::with_own`
/// takes it.
fn load_seeds(bundle: &Bundle) -> Result<TableSet, Vec<ContentError>> {
    let mut formats = Formats::new();
    formats.register(Ron::<Table<Seed>>::new()).unwrap();
    TableSet::load(&formats, bundle)
        .file::<Seed>("seeds")
        .finish()
}

#[test]
fn check_reports_every_problem_of_the_games_tables() {
    static SEEDS: &[(&str, &[u8])] = &[
        ("en.ron", EN),
        ("font/atlas.png", ATLAS_PNG),
        ("font/atlas.ron", ATLAS_RON),
        ("keymap.ron", KEYMAP),
        ("palette.ron", PALETTE),
        (
            "seeds.ron",
            b"[\n(id: \"oak\", grows_into: \"oka\"),\n(id: \"oak\", grows_into: \"oak\"),\n]",
        ),
    ];
    let app = shuyi_platform::AppInfo::new("Demo", "com.example.demo", "0.1.0");
    let files = Layer::table("files", SEEDS);
    let game: BasicGame<UiAction, TableSet> =
        BasicGame::with_own(app, files, load_seeds, |_| Box::new(Hello));
    let answer = check(&BasicTools::new(game), &CheckInput::default());
    assert!(!answer.ok);
    let shown = text(&answer.result.unwrap());
    let problems: Vec<_> = shown.lines().filter(|line| line.contains(".ron")).collect();
    assert_eq!(
        problems,
        [
            "  files/seeds.ron:3: error[SH2009]: the seed id \"oak\" is written twice, here and at files/seeds.ron:2: keep one",
            "  files/seeds.ron:2:25: error[SH2008]: no seed \"oka\"",
        ]
    );
}
