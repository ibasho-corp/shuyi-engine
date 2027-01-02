//! A number in big digits, three rows tall, drawn in half blocks: the
//! count an idle game is about.

use shuyi::prelude::*;

/// The shapes drawn big, each five rows of pixels, a bit a pixel, the
/// leftmost the highest of its three.
const SHAPES: [(char, [u8; 5]); 12] = [
    ('0', [0b111, 0b101, 0b101, 0b101, 0b111]),
    ('1', [0b110, 0b010, 0b010, 0b010, 0b111]),
    ('2', [0b111, 0b001, 0b111, 0b100, 0b111]),
    ('3', [0b111, 0b001, 0b111, 0b001, 0b111]),
    ('4', [0b101, 0b101, 0b111, 0b001, 0b001]),
    ('5', [0b111, 0b100, 0b111, 0b001, 0b111]),
    ('6', [0b111, 0b100, 0b111, 0b101, 0b111]),
    ('7', [0b111, 0b001, 0b001, 0b001, 0b001]),
    ('8', [0b111, 0b101, 0b111, 0b101, 0b111]),
    ('9', [0b111, 0b101, 0b111, 0b001, 0b111]),
    ('.', [0, 0, 0, 0, 0b100]),
    (',', [0, 0, 0, 0b100, 0b100]),
];

/// The columns from one shape to the next: a digit's three, or a point's
/// one, and a gap.
fn columns(c: char) -> i32 {
    if c.is_ascii_digit() { 4 } else { 2 }
}

/// The shape of `c`, if it has one.
fn shape(c: char) -> Option<&'static [u8; 5]> {
    SHAPES.iter().find(|(of, _)| *of == c).map(|(_, rows)| rows)
}

/// A number's digits, to draw big, and what follows them in the font's own
/// size: its suffix (`M`) and its unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number<'a> {
    digits: &'a str,
    rest: String,
}

impl<'a> Number<'a> {
    /// `number` as the player's language writes it, counting `unit`.
    pub fn new(number: &'a str, unit: &str) -> Self {
        let end = number.find(|c| shape(c).is_none()).unwrap_or(number.len());
        let (digits, suffix) = number.split_at(end);
        let rest = format!("{suffix} {unit}").trim_start().to_owned();
        Self { digits, rest }
    }

    /// Its columns in `buf`.
    pub fn width(&self, buf: &GlyphBuffer) -> i32 {
        self.digits.chars().map(columns).sum::<i32>() + buf.text_cells(&self.rest)
    }

    /// Paints it from the cell `(x, y)` down three rows, the digits in the
    /// first of `inks` and the rest, at their foot, in the second.
    pub fn paint(&self, buf: &mut GlyphBuffer, (mut x, y): (i32, i32), inks: (Rgb, Rgb), bg: Rgb) {
        for c in self.digits.chars() {
            let Some(rows) = shape(c) else { continue };
            for (row, pair) in (y..).zip(rows.chunks(2)) {
                for (col, bit) in (x..).zip([0b100, 0b010, 0b001]) {
                    let on = |at: usize| pair.get(at).is_some_and(|bits| bits & bit != 0);
                    let block = match (on(0), on(1)) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        (false, false) => continue,
                    };
                    buf.set(col, row, Cell::new(block, inks.0, bg));
                }
            }
            x += columns(c);
        }
        buf.print(x, y + 2, &self.rest, inks.1, bg);
    }
}
