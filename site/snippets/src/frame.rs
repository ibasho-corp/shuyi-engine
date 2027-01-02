//! Chapter 2, the frame and skins: what the garden shows as plain data
//! (its view), and the skin that paints that view in glyphs. The rules
//! and the view never name a color or a glyph; only the skin does. And a
//! skin that paints a picture's pixels itself, a plasma moving with the
//! steps. And the garden's own channel of the debug view: where each plot
//! is, drawn over the running game. And a title drawn as a text run,
//! off the cells, in a proportional font named by id. And a pond of
//! overlapping tiles with a glint kept inside its water and light along
//! its shore, by a mask. And one white seed picture drawn in each plot's
//! colour, a spark added over it and a shadow multiplied under it. And a
//! widget of the game's own, a ring of seed bags, beside the engine's menu.
//! And a shop laid out in rows and columns, its focus moved by the d-pad.

use shuyi::assets::font::FontTable;
use shuyi::assets::image::{ImageId, Picture};
use shuyi::assets::keymap::ActionSet;
use shuyi::core::prelude::{Dir, Ease, Family, TurnRules, Tween};
use shuyi::prelude::audio::MenuSound;
use shuyi::prelude::*;
use shuyi::ui::debug::gizmo::{Channel, Gizmo, GizmoRole, Gizmos};
use shuyi::ui::focus::{Focus, FocusError, FocusMap, FocusNode};
use shuyi::ui::frame::draw::PanelFrame;
use shuyi::ui::frame::hit::WidgetKey;
use shuyi::ui::frame::slice::{Borders, EdgeFill, NineSlice};
use shuyi::ui::frame::text::{Shadow, TextAlign, TextStyle};
use shuyi::ui::frame::{
    Blend, Layer, MaskId, Masking, Overlay, Paint, Painted, PaintedId, PaintedSprite, Rect, Sprite,
    TextRunId,
};
use shuyi::ui::layout::{Edges, Layout, Length, Node, NodeKey, Style, layout_widgets};
use shuyi::ui::widgets::{
    Handled, PaintCtx, PanelPen, PenRole, Size, Widget, WidgetArgs, WidgetEvent, WidgetInput,
    WidgetKindError, WidgetKinds,
};

use crate::Data;
use crate::rules::Outcome;
use crate::screens::GardenScreen;

// ANCHOR: view
/// What the garden shows: plain data, built from the rules' state and
/// the game's text, which tests read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GardenView {
    /// Each plot, left to right.
    pub plots: Vec<Plot>,
    /// The plot the player stands at.
    pub at: usize,
    /// The seeds left, in words.
    pub seeds: String,
    /// The help line, or how the game ended.
    pub help: String,
}

/// A plot as the garden shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plot {
    /// Bare soil.
    Soil,
    /// Something grows.
    Sprout,
}

impl GardenScreen {
    /// What the garden shows now.
    pub fn view(&self, ctx: &Ctx<Data>) -> GardenView {
        let garden = &self.garden;
        let plots = garden.plots().iter();
        let help = match garden.outcome() {
            None => "garden.help",
            Some(Outcome::Won) => "garden.won",
            Some(Outcome::Lost) => "garden.lost",
        };
        GardenView {
            plots: plots
                .map(|&grows| if grows { Plot::Sprout } else { Plot::Soil })
                .collect(),
            at: garden.at(),
            seeds: ctx.text_with("garden.seeds", &[("seeds", &garden.seeds())]),
            help: ctx.text_with(help, &[]),
        }
    }
}
// ANCHOR_END: view

// ANCHOR: skin
/// The glyph skin: paints a garden's view into the frame's cells, its
/// colors by name from the game's palette.
pub fn paint_garden(view: &GardenView, ctx: &Ctx<Data>, buf: &mut GlyphBuffer) {
    let c = |color| ctx.palette.engine(color);
    let own = |name| ctx.palette.lookup(name).unwrap_or(c(EngineColor::Text));
    let bg = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
    let count = i32::try_from(view.plots.len()).unwrap_or(0);
    let left = (i32::from(buf.width()) - count * 4) / 2;
    for (x, plot) in (left..).step_by(4).zip(&view.plots) {
        let (glyph, fg) = match plot {
            Plot::Soil => ('·', own("soil")),
            Plot::Sprout => ('▲', own("sprout")),
        };
        buf.set(x + 1, 10, Cell::new(glyph, fg, bg));
    }
    let at = left + i32::try_from(view.at).unwrap_or(0) * 4;
    buf.draw_box(
        Rect::new(at, 9, 3, 3),
        BoxStyle::Single,
        c(EngineColor::Focus),
        bg,
    );
    print_centered(buf, 14, &view.seeds, c(EngineColor::Text), bg);
    let last = i32::from(buf.height()) - 1;
    print_centered(buf, last, &view.help, c(EngineColor::TextDim), bg);
}
// ANCHOR_END: skin

// ANCHOR: tween
/// How a new sprout comes up: from 8 pixels below its plot to its place in
/// 300 milliseconds, a little past and back, eased out with a "back".
pub const SPROUT_RISE: Tween<i32> = Tween::new(8, 0, 300).with_ease(Ease::Out(Family::Back));

/// How many pixels below its plot a sprout planted `ms` milliseconds ago is
/// drawn: worked out from the time alone, so nothing has to update it.
pub fn sprout_offset(ms: u32) -> i32 {
    SPROUT_RISE.value_at(ms)
}
// ANCHOR_END: tween

// ANCHOR: plasma
/// The plasma's name among the frame's pictures.
pub const PLASMA: PaintedId = PaintedId::new("plasma");

/// A skin that paints a 64 × 48 plasma from the step count, pixel by
/// pixel, and shows it twice its size with its top-left at `(x, y)`.
pub fn paint_plasma(step: u32, (x, y): (i32, i32), buf: &mut GlyphBuffer) {
    // Up from 0 to 248 and back down over 64 steps of `v`.
    let wave = |v: u32| u8::try_from((v % 64).abs_diff(32) * 31 / 4).unwrap_or(u8::MAX);
    let mut picture = Painted::rgba(64, 48);
    let rows = picture.pixels_mut().as_chunks_mut::<4>().0.chunks_mut(64);
    for (py, row) in (0u32..).zip(rows) {
        for (px, pixel) in (0u32..).zip(row) {
            let red = wave(px + step);
            let green = wave(py + 2 * step);
            let blue = wave(px + py + 3 * step);
            *pixel = [red, green, blue, 255];
        }
    }
    buf.pictures_mut().update(PLASMA, picture);
    let whole = Rect::new(0, 0, 64, 48);
    let place = Rect::new(x, y, 128, 96);
    buf.add_painted(PaintedSprite::new(PLASMA, whole, place, Layer::Over));
}
// ANCHOR_END: plasma

// ANCHOR: minimap
/// The minimap's name among the frame's pictures.
pub const MINIMAP: PaintedId = PaintedId::new("minimap");

/// A skin that shows a minimap of the rooms the player has seen in
/// `level`: a square of 4 × 4 pixels a room, eight rooms a row, shown
/// twice its size with its top-left at `(x, y)`. `seen` holds each room
/// once, in the order they were seen. The picture is tagged with what it
/// was made from, so it's painted again only when a room is added or the
/// level changes.
pub fn paint_minimap(level: u8, seen: &[u8], (x, y): (i32, i32), buf: &mut GlyphBuffer) {
    let made_from = [&[level], seen].concat();
    buf.pictures_mut()
        .tagged_or_insert_with(MINIMAP, &made_from, || {
            let mut picture = Painted::rgba(32, 32);
            let rows = picture.pixels_mut().as_chunks_mut::<4>().0.chunks_mut(32);
            for (py, row) in (0u8..).zip(rows) {
                for (px, pixel) in (0u8..).zip(row) {
                    let room = py / 4 * 8 + px / 4;
                    if seen.contains(&room) {
                        *pixel = [255, 255, 255, 255];
                    }
                }
            }
            picture
        });
    let whole = Rect::new(0, 0, 32, 32);
    let place = Rect::new(x, y, 64, 64);
    buf.add_painted(PaintedSprite::new(MINIMAP, whole, place, Layer::Over));
}
// ANCHOR_END: minimap

// ANCHOR: tiles
/// The game's panel frame: `picture` cut 4 pixels in on each side, its
/// edges repeated rather than stretched, drawn twice its size. Give it
/// back for `"panel"` from `GameData::nine_slice`, and every engine box
/// wears it.
pub fn panel_frame(picture: Picture) -> PanelFrame {
    let slice = NineSlice::new(picture, Borders::uniform(4))
        .with_edges(EdgeFill::Tile)
        .with_zoom(2);
    PanelFrame::new(slice)
}

/// A backdrop of `tile` over the whole frame, scrolled `scroll` pixels to
/// the left: only the tiles on the screen are drawn.
pub fn paint_backdrop(tile: Picture, scroll: i32, buf: &mut GlyphBuffer) {
    let origin = (-scroll, 0);
    buf.tiled(tile, buf.pixel_bounds(), origin, 1, Layer::Under);
}
// ANCHOR_END: tiles

// ANCHOR: mask
/// A pond: `water` (16 × 16) on each of `tiles`, the tiles making mask 0;
/// then `glint` stretched over `around`, drawn only on the water and added
/// to it as light; then white light added on the water's shore, a pixel
/// wide.
pub fn paint_pond(
    water: ImageId,
    glint: ImageId,
    tiles: &[Rect],
    around: Rect,
    buf: &mut GlyphBuffer,
) {
    let Some(pond) = MaskId::new(0) else { return };
    let whole = Rect::new(0, 0, 16, 16);
    for &tile in tiles {
        let sprite = Sprite::new(water, whole, tile, Layer::Under);
        buf.add_sprite(sprite.masked(Masking::Marks(pond)));
    }
    let light = Sprite::new(glint, whole, around, Layer::Under).blended(Blend::Add);
    buf.add_sprite(light.masked(Masking::Inside(pond)));
    let shore = light.painted(Paint::Solid(Rgb::new(255, 255, 255)));
    buf.add_sprite(shore.masked(Masking::Edge(pond, 1)));
}
// ANCHOR_END: mask

// ANCHOR: tint
/// One white `seed` picture (16 × 16) at `at`, drawn in `color`: a soft
/// shadow multiplied under it, the seed tinted, and `spark` added over it
/// as light, brighter as `glow` (0 to 255) rises. A tint and a blend cost
/// nothing to change every frame.
pub fn paint_seed(
    seed: ImageId,
    spark: ImageId,
    at: Rect,
    color: Rgb,
    glow: u8,
    buf: &mut GlyphBuffer,
) {
    let whole = Rect::new(0, 0, 16, 16);
    let under = Rect::new(at.x + 2, at.y + at.h - 3, at.w - 4, 3);
    let shadow = Overlay::new(under, Rgb::new(40, 30, 60), Layer::Under);
    buf.add_overlay(shadow.with_opacity(160).blended(Blend::Multiply));
    let tinted = Sprite::new(seed, whole, at, Layer::Under).painted(Paint::Tinted(color));
    buf.add_sprite(tinted);
    let mut light = Sprite::new(spark, whole, at, Layer::Under).blended(Blend::Add);
    light.opacity = glow;
    buf.add_sprite(light);
}
// ANCHOR_END: tint

// ANCHOR: text_run
/// The title's font: its id in the game's font table.
pub const TITLE_FONT: &str = "fonts/title";

/// Draws `title` as a text run in the font [`TITLE_FONT`] of `fonts`
/// (a screen hands in `ctx.game.fonts()`): gold, with a dark outline and
/// a shadow a pixel right and down, centred in the frame's width, its top
/// 8 pixels down. `None` if the table lacks the font, or nothing shows.
pub fn paint_title(fonts: &FontTable, title: &str, buf: &mut GlyphBuffer) -> Option<TextRunId> {
    let font = fonts.id(TITLE_FONT)?;
    let mut style = TextStyle::new(font);
    style.color = Some(Rgb::new(250, 200, 60));
    style.outline = Some(Rgb::new(40, 20, 10));
    style.shadow = Some(Shadow::new(Rgb::new(0, 0, 0), 1, 1));
    style.align = TextAlign::Center;
    style.max_width = u16::try_from(buf.pixel_bounds().w).ok();
    buf.add_text(fonts.get(font)?, title, (0, 8), &style)
}
// ANCHOR_END: text_run

// ANCHOR: gizmos
/// The garden's channel of the debug view.
pub const PLOTS: Channel = Channel::new("plots", "Garden plots");

/// Hands in a box round each plot's cell, and a cross on the one the
/// player stands at, in console pixels: where the skin put them. The
/// garden screen's `debug_draw` calls it with its view.
pub fn plot_gizmos(view: &GardenView, ctx: &Ctx<Data>, out: &mut Gizmos) {
    if !out.channel_on(PLOTS) {
        return;
    }
    let (cell_w, cell_h) = (i32::from(ctx.console.cell_w), i32::from(ctx.console.cell_h));
    let count = i32::try_from(view.plots.len()).unwrap_or(0);
    let left = (i32::from(ctx.console.cols) - count * 4) / 2;
    for (i, x) in (0..view.plots.len()).zip((left + 1..).step_by(4)) {
        let rect = Rect::new(x * cell_w, 10 * cell_h, cell_w, cell_h);
        out.push(PLOTS, GizmoRole::Bounds, Gizmo::Rect { rect });
        if i == view.at {
            let at = (rect.x + cell_w / 2, rect.y + cell_h / 2);
            out.push(PLOTS, GizmoRole::Note, Gizmo::Cross { at, size: 3 });
        }
    }
}
// ANCHOR_END: gizmos

// ANCHOR: widget
/// A ring of seed bags, turned with Left and Right: the one in front is
/// the one picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedRing {
    /// The text key of each bag's name, round the ring.
    bags: Vec<String>,
    /// The bag in front.
    front: usize,
}

/// The key the ring's hit areas are recorded under.
const RING: WidgetKey = WidgetKey(1);

impl SeedRing {
    /// What the ring shows, by text key: the bag to the left, the one in
    /// front, and the one to the right.
    pub fn view(&self) -> [&str; 3] {
        let bags = self.bags.len();
        [bags - 1, 0, 1].map(|turn| self.bags[(self.front + turn) % bags].as_str())
    }
}

impl<G: GameData> Widget<G> for SeedRing {
    // check-text: not player text, the widget's kind
    fn kind(&self) -> &'static str {
        "seed_ring"
    }

    fn key(&self) -> WidgetKey {
        RING
    }

    fn measure(&self, ctx: &Ctx<G>, _room: Size) -> Size {
        let names = self.bags.iter().map(|bag| ctx.text(bag).chars().count());
        let widest = i32::try_from(names.max().unwrap_or(0)).unwrap_or(0);
        Size {
            w: 3 * (widest + 2),
            h: 1,
        }
    }

    fn handle(&mut self, ctx: &mut Ctx<G>, input: &WidgetInput<'_, G::Action>) -> Handled {
        let clicked = input.pointer.and_then(|p| p.clicked);
        let place = clicked.filter(|hit| hit.widget == RING).map(|hit| hit.item);
        let turn = match (place, input.action.and_then(ActionSet::ui)) {
            (Some(0), _) | (None, Some(UiAction::Left)) => self.bags.len() - 1,
            (Some(2), _) | (None, Some(UiAction::Right)) => 1,
            (Some(1), _) | (None, Some(UiAction::Confirm)) => {
                let bag = u32::try_from(self.front).unwrap_or(0);
                return Handled::Event(WidgetEvent::Chosen(bag));
            }
            _ => return Handled::Unused,
        };
        self.front = (self.front + turn) % self.bags.len();
        ctx.audio.menu(MenuSound::Move);
        Handled::Used
    }

    fn keeps(&self) -> &'static [Dir] {
        &[Dir::Left, Dir::Right]
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        let c = |color| paint.ctx.palette.engine(color);
        let bar = if paint.focused {
            EngineColor::Focus
        } else {
            EngineColor::Border
        };
        let (text, bg, bar) = (c(EngineColor::Text), c(EngineColor::Panel), c(bar));
        let w = paint.rect.w / 3;
        for (place, bag) in (0..).zip(self.view()) {
            let x = paint.rect.x + place * w;
            let (fg, bg) = if place == 1 { (bg, bar) } else { (text, bg) };
            buf.bar_label(x, paint.rect.y, paint.ctx.text(bag), fg, bg);
            let item = place.unsigned_abs();
            buf.hit_cells(Rect::new(x, paint.rect.y, w, 1), RING, item);
        }
    }
}
// ANCHOR_END: widget

// ANCHOR: widget_kinds
/// The game's own widgets by kind: a seed ring is built from the list of
/// its bags' text keys. Keep it in your data, and hand it to the engine
/// from `GameData::widget_kinds`.
pub fn widget_kinds<G: GameData>() -> Result<WidgetKinds<G>, WidgetKindError> {
    let mut kinds = WidgetKinds::new();
    kinds.register("seed_ring", |args: &WidgetArgs| {
        let bags: Vec<String> = args.read()?;
        if bags.is_empty() {
            return Err("a seed ring needs a bag".to_owned());
        }
        Ok(Box::new(SeedRing { bags, front: 0 }))
    })?;
    Ok(kinds)
}

/// Paints `widgets` side by side, the engine's and the game's alike.
pub fn paint_row<G: GameData>(widgets: &[Box<dyn Widget<G>>], ctx: &Ctx<G>, buf: &mut GlyphBuffer) {
    let mut x = 1;
    for widget in widgets {
        let room = Size {
            w: i32::from(buf.width()) - x,
            h: i32::from(buf.height()),
        };
        let Size { w, h } = widget.measure(ctx, room);
        widget.paint(&PaintCtx::new(ctx, Rect::new(x, 1, w, h)), buf);
        x += w + 1;
    }
}
// ANCHOR_END: widget_kinds

// ANCHOR: layout
/// The shop's sign.
const SIGN: NodeKey = NodeKey(0);
/// The menu of what it sells.
const GOODS: NodeKey = NodeKey(1);
/// The ring of seed bags.
const BAGS: NodeKey = NodeKey(2);

/// Where the shop's parts go in `room`: a sign over the goods, and the
/// bags beside them in all the width that is left.
pub fn shop<G: GameData>(
    ctx: &Ctx<G>,
    room: Size,
    goods: &dyn Widget<G>,
    bags: &dyn Widget<G>,
) -> Layout {
    let rest = Style::row().with_width(Length::Fill);
    let shelf = Node::new(
        Style::row().with_gap(2),
        vec![Node::widget(GOODS), Node::widget(BAGS).styled(rest)],
    );
    let sign = Node::leaf(Size { w: 9, h: 1 }).keyed(SIGN);
    let page = Style::column().with_padding(Edges::all(1)).with_gap(1);
    let tree = Node::new(page, vec![sign, shelf]);
    layout_widgets(ctx, &tree, room, &[(GOODS, goods), (BAGS, bags)])
}
// ANCHOR_END: layout

// ANCHOR: focus
/// The focus between the shop's widgets, on the goods first. The ring
/// keeps Left and Right, so Up leads back to the goods.
pub fn shop_focus<G: GameData>(
    places: &Layout,
    goods: &dyn Widget<G>,
    bags: &dyn Widget<G>,
) -> Result<Focus, FocusError> {
    let goods = FocusNode::new(GOODS).keeps(goods.keeps());
    let bags = FocusNode::new(BAGS).keeps(bags.keeps());
    let nodes = vec![goods, bags.neighbour(Dir::Up, GOODS)];
    Ok(Focus::new(FocusMap::new(places, nodes)?))
}

/// Gives `action` to the widget with the focus. A direction it has no use
/// for moves the focus.
pub fn act<G: GameData>(
    ctx: &mut Ctx<G>,
    focus: &mut Focus,
    widget: &mut dyn Widget<G>,
    action: G::Action,
) -> Handled {
    let handled = widget.handle(ctx, &WidgetInput::new(Some(action), None));
    if let (Handled::Unused, Some(dir)) = (handled, action.ui().and_then(UiAction::dir))
        && focus.pass(dir)
    {
        ctx.audio.menu(MenuSound::Move);
    }
    handled
}
// ANCHOR_END: focus

// ANCHOR: pen
/// The shed: each kind of seed and how many bags are left, the one at `at`
/// in focus, and the water in the barrel, of 20 cans.
pub fn paint_shed(
    ctx: &Ctx<Data>,
    buf: &mut GlyphBuffer,
    (title, seeds): (&str, &[(String, u32)]),
    at: usize,
    water: u32,
) {
    let whole = buf.bounds();
    let mut pen = PanelPen::open(ctx, buf, whole, Some(title));
    let (w, h) = pen.size();
    // The last row is the water's.
    for ((y, i), (name, bags)) in (0..h - 1).zip(0..).zip(seeds) {
        let row = |pen: &mut PanelPen<'_, Data>| {
            let role = if *bags > 0 {
                PenRole::Text
            } else {
                PenRole::Off
            };
            let start = pen.right(w, y, PenRole::Highlight, &bags.to_string());
            pen.cut(0, y, start - 1, role, name);
        };
        if i == at {
            pen.focus_row(y, *bags > 0, row);
        } else {
            row(&mut pen);
        }
    }
    pen.meter(0, h - 1, w, water, 20);
}
// ANCHOR_END: pen

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use shuyi::ui::input::pointer::PointerInput;
    use shuyi::ui::platform_facts::ScreenColor;
    use shuyi::ui::widgets::{Menu, MenuItem};

    use super::*;
    use crate::game;

    // ANCHOR: test_view
    #[test]
    fn planting_shows_in_the_view() {
        let mut h = game().harness();
        h.keys("Enter Enter");
        let garden = h.screen::<GardenScreen>().unwrap();
        let view = garden.view(h.ctx());
        assert_eq!(view.at, 0);
        assert_eq!(view.seeds, "8 seeds left");
        // A test of what happened reads the view: a new glyph or color
        // doesn't break it.
        assert_eq!(view.plots.len(), 6);
    }
    // ANCHOR_END: test_view

    // ANCHOR: test_look
    #[test]
    fn the_garden_looks_like_a_row_of_plots() {
        let mut h = game().harness();
        h.keys("Enter");
        // A test of a look reads the frame, here as text.
        let frame = h.snapshot();
        assert!(frame.contains("│·│  ·   ·   ·   ·   ·"), "{frame}");
        assert!(frame.contains("9 seeds left"), "{frame}");
    }
    // ANCHOR_END: test_look

    // ANCHOR: test_widget
    #[test]
    fn a_seed_ring_sits_beside_the_shops_menu() {
        let mut h = game().harness();
        let bags = r#"["seed.turnip", "seed.melon", "seed.pumpkin"]"#;
        let args = WidgetArgs::from_ron(bags).unwrap();
        let mut ring = widget_kinds::<Data>()
            .and_then(|kinds| kinds.build("seed_ring", &args))
            .unwrap();
        let right = WidgetInput::new(Some(UiAction::Right), None);
        assert_eq!(ring.handle(h.ctx_mut(), &right), Handled::Used);
        let buy = WidgetInput::new(Some(UiAction::Confirm), None);
        let picked = ring.handle(h.ctx_mut(), &buy);
        assert_eq!(picked, Handled::Event(WidgetEvent::Chosen(1)));

        let menu = Menu::new(vec![MenuItem::new("Buy"), MenuItem::new("Leave")]);
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(48, 8, blank);
        paint_row(&[Box::new(menu), ring], h.ctx(), &mut buf);
        let row = |y| -> String { (0..38).map(|x| buf.get(x, y).unwrap().glyph).collect() };
        assert_eq!(row(1), " ┌───────┐  Turnip   Melon    Pumpkin ");
        assert_eq!(row(2), " │ Buy   │                            ");
    }
    // ANCHOR_END: test_widget

    // ANCHOR: test_layout
    #[test]
    fn the_shop_fits_its_console_and_a_narrow_one_cuts_the_bags() {
        let h = game().harness();
        let goods = Menu::new(vec![MenuItem::new("Buy"), MenuItem::new("Leave")]);
        let places = shop(h.ctx(), Size { w: 48, h: 8 }, &goods, &ring());
        assert_eq!(places.rect(SIGN), Rect::new(1, 1, 46, 1));
        assert_eq!(places.rect(GOODS), Rect::new(1, 3, 9, 4));
        assert_eq!(places.rect(BAGS), Rect::new(12, 3, 35, 4));
        assert_eq!(places.overflows(), []);

        let narrow = shop(h.ctx(), Size { w: 30, h: 8 }, &goods, &ring());
        assert_eq!(narrow.overflows(), [BAGS]);
    }
    // ANCHOR_END: test_layout

    // ANCHOR: test_focus
    #[test]
    fn every_widget_of_the_shop_is_reached_without_a_pointer() {
        let mut h = game().harness();
        let mut goods = Menu::new(vec![MenuItem::new("Buy"), MenuItem::new("Leave")]);
        let mut bags = ring();
        let places = shop(h.ctx(), Size { w: 48, h: 8 }, &goods, &bags);
        let mut focus = shop_focus::<Data>(&places, &goods, &bags).unwrap();
        assert_eq!(focus.map().unreachable(), []);

        act(h.ctx_mut(), &mut focus, &mut goods, UiAction::Right);
        assert_eq!(focus.at(), Some(BAGS));
        act(h.ctx_mut(), &mut focus, &mut bags, UiAction::Left);
        assert_eq!(focus.at(), Some(BAGS), "the ring turned");
        act(h.ctx_mut(), &mut focus, &mut bags, UiAction::Up);
        assert_eq!(focus.at(), Some(GOODS));
    }
    // ANCHOR_END: test_focus

    #[test]
    fn one_painter_draws_the_shed_in_either_look() {
        let mut h = game().harness();
        let shed = |ctx: &Ctx<Data>| {
            let mut buf = GlyphBuffer::new(16, 5, ctx.game.blank_cell(&ctx.palette));
            let seeds = [("Moonflowers".to_owned(), 12), ("Ferns".to_owned(), 0)];
            paint_shed(ctx, &mut buf, ("Shed", &seeds), 0, 5);
            let glyph = |x, y| buf.get(x, y).map_or(' ', |c| c.glyph);
            let row = |y| (0..16).map(|x| glyph(x, y)).collect::<String>();
            [0, 1, 2, 3].map(row)
        };
        let color = ["┌─ Shed ───────┐", "│ Moonflow… 12 │", "│ Ferns      0 │"];
        assert_eq!(shed(h.ctx())[..3], color);
        h.ctx_mut().platform.screen = ScreenColor::OneBit;
        let one_bit = ["╔═ Shed ═══════╗", "║ Moonflow… 12 ║", "║×Ferns      0 ║"];
        assert_eq!(shed(h.ctx())[..3], one_bit);
        assert_eq!(shed(h.ctx())[3], "║ ███░░░░░░░░░ ║");
    }

    #[test]
    fn the_sheds_last_row_is_the_waters() {
        let h = game().harness();
        let painted = |kinds: usize| {
            let mut buf = GlyphBuffer::new(16, 5, h.ctx().game.blank_cell(&h.ctx().palette));
            let seeds = vec![("Ferns".to_owned(), 3); kinds];
            paint_shed(h.ctx(), &mut buf, ("Shed", &seeds), 2, 5);
            buf
        };
        // A third kind has no row, in focus or not.
        assert_eq!(painted(3), painted(2));
        assert_ne!(painted(2), painted(1));
    }

    #[test]
    fn the_sheds_bar_is_on_the_seeds_in_focus_and_dull_on_none_left() {
        let h = game().harness();
        let ctx = h.ctx();
        // What is behind each of the two rows, the one at `at` in focus.
        let behind = |at| {
            let mut buf = GlyphBuffer::new(16, 5, ctx.game.blank_cell(&ctx.palette));
            let seeds = [("Moonflowers".to_owned(), 12), ("Ferns".to_owned(), 0)];
            paint_shed(ctx, &mut buf, ("Shed", &seeds), at, 5);
            [1, 2].map(|y| buf.get(1, y).map(|c| c.bg))
        };
        let color = |e| Some(ctx.palette.engine(e));
        let (panel, bar) = (color(EngineColor::Panel), color(EngineColor::Focus));
        assert_ne!(bar, color(EngineColor::Border));
        assert_eq!(behind(0), [bar, panel]);
        assert_eq!(behind(1), [panel, color(EngineColor::Border)]);
    }

    /// A ring of three bags, the first in front.
    fn ring() -> SeedRing {
        let bags = ["seed.turnip", "seed.melon", "seed.pumpkin"];
        SeedRing {
            bags: bags.map(str::to_owned).to_vec(),
            front: 0,
        }
    }

    #[test]
    fn a_seed_ring_turns_both_ways_and_leaves_up_and_down() {
        let mut h = game().harness();
        let mut ring = ring();
        let mut press = |action| {
            let input = WidgetInput::new(Some(action), None);
            let handled = Widget::<Data>::handle(&mut ring, h.ctx_mut(), &input);
            (handled, ring.front)
        };
        assert_eq!(press(UiAction::Left), (Handled::Used, 2));
        assert_eq!(press(UiAction::Left), (Handled::Used, 1));
        assert_eq!(press(UiAction::Right), (Handled::Used, 2));
        assert_eq!(press(UiAction::Right), (Handled::Used, 0));
        assert_eq!(press(UiAction::Up), (Handled::Unused, 0));
        let keeps = Widget::<Data>::keeps(&ring);
        assert_eq!(keeps, [Dir::Left, Dir::Right]);
    }

    #[test]
    fn a_seed_ring_is_clicked_by_the_hits_it_paints() {
        let mut h = game().harness();
        let mut ring = ring();
        assert_eq!(Widget::<Data>::key(&ring), RING);
        assert_eq!(Widget::<Data>::kind(&ring), "seed_ring");
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(48, 8, blank);
        ring.paint(&PaintCtx::new(h.ctx(), Rect::new(2, 1, 27, 1)), &mut buf);
        let bar = h.ctx().palette.engine(EngineColor::Focus);
        let mut click = |x: i32, widget| {
            let mut pointer = PointerInput::at(x * 8, 16);
            pointer.clicked = buf.hit_at(x * 8, 16).map(|mut hit| {
                hit.widget = widget;
                hit
            });
            let input = WidgetInput::new(None, Some(&pointer));
            let handled = Widget::<Data>::handle(&mut ring, h.ctx_mut(), &input);
            (handled, ring.front)
        };
        let chosen = Handled::Event(WidgetEvent::Chosen(0));
        assert_eq!(click(12, RING), (chosen, 0));
        assert_eq!(click(12, WidgetKey(9)), (Handled::Unused, 0));
        assert_eq!(click(2, RING), (Handled::Used, 2));
        assert_eq!(click(28, RING), (Handled::Used, 0));
        assert_eq!(click(29, RING), (Handled::Unused, 0));
        // The bag in front is on the bar, and only it.
        let on = |buf: &GlyphBuffer, bar| [3, 12, 21].map(|x| buf.get(x, 1).unwrap().bg == bar);
        assert_eq!(on(&buf, bar), [false, true, false]);
        // With the focus elsewhere, the bar there is the quiet one.
        let paint = PaintCtx::new(h.ctx(), Rect::new(2, 1, 27, 1));
        ring.paint(&paint.with_focused(false), &mut buf);
        let quiet = h.ctx().palette.engine(EngineColor::Border);
        assert_eq!(on(&buf, bar), [false; 3]);
        assert_eq!(on(&buf, quiet), [false, true, false]);
    }

    #[test]
    fn a_seed_ring_needs_a_bag() {
        let refused = widget_kinds::<Data>()
            .and_then(|kinds| kinds.build("seed_ring", &WidgetArgs::from_ron("[]").unwrap()))
            .err();
        let why = refused.map(|e| e.to_string());
        let expected = "the widget \"seed_ring\": a seed ring needs a bag";
        assert_eq!(why.as_deref(), Some(expected));
    }

    /// A widget that keeps the room it was measured in.
    struct Probe(Rc<RefCell<Vec<Size>>>);

    impl<G: GameData> Widget<G> for Probe {
        fn kind(&self) -> &'static str {
            "probe"
        }

        fn measure(&self, _: &Ctx<G>, room: Size) -> Size {
            self.0.borrow_mut().push(room);
            Size { w: 5, h: 1 }
        }

        fn handle(&mut self, _: &mut Ctx<G>, _: &WidgetInput<'_, G::Action>) -> Handled {
            Handled::Unused
        }

        fn paint(&self, _: &PaintCtx<'_, G>, _: &mut GlyphBuffer) {}
    }

    #[test]
    fn a_row_gives_each_widget_the_room_that_is_left() {
        let h = game().harness();
        let rooms = Rc::new(RefCell::new(Vec::new()));
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(48, 8, blank);
        let probe = || -> Box<dyn Widget<Data>> { Box::new(Probe(Rc::clone(&rooms))) };
        paint_row(&[probe(), probe()], h.ctx(), &mut buf);
        assert_eq!(
            *rooms.borrow(),
            [Size { w: 47, h: 8 }, Size { w: 41, h: 8 }]
        );
    }

    // ANCHOR: test_tween
    #[test]
    fn a_sprout_rises_past_its_place_and_settles() {
        assert_eq!(sprout_offset(0), 8);
        // Over half the way up in a sixth of the time, then a pixel past.
        assert_eq!(sprout_offset(50), 3);
        assert_eq!(sprout_offset(200), -1);
        assert_eq!(sprout_offset(300), 0);
        assert_eq!(sprout_offset(5000), 0);
        // "It landed": true in exactly one frame, given the last frame's
        // time and this one's.
        let frames = [0, 16, 33, 150, 290, 307, 323];
        let landed = frames
            .windows(2)
            .filter(|w| SPROUT_RISE.finished_between(w[0], w[1]))
            .count();
        assert_eq!(landed, 1);
    }
    // ANCHOR_END: test_tween

    // ANCHOR: test_gizmos
    #[test]
    fn the_plots_channel_boxes_each_plot_and_marks_the_players() {
        let mut h = game().harness();
        h.keys("Enter Right");
        let garden = h.screen::<GardenScreen>().unwrap();
        let view = garden.view(h.ctx());
        // Off: nothing is built, but the channel is offered.
        let mut off = Gizmos::new();
        plot_gizmos(&view, h.ctx(), &mut off);
        assert_eq!(off.len(), 0);
        assert_eq!(off.offered(), [PLOTS]);
        // On: six boxes, and a cross after the second.
        let mut on = Gizmos::with_on(["plots"]);
        plot_gizmos(&view, h.ctx(), &mut on);
        let roles: Vec<GizmoRole> = on.drawn().iter().map(|d| d.role).collect();
        assert_eq!(roles.len(), 7);
        assert_eq!(roles[2], GizmoRole::Note);
    }
    // ANCHOR_END: test_gizmos

    #[test]
    fn the_plots_gizmos_sit_on_the_plots_the_skin_drew() {
        let mut h = game().harness();
        h.keys("Enter Right");
        // The garden screen hands them in once the channel is on.
        assert_eq!(h.game().buffer().gizmos().len(), 0);
        h.ctx_mut().debug_view.set("plots", true);
        h.wait(0.1);
        let shapes: Vec<Gizmo> = {
            let garden = h.screen::<GardenScreen>().unwrap();
            let mut on = Gizmos::with_on(["plots"]);
            plot_gizmos(&garden.view(h.ctx()), h.ctx(), &mut on);
            on.drawn().iter().map(|d| d.gizmo.clone()).collect()
        };
        assert_eq!(h.game().buffer().gizmos().len(), shapes.len());
        // Six plots four cells apart from column 13, on row 10, each cell
        // 8 × 16 pixels; the cross in the middle of the second.
        let boxed = |column: i32| Gizmo::Rect {
            rect: Rect::new(column * 8, 160, 8, 16),
        };
        let cross = Gizmo::Cross {
            at: (140, 168),
            size: 3,
        };
        let want = [
            boxed(13),
            boxed(17),
            cross,
            boxed(21),
            boxed(25),
            boxed(29),
            boxed(33),
        ];
        assert_eq!(shapes, want);
        // The skin's plots are in those cells.
        let frame = h.snapshot();
        let row: Vec<char> = frame.lines().nth(10).unwrap().chars().collect();
        assert_eq!((row[13], row[33]), ('·', '·'));
    }

    // ANCHOR: test_text_run
    #[test]
    fn the_title_is_a_run_a_test_reads() {
        use shuyi::assets::font::{Glyph, ProportionalFont};
        use shuyi::assets::image::{ImageInfo, ImageRect, ImageTable};
        // A font of one glyph, `o`: a 5 × 7 box on a 16 × 8 page, the pen
        // moving 6 pixels, lines 8 apart.
        let mut font = ProportionalFont::new(8);
        font.pages = vec!["title_0.png".into()];
        let o = ImageRect {
            x: 0,
            y: 0,
            w: 5,
            h: 7,
        };
        font.glyphs.insert('o', Glyph::new(0, o, 6));
        let images = ImageTable::new([("fonts/title_0.png", ImageInfo::new(16, 8))].into());
        let mut fonts = FontTable::new();
        fonts.insert(TITLE_FONT, font, &images).unwrap();
        let black = Rgb::new(0, 0, 0);
        let mut buf = GlyphBuffer::new(10, 4, Cell::new(' ', black, black));
        let run = paint_title(&fonts, "oo", &mut buf).unwrap();
        // A test reads the run's record, not its pixels: what it says
        // and what it covers. "oo" is 12 pixels, centred in 80 from x 34;
        // the outline adds a pixel all round, the shadow one right and down.
        let drawn = &buf.texts()[run.index()];
        assert_eq!(drawn.text, "oo");
        assert_eq!(drawn.rect, Rect::new(33, 7, 15, 11));
        assert!(!drawn.cut);
    }
    // ANCHOR_END: test_text_run

    #[test]
    fn the_pond_marks_its_water_and_keeps_its_glint_and_shore_to_it() {
        use shuyi::assets::image::{ImageInfo, ImageTable};
        let size = ImageInfo::new(16, 16);
        let table = ImageTable::new([("water.png", size), ("glint.png", size)].into());
        let (water, glint) = (
            table.id("water.png").unwrap(),
            table.id("glint.png").unwrap(),
        );
        let black = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(8, 2, black);
        let tiles = [Rect::new(0, 0, 16, 16), Rect::new(16, 0, 16, 16)];
        paint_pond(water, glint, &tiles, Rect::new(0, 0, 32, 16), &mut buf);
        let sprites = buf.sprites();
        let pond = MaskId::new(0).unwrap();
        let ways: Vec<(Masking, Blend)> = sprites.iter().map(|s| (s.masking, s.blend)).collect();
        assert_eq!(
            ways,
            [
                (Masking::Marks(pond), Blend::Alpha),
                (Masking::Marks(pond), Blend::Alpha),
                (Masking::Inside(pond), Blend::Add),
                (Masking::Edge(pond, 1), Blend::Add),
            ]
        );
    }

    #[test]
    fn a_seed_is_tinted_its_spark_added_and_its_shadow_multiplied() {
        use shuyi::assets::image::{ImageInfo, ImageTable};
        let size = ImageInfo::new(16, 16);
        let table = ImageTable::new([("seed.png", size), ("spark.png", size)].into());
        let (seed, spark) = (
            table.id("seed.png").unwrap(),
            table.id("spark.png").unwrap(),
        );
        let mut buf = GlyphBuffer::new(4, 2, Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)));
        let red = Rgb::new(220, 60, 40);
        paint_seed(seed, spark, Rect::new(8, 8, 16, 16), red, 90, &mut buf);
        let looks: Vec<(Paint, Blend, u8)> = buf
            .sprites()
            .iter()
            .map(|s| (s.paint, s.blend, s.opacity))
            .collect();
        assert_eq!(
            looks,
            [
                (Paint::Tinted(red), Blend::Alpha, 255),
                (Paint::Image, Blend::Add, 90)
            ]
        );
        let shadow = buf.overlays()[0];
        assert_eq!((shadow.blend, shadow.opacity), (Blend::Multiply, 160));
        // Along the seed's foot, 2 pixels in from each side, 3 tall.
        assert_eq!(shadow.rect, Rect::new(10, 21, 12, 3));
    }

    #[test]
    fn the_backdrop_scrolls_and_the_frame_is_twice_its_picture() {
        use shuyi::assets::image::{ImageInfo, ImageRect, ImageTable};
        let table = ImageTable::new([("brick.png", ImageInfo::new(16, 16))].into());
        let rect = ImageRect {
            x: 0,
            y: 0,
            w: 16,
            h: 16,
        };
        let tile = Picture {
            image: table.id("brick.png").unwrap(),
            rect,
        };
        let black = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(4, 1, black);
        paint_backdrop(tile, 4, &mut buf);
        // 32 by 16 pixels, scrolled 4: three tiles, the first and last cut.
        let tiles = buf.sprites();
        assert_eq!(tiles.len(), 3);
        assert_eq!(tiles[0].dest, Rect::new(-4, 0, 16, 16));
        assert_eq!(panel_frame(tile).slice.zoom, 2);
    }

    // ANCHOR: test_plasma
    #[test]
    fn the_plasma_moves_with_the_steps() {
        let black = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(48, 24, black);
        let mut revision = |step| {
            buf.fill_rect(buf.bounds(), black);
            paint_plasma(step, (16, 16), &mut buf);
            buf.pictures().get(PLASMA).map(Painted::revision)
        };
        let first = revision(0);
        // The same step paints the same picture: nothing to upload.
        assert_eq!(revision(0), first);
        // The next one moves it.
        assert_ne!(revision(1), first);
    }
    // ANCHOR_END: test_plasma

    // ANCHOR: test_minimap
    #[test]
    fn the_minimap_is_painted_again_only_when_a_room_is_added() {
        let black = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(48, 24, black);
        let mut revision = |seen: &[u8]| {
            buf.fill_rect(buf.bounds(), black);
            paint_minimap(3, seen, (8, 8), &mut buf);
            buf.pictures().get(MINIMAP).map(Painted::revision)
        };
        let first = revision(&[0, 1]);
        // The same rooms: the picture is kept, and nothing is painted.
        assert_eq!(revision(&[0, 1]), first);
        // A room more: painted again.
        assert_ne!(revision(&[0, 1, 9]), first);
        let made_from = buf.pictures().get(MINIMAP).map(Painted::tag);
        assert_eq!(made_from, Some(&[3, 0, 1, 9][..]));
    }
    // ANCHOR_END: test_minimap

    #[test]
    fn the_minimaps_pixels_are_its_rooms() {
        let black = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::new(48, 24, black);
        paint_minimap(3, &[9], (8, 8), &mut buf);
        let picture = buf.pictures().get(MINIMAP).unwrap();
        // Room 9 is the second of the second row: pixels 4 to 7 each way.
        assert_eq!(picture.rgba_at(4, 4), [255; 4]);
        assert_eq!(picture.rgba_at(7, 7), [255; 4]);
        assert_eq!(picture.rgba_at(3, 4), [0; 4]);
        assert_eq!(picture.rgba_at(8, 7), [0; 4]);
        assert_eq!(buf.painted_sprites()[0].dest, Rect::new(8, 8, 64, 64));
    }

    #[test]
    fn the_plasmas_pixels_are_its_waves() {
        let black = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let pixel = |step: u32, (x, y): (usize, usize)| {
            let mut buf = GlyphBuffer::new(48, 24, black);
            paint_plasma(step, (0, 0), &mut buf);
            let picture = buf.pictures().get(PLASMA).unwrap();
            let at = (y * 64 + x) * 4;
            picture.pixels()[at..at + 4].to_vec()
        };
        // A wave is `|v % 64 - 32| × 31 / 4`.
        assert_eq!(pixel(0, (0, 0)), [248, 248, 248, 255]);
        // Red wave(10 + 5), green wave(3 + 10), blue wave(13 + 15).
        assert_eq!(pixel(5, (10, 3)), [131, 147, 31, 255]);
        // wave(163), wave(247), wave(410).
        assert_eq!(pixel(100, (63, 47)), [23, 178, 46, 255]);
    }

    #[test]
    fn the_row_is_centred_the_cursor_boxes_its_plot_and_the_help_is_last() {
        let mut h = game().harness();
        h.keys("Enter Right");
        let frame = h.snapshot();
        let lines: Vec<&str> = frame.lines().collect();
        // Six plots four cells apart from column 12, the second one boxed.
        assert_eq!(
            lines[10].trim_end(),
            "             ·  │·│  ·   ·   ·   ·",
            "{frame}"
        );
        assert_eq!(lines[9].trim(), "┌─┐", "{frame}");
        assert_eq!(lines[9].find('┌'), Some(16), "{frame}");
        assert!(lines[23].contains("Enter plant"), "{frame}");
    }
}
