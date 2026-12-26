//! The pages of the name grid a language spells names on
//! ([`LangInfo::name_grid`](super::LangInfo::name_grid)): the letter grid
//! of a console's naming screen, for a device with no keyboard.
use crate::prelude::*;

use alloc::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::text_width;
use crate::font::CellWidths;

/// The most pages a language's name grid has.
pub const MAX_PAGES: usize = 8;
/// The most rows of letters a page has: with the digit row and the bottom
/// row, the grid's box is then 20 cells tall.
pub const MAX_ROWS: usize = 6;
/// The most characters a row of a page has.
pub const MAX_ROW_CHARS: usize = 13;
/// The most cells a row of a page takes drawn, each letter with a space
/// either side: 13 narrow letters (39), or 10 wide ones (40), so a row
/// fits the 46-cell box of the engine's profiles screen.
pub const MAX_ROW_CELLS: usize = 40;

/// The `Latin` page's rows: A to Z, then a to z.
// check-text: not player text
const LATIN_ROWS: [&str; 4] = [
    "ABCDEFGHIJKLM",
    "NOPQRSTUVWXYZ",
    "abcdefghijklm",
    "nopqrstuvwxyz",
];

/// The `Accented` page's rows: the 62 letters of Latin-1 (U+00C0 to
/// U+00FF without `×` and `÷`), the 30 capitals in code order, then the 32
/// small letters from a new row, 13 to a row.
// check-text: not player text
const ACCENTED_ROWS: [&str; 6] = [
    "ÀÁÂÃÄÅÆÇÈÉÊËÌ",
    "ÍÎÏÐÑÒÓÔÕÖØÙÚ",
    "ÛÜÝÞ",
    "ßàáâãäåæçèéêë",
    "ìíîïðñòóôõöøù",
    "úûüýþÿ",
];

/// One page of a language's name grid.
///
/// A pack's `lang.ron` lists its pages: `name_grid: [Latin, Accented]`
/// for French, or its own letters, one string a row:
/// `name_grid: [Rows(["あいうえお", "かきくけこ"])]`.
///
/// Kind 6 of ADR-0039: more pages may come, so a `match` on it has a `_`
/// arm.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[non_exhaustive]
pub enum GridPage {
    /// A to Z and a to z, in four rows.
    Latin,
    /// The 62 accented and other letters of Latin-1 (`À` to `ÿ`), in six
    /// rows: the capitals, then the small letters.
    Accented,
    /// A pack's own letters, one string a row: 1 to [`MAX_ROWS`] rows of 1
    /// to [`MAX_ROW_CHARS`] letters, `-` or `'`, at most
    /// [`MAX_ROW_CELLS`] cells drawn, none twice in the page.
    Rows(Vec<String>),
}

impl GridPage {
    /// The page's rows of characters, top to bottom.
    pub fn rows(&self) -> Vec<&str> {
        match self {
            GridPage::Latin => LATIN_ROWS.to_vec(),
            GridPage::Accented => ACCENTED_ROWS.to_vec(),
            GridPage::Rows(rows) => rows.iter().map(String::as_str).collect(),
        }
    }
}

/// Whether `c` may be a cell of a page: a letter, `-` or `'`.
fn is_grid_char(c: char) -> bool {
    c.is_alphabetic() || c == '-' || c == '\''
}

/// The cells `row` takes drawn on the grid with `widths`: each character's
/// cells and a space either side.
fn drawn_cells(row: &str, widths: &CellWidths) -> usize {
    let mut one = [0; 4];
    row.chars()
        .map(|c| text_width(c.encode_utf8(&mut one), widths) + 2)
        .sum()
}

/// What is wrong with `pages`, a pack's name grid, its characters as wide
/// as `widths` has them, each problem naming the page by its number from 1
/// (and the row, for a row's): more than [`MAX_PAGES`] pages; a `Rows`
/// page with no row, or more than [`MAX_ROWS`]; a row empty or longer than
/// [`MAX_ROW_CHARS`], or wider drawn than [`MAX_ROW_CELLS`]; a character
/// that isn't a letter, `-` or `'`; a character twice in a page.
pub(crate) fn problems(pages: &[GridPage], widths: &CellWidths) -> Vec<String> {
    let mut problems = Vec::new();
    if pages.len() > MAX_PAGES {
        problems.push(format!(
            "name_grid has {} pages: at most {MAX_PAGES}",
            pages.len()
        ));
    }
    for (index, page) in pages.iter().enumerate() {
        let page_no = index + 1;
        let GridPage::Rows(rows) = page else {
            continue;
        };
        if rows.is_empty() || rows.len() > MAX_ROWS {
            problems.push(format!(
                "name_grid page {page_no} has {} rows: it needs 1 to {MAX_ROWS}",
                rows.len()
            ));
        }
        let mut seen = BTreeSet::new();
        let mut twice = BTreeSet::new();
        for (row_index, row) in rows.iter().enumerate() {
            let row_no = row_index + 1;
            let count = row.chars().count();
            let cells = drawn_cells(row, widths);
            if count == 0 || count > MAX_ROW_CHARS {
                problems.push(format!(
                    "name_grid page {page_no}, row {row_no} has {count} characters: \
                     it needs 1 to {MAX_ROW_CHARS}"
                ));
            } else if cells > MAX_ROW_CELLS {
                problems.push(format!(
                    "name_grid page {page_no}, row {row_no} is {cells} cells wide drawn \
                     (each letter with a space either side): at most {MAX_ROW_CELLS}"
                ));
            }
            for c in row.chars() {
                if !is_grid_char(c) {
                    problems.push(format!(
                        "name_grid page {page_no}, row {row_no}: `{c}` is not a letter, `-` or `'`"
                    ));
                }
                if !seen.insert(c) {
                    twice.insert(c);
                }
            }
        }
        for c in twice {
            problems.push(format!("name_grid page {page_no}: `{c}` is in it twice"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No problem.
    const NONE: [&str; 0] = [];

    fn rows(rows: &[&str]) -> GridPage {
        GridPage::Rows(rows.iter().map(|&r| r.to_owned()).collect())
    }

    #[test]
    fn the_accented_page_holds_exactly_the_62_latin1_letters_in_six_rows() {
        let page = GridPage::Accented.rows();
        assert_eq!(page.len(), 6);
        let counts: Vec<usize> = page.iter().map(|r| r.chars().count()).collect();
        assert_eq!(counts, [13, 13, 4, 13, 13, 6]);
        let chars: Vec<char> = page.iter().flat_map(|r| r.chars()).collect();
        let latin1: Vec<char> = ('\u{C0}'..='\u{FF}')
            .filter(|&c| c != '×' && c != '÷')
            .collect();
        assert_eq!(latin1.len(), 62);
        // In code order: the capitals end at U+00DE, and ß (U+00DF) opens
        // the small letters' first row.
        assert_eq!(chars, latin1);
        assert!(page[3].starts_with('ß'));
        assert!(chars.iter().all(|c| c.is_alphabetic()));
        assert!(page.iter().all(|r| r.chars().count() <= MAX_ROW_CHARS));
        assert_eq!(
            problems(&[GridPage::Latin, GridPage::Accented], &CellWidths::NARROW),
            NONE
        );
    }

    #[test]
    fn the_latin_page_is_a_to_z_then_a_to_z_small() {
        let chars: String = GridPage::Latin.rows().concat();
        let expected: String = ('A'..='Z').chain('a'..='z').collect();
        assert_eq!(chars, expected);
    }

    #[test]
    fn a_page_of_rows_within_the_limits_is_valid() {
        let kana = rows(&["あいうえお", "かきくけこ", "-'"]);
        assert_eq!(
            problems(
                &[GridPage::Latin, GridPage::Accented, kana],
                &CellWidths::NARROW
            ),
            NONE
        );
    }

    #[test]
    fn nine_pages_are_refused() {
        let pages = vec![GridPage::Latin; 9];
        assert_eq!(
            problems(&pages, &CellWidths::NARROW),
            ["name_grid has 9 pages: at most 8"]
        );
        assert_eq!(problems(&pages[..8], &CellWidths::NARROW), NONE);
    }

    #[test]
    fn seven_rows_or_none_are_refused_naming_the_page() {
        let seven = rows(&["a", "b", "c", "d", "e", "f", "g"]);
        assert_eq!(
            problems(&[GridPage::Latin, seven], &CellWidths::NARROW),
            ["name_grid page 2 has 7 rows: it needs 1 to 6"]
        );
        assert_eq!(
            problems(&[rows(&[])], &CellWidths::NARROW),
            ["name_grid page 1 has 0 rows: it needs 1 to 6"]
        );
        // Six, the most, are fine.
        let six = rows(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(problems(&[six], &CellWidths::NARROW), NONE);
    }

    #[test]
    fn a_row_of_14_characters_or_none_is_refused_naming_page_and_row() {
        let long = rows(&["xyz", "abcdefghijklmn"]);
        assert_eq!(
            problems(&[long], &CellWidths::NARROW),
            ["name_grid page 1, row 2 has 14 characters: it needs 1 to 13"]
        );
        assert_eq!(
            problems(&[GridPage::Accented, rows(&[""])], &CellWidths::NARROW),
            ["name_grid page 2, row 1 has 0 characters: it needs 1 to 13"]
        );
    }

    #[test]
    fn a_row_too_wide_drawn_is_refused_naming_page_and_row() {
        let wide = CellWidths::wide("あいうえおかきくけこさしす".chars());
        let ten = rows(&["あいうえおかきくけこ"]);
        assert_eq!(problems(&[ten], &wide), NONE, "10 wide letters fit");
        let thirteen = rows(&["ab", "あいうえおかきくけこさしす"]);
        assert_eq!(
            problems(core::slice::from_ref(&thirteen), &wide),
            [
                "name_grid page 1, row 2 is 52 cells wide drawn (each letter with a space either \
              side): at most 40"
            ]
        );
        // Narrow, the same row fits.
        assert_eq!(problems(&[thirteen], &CellWidths::NARROW), NONE);
        assert_eq!(drawn_cells("ABCDEFGHIJKLM", &wide), 39);
    }

    #[test]
    fn a_symbol_is_refused_naming_page_and_row() {
        assert_eq!(
            problems(&[rows(&["abc", "d×e"])], &CellWidths::NARROW),
            ["name_grid page 1, row 2: `×` is not a letter, `-` or `'`"]
        );
        assert_eq!(
            problems(&[rows(&["a1"])], &CellWidths::NARROW),
            ["name_grid page 1, row 1: `1` is not a letter, `-` or `'`"]
        );
    }

    #[test]
    fn a_character_twice_in_a_page_is_refused_naming_the_page() {
        assert_eq!(
            problems(
                &[GridPage::Latin, rows(&["abc", "dea"])],
                &CellWidths::NARROW
            ),
            ["name_grid page 2: `a` is in it twice"]
        );
        // Twice across two pages is fine.
        assert_eq!(
            problems(&[rows(&["abc"]), rows(&["abc"])], &CellWidths::NARROW),
            NONE
        );
    }
}
