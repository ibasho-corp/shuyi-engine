//! A screen of widgets it knows only by their contract: the engine's menu
//! and question, and a widget of the game's own built by its kind's name,
//! side by side, measured, painted, handled and clicked through
//! `dyn Widget`.

use shuyi_platform::harness::Harness;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::{Hit, WidgetKey};
use shuyi_ui::frame::{EngineColor, GlyphBuffer};
use shuyi_ui::input::FrameInput;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{
    Ask, Handled, Menu, MenuItem, PaintCtx, Size, Widget, WidgetArgs, WidgetEvent, WidgetInput,
    WidgetKinds,
};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

/// A row of lamps, each switched by a click on it: the game's own widget.
struct Lamps {
    lit: Vec<bool>,
}

impl Lamps {
    fn build(args: &WidgetArgs) -> Result<Box<dyn Widget<Toy>>, String> {
        let lit = args.read()?;
        Ok(Box::new(Self { lit }))
    }
}

impl Widget<Toy> for Lamps {
    fn kind(&self) -> &'static str {
        "lamps"
    }

    fn key(&self) -> WidgetKey {
        WidgetKey(3)
    }

    fn measure(&self, _: &ToyCtx, _: Size) -> Size {
        let w = i32::try_from(self.lit.len()).unwrap_or(i32::MAX);
        Size { w, h: 1 }
    }

    fn handle(&mut self, _: &mut ToyCtx, input: &WidgetInput<'_, Action>) -> Handled {
        let hit = input.pointer.and_then(|p| p.clicked);
        let lamp = hit
            .filter(|h| h.widget == WidgetKey(3))
            .and_then(|h| usize::try_from(h.item).ok())
            .and_then(|i| self.lit.get_mut(i));
        let Some(lamp) = lamp else {
            return Handled::Unused;
        };
        *lamp = !*lamp;
        Handled::Event(WidgetEvent::Changed)
    }

    fn paint(&self, paint: &PaintCtx<'_, Toy>, buf: &mut GlyphBuffer) {
        let color = |e| paint.ctx.palette.engine(e);
        let (fg, bg) = (color(EngineColor::Text), color(EngineColor::Panel));
        for ((x, item), lit) in (paint.rect.x..).zip(0..).zip(&self.lit) {
            buf.print(x, paint.rect.y, if *lit { "*" } else { "." }, fg, bg);
            buf.hit_cells(Rect::new(x, paint.rect.y, 1, 1), self.key(), item);
        }
    }
}

/// The widgets left to right, one of them with the focus, and what each
/// told the screen, by its kind.
struct Shelf {
    widgets: Vec<Box<dyn Widget<Toy>>>,
    focus: usize,
    told: Vec<(&'static str, WidgetEvent)>,
}

impl Screen<Toy> for Shelf {
    fn name(&self) -> &'static str {
        "shelf"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        for (i, widget) in self.widgets.iter_mut().enumerate() {
            let handled = if i == self.focus {
                widget.update(ctx, input)
            } else {
                widget.handle(ctx, &WidgetInput::new(None, input.pointer()))
            };
            if let Some(event) = handled.event() {
                self.told.push((widget.kind(), event));
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let mut x = 0;
        for widget in &self.widgets {
            let room = Size {
                w: i32::from(buf.width()) - x,
                h: i32::from(buf.height()),
            };
            let Size { w, h } = widget.measure(ctx, room);
            widget.paint(&PaintCtx::new(ctx, Rect::new(x, 1, w, h)), buf);
            x += w + 1;
        }
    }
}

/// The shelf of a menu, a question and three lamps built from RON, the
/// widget at `focus` with the focus.
fn shelf(focus: usize) -> Harness<Toy> {
    let mut kinds = WidgetKinds::new();
    let args = WidgetArgs::from_ron("[false, false, false]").unwrap_or_else(|e| panic!("{e}"));
    let lamps = kinds
        .register("lamps", Lamps::build)
        .and_then(|()| kinds.build("lamps", &args));
    let lamps = lamps.unwrap_or_else(|e| panic!("{e}"));
    let menu = Menu::new(vec![MenuItem::new("Hoe"), MenuItem::new("Can")]);
    let answers = [
        (true, "options.leave.keep"),
        (false, "options.leave.discard"),
    ];
    let ask = Ask::new("options.question.keep", answers).keyed(WidgetKey(2));
    let screen = Shelf {
        widgets: vec![Box::new(menu.keyed(WidgetKey(1))), Box::new(ask), lamps],
        focus,
        told: Vec::new(),
    };
    let hooks = GameHooks::default();
    Harness::new(Game::new(toy::ctx(), Box::new(screen), hooks))
}

/// What the widgets told the screen so far.
fn told(h: &Harness<Toy>) -> Vec<(&'static str, WidgetEvent)> {
    let Some(shelf) = h.screen::<Shelf>() else {
        panic!("the shelf is the top screen");
    };
    shelf.told.clone()
}

/// A click in the middle of `item` of the widget keyed `key`.
fn click(h: &mut Harness<Toy>, key: u16, item: u32) {
    let hits = h.game().buffer().hits();
    let hit = hits
        .iter()
        .rev()
        .find(|hit| hit.widget == WidgetKey(key) && hit.item == item);
    let Some(&Hit { rect, .. }) = hit else {
        panic!("no item {item} of widget {key}: {hits:?}");
    };
    h.click(rect.x + rect.w / 2, rect.y + rect.h / 2);
}

#[test]
fn widgets_known_by_their_contract_are_laid_side_by_side() {
    let h = shelf(0);
    insta::assert_snapshot!(h.snapshot());
}

#[test]
fn each_is_clicked_under_its_own_key() {
    let mut h = shelf(0);
    click(&mut h, 3, 1);
    click(&mut h, 2, 1);
    click(&mut h, 1, 1);
    let expected = [
        ("lamps", WidgetEvent::Changed),
        ("question", WidgetEvent::Chosen(1)),
        ("menu", WidgetEvent::Chosen(1)),
    ];
    assert_eq!(told(&h), expected);
}

#[test]
fn the_one_with_the_focus_takes_the_frames_actions() {
    let mut h = shelf(1);
    h.keys("Right f");
    assert_eq!(told(&h), [("question", WidgetEvent::Chosen(1))]);
    let mut h = shelf(0);
    h.keys("Down f Escape");
    let expected = [
        ("menu", WidgetEvent::Chosen(1)),
        ("menu", WidgetEvent::Cancelled),
    ];
    assert_eq!(told(&h), expected);
}
