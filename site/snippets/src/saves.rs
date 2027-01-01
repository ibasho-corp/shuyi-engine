//! Chapter 7, saves and settings: a best score kept in the player's storage
//! with the version of its format, in one call each way, and never written
//! over when it couldn't be read; a whole garden kept the same way, by its
//! screen as the game stops; a save
//! of an older version read as this one's; the
//! player's settings changed and kept; a save handed to the player as a
//! file they keep, and read back from one they pick; and the saves packed
//! in a bundle and read back with a verdict each.

use serde::{Deserialize, Deserializer, Serialize};
use shuyi::assets::ron::{read_save, write_save};
use shuyi::core::prelude::{Made, SaveError, SaveFormat};
use shuyi::platform::ChosenFile;
use shuyi::prelude::{
    Ctx, FrameInput, GameData, GlyphBuffer, Screen, ScreenResult, SystemEvent, Transition, UiAction,
};
use shuyi::ui::log::{LogCategory, LogLevel};
use shuyi::ui::storage::bundle::{
    Applied, BundleError, FormatCheck, ImportPlan, apply, plan_import, write_bundle,
};
use shuyi::ui::storage::{KeepError, KeptSave, Storage, StorageError};

use crate::Data;
use crate::rules::Garden;
use crate::screens::GardenScreen;

// ANCHOR: best
/// The player's best score: the most seeds left after a garden was won.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Best {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The seeds left.
    pub seeds_left: u32,
}

impl SaveFormat for Best {
    const NAME: &'static str = "Best";
    /// Raised whenever the saved form changes shape or meaning.
    const VERSION: u32 = 1;
}

/// The best score kept in the player's profile, under the key `best`.
pub fn kept_best() -> KeptSave<Best> {
    KeptSave::new("best")
}

/// The best score to show: 0 if there is none this build can read.
pub fn read_best(kept: &mut KeptSave<Best>, storage: &dyn Storage) -> u32 {
    kept.read(storage)
        .into_save()
        .map_or(0, |best| best.seeds_left)
}

/// Keeps a new best score.
pub fn write_best(
    kept: &mut KeptSave<Best>,
    storage: &mut dyn Storage,
    seeds_left: u32,
) -> Result<(), KeepError> {
    let version = Best::VERSION;
    kept.write(
        storage,
        &Best {
            version,
            seeds_left,
        },
    )
}
// ANCHOR_END: best

// ANCHOR: save
/// A game in progress: the version of its format, and the garden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Save {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The game in progress.
    pub garden: Garden,
}

impl SaveFormat for Save {
    const NAME: &'static str = "Save";
    const VERSION: u32 = 1;
}

impl Save {
    /// A save of `garden`, of this build's version.
    pub fn new(garden: &Garden) -> Self {
        Self {
            version: Self::VERSION,
            garden: garden.clone(),
        }
    }
}

/// Where the garden is kept, in the player's profile.
// check-text: not player text, a storage key
pub const SAVE_KEY: &str = "garden";
// ANCHOR_END: save

// ANCHOR: stopping
/// Keeps `garden`: its screen calls this in `stopping`.
pub fn keep_garden(kept: &mut KeptSave<Save>, ctx: &mut Ctx<Data>, garden: &Garden) {
    if let Err(why) = kept.write(&mut ctx.storage, &Save::new(garden)) {
        // check-text: not player text, a line of the log
        let line = format!("the garden was not saved: {why}");
        ctx.log(LogLevel::Warn, LogCategory::Storage, line);
    }
}
// ANCHOR_END: stopping

/// The garden, played on from where the player left it.
pub struct KeptGarden {
    screen: GardenScreen,
    kept: KeptSave<Save>,
}

impl KeptGarden {
    /// The garden in progress, or a new one.
    pub fn open(ctx: &Ctx<Data>) -> Self {
        let mut screen = GardenScreen::new(&ctx.game.own);
        let mut kept = KeptSave::<Save>::new(SAVE_KEY);
        if let Some(save) = kept.read(&ctx.storage).into_save() {
            screen.garden = save.garden;
        }
        Self { screen, kept }
    }
}

impl Screen<Data> for KeptGarden {
    fn stopping(&mut self, ctx: &mut Ctx<Data>) {
        keep_garden(&mut self.kept, ctx, &self.screen.garden);
    }

    // The rest is the garden's own.
    fn name(&self) -> &'static str {
        self.screen.name()
    }

    fn actions(&self) -> Option<Vec<UiAction>> {
        self.screen.actions()
    }

    fn update(&mut self, ctx: &mut Ctx<Data>, input: &FrameInput<UiAction>) -> Transition<Data> {
        self.screen.update(ctx, input)
    }

    fn uncovered(&mut self, ctx: &mut Ctx<Data>, result: Option<ScreenResult>) -> Transition<Data> {
        self.screen.uncovered(ctx, result)
    }

    fn draw(&self, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
        self.screen.draw(ctx, buf);
    }
}

// ANCHOR: upgrade
/// The most plots harvested in one garden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Harvest {
    /// The version of the format that wrote it.
    pub version: u32,
    /// The plots harvested: `best` in version 1.
    pub plots: u32,
}

/// The harvest as version 1 saved it.
mod v1 {
    #[derive(serde::Deserialize)]
    pub struct Harvest {
        pub best: u32,
    }
}

impl From<v1::Harvest> for Harvest {
    fn from(old: v1::Harvest) -> Self {
        Self {
            version: Self::VERSION,
            plots: old.best,
        }
    }
}

impl SaveFormat for Harvest {
    const NAME: &'static str = "Harvest";
    const VERSION: u32 = 2;
    const OLDEST: u32 = 1;

    fn upgrade<'de, D: Deserializer<'de>>(_version: u32, from: D) -> Result<Self, D::Error> {
        Ok(v1::Harvest::deserialize(from)?.into())
    }
}
// ANCHOR_END: upgrade

// ANCHOR: files
/// Hands the player their garden as a file they keep, after this frame: a
/// download on the web, a file in the game's `exports` folder on a desktop.
pub fn back_up<G: GameData>(ctx: &mut Ctx<G>, garden: &Garden) -> Result<(), SaveError> {
    ctx.offer_file("garden.ron", write_save(&Save::new(garden))?);
    Ok(())
}

/// The garden in the file the player picked, when the game's system hook
/// hears one: `None` for any other event.
pub fn restore(event: &SystemEvent) -> Option<Result<Garden, SaveError>> {
    let SystemEvent::FileChosen(ChosenFile::Picked { text, .. }) = event else {
        return None;
    };
    Some(read_save(text).map(|save: Save| save.garden))
}
// ANCHOR_END: files

// ANCHOR: bundle
/// The player's saves as one file's text, stamped with what made them.
pub fn export_saves(storage: &dyn Storage, made: &Made) -> Result<String, StorageError> {
    write_bundle(storage, made, |key| key == SAVE_KEY)
}

/// What importing the file's `text` would do, before anything is written:
/// each save with its verdict, and whether it replaces one.
pub fn plan_saves(
    text: &str,
    storage: &dyn Storage,
    now: &Made,
) -> Result<ImportPlan, BundleError> {
    let check = FormatCheck::<Save>::new(|key| key == SAVE_KEY);
    plan_import(text, storage, &check, now)
}

/// Writes every save of `plan` this build reads, all or nothing.
pub fn import_saves(plan: &ImportPlan, storage: &mut dyn Storage) -> Result<Applied, StorageError> {
    apply(plan, storage, |_| true)
}
// ANCHOR_END: bundle

#[cfg(test)]
mod tests {
    use shuyi::assets::ron::check_saved_forms;
    use shuyi::core::prelude::TurnRules;
    use shuyi::prelude::audio::groups::MUSIC;
    use shuyi::prelude::test::{FRAME_DT, Harness};
    use shuyi::prelude::{Game, GameHooks};
    use shuyi::ui::settings::SETTINGS_KEY;
    use shuyi::ui::storage::Kept;
    use shuyi::ui::storage::bundle::Verdict;

    use super::*;
    use crate::assets::Plan;
    use crate::game;
    use crate::rules::Command;

    fn garden() -> Garden {
        Garden::new(&Plan::new(6, 9, 75), 3)
    }

    /// What the player's storage keeps of their garden.
    fn kept_garden(storage: &dyn Storage) -> Kept<Save> {
        KeptSave::new(SAVE_KEY).read(storage)
    }

    // ANCHOR: test_save
    #[test]
    fn a_best_score_comes_back_from_the_players_storage() {
        let mut ctx = game().ctx().unwrap();
        let mut kept = kept_best();
        assert_eq!(read_best(&mut kept, &ctx.storage), 0);
        write_best(&mut kept, &mut ctx.storage, 3).unwrap();
        assert_eq!(read_best(&mut kept, &ctx.storage), 3);
    }
    // ANCHOR_END: test_save

    // ANCHOR: test_kept
    #[test]
    fn a_damaged_best_score_is_recovered_and_never_written_over() {
        let mut ctx = game().ctx().unwrap();
        let mut kept = kept_best();
        write_best(&mut kept, &mut ctx.storage, 3).unwrap();
        ctx.storage.write("best", "(seeds_left: ").unwrap();

        // The one before it, from the copy the storage keeps.
        assert!(matches!(kept.read(&ctx.storage), Kept::Recovered(_)));
        let refused = write_best(&mut kept, &mut ctx.storage, 1);
        assert_eq!(refused, Err(KeepError::WouldOverwrite));

        // The game goes on from it, on purpose.
        kept.allow_overwrite();
        write_best(&mut kept, &mut ctx.storage, 4).unwrap();
        assert_eq!(read_best(&mut kept, &ctx.storage), 4);
    }
    // ANCHOR_END: test_kept

    // ANCHOR: test_forms
    #[test]
    fn the_saved_form_of_the_best_score_holds() {
        let files = [("v1_first.ron", include_str!("../saves/best/v1_first.ron"))];
        let sample = Best {
            version: Best::VERSION,
            seeds_left: 3,
        };
        check_saved_forms(files, &sample, write_save);
    }
    // ANCHOR_END: test_forms

    #[test]
    fn the_saved_form_of_the_garden_holds() {
        let files = [("v1_start.ron", include_str!("../saves/garden/v1_start.ron"))];
        check_saved_forms(files, &Save::new(&garden()), write_save);
    }

    #[test]
    fn a_harvest_of_version_1_reads_as_this_versions() {
        let files = [
            ("v1_five.ron", "(version:1,best:5)"),
            ("v2_five.ron", "(version:2,plots:5)"),
        ];
        let sample = Harvest {
            version: Harvest::VERSION,
            plots: 5,
        };
        check_saved_forms(files, &sample, write_save);
        assert_eq!(read_save(files[0].1), Ok(sample));
    }

    #[test]
    fn a_garden_comes_back_and_one_of_another_version_is_refused_not_read() {
        let mut ctx = game().ctx().unwrap();
        assert_eq!(kept_garden(&ctx.storage), Kept::Nothing);
        let save = Save::new(&garden());
        KeptSave::new(SAVE_KEY)
            .write(&mut ctx.storage, &save)
            .unwrap();
        assert_eq!(kept_garden(&ctx.storage), Kept::Save(save));
        ctx.storage
            .write(SAVE_KEY, "(version: 9, garden: ())")
            .unwrap();
        assert_eq!(
            kept_garden(&ctx.storage),
            Kept::OtherVersion(SaveError::Newer { found: 9, reads: 1 })
        );
    }

    #[test]
    fn a_garden_is_kept_as_the_window_closes_and_played_on() {
        let ctx = game().ctx().unwrap();
        let screen = Box::new(KeptGarden::open(&ctx));
        let mut left = screen.screen.garden.clone();
        let mut h = Harness::new(Game::new(ctx, screen, GameHooks::default()));
        h.act(UiAction::Right);
        h.system(SystemEvent::QuitRequested);

        left.apply(&Command::Right).unwrap();
        assert_eq!(KeptGarden::open(h.ctx()).screen.garden, left);
    }

    #[test]
    fn a_kept_garden_plays_and_looks_as_the_garden_does() {
        let shown = |open: fn(&Ctx<Data>) -> Box<dyn Screen<Data>>| {
            let ctx = game().ctx().unwrap();
            let screen = open(&ctx);
            let actions = screen.actions();
            let mut h = Harness::new(Game::new(ctx, screen, GameHooks::default()));
            h.act(UiAction::Right);
            (actions, h.screens(), h.snapshot())
        };
        let garden = shown(|ctx| Box::new(GardenScreen::new(&ctx.game.own)));
        assert!(garden.0.is_some());
        assert_eq!(shown(|ctx| Box::new(KeptGarden::open(ctx))), garden);
    }

    #[test]
    fn a_garden_that_cant_be_kept_says_so_in_the_log() {
        let mut ctx = game().ctx().unwrap();
        let newer = "(version: 9, garden: ())";
        ctx.storage.write(SAVE_KEY, newer).unwrap();
        KeptGarden::open(&ctx).stopping(&mut ctx);
        // The save of the newer build stays.
        assert_eq!(ctx.storage.read(SAVE_KEY), Ok(Some(newer.into())));
        let (logged, _) = ctx.take_log();
        assert!(
            logged
                .iter()
                .any(|line| line.text.contains("the garden was not saved")),
            "{logged:?}"
        );
    }

    // ANCHOR: test_files
    #[test]
    fn a_backed_up_garden_comes_back_from_the_file() {
        let mut h = Harness::start(game().start()).unwrap();
        let garden = garden();
        back_up(h.ctx_mut(), &garden).unwrap();
        h.wait(FRAME_DT);
        let [(name, text)] = h.offered() else {
            panic!("one file offered");
        };
        assert_eq!(name, "garden.ron");
        // The player picks that file again later.
        let picked = SystemEvent::FileChosen(ChosenFile::picked(name, text.as_str()));
        assert_eq!(restore(&picked), Some(Ok(garden)));
    }

    #[test]
    fn a_file_that_says_what_no_garden_can_be_is_refused() {
        // Six plots, 0 to 5, and a player at the 99th.
        let text = write_save(&Save::new(&garden())).unwrap();
        let edited = text.replace("at:0", "at:99");
        assert_ne!(text, edited);
        let picked = SystemEvent::FileChosen(ChosenFile::picked("garden.ron", edited.as_str()));
        let Some(Err(SaveError::Unreadable(why))) = restore(&picked) else {
            panic!("the file is refused");
        };
        assert!(why.contains("no plot 99 to stand at"), "{why}");
    }
    // ANCHOR_END: test_files

    // ANCHOR: test_bundle
    #[test]
    fn saves_come_back_from_a_bundle_with_a_verdict_each() {
        let mut ctx = game().ctx().unwrap();
        let save = Save::new(&garden());
        KeptSave::new(SAVE_KEY)
            .write(&mut ctx.storage, &save)
            .unwrap();
        let text = export_saves(&ctx.storage, &game().made()).unwrap();

        // On another computer, with no save yet.
        let mut other = game().ctx().unwrap();
        let plan = plan_saves(&text, &other.storage, &game().made()).unwrap();
        let entry = plan.entry(SAVE_KEY).unwrap();
        assert_eq!(entry.verdict, Verdict::Ready);
        assert!(!entry.replaces);
        assert_eq!(plan.mismatch, None);
        import_saves(&plan, &mut other.storage).unwrap();
        assert_eq!(kept_garden(&other.storage), Kept::Save(save));
    }
    // ANCHOR_END: test_bundle

    #[test]
    fn a_bundles_save_of_another_version_is_not_imported() {
        let mut ctx = game().ctx().unwrap();
        ctx.storage
            .write(SAVE_KEY, "(version: 9, garden: ())")
            .unwrap();
        let text = export_saves(&ctx.storage, &game().made()).unwrap();
        let mut other = game().ctx().unwrap();
        let plan = plan_saves(&text, &other.storage, &game().made()).unwrap();
        assert_eq!(
            plan.entry(SAVE_KEY).unwrap().verdict,
            Verdict::Incompatible { found: 9, wants: 1 }
        );
        let applied = import_saves(&plan, &mut other.storage).unwrap();
        assert_eq!(applied.written, Vec::<String>::new());
        assert_eq!(kept_garden(&other.storage), Kept::Nothing);
    }

    #[test]
    fn a_bundles_garden_that_cant_be_is_not_imported() {
        let mut ctx = game().ctx().unwrap();
        let text = write_save(&Save::new(&garden())).unwrap();
        ctx.storage
            .write(SAVE_KEY, &text.replace("at:0", "at:99"))
            .unwrap();
        let text = export_saves(&ctx.storage, &game().made()).unwrap();
        let other = game().ctx().unwrap();
        let plan = plan_saves(&text, &other.storage, &game().made()).unwrap();
        assert_eq!(plan.entry(SAVE_KEY).unwrap().verdict, Verdict::Unreadable);
    }

    // ANCHOR: settings
    #[test]
    fn a_changed_setting_is_kept_in_the_players_profile() {
        let mut ctx = game().ctx().unwrap();
        ctx.change_settings(|settings| settings.volumes.set(MUSIC, 40))
            .unwrap();
        assert_eq!(ctx.volume(MUSIC), 40);
        assert!(ctx.storage.read(SETTINGS_KEY).unwrap().is_some());
    }
    // ANCHOR_END: settings
}
