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
fn painted(ctx: &ToyCtx, (cols, rows): (u16, u16), element: &impl Widget<toy::Toy>) -> GlyphBuffer {
    let bg = ctx.palette.engine(EngineColor::Background);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::text(cols, rows), Cell::new(' ', bg, bg));
    buf.set_widths(ctx.widths().clone());
    buf.set_key_caps(ctx.key_caps());
    paint(ctx, &mut buf, Anchor::TopLeft, (0, 0), element);
    buf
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
    // Too narrow for its gaps: one piece.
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
