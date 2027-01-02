//! A screen of 2,000 slots in a slot grid, driven as a platform drives it:
//! the wheel, the keys and clicks, and what a frame of it draws.

use shuyi_assets::image::{ImageRect, Picture};
use shuyi_platform::harness::Harness;
use shuyi_ui::frame::GlyphBuffer;
use shuyi_ui::frame::glyph_buffer::Rect;
use shuyi_ui::frame::hit::{WidgetKey, grid_item};
use shuyi_ui::input::FrameInput;
use shuyi_ui::toy::{self, Action, Toy, ToyCtx};
use shuyi_ui::widgets::{Press, Size, SlotGrid, SlotView, slot_grid};
use shuyi_ui::{Game, GameHooks, Screen, Transition};

use super::mouse_buttons::bind;

const KEY: WidgetKey = WidgetKey(2);
/// 4 columns of 6 x 3 cells, 3 rows of them in view.
const ROOM: Rect = Rect::new(1, 1, 25, 9);

fn slot(ctx: &ToyCtx, index: usize) -> SlotView {
    let mut slot = SlotView::new();
    slot.picture = Some(Picture {
        image: ctx.game.card(),
        rect: ImageRect {
            x: 0,
            y: 0,
            w: 16,
            h: 16,
        },
    });
    slot.count = index.to_string();
    slot
}

/// The chest's screen, and what was chosen: the index, and whether the
/// game's Shift-like action was held.
struct Chest {
    grid: SlotGrid,
    chosen: Vec<(usize, bool)>,
}

impl Chest {
    fn told(&mut self, press: Option<Press<usize>>) {
        if let Some(press) = press {
            let shift = press.held.contains(Action::Info);
            self.chosen.push((press.value, shift));
        }
    }
}

impl Screen<Toy> for Chest {
    fn name(&self) -> &'static str {
        "chest"
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<Action>) -> Transition<Toy> {
        let press = self.grid.point(input.pointer(), |i| slot(ctx, i));
        self.told(press);
        for &action in &input.actions {
            let press = self.grid.handle(action, |i| slot(ctx, i));
            self.told(press);
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let view = self.grid.view(|i| slot(ctx, i));
        slot_grid::glyph::paint(ctx, &view, buf, ROOM);
    }
}

fn chest() -> Harness<Toy> {
    let room = Size {
        w: ROOM.w,
        h: ROOM.h,
    };
    let mut grid = SlotGrid::new(Size { w: 6, h: 3 }, room).keyed(KEY);
    grid.arrange(2000, |i| i, |_| true, |i| i);
    let screen = Chest {
        grid,
        chosen: Vec::new(),
    };
    let game = Game::new(toy::ctx(), Box::new(screen), GameHooks::default());
    let mut h = Harness::new(game);
    h.frame(&[], 0.016);
    h
}

fn screen(h: &Harness<Toy>) -> &Chest {
    h.screen::<Chest>()
        .unwrap_or_else(|| panic!("no chest: {:?}", h.screens()))
}

/// The focused entry and the rows in view, the focus among them.
fn focus(h: &Harness<Toy>) -> (usize, core::ops::Range<usize>) {
    let grid = &screen(h).grid;
    let shown = grid.shown_rows();
    let focus = grid.focus().unwrap_or_else(|| panic!("no focus"));
    assert!(shown.contains(&(focus / 4)), "{focus} out of {shown:?}");
    (focus, shown)
}

#[test]
fn a_frame_of_two_thousand_slots_draws_the_twelve_in_view() {
    let h = chest();
    assert_eq!(h.game().buffer().sprites().len(), 12);
}

#[test]
fn the_wheel_and_the_arrows_keep_the_focus_in_view() {
    let mut h = chest();
    h.click_hit(KEY, grid_item(1, 1));
    assert_eq!(focus(&h), (5, 0..3));
    h.wheel(-4);
    assert_eq!(focus(&h), (17, 4..7));
    h.wheel(1);
    assert_eq!(focus(&h), (17, 3..6));
    h.keys("Down Down Right");
    assert_eq!(focus(&h), (26, 4..7));
    h.keys("Up Up Up Up Left");
    assert_eq!(focus(&h), (9, 2..5));
    assert_eq!(h.game().buffer().sprites().len(), 12);
}

#[test]
fn a_click_yields_its_slot_once_and_a_shift_click_says_so() {
    let mut h = chest();
    bind(&mut h, Action::Info, "Shift");
    h.click_hit(KEY, grid_item(2, 3));
    assert_eq!(screen(&h).chosen, [(11, false)]);
    let (x, y) = h.game().buffer().hit_center(KEY, grid_item(0, 2)).unwrap();
    h.click_holding(x, y, "Shift");
    assert_eq!(screen(&h).chosen, [(11, false), (2, true)]);
}

#[test]
fn a_grid_scrolled_to_its_middle_snapshot() {
    let mut h = chest();
    h.point(40, 40).wheel(-250);
    insta::assert_snapshot!(h.snapshot());
}
