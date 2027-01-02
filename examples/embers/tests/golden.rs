//! Embers' golden table, `tests/golden/embers.ron`: the commands of a bot
//! that tends a fire for three hours, three fires banked among them, replayed as
//! `shuyi replay` replays a turn game's, with the state's hash every
//! five hundredth command. CI checks it natively on x64 and ARM64 (`test`) and on
//! wasm32 under wasmtime (`determinism`), so a fire recorded on one burns
//! the same on the others.

use embers::rules::Hearth;
use embers::tools::{ENTRANTS, Player};
use shuyi::core::prelude::play;
use shuyi_cli::prelude::turns;

#[test]
fn the_watchers_commands_replay_to_their_golden_hashes() {
    let mut golden = shuyi_assets::golden!("tests/golden/embers.ron");
    let (mut hearth, mut watcher) = (Hearth::default(), ENTRANTS[0]);
    let report = play(&mut hearth, &mut [(Player, &mut watcher)], 3 * 3_600)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let run = turns("the watcher's", Hearth::default(), &report.commands)
        .unwrap_or_else(|e| panic!("{e}"));
    let end = shuyi::core::prelude::state_hash(&hearth).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run.steps.last().map(|s| &s.hash), Some(&end.to_string()));
    for step in run.steps.iter().step_by(500) {
        golden.check(format!("command {:05}", step.step), &step.hash);
    }
    golden.check("end", &end);
    golden.check("embers made", hearth.made);
    golden.check("coals", hearth.coals);
    golden.assert();
}
