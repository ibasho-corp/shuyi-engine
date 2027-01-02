//! The HUD kit as `frame-png` paints it (ticket 4102), in the template's
//! font: every element at once, as glyphs, in a game's pictures and on a
//! black and white screen, and its values in a scene. Review a change with
//! `cargo insta review`; the `.png` beside the `.snap` is the picture.

use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
use shuyi_cli::codec::encode_png;
use shuyi_cli::contract::session::Scene;
use shuyi_cli::frame_png::Painter;
use shuyi_ui::GameData as _;
use shuyi_ui::frame::color::{EngineColor, KEY, KEY_BG, Palette};
use shuyi_ui::frame::draw::PanelFrame;
use shuyi_ui::frame::slice::{Borders, CenterFill, NineSlice};
use shuyi_ui::frame::{Cell, ConsoleSpec, GlyphBuffer, Rgb};
use shuyi_ui::layout::Anchor;
use shuyi_ui::platform_facts::ScreenColor;
use shuyi_ui::text::Label;
use shuyi_ui::toy::{self, Action, ToyCtx};
use shuyi_ui::widgets::hud::{
    self, BossBar, BossBarView, Counter, CounterView, HUD_FILL, HUD_TRACK, HudBar, HudBarView,
    HudIcon, ObjectiveLine, ObjectiveView, Prompt, PromptView, Slot, SlotStrip, Toast, Toasts,
    ToastsView,
};

const ATLAS: &str =
    include_str!("../../../../templates/shuyi-default/base/crates/game/files/font/atlas.ron");
const ATLAS_PNG: &[u8] =
    include_bytes!("../../../../templates/shuyi-default/base/crates/game/files/font/atlas.png");

/// The art: 16 by 16 pixel tiles in a row, a frame, a focused frame, a
/// bar's track, its fill, a heart and a sword.
const ART: &str = "hud.png";
const TILE: u32 = 16;

fn art() -> Vec<u8> {
    let heart = |x: i32, y: i32| {
        let (dx, dy) = ((2 * x - 15).abs(), y - 3);
        (0..11).contains(&dy) && dx <= 14 - (dy - 3).max(0) * 2 && (dy > 1 || dx > 2)
    };
    let pixel = |tile: u32, x: i32, y: i32| -> [u8; 4] {
        let edge = x.min(y).min(15 - x).min(15 - y);
        let solid = |r, g, b| [r, g, b, 255];
        match (tile, edge) {
            (0, 0) => solid(96, 78, 52),
            (0, 1..=2) => solid(168, 138, 88),
            (1, 0) => solid(150, 110, 30),
            (1, 1..=2) => solid(250, 214, 96),
            (2, 0) => solid(12, 12, 18),
            (2, 1) => solid(120, 124, 140),
            (2, _) => solid(36, 38, 50),
            (3, 0) => solid(190, 190, 190),
            (3, _) => solid(255, 255, 255),
            (4, _) if heart(x, y) => solid(224, 56, 72),
            (5, _) if (x + y - 15).abs() <= 1 && x > 3 => solid(210, 220, 232),
            (5, _) if (x - y + 7).abs() <= 1 && x < 8 && y > 7 => solid(150, 104, 52),
            _ => [0; 4],
        }
    };
    let mut rgba = Vec::new();
    for y in 0..16 {
        for tile in 0..6 {
            for x in 0..16 {
                rgba.extend(pixel(tile, x, y));
            }
        }
    }
    encode_png(6 * TILE, TILE, &rgba).unwrap_or_else(|e| panic!("{e}"))
}

/// Tile `n` of [`ART`].
fn tile(ctx: &ToyCtx, n: u32) -> Picture {
    let rect = ImageRect {
        x: n * TILE,
        y: 0,
        w: TILE,
        h: TILE,
    };
    let image = ctx.game.images.id(ART).unwrap_or_else(|| panic!("{ART}"));
    Picture { image, rect }
}

/// The toy's context in colors a picture can be read in.
fn ctx() -> ToyCtx {
    let mut ctx = toy::ctx();
    ctx.console = ConsoleSpec::text(56, 20);
    let mut def = ctx.game.palette_def().clone();
    for (name, rgb) in [
        (EngineColor::Panel.name(), [30, 34, 48]),
        (EngineColor::Background.name(), [14, 16, 24]),
        (EngineColor::Text.name(), [200, 200, 200]),
        (EngineColor::TextDim.name(), [110, 114, 128]),
        (EngineColor::Border.name(), [110, 114, 128]),
        (EngineColor::Focus.name(), [90, 180, 250]),
        (EngineColor::Warning.name(), [250, 150, 40]),
        (EngineColor::Highlight.name(), [250, 220, 90]),
        (EngineColor::Accent.name(), [210, 60, 70]),
        (KEY, [20, 20, 28]),
        (KEY_BG, [230, 230, 220]),
    ] {
        def.colors.insert(name.to_owned(), rgb);
    }
    ctx.palette = Palette::new::<EngineColor>(&def).unwrap_or_else(|e| panic!("{e:?}"));
    ctx.game.images = ImageTable::new([(ART, ImageInfo::new(6 * TILE, TILE))].into());
    ctx
}

/// The same game, its bars and boxes named pictures.
fn in_pictures() -> ToyCtx {
    let mut ctx = ctx();
    for (n, name, border) in [
        (0, "panel", 3),
        (1, "focus", 3),
        (2, HUD_TRACK, 2),
        (3, HUD_FILL, 1),
    ] {
        let slice = NineSlice::new(tile(&ctx, n), Borders::uniform(border));
        let slice = slice.with_center(CenterFill::Stretch);
        let frame = PanelFrame::new(slice);
        ctx.game.frames.insert(name.to_owned(), frame);
    }
    ctx
}

/// Every element, as a stage's scene holds them.
#[derive(serde::Serialize, schemars::JsonSchema)]
struct Hud {
    health: HudBarView,
    stamina: HudBarView,
    boss: BossBarView,
    hearts: CounterView,
    slots: SlotStrip,
    objective: ObjectiveView,
    prompt: PromptView,
    toasts: ToastsView,
}

fn says(text: &str) -> Label {
    Label::Text(text.to_owned())
}

/// The HUD at step 130, the player and the boss just hit.
fn hud(ctx: &ToyCtx) -> Hud {
    let now = 130;
    let pictures = ctx.game.frames.contains_key(HUD_TRACK);
    let icon = |glyph, n| {
        let icon = HudIcon::new(glyph);
        if pictures {
            icon.with_picture(tile(ctx, n))
        } else {
            icon
        }
    };
    let mut health = HudBar::new(100).colored(EngineColor::Accent);
    health.set(62, 120);
    let stamina = HudBar::new(5).with_value(3).with_segments(5);
    let mut boss = HudBar::new(900).with_width(30);
    boss.set(520, 90);
    let mut hearts = Counter::new(icon('♥', 4), 3);
    hearts.set(2, 128);
    let sword = Slot::new(icon('†', 5));
    let slots = vec![sword, sword.cooling(40, 60), Slot::EMPTY];
    let mut toasts = Toasts::new().with_most(2);
    let found = Toast::new(says("You found a heart")).with_icon(icon('♥', 4));
    let others = ["Game saved", "A new song"].map(|text| Toast::new(says(text)));
    for toast in [found].into_iter().chain(others) {
        toasts.push(toast, 100);
    }
    Hud {
        health: health.view(ctx, now),
        stamina: stamina.view(ctx, now),
        boss: BossBar::new(says("The Old Gate"), boss).view(ctx, now),
        hearts: hearts.view(ctx, now),
        slots: SlotStrip::new(slots).with_selected(0),
        objective: ObjectiveLine::new(says("Light the lamps (2 of 3)")).view(ctx),
        prompt: Prompt::new(Action::Confirm, says("Open the door")).view(ctx),
        toasts: toasts.view(ctx, now),
    }
}

/// The HUD over a stage's floor.
fn paint(ctx: &ToyCtx) -> GlyphBuffer {
    let color = |role| ctx.palette.engine(role);
    let floor = Cell::new(
        '.',
        color(EngineColor::Border),
        color(EngineColor::Background),
    );
    let mut buf = GlyphBuffer::with_spec(ctx.console, floor);
    let hud = hud(ctx);
    hud::paint(ctx, &mut buf, Anchor::TopLeft, (1, 1), &hud.health);
    hud::paint(ctx, &mut buf, Anchor::TopLeft, (1, 3), &hud.stamina);
    hud::paint(ctx, &mut buf, Anchor::TopLeft, (1, 5), &hud.hearts);
    hud::paint(ctx, &mut buf, Anchor::TopRight, (1, 1), &hud.objective);
    hud::paint(ctx, &mut buf, Anchor::Right, (1, -2), &hud.toasts);
    hud::paint(ctx, &mut buf, Anchor::BottomLeft, (1, 1), &hud.slots);
    hud::paint(ctx, &mut buf, Anchor::BottomRight, (1, 1), &hud.boss);
    hud::paint(ctx, &mut buf, Anchor::Bottom, (0, 6), &hud.prompt);
    buf.seal();
    buf
}

fn png(ctx: &ToyCtx, buf: &GlyphBuffer) -> Vec<u8> {
    let atlas: FontAtlasDef = ron::from_str(ATLAS).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(buf.glyphs_missing(&atlas), Vec::<char>::new());
    let (art, images) = (art(), &ctx.game.images);
    let read = |_: &str| Some(art.as_slice());
    let painter = Painter::new(atlas, ATLAS_PNG, images, read, Rgb::new(0, 0, 0));
    let painter = painter.unwrap_or_else(|e| panic!("{e}"));
    let image = painter.render(buf, 2);
    encode_png(image.width, image.height, &image.rgba).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn frame_png_shows_the_hud_as_glyphs() {
    let ctx = ctx();
    insta::assert_binary_snapshot!("hud_glyphs.png", png(&ctx, &paint(&ctx)));
}

#[test]
fn frame_png_shows_the_hud_in_the_games_pictures() {
    let ctx = in_pictures();
    insta::assert_binary_snapshot!("hud_pictures.png", png(&ctx, &paint(&ctx)));
}

#[test]
fn a_black_and_white_screen_keeps_the_glyphs_and_needs_no_color() {
    let mut ctx = in_pictures();
    ctx.platform.screen = ScreenColor::OneBit;
    let buf = paint(&ctx);
    assert!(buf.sprites().is_empty(), "no picture of the game's");
    let text = ctx.palette.engine(EngineColor::Text);
    let hearts = buf.row_text(5);
    let at = i32::try_from(hearts.chars().position(|c| c == '2').unwrap_or(0)).unwrap_or(0);
    // The number that just changed is on a bar.
    assert_eq!(buf.get(at, 5).map(|cell| cell.bg), Some(text));
    insta::assert_snapshot!("hud_one_bit", buf.rows().join("\n"));
}

#[test]
fn the_huds_values_are_in_the_scene() {
    let ctx = ctx();
    let scene = Scene::new("stage", "hud", "").with_data(&hud(&ctx));
    let scene = scene.unwrap_or_else(|e| panic!("{e}"));
    assert!(scene.shape.is_some());
    insta::assert_snapshot!("hud_scene", format!("{:#}", scene.data));
}
