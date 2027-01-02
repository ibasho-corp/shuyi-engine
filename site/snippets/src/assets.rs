//! Chapter 3, assets and formats: the garden's plan as a kind of asset of
//! the game's own, read from `files/garden.ron` through the format
//! registry, the bundle's layers, a player's mod laid over the game's
//! files, and the plan reloading as its file changes.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use shuyi::assets::Formats;
use shuyi::assets::content_parts::{ContentParts, Loaded};
use shuyi::assets::format::AssetKind;
use shuyi::assets::hot::Hot;
use shuyi::assets::ron::{Ron, parse_ron};
use shuyi::assets::table::{Row, RowRef, Table, TableSet};
use shuyi::prelude::*;

// ANCHOR: kind
/// The garden's plan: a kind of asset of the game's own, plain data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// How many plots the garden has.
    pub plots: u8,
    /// How many seeds the player starts with.
    pub seeds: u32,
    /// How often a seed grows, in percent.
    pub grow_percent: u8,
}

impl AssetKind for Plan {
    const NAME: &'static str = "garden plan";
}
// ANCHOR_END: kind

impl Plan {
    /// A plan of `plots` plots, `seeds` seeds and a `grow_percent` chance.
    pub fn new(plots: u8, seeds: u32, grow_percent: u8) -> Self {
        Self {
            plots,
            seeds,
            grow_percent,
        }
    }
}

// ANCHOR: formats
/// The formats the game reads its files with: the short path's, and a
/// RON file for its plan.
pub fn formats() -> Formats {
    let mut formats = BasicData::<UiAction, Plan>::formats();
    // The first format of its kind: never refused.
    let _ = formats.register(Ron::<Plan>::new());
    formats
}

/// Reads the game's own part, its plan, from `garden.ron` (the id needs
/// no extension: the registry finds the file a format of the kind reads),
/// then checks what the format can't.
pub fn read_plan(bundle: &Bundle) -> Result<Plan, Vec<ContentError>> {
    let plan = formats().load::<Plan>(bundle, "garden")?;
    if plan.grow_percent > 100 {
        let file = bundle.display_path("garden.ron");
        return Err(vec![ContentError::new(file, "grow_percent is over 100")]);
    }
    Ok(plan)
}
// ANCHOR_END: formats

/// A crop: a row of the game's own table.
// ANCHOR: rows
#[derive(Debug, Serialize, Deserialize)]
pub struct Crop {
    /// What other rows call it.
    pub id: String,
    /// The crop it turns into, if it does.
    pub grows_into: Option<RowRef<Crop>>,
}

impl Row for Crop {
    const NAME: &'static str = "crop";

    fn id(&self) -> &str {
        &self.id
    }
}
// ANCHOR_END: rows

/// Reads every table of the game, or gives every problem in them.
// ANCHOR: tables
pub fn read_tables(bundle: &Bundle) -> Result<TableSet, Vec<ContentError>> {
    let mut formats = Formats::new();
    // The first format of its kind: never refused.
    let _ = formats.register(Ron::<Table<Crop>>::new());
    TableSet::load(&formats, bundle)
        .file::<Crop>("crops")
        .finish()
}
// ANCHOR_END: tables

// ANCHOR: parts
/// What the market pays for each crop, by its id.
pub struct Prices(pub BTreeMap<String, u32>);

/// Reads the prices, each of a crop the tables have.
fn read_prices(bundle: &Bundle, tables: &TableSet) -> Result<Prices, Vec<ContentError>> {
    let (file, text) = bundle.source("prices.ron").map_err(|e| vec![e])?;
    let prices: BTreeMap<String, u32> = parse_ron(&file, &text).map_err(|e| vec![e])?;
    let crops = tables.table::<Crop>();
    let unknown = |id: &&String| crops.is_none_or(|crops| crops.find(id).is_none());
    let errors: Vec<_> = prices
        .keys()
        .filter(unknown)
        .map(|id| {
            let key = format!("\"{id}\"");
            ContentError::new(&file, format!("no crop {key}")).near(&text, &key)
        })
        .collect();
    if errors.is_empty() {
        Ok(Prices(prices))
    } else {
        Err(errors)
    }
}

/// Every value of the game that reads another, in the order they need.
pub fn read_market(bundle: &Bundle) -> Result<Loaded, Vec<ContentError>> {
    let parts = ContentParts::new()
        .part(read_prices)
        .part(read_tables)
        .build()?;
    Ok(parts.load(bundle)?)
}
// ANCHOR_END: parts

// ANCHOR: hot
/// The garden's plan, reloading as its file changes. A screen reads it from
/// the context, as it reads any module's state.
pub struct HotPlan {
    /// The plan: reads like a `Plan`.
    pub plan: Hot<Plan>,
}

impl HotPlan {
    /// The plan of `bundle`, or every problem with it.
    pub fn new(bundle: &Bundle) -> Result<Self, Vec<ContentError>> {
        let plan = Hot::load(&Arc::new(formats()), bundle, "garden")?;
        Ok(Self { plan })
    }
}

impl<G: GameData> Module<G> for HotPlan {
    fn name(&self) -> &'static str {
        "hot_plan"
    }

    fn install(&mut self, install: &mut Install<'_, G>) {
        install.hook(Hook::Reloaded);
    }

    fn reloaded(&mut self, ctx: &mut Ctx<G>, changed: &[String]) {
        // A broken file keeps the old plan, and shows its error.
        let reload = self.plan.refresh(changed);
        ctx.note_reload(self.plan.id(), &reload);
    }
}
// ANCHOR_END: hot

#[cfg(test)]
mod tests {
    use shuyi::assets::hot::Reload;
    use shuyi::prelude::Layer;

    use super::*;
    use crate::game;

    #[test]
    fn a_hot_plan_follows_its_file_and_keeps_the_last_good_one() {
        let plan =
            |plots: u32| format!("(plots: {plots}, seeds: 20, grow_percent: 50)").into_bytes();
        let files = BTreeMap::from([("garden.ron".to_owned(), plan(12))]);
        let layer = Layer::owned("assets".to_owned(), files).unwrap();
        let bundle = Bundle::new(vec![layer]);
        let mut hot = HotPlan::new(&bundle).unwrap();
        assert_eq!(*hot.plan, Plan::new(12, 20, 50));
        assert!(bundle.replace("garden.ron", plan(14)));
        let changed = ["garden.ron".to_owned()];
        assert_eq!(hot.plan.refresh(&changed), Reload::Reloaded);
        assert_eq!(*hot.plan, Plan::new(14, 20, 50));
        assert!(bundle.replace("garden.ron", b"(plots".to_vec()));
        assert!(matches!(hot.plan.refresh(&changed), Reload::Failed(_)));
        assert_eq!(*hot.plan, Plan::new(14, 20, 50));
    }

    #[test]
    fn a_game_with_the_module_shows_a_broken_plan_until_a_good_one() {
        let good = b"(plots: 12, seeds: 20, grow_percent: 50)".to_vec();
        let files = BTreeMap::from([("garden.ron".to_owned(), good.clone())]);
        let layer = Layer::owned("assets".to_owned(), files).unwrap();
        let bundle = Bundle::new(vec![layer]);
        let basic = game();
        let running = basic.game(basic.ctx().unwrap()).unwrap();
        let mut running = running.with_module(HotPlan::new(&bundle).unwrap()).unwrap();
        // After the engine's own `basic_reload`, in a build with debug tools.
        let hot_plan = running.modules().last().unwrap();
        assert_eq!(hot_plan.name, "hot_plan");
        assert_eq!(hot_plan.hooks, [Hook::Reloaded]);
        let changed = ["garden.ron".to_owned()];
        assert!(bundle.replace("garden.ron", b"(plots".to_vec()));
        running.reloaded(&changed);
        let errors = running.ctx().reload_errors();
        assert!(errors[0].contains("assets/garden.ron"), "{errors:?}");
        assert!(bundle.replace("garden.ron", good));
        running.reloaded(&changed);
        let errors = running.ctx().reload_errors();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn a_crop_names_another_and_a_misspelled_one_is_told_at_its_place() {
        let bundle = |text: &str| {
            let files = BTreeMap::from([("crops.ron".to_owned(), text.as_bytes().to_vec())]);
            Bundle::new(vec![Layer::owned("files".to_owned(), files).unwrap()])
        };
        let good = "[\n(id: \"seedling\", grows_into: Some(\"tomato\")),\n(id: \"tomato\", grows_into: None),\n]";
        let set = read_tables(&bundle(good)).unwrap();
        let crops = set.table::<Crop>().unwrap();
        let seedling = crops.get(crops.find("seedling").unwrap()).unwrap();
        let grown = seedling.grows_into.as_ref().and_then(RowRef::row).unwrap();
        assert_eq!(set.get(grown).unwrap().id, "tomato");
        // The message the chapter shows.
        let bad = "[\n(id: \"tomato\", grows_into: None),\n(id: \"sprig\", grows_into: Some(\"tomatto\")),\n]";
        let errors = read_tables(&bundle(bad)).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(
            errors[0].to_string(),
            "files/crops.ron:3:32: no crop \"tomatto\""
        );
    }

    #[test]
    fn prices_are_read_after_the_crops_and_not_checked_when_those_are_broken() {
        let bundle = |crops: &str, prices: &str| {
            let files = [("crops.ron", crops), ("prices.ron", prices)];
            let files = files.map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()));
            let layer = Layer::owned("files".to_owned(), BTreeMap::from(files)).unwrap();
            Bundle::new(vec![layer])
        };
        let crops = "[(id: \"tomato\", grows_into: None)]";
        let good = bundle(crops, "{\"tomato\": 3}");
        let mut market = read_market(&good).unwrap();
        assert_eq!(market.get::<Prices>().0["tomato"], 3);
        assert!(good.replace("prices.ron", b"{\"tomato\": 4}".to_vec()));
        let new = market.reload(&good, &["prices.ron".to_owned()]).unwrap();
        assert!(new.has::<Prices>() && !new.has::<TableSet>());
        assert_eq!(market.get::<Prices>().0["tomato"], 4);

        let errors = |crops, prices| read_market(&bundle(crops, prices)).unwrap_err();
        let unknown = errors(crops, "{\n\"leek\": 3}");
        assert_eq!(unknown.len(), 1, "{unknown:?}");
        let shown = unknown[0].to_string();
        assert_eq!(shown, "files/prices.ron:2: no crop \"leek\"");
        // The line of its own key, not of a key that holds its letters.
        let inside = errors(crops, "{\n\"tomato\": 3,\n\"mat\": 2}");
        assert_eq!(inside.len(), 1, "{inside:?}");
        let shown = inside[0].to_string();
        assert_eq!(shown, "files/prices.ron:3: no crop \"mat\"");
        let broken = errors("[(id: 3)]", "{\"tomato\": 3}");
        assert_eq!(broken.len(), 1, "{broken:?}");
        assert_eq!(broken[0].file, "files/crops.ron");
    }

    // ANCHOR: layers
    #[test]
    fn a_mod_laid_over_the_games_files_replaces_its_plan() {
        let files = BTreeMap::from([(
            "garden.ron".to_owned(),
            b"(plots: 12, seeds: 20, grow_percent: 50)".to_vec(),
        )]);
        let layer = Layer::owned("mods/big-garden".to_owned(), files).unwrap();
        // The first layer that has a file gives it.
        let bundle = Bundle::new(vec![layer, game().bundle().layers()[0]]);
        assert_eq!(read_plan(&bundle), Ok(Plan::new(12, 20, 50)));
        // Every other file still comes from the game's own layer.
        assert!(bundle.has("en.ron"));
    }
    // ANCHOR_END: layers

    #[test]
    fn a_game_written_in_chinese_names_its_wide_set_in_its_code() {
        use shuyi::prelude::text::{CellWidths, Lang, LangCode, SourceLang};
        let ui = BTreeMap::from([("menu.title".to_owned(), "“开始”".to_owned())]);
        let zh = LangCode::new("zh-Hans").unwrap();
        // ANCHOR: source_lang
        let source = SourceLang::new(zh.clone(), "简体中文")
            .with_wide_font("zh-Hans")
            .with_wide_punctuation(true);
        let lang = Lang::new(ui, BTreeMap::new()).with_source_lang(source);
        // ANCHOR_END: source_lang
        let widths = lang.widths(&zh, &CellWidths::wide(['开', '始']));
        assert_eq!(widths.wide_font(), Some("zh-Hans"));
        let title = lang.source_text("menu.title").unwrap();
        assert_eq!(shuyi::prelude::text::text_width(title, &widths), 8);
    }

    #[test]
    fn a_plan_that_cant_be_is_refused_naming_its_file() {
        let files = BTreeMap::from([(
            "garden.ron".to_owned(),
            b"(plots: 6, seeds: 9, grow_percent: 140)".to_vec(),
        )]);
        let layer = Layer::owned("mods/broken".to_owned(), files).unwrap();
        let errors = read_plan(&Bundle::new(vec![layer])).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        let shown = errors[0].to_string();
        assert!(shown.contains("mods/broken/garden.ron"), "{shown}");
        // A seed that always grows is a plan.
        let files = BTreeMap::from([(
            "garden.ron".to_owned(),
            b"(plots: 6, seeds: 9, grow_percent: 100)".to_vec(),
        )]);
        let layer = Layer::owned("mods/sure".to_owned(), files).unwrap();
        assert_eq!(
            read_plan(&Bundle::new(vec![layer])),
            Ok(Plan::new(6, 9, 100))
        );
    }
}
