//! A flash on the one-bit screen (ticket 4153): a flash asked for in a
//! colour whose role's pattern says `invert: true` (the test map's
//! [`Swatch::Invert`]) flips the pixels under its veil as it fades, played
//! by `Game` with idle motion on and drawn by the one-bit renderer. A
//! golden picture (the `.png` beside the `.snap`): the frame before, and
//! 0, 100 and 200 ms into a flash of 300 ms.

use super::*;

use shuyi_assets::font::FontAtlasDef;

use crate::frame::console::ConsoleSpec;
use crate::frame::flash::Flash;
use crate::frame::onebit::test_map::{Swatch, c, test_map};
use crate::frame::onebit::{FRAME_BYTES, Font, Frame, HEIGHT, WIDTH, is_white, render};
use crate::toy::{Toy, ToyCtx};

/// A board on white: a black block, a grey one and a row of `X`s.
struct Board;

impl Screen<Toy> for Board {
    fn name(&self) -> &'static str {
        "board"
    }
    fn update(&mut self, _: &mut ToyCtx, _: &FrameInput<crate::toy::Action>) -> Transition<Toy> {
        Transition::None
    }
    fn draw(&self, _: &ToyCtx, buf: &mut GlyphBuffer) {
        let cell = |fg: Swatch, bg: Swatch| Cell::new(' ', c(fg), c(bg));
        buf.fill_rect(buf.bounds(), cell(Swatch::Black, Swatch::White));
        buf.fill_rect(Rect::new(3, 3, 12, 6), cell(Swatch::Black, Swatch::Black));
        buf.fill_rect(Rect::new(20, 3, 12, 6), cell(Swatch::Black, Swatch::Grey));
        for x in 3..47 {
            buf.set(x, 11, Cell::new('X', c(Swatch::Black), c(Swatch::White)));
        }
    }
}

/// The one-bit font: `X` a 4 × 8 block in its cell.
fn font_bits() -> (FontAtlasDef, Vec<u8>) {
    let atlas = FontAtlasDef::new(8, 16, [('X', 0)].into(), 32);
    let mut bits = vec![0u8; 16];
    bits[4..12].fill(0b0011_1100);
    (atlas, bits)
}

/// The frame `game` shows, drawn one-bit.
fn one_bit(game: &Game<Toy>) -> Box<Frame> {
    let (atlas, bits) = font_bits();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    render(game.buffer(), &font, &(), &test_map(), &mut frame);
    frame
}

/// How many pixels differ between `a` and `b`.
fn flipped(a: &Frame, b: &Frame) -> usize {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x ^ y).count_ones() as usize)
        .sum()
}

/// `frames` side by side, two pixels of grey between, as a greyscale PNG.
fn sheet(frames: &[Box<Frame>]) -> Vec<u8> {
    let gap = 2;
    let count = i32::try_from(frames.len()).unwrap();
    let width = WIDTH * count + gap * (count - 1);
    let mut pixels = Vec::new();
    for y in 0..HEIGHT {
        for (i, frame) in frames.iter().enumerate() {
            if i > 0 {
                pixels.extend([128; 2]);
            }
            pixels.extend((0..WIDTH).map(|x| if is_white(frame, x, y) { 255 } else { 0 }));
        }
    }
    let mut png = Vec::new();
    let size = |n: i32| u32::try_from(n).unwrap();
    let mut encoder = png::Encoder::new(&mut png, size(width), size(HEIGHT));
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    png
}

#[test]
fn an_invert_flash_flips_the_one_bit_screen_as_it_fades() {
    let mut ctx = crate::toy::ctx();
    ctx.console = ConsoleSpec::text(50, 15);
    ctx.idle_motion = IdleMotion::On;
    let mut game = Game::new(ctx, Box::new(Board), GameHooks::default());
    let before = one_bit(&game);
    game.ctx_mut().flash(Flash::new(c(Swatch::Invert), 300));
    game.redraw();
    let mut frames = vec![before.clone(), one_bit(&game)];
    for _ in 0..2 {
        game.frame(&[], 0.1);
        frames.push(one_bit(&game));
    }
    let all = usize::try_from(WIDTH * HEIGHT).unwrap();
    let seen: Vec<usize> = frames[1..].iter().map(|f| flipped(&before, f)).collect();
    // At full strength every pixel flips; then fewer and fewer.
    assert_eq!(seen[0], all);
    assert!(
        seen[0] > seen[1] && seen[1] > seen[2] && seen[2] > 0,
        "{seen:?}"
    );
    // Faded out, the frame is the one before.
    game.frame(&[], 0.1);
    assert_eq!(flipped(&before, &one_bit(&game)), 0);
    assert_eq!(game.buffer().veil(), None);
    insta::assert_binary_snapshot!("onebit_invert_flash.png", sheet(&frames));
}
