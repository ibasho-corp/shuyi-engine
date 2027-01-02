//! A toy farm whose content loads as parts (`shuyi_assets::content_parts`):
//! at once, in steps behind its card (`Start::in_steps`), and again after a
//! file changed, through a module.

use std::collections::BTreeMap;
use std::sync::Arc;

use shuyi_assets::ContentError;
use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::content_parts::{ContentLoader, ContentParts, ContentStep, Loaded};
use shuyi_assets::hot::Reload;
use shuyi_platform::Millis;
use shuyi_platform::app::{App, Card, Progress, Start};
use shuyi_platform::harness::{FRAME_DT, Harness};
use shuyi_platform::headless::{HeadlessPlatform, Presented};
use shuyi_ui::module::{Hook, Install, Module};
use shuyi_ui::toy::{self, Toy, ToyCtx};

use super::session::look;

struct Items(Vec<String>);
struct Shops(Vec<String>);

fn read(bundle: &Bundle, file: &str) -> Result<(String, Vec<String>), Vec<ContentError>> {
    let (shown, text) = bundle.source(file).map_err(|e| vec![e])?;
    Ok((shown, text.lines().map(ToOwned::to_owned).collect()))
}

fn items(bundle: &Bundle) -> Result<Items, Vec<ContentError>> {
    Ok(Items(read(bundle, "items.txt")?.1))
}

fn shops(bundle: &Bundle, items: &Items) -> Result<Shops, Vec<ContentError>> {
    let (shown, sold) = read(bundle, "shops.txt")?;
    match sold.iter().find(|id| !items.0.contains(id)) {
        Some(id) => Err(vec![ContentError::new(shown, format!("no item {id}"))]),
        None => Ok(Shops(sold)),
    }
}

fn farm() -> ContentLoader {
    let parts = ContentParts::new().part(shops).part(items);
    parts.build().unwrap_or_else(|e| panic!("{e}"))
}

/// The farm's files, its shops selling `sold`.
fn folder(sold: &str) -> Layer {
    let files = [("items.txt", "egg\nfig"), ("shops.txt", sold)];
    let files = files.map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()));
    Layer::owned("farm".to_owned(), BTreeMap::from(files)).unwrap_or_else(|e| panic!("{e}"))
}

/// The farm, in the context's state, following its files.
struct Farm(Arc<Shops>, Loaded, Bundle);

impl Module<Toy> for Farm {
    fn name(&self) -> &'static str {
        "farm"
    }

    fn install(&mut self, install: &mut Install<'_, Toy>) {
        install.hook(Hook::Reloaded);
        install.state(Arc::clone(&self.0));
    }

    fn reloaded(&mut self, ctx: &mut ToyCtx, changed: &[String]) {
        let reload = self.1.reload(&self.2, changed);
        ctx.note_reload("farm", &Reload::from(&reload));
        if reload.is_ok_and(|new| new.has::<Shops>())
            && let Some(shops) = ctx.module_state_mut::<Arc<Shops>>()
        {
            *shops = self.1.get();
        }
    }
}

/// What the running game's shops sell.
fn sold(ctx: &ToyCtx) -> Vec<String> {
    let shops = ctx.module_state::<Arc<Shops>>();
    shops.map_or_default(|shops| shops.0.clone())
}

/// The toy on the farm of `layer`, loaded a part a step behind its card.
fn start(layer: Layer) -> Start<Toy> {
    Start::in_steps(Card::text("Farm"), look, move |setup| {
        let mut ctx = Some(setup.ctx(toy::ctx()));
        let bundle = Bundle::new(vec![layer]);
        let mut load = farm().start(&bundle);
        move || match load.step() {
            ContentStep::Of { done, of } => Progress::Of { done, of },
            ContentStep::Done(Err(problems)) => Progress::done(Err(problems.to_string())),
            ContentStep::Done(Ok(loaded)) => {
                let game = ctx.take().map(toy::game_on);
                let game = game.ok_or_else(|| "loaded twice".to_owned());
                let farm = Farm(loaded.get(), loaded, bundle.clone());
                Progress::done(game.and_then(|game| {
                    let game = game.with_module(farm);
                    game.map_err(|error| error.to_string())
                }))
            }
        }
    })
}

#[test]
fn a_farm_loads_in_steps_behind_its_card_and_follows_its_files() {
    let layer = folder("egg");
    let at_once = farm().load(&Bundle::new(vec![layer])).unwrap();
    let mut h = Harness::start(start(layer)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(h.app().load_steps(), 2, "a part a step");
    assert_eq!(sold(h.ctx()), at_once.get::<Shops>().0);

    h.change_file(layer, "shops.txt", b"egg\nnut".to_vec());
    h.wait(FRAME_DT);
    assert_eq!(
        h.platform().reload_errors(),
        ["farm/shops.txt: no item nut"]
    );
    assert_eq!(sold(h.ctx()), ["egg"]);

    h.change_file(layer, "shops.txt", b"egg\nfig".to_vec());
    h.wait(FRAME_DT);
    assert_eq!(h.platform().reload_errors(), [] as [String; 0]);
    assert_eq!(sold(h.ctx()), ["egg", "fig"]);
}

#[test]
fn a_broken_farm_shows_its_problems_in_place_of_the_game() {
    let layer = folder("nut");
    let mut app = App::new(start(layer));
    let mut p = HeadlessPlatform::new();
    let _ = app.frame(&mut p, Millis(0));
    let _ = app.frame(&mut p, Millis(16));
    let problems = farm().load(&Bundle::new(vec![layer])).unwrap_err();
    let shown = Presented::Errors(problems.to_string());
    assert_eq!(p.last_frame(), Some(&shown));
}
