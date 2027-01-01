//! A host whose pages swap while its nav and its header stay (ticket
//! 4132), through the Harness: by keys and by clicks, the game's own hook
//! every frame, the engine's Options as a page, and a page that draws past
//! its region.

use std::any::Any;
use std::cell::Cell as Shared;
use std::rc::Rc;

use insta::assert_snapshot;
use shuyi_core::StateHash;
use shuyi_platform::harness::Harness;
use shuyi_ui::frame::{
    Cell, ConsoleSpec, EngineColor, GlyphBuffer, Hit, Layer, Overlay, Rect, WidgetKey, grid_item,
};
use shuyi_ui::screens::BACK_WIDGET;
use shuyi_ui::screens::options::{LeaveChoice, OptionsScreen};
use shuyi_ui::screens::pages::{HOST_BACK_WIDGET, NAV_WIDGET, PageHost, PageLayout};
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::{Ctx, FrameInput, Game, GameHooks, Screen, Transition};

/// A page that counts Info and draws `mark` in a corner, and far past
/// every side of its region.
struct Counter {
    mark: &'static str,
    count: u64,
}

impl Counter {
    fn boxed(mark: &'static str) -> Box<dyn Screen<Toy>> {
        Box::new(Self { mark, count: 0 })
    }
}

impl Screen<Toy> for Counter {
    fn name(&self) -> &'static str {
        "counter"
    }

    fn actions(&self) -> Option<Vec<Action>> {
        Some(vec![Action::Info])
    }

    fn update(&mut self, _: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        if input.actions.contains(&Action::Info) {
            self.count += 1;
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let color = |c| ctx.palette.engine(c);
        let (ink, paper) = (color(EngineColor::Text), color(EngineColor::Panel));
        buf.fill_rect(Rect::new(-50, -50, 200, 200), Cell::new('~', ink, paper));
        buf.print(-3, 1, "past the left side and the right side", ink, paper);
        buf.print(1, 0, &format!("{} {}", self.mark, self.count), ink, paper);
        buf.add_overlay(Overlay::new(Rect::new(-40, 40, 900, 4), ink, Layer::Over));
        buf.hit(Rect::new(-500, -500, 2000, 2000), WidgetKey(0), 0);
    }

    fn state_hash(&self) -> Option<StateHash> {
        Some(StateHash(self.count))
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

/// The nav under a header of two rows, the page in the cells after the
/// 16th column, one short of the frame's right and bottom sides.
fn beside(console: ConsoleSpec) -> PageLayout {
    let (cols, rows) = (i32::from(console.cols), i32::from(console.rows));
    PageLayout::new((0, 2), Rect::new(16, 2, cols - 17, rows - 3))
}

/// A header that shows how many frames the hook has run, `frames`.
fn header(frames: &Rc<Shared<u32>>) -> impl Fn(&Ctx<Toy>, &mut GlyphBuffer) + use<> {
    let frames = Rc::clone(frames);
    move |ctx, buf| {
        let color = |c| ctx.palette.engine(c);
        let (ink, paper) = (color(EngineColor::Text), color(EngineColor::Background));
        buf.print(1, 0, &format!("Gold {}", frames.get()), ink, paper);
    }
}

/// The host over the toy's home, on a console of `cols` by `rows` cells,
/// its hook counting in the counter given.
fn harness(host: PageHost<Toy>, cols: u16, rows: u16) -> (Harness<Toy>, Rc<Shared<u32>>) {
    let frames = Rc::new(Shared::new(0));
    let count = Rc::clone(&frames);
    let host = host
        .with_header(header(&frames))
        .every_frame(move |_, _| count.set(count.get() + 1));
    let mut game = Toy::default();
    game.console = ConsoleSpec::text(cols, rows);
    let mut ctx = Ctx::new(game).unwrap_or_else(|missing| panic!("{missing:?}"));
    ctx.use_layout(toy::RIGHT_HANDED);
    ctx.debug_tools = true;
    let mut game = Game::new(ctx, Box::new(toy::Home::default()), GameHooks::default());
    game.push(Box::new(host));
    (Harness::new(game), frames)
}

/// Two counters, called Menu and Levels, on the toy's own console.
fn two_counters() -> (Harness<Toy>, Rc<Shared<u32>>) {
    let host = PageHost::new(beside, "menu.title", Counter::boxed("one"))
        .with_page("levels.title", Counter::boxed("two"));
    harness(host, 40, 20)
}

fn mark(h: &Harness<Toy>) -> (&'static str, u64) {
    let page = h
        .screen::<Counter>()
        .unwrap_or_else(|| panic!("a counter is shown"));
    (page.mark, page.count)
}

fn row(h: &Harness<Toy>, y: i32) -> String {
    let buf = h.game().buffer();
    let cells = (0..i32::from(buf.width())).filter_map(|x| buf.get(x, y));
    cells.map(|c| c.glyph).collect()
}

/// The centre pixel of the last hit area of `widget`'s `item`.
fn centre_of(h: &Harness<Toy>, widget: WidgetKey, item: u32) -> (i32, i32) {
    let hits = h.game().buffer().hits();
    let hit: &Hit = hits
        .iter()
        .rev()
        .find(|hit| hit.widget == widget && hit.item == item)
        .unwrap_or_else(|| panic!("no hit {widget:?} {item}: {hits:?}"));
    (hit.rect.x + hit.rect.w / 2, hit.rect.y + hit.rect.h / 2)
}

fn click(h: &mut Harness<Toy>, widget: WidgetKey, item: u32) {
    let (x, y) = centre_of(h, widget, item);
    h.click(x, y);
}

#[test]
fn choosing_an_entry_swaps_the_page_and_the_rest_stays() {
    let (mut h, frames) = two_counters();
    assert_eq!(h.screens(), ["home", "page_host"]);
    assert_eq!(mark(&h), ("one", 0));
    h.keys("f").act(Action::Info).act(Action::Info);
    assert_eq!(mark(&h), ("one", 2));
    h.keys("d Down f").act(Action::Info);
    assert_eq!(mark(&h), ("two", 1));
    // The header is there, and its count goes on.
    assert!(frames.get() > 0);
    assert!(row(&h, 0).starts_with(&format!(" Gold {}", frames.get())));
    // The first page kept its own state while it wasn't shown.
    h.keys("d");
    assert_eq!(mark(&h), ("one", 2));
    assert_eq!(h.screens(), ["home", "page_host"]);
}

#[test]
fn the_hook_runs_every_frame_whatever_page_is_shown() {
    let (mut h, frames) = two_counters();
    for script in ["Down", "f", "d"] {
        h.keys(script);
        let (before, from) = (frames.get(), h.frame_count());
        h.wait(0.5);
        let passed = h.frame_count() - from;
        assert!(passed > 1);
        assert_eq!(frames.get() - before, passed, "after {script}");
    }
}

#[test]
fn cancel_goes_back_then_leaves_the_host() {
    let (mut h, _) = two_counters();
    h.keys("Down f");
    assert_eq!(mark(&h).0, "two");
    h.clear_audio().keys("d");
    assert_eq!(mark(&h).0, "one");
    assert_eq!(h.sounds(), ["ui_cancel"]);
    h.keys("d");
    assert_eq!(h.screens(), ["home"]);
}

#[test]
fn the_nav_and_the_page_take_clicks() {
    let (mut h, _) = two_counters();
    click(&mut h, NAV_WIDGET, 1);
    assert_eq!(mark(&h).0, "two");
    // The keys are the page's from then on.
    h.act(Action::Info);
    assert_eq!(mark(&h), ("two", 1));
    click(&mut h, NAV_WIDGET, 0);
    assert_eq!(mark(&h).0, "one");
}

#[test]
fn the_hosts_back_mark_goes_back_then_leaves_by_clicks_alone() {
    let (mut h, _) = two_counters();
    // `beside` gives the mark no place.
    let marks = |h: &Harness<Toy>| {
        let hits = h.game().buffer().hits();
        (hits.iter().filter(|hit| hit.widget == HOST_BACK_WIDGET)).count()
    };
    assert_eq!(marks(&h), 0);

    let layout = |console| beside(console).with_back((0, 11));
    let host = PageHost::new(layout, "menu.title", Counter::boxed("first")).with_page(
        "levels.title",
        Box::new(OptionsScreen::new(toy::option_rows)),
    );
    (h, _) = harness(host, 60, 20);
    click(&mut h, NAV_WIDGET, 1);
    assert!(h.screen::<OptionsScreen<Toy>>().is_some());
    assert_eq!(marks(&h), 1);
    // The page's own mark goes back to the page before, on the nav.
    click(&mut h, BACK_WIDGET, 0);
    assert_eq!(mark(&h).0, "first");
    assert_eq!(h.screens(), ["home", "page_host"]);
    // The host's goes from the page to the nav, and from there leaves.
    click(&mut h, NAV_WIDGET, 0);
    h.clear_audio();
    click(&mut h, HOST_BACK_WIDGET, 0);
    assert_eq!(h.screens(), ["home", "page_host"]);
    click(&mut h, HOST_BACK_WIDGET, 0);
    assert_eq!(h.screens(), ["home"]);
    assert_eq!(h.sounds(), ["ui_cancel", "ui_cancel"]);
}

#[test]
fn the_state_hash_is_that_of_the_page_shown() {
    let (mut h, _) = two_counters();
    let hash = |h: &Harness<Toy>| h.game().state_hash();
    assert_eq!(hash(&h), Some(StateHash(0)));
    h.keys("f").act(Action::Info);
    assert_eq!(hash(&h), Some(StateHash(1)));
}

/// The options in a region of 48 by 24 cells, after a counter.
fn with_options() -> Harness<Toy> {
    let layout = |_: ConsoleSpec| PageLayout::new((0, 2), Rect::new(16, 2, 48, 24));
    let options = OptionsScreen::new(toy::option_rows);
    let host = PageHost::new(layout, "menu.title", Counter::boxed("one"))
        .with_page("options.title", Box::new(options));
    harness(host, 64, 26).0
}

const THEME: &str = "options.row.theme";

fn options(h: &Harness<Toy>) -> &OptionsScreen<Toy> {
    h.screen()
        .unwrap_or_else(|| panic!("the options are shown"))
}

#[test]
fn the_engines_options_work_as_a_page_by_keys_and_by_clicks() {
    let mut keys = with_options();
    let before = keys.ctx().settings().theme;
    keys.keys("Down f");
    while options(&keys).focus(keys.ctx()) != THEME {
        keys.keys("Down");
    }
    keys.keys("f");
    let theme = keys.ctx().settings().theme;
    assert_ne!(theme, before);

    let mut clicks = with_options();
    click(&mut clicks, NAV_WIDGET, 1);
    let view = options(&clicks).view(clicks.ctx());
    let row = view.rows.iter().position(|r| r.key == THEME).unwrap();
    click(&mut clicks, WidgetKey(0), grid_item(row, 0));
    assert_eq!(options(&clicks).focus(clicks.ctx()), THEME);
    assert_eq!(clicks.ctx().settings().theme, theme);

    // It reads Cancel itself, to ask about the change; once kept, its pop
    // goes back to the first page, and the host stays.
    for h in [&mut keys, &mut clicks] {
        h.keys("d");
        assert_eq!(options(h).leaving(), Some(LeaveChoice::Back));
        h.keys("Up Up f");
        assert_eq!(mark(h).0, "one");
        assert_eq!(h.screens(), ["home", "page_host"]);
        assert_eq!(h.ctx().settings().theme, theme);
    }
}

#[test]
fn the_options_page_snapshot() {
    let mut h = with_options();
    h.keys("Down f");
    assert_snapshot!(h.snapshot());
}

#[test]
fn a_page_that_draws_past_its_region_leaves_the_frame_around_it() {
    let (mut h, _) = two_counters();
    let buf = h.game().buffer();
    let region = beside(buf.spec()).page;
    let px = Rect::new(16 * 8, 2 * 16, 23 * 8, 17 * 16);
    for y in 0..20 {
        for x in 0..40 {
            let stray = buf.get(x, y).is_some_and(|c| c.glyph == '~');
            assert!(!stray || region.contains(x, y), "{x}, {y}");
        }
    }
    for overlay in buf.overlays() {
        assert_eq!(overlay.rect.intersect(&px), Some(overlay.rect));
    }
    let page: Vec<Rect> = (buf.hits().iter())
        .filter(|hit| hit.widget != NAV_WIDGET)
        .map(|hit| hit.rect)
        .collect();
    assert_eq!(page, [px]);
    h.keys("f");
    assert_snapshot!(h.snapshot());
}

/// A page's picture is in the nav beside its label (ticket 4130).
#[test]
fn a_page_has_a_picture_in_the_nav() {
    let ctx = shuyi_ui::toy::ctx();
    let picture = shuyi_assets::image::Picture {
        image: ctx.game.card(),
        rect: shuyi_assets::image::ImageRect {
            x: 0,
            y: 0,
            w: 16,
            h: 16,
        },
    };
    let host = PageHost::new(
        |_| PageLayout::new((0, 0), Rect::new(20, 0, 10, 10)),
        "options.title",
        Box::new(OptionsScreen::new(toy::option_rows)),
    )
    .with_page_picture(picture);
    let game = Game::new(ctx, Box::new(host), GameHooks::default());
    let mut h = Harness::new(game);
    h.frame(&[], 0.02);
    assert_eq!(h.game().buffer().sprites().len(), 1);
}
