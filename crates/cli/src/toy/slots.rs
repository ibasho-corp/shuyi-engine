//! The screen of `bench`'s fixtures `slots-100` and `slots-2000`: a slot
//! grid drawn each frame, whose cost must not grow with its list.

use shuyi_assets::image::{ImageRect, Picture};
use shuyi_ui::Game;
use shuyi_ui::frame::glyph_buffer::{GlyphBuffer, Rect};
use shuyi_ui::screen::{FrameInput, Screen, Transition};
use shuyi_ui::toy::{self, Toy, ToyCtx};
use shuyi_ui::widgets::{Size, SlotGrid, SlotView, slot_grid};

/// The grid's cells: the Playdate's console, the smaller of the two.
const ROOM: Rect = Rect::new(0, 0, 50, 15);

struct Slots(SlotGrid);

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
    // The same digits in view however long the list is.
    slot.count = (index % 100).to_string();
    slot
}

impl Screen<Toy> for Slots {
    fn name(&self) -> &'static str {
        "slots"
    }

    fn update(&mut self, ctx: &mut ToyCtx, input: &FrameInput<toy::Action>) -> Transition<Toy> {
        self.0.point(input.pointer(), |i| slot(ctx, i));
        for &action in &input.actions {
            self.0.handle(action, |i| slot(ctx, i));
        }
        Transition::None
    }

    fn draw(&self, ctx: &ToyCtx, buf: &mut GlyphBuffer) {
        let view = self.0.view(|i| slot(ctx, i));
        slot_grid::glyph::paint(ctx, &view, buf, ROOM);
    }
}

/// The toy on a grid of `count` slots.
pub(super) fn game_on(ctx: ToyCtx, count: u64) -> Game<Toy> {
    let room = Size {
        w: ROOM.w,
        h: ROOM.h,
    };
    let mut grid = SlotGrid::new(Size { w: 6, h: 3 }, room);
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    grid.arrange(count, |i| i, |_| true, |i| i);
    Game::new(ctx, Box::new(Slots(grid)), toy::hooks())
}
