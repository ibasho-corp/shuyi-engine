//! The HUD kit's elements: what each shows at a step, and its look in
//! cells and in pictures (ticket 4102).

use proptest::prelude::*;
use shuyi_assets::keymap::{Chord, Key};

use super::*;
use crate::frame::glyph_buffer::{Paint, PxRect, Sprite};
use crate::frame::key_cap::KeyCapStyle;
use crate::frame::{ConsoleSpec, Layer, SortKey};
use crate::platform_facts::ScreenColor;
use crate::prelude::*;
use crate::settings::Motion;
use crate::text::Label;
use crate::toy::{self, Action, RIGHT_HANDED, ToyCtx};

fn says(text: &str) -> Label {
    Label::Text(text.into())
}

/// `element` on a blank console of `cols` by `rows` cells, in its top left
/// corner.
fn painted(ctx: &ToyCtx, size: (u16, u16), element: &impl Widget<toy::Toy>) -> GlyphBuffer {
    painted_at(ctx, size, (0, 0), element).0
}

/// [`painted`] `at` cells in from the corner, and the cells it took.
fn painted_at(
    ctx: &ToyCtx,
    (cols, rows): (u16, u16),
    at: (i32, i32),
    element: &impl Widget<toy::Toy>,
) -> (GlyphBuffer, Rect) {
    let bg = ctx.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(cols, rows), Cell::new(' ', bg, bg));
    buf.set_widths(ctx.widths().clone());
    buf.set_key_caps(ctx.key_caps());
    let place = paint(ctx, &mut buf, Anchor::TopLeft, at, element);
    (buf, place)
}

fn still() -> ToyCtx {
    let mut ctx = toy::ctx();
    ctx.preview_settings(|s| s.motion = Motion::Reduced);
    ctx
}

fn one_bit() -> ToyCtx {
    let mut ctx = toy::ctx();
    ctx.platform.screen = ScreenColor::OneBit;
    ctx
}

#[test]
fn a_loss_stays_on_the_bar_then_drains_to_the_value() {
    let ctx = toy::ctx();
    let mut bar = HudBar::new(100);
    assert_eq!(bar.view(&ctx, 0).trail, 100);
    bar.set(40, 50);
    let trail = |bar: &HudBar, now| bar.view(&ctx, now).trail;
    assert_eq!((trail(&bar, 50), trail(&bar, 70)), (100, 100));
    // Eased out: three quarters of the way at half the time.
    assert_eq!(trail(&bar, 85), 55);
    assert_eq!((trail(&bar, 99) > 39, trail(&bar, 100)), (true, 40));
    // Set to the same each frame, it drains all the same.
    bar.set(40, 84);
    assert_eq!(trail(&bar, 85), 55);
    // A second loss goes on from what still shows, after its own wait.
    bar.set(10, 85);
    assert_eq!((trail(&bar, 105), trail(&bar, 135)), (55, 10));
    // What is gained shows at once, and never past the most.
    bar.set(500, 200);
    assert_eq!((bar.value(), trail(&bar, 200)), (100, 100));
    let low = HudBar::new(9).with_value(4);
    assert_eq!((low.value(), trail(&low, 0)), (4, 4));
}

#[test]
fn reduced_motion_slides_and_fades_nothing() {
    let ctx = still();
    let mut bar = HudBar::new(100);
    bar.set(40, 0);
    let trails = [0, 35, 49, 50].map(|now| bar.view(&ctx, now).trail);
    assert_eq!(trails, [100, 100, 100, 40]);
    let mut coins = Counter::new(HudIcon::new('$'), 1);
    coins.set(2, 0);
    let pulses = [0, 23, 24].map(|now| coins.view(&ctx, now).pulse);
    assert_eq!(pulses, [255, 255, 0]);
}

#[test]
fn a_bar_in_pieces_fills_them_in_turn() {
    let ctx = toy::ctx();
    let row = |value, width, segments| {
        let bar = HudBar::new(4).with_value(value);
        let bar = bar.with_width(width).with_segments(segments);
        painted(&ctx, (12, 1), &bar.view(&ctx, 0)).row_text(0)
    };
    assert_eq!(row(3, 11, 4), "██ ██ ██ ░░ ");
    // The cells left over go to the first pieces; a piece half full.
    assert_eq!(row(1, 12, 2), "███░░░ ░░░░░");
    // Just wide enough for its gaps, then too narrow: one piece.
    assert_eq!(row(2, 7, 4), "█ █ ░ ░     ");
    assert_eq!(row(2, 6, 4), "███░░░      ");
    assert_eq!(row(0, 6, 0), "░░░░░░      ");
    // A bar of nothing is empty, not a panic.
    let none = HudBar::new(0).with_width(3).view(&ctx, 0);
    assert_eq!(painted(&ctx, (3, 1), &none).row_text(0), "░░░");
}

#[test]
fn a_bar_is_painted_in_its_own_color_and_in_the_texts_without_colors() {
    let color = |ctx: &ToyCtx| {
        let bar = HudBar::new(4).colored(EngineColor::Accent);
        let buf = painted(ctx, (20, 1), &bar.view(ctx, 0));
        buf.get(0, 0).map(|cell| cell.fg)
    };
    let (ctx, mono) = (toy::ctx(), one_bit());
    assert_eq!(color(&ctx), Some(ctx.palette.engine(EngineColor::Accent)));
    assert_eq!(color(&mono), Some(mono.palette.engine(EngineColor::Text)));
}

/// The toy naming its card for a bar's track, 2 pixels of border, and for
/// its fill.
fn pictures() -> ToyCtx {
    let mut ctx = toy::ctx();
    for (name, border) in [(HUD_TRACK, 2), (HUD_FILL, 0)] {
        let frame = ctx.game.whole_card_frame(border, 1);
        ctx.game.frames.insert(name.into(), frame);
    }
    ctx
}

#[test]
fn a_bar_in_pictures_fills_the_tracks_inside_by_the_pixel() {
    let ctx = pictures();
    let mut bar = HudBar::new(100).with_width(8);
    bar.set(25, 0);
    let buf = painted(&ctx, (8, 1), &bar.view(&ctx, 0));
    assert_eq!(buf.row_text(0), "        ", "no glyph of the bar's");
    let sprites = buf.sprites();
    assert!(
        sprites
            .iter()
            .all(|s| (s.layer, s.sort) == (Layer::Over, SortKey::UI))
    );
    let fills = |role| {
        let paint = Paint::Tinted(ctx.palette.engine(role));
        let of = sprites.iter().filter(move |s: &&Sprite| s.paint == paint);
        of.map(|s| s.dest).collect::<Vec<_>>()
    };
    // 64 by 16 pixels, the track's borders left out: 60 by 12.
    assert_eq!(fills(EngineColor::Warning), [PxRect::new(2, 2, 60, 12)]);
    assert_eq!(fills(EngineColor::Highlight), [PxRect::new(2, 2, 15, 12)]);
    // Without its fill, or with the pictures off, a bar is cells.
    let mut no_fill = pictures();
    no_fill.game.frames.remove(HUD_FILL);
    let cells = painted(&no_fill, (8, 1), &bar.view(&no_fill, 0));
    assert_eq!(
        (cells.row_text(0).as_str(), cells.sprites().len()),
        ("██▒▒▒▒▒▒", 0)
    );
}

#[test]
fn a_counter_writes_its_number_and_pulses_when_it_changes() {
    let ctx = toy::ctx();
    let mut coins = Counter::new(HudIcon::new('$'), 1234);
    let view = coins.view(&ctx, 0);
    assert_eq!((view.text.as_str(), view.pulse), ("1,234", 0));
    assert_eq!(painted(&ctx, (10, 1), &view).row_text(0), " $ 1,234  ");
    coins.set(1234, 5);
    assert_eq!(coins.view(&ctx, 5).pulse, 0, "the same number");
    coins.set(1235, 5);
    assert_eq!(coins.value(), 1235);
    let pulses = [5, 17, 29].map(|now| coins.view(&ctx, now).pulse);
    assert_eq!(pulses, [255, 128, 0]);
    let fg = |now| {
        painted(&ctx, (10, 1), &coins.view(&ctx, now))
            .get(3, 0)
            .map(|c| c.fg)
    };
    assert_eq!(fg(5), Some(ctx.palette.engine(EngineColor::Highlight)));
    assert_eq!(fg(29), Some(ctx.palette.engine(EngineColor::Text)));
}

#[test]
fn an_objective_done_has_another_mark() {
    let ctx = toy::ctx();
    let mut line = ObjectiveLine::new(says("Find the key"));
    let row = |line: &ObjectiveLine| painted(&ctx, (16, 1), &line.view(&ctx)).row_text(0);
    assert_eq!(row(&line), " ► Find the key ");
    line.done = true;
    assert_eq!(row(&line), " √ Find the key ");
    // One wider than the frame is cut, never past its edge.
    let long = ObjectiveLine::new(says("Find the key of the north gate"));
    assert_eq!(row(&long), " ► Find the key…");
}

#[test]
fn a_prompt_names_the_players_key_and_follows_a_rebind() {
    let mut ctx = toy::ctx();
    let prompt = Prompt::new(Action::Confirm, says("Open"));
    let key = key_name_of(&ctx);
    let view = prompt.view(&ctx);
    assert_eq!((view.action, &view.key), ("Confirm", &key));
    assert!(painted(&ctx, (20, 1), &view).shows(&format!("{key} Open")));

    let mut bindings = ctx.layout_bindings(RIGHT_HANDED);
    let taken = bindings.bind(Action::Confirm, 0, Chord::plain(Key::G));
    assert_eq!(taken, Ok(None));
    ctx.set_layout_bindings(RIGHT_HANDED, bindings).unwrap();
    let rebound = prompt.view(&ctx);
    assert_ne!(rebound.key, key);
    assert_eq!(rebound.key, key_name_of(&ctx));
    assert!(painted(&ctx, (20, 1), &rebound).shows(&format!("{} Open", rebound.key)));
}

fn key_name_of(ctx: &ToyCtx) -> String {
    crate::input::help_keys::key_name(ctx.help_keys(), Action::Confirm)
}

#[test]
fn a_prompts_key_is_a_cap_where_the_game_draws_them() {
    let toy = toy::ctx().game.with_key_caps(Some(KeyCapStyle::new()));
    let mut ctx = Ctx::new(toy).unwrap();
    ctx.use_layout(RIGHT_HANDED);
    let view = Prompt::new(Action::Confirm, says("Open")).view(&ctx);
    let buf = painted(&ctx, (20, 1), &view);
    assert_eq!(buf.glyph_styles().count(), view.key.chars().count());
    // The cap's extra cells are measured: the text isn't cut.
    assert!(buf.shows("Open"));
}

#[test]
fn slots_shade_what_is_left_of_a_cooldown() {
    let ctx = one_bit();
    let bow = Slot::new(HudIcon::new('b'));
    let strip = SlotStrip::new(vec![bow, bow.cooling(1, 3), Slot::EMPTY]).with_selected(2);
    let buf = painted(&ctx, (15, 3), &strip);
    assert_eq!(
        buf.rows(),
        ["╔═══╗╔═══╗╔═══╗", "║ b ║║░b ║║   ║", "╚═══╝╚═══╝╚═▲═╝"]
    );
    // Ready again, or with no cooldown at all, it isn't shaded.
    let ready = SlotStrip::new(vec![bow.cooling(0, 3), bow.cooling(3, 0)]);
    assert_eq!(painted(&ctx, (10, 3), &ready).row_text(1), "║ b ║║ b ║");
    // Only the slots that fit whole are painted.
    assert_eq!(painted(&ctx, (12, 3), &strip).row_text(1), "║ b ║║░b ║  ");
}

#[test]
fn a_cooldown_darkens_a_slot_from_the_bottom_on_a_screen_with_colors() {
    let ctx = toy::ctx();
    let bow = Slot::new(HudIcon::new('b'));
    let buf = painted(&ctx, (5, 3), &SlotStrip::new(vec![bow.cooling(1, 4)]));
    let shades: Vec<_> = buf.overlays().iter().map(|o| o.rect).collect();
    assert_eq!(shades, [PxRect::new(5, 31, 30, 8)]);
    assert_eq!(buf.row_text(1), "│ b │");
    let buf = painted(&ctx, (5, 3), &SlotStrip::new(vec![bow.cooling(4, 4)]));
    let shades: Vec<_> = buf.overlays().iter().map(|o| o.rect).collect();
    assert_eq!(shades, [PxRect::new(5, 9, 30, 30)]);
}

#[test]
fn a_toast_waits_for_room_then_stays_its_whole_time() {
    let ctx = toy::ctx();
    let mut toasts = Toasts::new().with_most(2);
    for (text, lasts) in [("a", 10), ("b", 30), ("c", 10), ("d", 10)] {
        toasts.push(Toast::new(says(text)).lasting(lasts), 100);
    }
    let shown = |now| {
        let view = toasts.view(&ctx, now);
        let texts: String = view
            .toasts
            .iter()
            .map(|toast| toast.text.as_str())
            .collect();
        (texts, view.waiting)
    };
    assert_eq!(shown(99), (String::new(), 4));
    assert_eq!(shown(100), ("ab".into(), 2));
    assert_eq!(shown(109), ("ab".into(), 2));
    assert_eq!(shown(110), ("bc".into(), 1));
    assert_eq!(shown(120), ("bd".into(), 0));
    assert_eq!(shown(130), (String::new(), 0));
    toasts.drop_finished(129);
    assert!(!toasts.is_empty());
    toasts.drop_finished(130);
    assert!(toasts.is_empty());
}

proptest! {
    /// However they are pushed, no more than the most show at once, in the
    /// order they came, and each shows for exactly as long as it lasts.
    #[test]
    fn toasts_keep_their_order_their_time_and_the_most(
        most in 1usize..4,
        pushes in prop::collection::vec((0u32..20, 1u32..25), 1..8),
    ) {
        let ctx = toy::ctx();
        let mut toasts = Toasts::new().with_most(most);
        let mut shown = vec![0; pushes.len()];
        let (mut due, mut at) = (Vec::new(), 0);
        for &(wait, lasts) in &pushes {
            at += wait;
            due.push((at, lasts));
        }
        for now in 0..at + 25 * 8 {
            for (i, &(_, lasts)) in due.iter().enumerate().filter(|(_, d)| d.0 == now) {
                toasts.push(Toast::new(says(&i.to_string())).lasting(lasts), now);
            }
            toasts.drop_finished(now);
            let view = toasts.view(&ctx, now);
            let ids: Vec<usize> = view.toasts.iter().map(|t| t.text.parse().unwrap()).collect();
            prop_assert!(ids.len() <= most && ids.is_sorted(), "{ids:?}");
            // Nothing waits while there is room.
            prop_assert!(view.waiting == 0 || ids.len() == most);
            for i in ids {
                shown[i] += 1;
            }
        }
        prop_assert!(toasts.is_empty());
        let lasts: Vec<u32> = pushes.iter().map(|push| push.1).collect();
        prop_assert_eq!(shown, lasts);
    }
}

#[test]
fn toasts_stack_in_boxes_of_one_width() {
    let ctx = toy::ctx();
    let mut toasts = Toasts::new();
    toasts.push(Toast::new(says("Saved")), 0);
    toasts.push(Toast::new(says("A heart")).with_icon(HudIcon::new('♥')), 0);
    let view = toasts.view(&ctx, TOAST_LASTS - 1);
    let boxes = [
        "┌───────────┐ ",
        "│ Saved     │ ",
        "└───────────┘ ",
        "┌───────────┐ ",
        "│ ♥ A heart │ ",
        "└───────────┘ ",
    ];
    assert_eq!(painted(&ctx, (14, 6), &view).rows(), boxes);
    // Of two, a room of five rows holds the older one alone.
    let cut = painted(&ctx, (14, 5), &view);
    assert!(cut.shows("Saved") && !cut.shows("A heart"));
}

#[test]
fn a_boss_has_its_name_on_the_box_of_its_bar() {
    let ctx = toy::ctx();
    let mut bar = HudBar::new(10).with_width(10);
    bar.set(5, 0);
    let boss = BossBar::new(says("Gate"), bar).view(&ctx, 0);
    let boxed = ["┌─ Gate ─────┐", "│ █████▒▒▒▒▒ │", "└────────────┘"];
    assert_eq!(painted(&ctx, (14, 3), &boss).rows(), boxed);
    // The box is its bar and two cells on each side, whatever room is left.
    for width in [1, 10, 17] {
        let bar = HudBar::new(10).with_width(width);
        let boss = BossBar::new(says("Gate"), bar).view(&ctx, 0);
        let (_, place) = painted_at(&ctx, (40, 6), (3, 1), &boss);
        assert_eq!(place, Rect::new(3, 1, i32::from(width) + 4, 3));
    }
    // A frame too small for the box paints no bar past it.
    painted(&ctx, (3, 2), &boss);
}

#[test]
fn an_icons_picture_makes_room_for_itself_where_pictures_show() {
    let card = |ctx: &ToyCtx| {
        let slice = ctx.game.whole_card_frame(0, 1).slice;
        HudIcon::new('♥').with_picture(slice.picture)
    };
    let (ctx, mono) = (toy::ctx(), one_bit());
    let hearts = Counter::new(card(&ctx), 3);
    let buf = painted(&ctx, (8, 1), &hearts.view(&ctx, 0));
    assert_eq!(buf.row_text(0), "    3   ");
    let dests: Vec<_> = buf.sprites().iter().map(|s| s.dest).collect();
    assert_eq!(dests, [PxRect::new(8, 0, 16, 16)]);
    let buf = painted(&mono, (8, 1), &hearts.view(&mono, 0));
    assert_eq!(
        (buf.row_text(0).as_str(), buf.sprites().len()),
        (" ♥ 3    ", 0)
    );
}

#[test]
fn an_element_takes_no_input_and_measures_no_more_than_its_room() {
    let mut ctx = toy::ctx();
    let mut bar = HudBar::new(4).view(&ctx, 0);
    let input = WidgetInput::new(Some(Action::Confirm), None);
    assert_eq!(bar.handle(&mut ctx, &input), Handled::Unused);
    assert_eq!(Widget::<toy::Toy>::kind(&bar), "hud_bar");
    let room = Size { w: 7, h: 0 };
    assert_eq!(bar.measure(&ctx, room), room);
}

/// An icon of `cols` by `rows` whole cells, as a picture.
fn big(ctx: &ToyCtx, (cols, rows): (u32, u32)) -> HudIcon {
    let mut picture = ctx.game.whole_card_frame(0, 1).slice.picture;
    (picture.rect.w, picture.rect.h) = (cols * 8, rows * 16);
    HudIcon::new('?').with_picture(picture)
}

/// Where `glyph` is in `buf`.
fn find(buf: &GlyphBuffer, glyph: char) -> Vec<(i32, i32)> {
    let Rect { w, h, .. } = buf.bounds();
    let cells = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
    let is = |&(x, y): &(i32, i32)| buf.get(x, y).is_some_and(|cell| cell.glyph == glyph);
    cells.filter(is).collect()
}

/// The one rectangle around all of `rects`.
fn hull(rects: &[PxRect]) -> PxRect {
    let low = |of: fn(&PxRect) -> i32| rects.iter().map(of).min().unwrap();
    let high = |of: fn(&PxRect) -> i32| rects.iter().map(of).max().unwrap();
    let (x, y) = (low(|r| r.x), low(|r| r.y));
    PxRect::new(x, y, high(|r| r.x + r.w) - x, high(|r| r.y + r.h) - y)
}

#[test]
fn a_glyph_is_in_the_middle_of_a_slot_sized_by_a_picture() {
    let ctx = toy::ctx();
    // (the picture's cells, the glyph's in the second box, the mark's)
    for (size, glyph, mark) in [
        ((6, 6), (13, 6), (13, 10)),
        ((3, 1), (9, 4), (9, 5)),
        ((7, 4), (15, 5), (15, 8)),
    ] {
        let slots = vec![Slot::new(big(&ctx, size)), Slot::new(HudIcon::new('b'))];
        let strip = SlotStrip::new(slots).with_selected(1);
        let (buf, place) = painted_at(&ctx, (40, 20), (2, 3), &strip);
        let (w, h) = (size.0.cast_signed(), size.1.cast_signed());
        assert_eq!(place, Rect::new(2, 3, 2 * (w + 2), h + 2));
        assert_eq!(find(&buf, 'b'), [glyph], "{size:?}");
        assert_eq!(find(&buf, '▲'), [mark], "{size:?}");
        let picture: Vec<_> = buf.sprites().iter().map(|s| s.dest).collect();
        assert_eq!(picture, [PxRect::new(24, 64, w * 8, h * 16)]);
    }
}

#[test]
fn a_line_is_as_wide_as_its_parts_and_its_text_is_level_with_a_tall_icon() {
    let ctx = toy::ctx();
    for (size, y) in [((2, 6), 5), ((4, 3), 4), ((1, 1), 3)] {
        let coins = Counter::new(big(&ctx, size), 1234).view(&ctx, 0);
        let (buf, place) = painted_at(&ctx, (30, 12), (2, 3), &coins);
        let (w, h) = (size.0.cast_signed(), size.1.cast_signed());
        assert_eq!(place, Rect::new(2, 3, 1 + w + 1 + 5 + 1, h));
        assert_eq!(buf.text_at(4 + w, y, 5), "1,234");
        assert_eq!(find(&buf, '1'), [(4 + w, y)]);
    }
}

#[test]
fn a_text_too_long_is_cut_at_its_elements_edge() {
    let ctx = toy::ctx();
    let coins = Counter::new(HudIcon::new('$'), 1_234_567).view(&ctx, 0);
    let prompt = Prompt::new(Action::Confirm, says("Open the door")).view(&ctx);
    let (buf, place) = painted_at(&ctx, (10, 1), (2, 0), &coins);
    assert_eq!(place, Rect::new(2, 0, 8, 1));
    assert_eq!(buf.row_text(0), "   $ 1,23…");
    let (buf, place) = painted_at(&ctx, (12, 1), (2, 0), &prompt);
    assert_eq!(place, Rect::new(2, 0, 10, 1));
    let row = buf.row_text(0);
    let open = format!("   {} Open", prompt.key);
    assert!(row.starts_with(&open) && row.ends_with('…'), "{row:?}");
}

#[test]
fn a_toasts_text_is_level_with_its_icon_and_cut_inside_its_box() {
    let ctx = toy::ctx();
    for (size, y) in [((2, 6), 3), ((2, 3), 2), ((2, 1), 1)] {
        let mut toasts = Toasts::new();
        toasts.push(
            Toast::new(says("012345678901")).with_icon(big(&ctx, size)),
            0,
        );
        let view = toasts.view(&ctx, 0);
        let buf = painted(&ctx, (14, 9), &view);
        assert_eq!(buf.row_text(y), "│    012345… │", "{size:?}");
        let (buf, place) = painted_at(&ctx, (30, 12), (1, 0), &view);
        assert_eq!(place, Rect::new(1, 0, 19, size.1.cast_signed() + 2));
        assert_eq!(buf.text_at(6, y, 12), "012345678901");
    }
}

#[test]
fn a_number_is_on_a_bar_only_while_it_pulses_without_colors() {
    let ctx = one_bit();
    let engine = |role| ctx.palette.engine(role);
    let (text, panel) = (engine(EngineColor::Text), engine(EngineColor::Panel));
    let mut coins = Counter::new(HudIcon::new('$'), 1);
    coins.set(2, 10);
    let at = |now| {
        let buf = painted(&ctx, (6, 1), &coins.view(&ctx, now));
        buf.get(3, 0).map(|cell| (cell.glyph, cell.fg, cell.bg))
    };
    assert_eq!(at(10), Some(('2', panel, text)));
    assert_eq!(at(33), Some(('2', panel, text)));
    assert_eq!(at(34), Some(('2', text, panel)));
}

#[test]
fn only_a_cooling_slot_is_dimmed_and_only_colors_shade_by_the_pixel() {
    let bow = Slot::new(HudIcon::new('b'));
    for (ctx, shades) in [(toy::ctx(), 1), (one_bit(), 0)] {
        let role = |role| Some(ctx.palette.engine(role));
        let (text, hint) = (role(EngineColor::Text), role(ctx.widget_look().hint));
        for (slot, fg, shades) in [
            (bow, text, 0),
            (bow.cooling(0, 3), text, 0),
            (bow.cooling(3, 0), text, 0),
            (bow.cooling(1, 3), hint, shades),
        ] {
            let buf = painted(&ctx, (5, 3), &SlotStrip::new(vec![slot]));
            assert_eq!(buf.get(2, 1).map(|cell| cell.fg), fg, "{slot:?}");
            assert_eq!(buf.overlays().len(), shades, "{slot:?}");
        }
    }
}

#[test]
fn a_cooldown_fills_a_slot_up_to_its_frames_inner_edge() {
    let toy = toy::ctx().game;
    // A box of 5 by 3 cells at (2, 3): 40 by 48 pixels at (16, 48).
    for (frame, room) in [
        (toy.whole_card_frame(3, 1), PxRect::new(19, 51, 34, 42)),
        (toy.whole_card_frame(2, 2), PxRect::new(20, 52, 32, 40)),
        // Reaching out, its border ends nearer the box's edge.
        (
            toy.whole_card_frame(3, 1).with_outset(2),
            PxRect::new(17, 49, 38, 46),
        ),
        // Thicker than a cell across, then also down: no border is drawn
        // over the inside cells.
        (toy.whole_card_frame(5, 2), PxRect::new(24, 58, 24, 28)),
        (toy.whole_card_frame(6, 3), PxRect::new(24, 64, 24, 16)),
    ] {
        let mut ctx = toy::ctx();
        ctx.game.frames.insert("panel".into(), frame);
        for (left, rows) in [(4, room.h), (2, room.h / 2)] {
            let strip = SlotStrip::new(vec![Slot::new(HudIcon::new('b')).cooling(left, 4)]);
            let (buf, _) = painted_at(&ctx, (12, 8), (2, 3), &strip);
            let shades: Vec<_> = buf.overlays().iter().map(|o| o.rect).collect();
            let y = room.y + room.h - rows;
            assert_eq!(shades, [PxRect::new(room.x, y, room.w, rows)], "{frame:?}");
        }
    }
}

#[test]
fn a_bars_track_reaches_out_and_stops_at_the_buffers_edge() {
    let mut ctx = pictures();
    let mut frame = ctx.game.whole_card_frame(2, 1).with_outset(3);
    (frame.slice.borders.left, frame.slice.borders.top) = (4, 5);
    ctx.game.frames.insert(HUD_TRACK.into(), frame);
    let bar = HudBar::new(4).with_width(6).view(&ctx, 0);
    let parts = |at| {
        let (buf, _) = painted_at(&ctx, (12, 4), at, &bar);
        let sprites = buf.sprites().into_iter();
        let (track, fill): (Vec<_>, Vec<_>) = sprites.partition(|s| s.paint == Paint::Image);
        let dests = |of: Vec<Sprite>| of.iter().map(|s| s.dest).collect::<Vec<_>>();
        (hull(&dests(track)), hull(&dests(fill)))
    };
    // 48 by 16 pixels at (16, 32), 3 more on each side.
    let (track, fill) = (PxRect::new(13, 29, 54, 22), PxRect::new(17, 34, 48, 15));
    assert_eq!(parts((2, 2)), (track, fill));
    // In the corner there is no room to reach out up and left.
    let (track, fill) = (PxRect::new(0, 0, 51, 19), PxRect::new(4, 5, 45, 12));
    assert_eq!(parts((0, 0)), (track, fill));
}
