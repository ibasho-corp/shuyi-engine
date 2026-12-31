//! The sprite test on the toy's card (moved from the game's tests, ticket
//! 3202), 16 × 16, on a console of 8 × 16-pixel cells.

use super::*;
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, Overlay};
use crate::toy::{Action, Toy, ToyCtx, ctx};

fn spec() -> ConsoleSpec {
    ConsoleSpec::text(100, 30)
}

fn card(ctx: &ToyCtx) -> (ImageId, ImageInfo) {
    (ctx.game.card(), ImageInfo::new(16, 16))
}

fn screen(ctx: &ToyCtx) -> SpriteTestScreen {
    SpriteTestScreen::new(Some(card(ctx)), "No card".to_owned())
}

/// What `screen` draws over stale cells on a console of `spec`.
fn draw_on(ctx: &ToyCtx, screen: &SpriteTestScreen, spec: ConsoleSpec) -> GlyphBuffer {
    let c = |e| ctx.palette.engine(e);
    let stale = Cell::new('x', c(EngineColor::Text), c(EngineColor::Panel));
    let mut buf = GlyphBuffer::with_spec(spec, stale);
    Screen::<Toy>::draw(screen, ctx, &mut buf);
    buf.seal();
    buf
}

fn painted(ctx: &ToyCtx, view: &SpriteTestView) -> GlyphBuffer {
    let c = |e| ctx.palette.engine(e);
    let blank = Cell::new(' ', c(EngineColor::Text), c(EngineColor::Panel));
    let mut buf = GlyphBuffer::with_spec(spec(), blank);
    crate::debug::glyph::paint_sprite_test(&ctx.palette, view, &mut buf);
    buf.seal();
    buf
}

fn row(buf: &GlyphBuffer, y: i32) -> String {
    let cells = (0..i32::from(buf.width())).map(|x| buf.get(x, y).map_or(' ', |c| c.glyph));
    cells.collect::<String>().trim().to_owned()
}

/// `sprite` with `change` made to it.
fn with(mut sprite: Sprite, change: impl FnOnce(&mut Sprite)) -> Sprite {
    change(&mut sprite);
    sprite
}

#[test]
fn shows_the_card_in_every_way_a_sprite_can_be_drawn() {
    let ctx = ctx();
    let buf = draw_on(&ctx, &screen(&ctx), spec());
    let whole = Rect::new(0, 0, 16, 16);
    let id = card(&ctx).0;
    let at = |x, y, side| Sprite::new(id, whole, Rect::new(x, y, side, side), Layer::Over);
    let cut = at(176, 208, 80);
    assert_eq!(
        buf.sprites(),
        [
            at(16, 48, 16),
            at(64, 48, 48),
            at(144, 48, 80),
            with(at(256, 48, 80), |s| s.flip_x = true),
            with(at(368, 48, 80), |s| s.src = Rect::new(8, 0, 8, 8)),
            with(at(528, 48, 80), |s| s.layer = Layer::Under),
            with(at(32, 208, 80), |s| s.opacity = 128),
            // Cut by the text box: the rows above it, and the left half.
            with(cut, |s| s.clip = Rect::new(176, 208, 80, 32)),
            with(cut, |s| s.clip = Rect::new(176, 240, 40, 48)),
        ]
    );
    // Only sprites: no rectangles stand in for a picture.
    assert_eq!(buf.overlays(), [] as [Overlay; 0]);
}

#[test]
fn glyphs_sit_on_the_picture_drawn_under_them() {
    let ctx = ctx();
    let buf = draw_on(&ctx, &screen(&ctx), spec());
    let black = ctx.palette.engine(EngineColor::Background);
    let view = screen(&ctx).view(&ctx, spec());
    for (y, line) in (3..).zip(&view.over_text) {
        // No wider than the card at 5x.
        assert!(line.chars().count() <= 10, "{line}");
        for (x, glyph) in (66..).zip(line.chars()) {
            assert_eq!(buf.get(x, y), Some(&Cell::new(glyph, black, black)));
        }
    }
}

#[test]
fn the_box_holds_its_lines_two_cells_in_from_its_top_row() {
    let ctx = ctx();
    let buf = draw_on(&ctx, &screen(&ctx), spec());
    let from = |x, y, len: i32| {
        let cells = (x..x + len).map(|x| buf.get(x, y).map_or(' ', |c| c.glyph));
        cells.collect::<String>()
    };
    // The box starts at cell 27, 15.
    assert_eq!(from(28, 16, 11), " A text box");
    assert_eq!(from(28, 17, 12), " drawn later");
}

#[test]
fn a_test_finds_it_by_its_type() {
    let ctx = ctx();
    let screen = screen(&ctx);
    let found = Screen::<Toy>::as_any(&screen).and_then(|a| a.downcast_ref());
    assert!(matches!(found, Some(SpriteTestScreen { .. })));
}

#[test]
fn the_view_says_what_it_shows_and_names_cancels_key() {
    let ctx = ctx();
    let view = screen(&ctx).view(&ctx, spec());
    assert_eq!(view.title, "Sprite test (debug)");
    assert!(
        view.help.plain().ends_with(" back"),
        "{}",
        view.help.plain()
    );
    assert_eq!(view.missing, None);
    let labels: Vec<&str> = view.shots.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "1x",
            "3x",
            "5x",
            "flipped",
            "top-right quarter",
            "under the glyphs",
            "half opacity",
            "cut by a box drawn after it",
        ]
    );
    let buf = draw_on(&ctx, &screen(&ctx), spec());
    assert_eq!(row(&buf, 0), view.title);
    assert_eq!(row(&buf, 29), view.help.plain());
    assert!(row(&buf, 2).starts_with("1x    3x"), "{}", row(&buf, 2));
}

#[test]
fn without_a_card_it_says_what_is_missing_and_adds_no_item() {
    let ctx = ctx();
    let screen = SpriteTestScreen::new(None, "No images/test_card.png".to_owned());
    let view = screen.view(&ctx, spec());
    assert_eq!(view.shots, [] as [SpriteShot; 0]);
    let buf = draw_on(&ctx, &screen, spec());
    assert_eq!(buf.items(), []);
    assert_eq!(row(&buf, 2), "No images/test_card.png");
    // Nor the panel and the box.
    assert_eq!(row(&buf, 12), "");
    assert_eq!(row(&buf, 16), "");
}

#[test]
fn a_shot_never_reaches_past_the_picture() {
    let ctx = ctx();
    let id = card(&ctx).0;
    for (w, h) in [(1, 1), (3, 5), (16, 16), (4096, 4096)] {
        let screen = SpriteTestScreen::new(Some((id, ImageInfo::new(w, h))), String::new());
        let (w, h) = (i32::try_from(w).unwrap(), i32::try_from(h).unwrap());
        for shot in screen.view(&ctx, spec()).shots {
            let src = shot.sprite.src;
            assert_eq!(src.intersect(&Rect::new(0, 0, w, h)), Some(src), "{w}×{h}");
        }
    }
}

#[test]
fn a_picture_of_one_pixel_is_shown_in_every_shot() {
    let ctx = ctx();
    let id = card(&ctx).0;
    let screen = SpriteTestScreen::new(Some((id, ImageInfo::new(1, 1))), String::new());
    let buf = draw_on(&ctx, &screen, spec());
    let sprites = buf.sprites();
    assert_eq!(sprites.len(), 8);
    assert!(sprites.iter().all(|s| s.src == Rect::new(0, 0, 1, 1)));
}

#[test]
fn a_console_too_small_drops_the_shots_outside_it() {
    let ctx = ctx();
    let buf = draw_on(&ctx, &screen(&ctx), ConsoleSpec::text(8, 5));
    // Only the 1x and 3x shots reach into 64 × 80 pixels.
    let dests: Vec<_> = buf.sprites().iter().map(|s| s.dest.x).collect();
    assert_eq!(dests, [16]);
}

#[test]
fn the_skin_keeps_a_shots_opacity_and_drops_one_wholly_clipped() {
    let ctx = ctx();
    let mut view = screen(&ctx).view(&ctx, spec());
    view.shots.truncate(3);
    view.shots[0].sprite.opacity = 0;
    view.shots[1].sprite.opacity = 1;
    view.shots[2].sprite.clip = Rect::new(0, 0, 0, 0);
    let shown: Vec<_> = painted(&ctx, &view)
        .sprites()
        .iter()
        .map(|s| s.opacity)
        .collect();
    assert_eq!(shown, [0, 1]);
}

#[test]
fn cancel_closes_with_the_cancel_sound_and_nothing_else_does_anything() {
    let mut ctx = ctx();
    let mut screen = screen(&ctx);
    assert_eq!(Screen::<Toy>::name(&screen), "sprite_test");
    let frame = |a: &[Action]| FrameInput::new(a.to_vec(), 0.0, vec![]);
    let others = frame(&[Action::Confirm, Action::CursorDown]);
    let stay = Screen::<Toy>::update(&mut screen, &mut ctx, &others);
    assert!(matches!(stay, Transition::None));
    assert_eq!(ctx.audio.pending(), []);
    let cancel = frame(&[Action::Confirm, Action::Cancel]);
    let pop = Screen::<Toy>::update(&mut screen, &mut ctx, &cancel);
    assert!(matches!(pop, Transition::Pop));
    let sounds = ctx.audio.take();
    let cues: Vec<_> = sounds.iter().map(|s| s.cue()).collect();
    assert_eq!(cues, [Some("ui_cancel")]);
}

#[test]
fn it_declares_cancel_alone() {
    let ctx = ctx();
    assert_eq!(
        Screen::<Toy>::actions(&screen(&ctx)),
        Some(vec![Action::Cancel])
    );
}

#[test]
fn the_frames_items_snapshot() {
    let ctx = ctx();
    let buf = draw_on(&ctx, &screen(&ctx), spec());
    let items: Vec<String> = buf
        .sprites()
        .iter()
        .map(|s| {
            format!(
                "{:?} src {:?} dest {:?} clip {:?} flip {} opacity {}",
                s.layer, s.src, s.dest, s.clip, s.flip_x, s.opacity
            )
        })
        .collect();
    insta::assert_snapshot!(items.join("\n"));
}
