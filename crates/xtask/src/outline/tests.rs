use super::*;

const RUST: &str = r##"//! A fixture.

use std::fmt;

/// Draws.
#[must_use]
pub fn draw(x: [u8; 4]) -> u8 {
    let s = "}{ not a brace";
    let c = '}';
    let r = r#"" } "#;
    x[0]
}

fn hidden() {}

pub struct Grid<'a> {
    cells: &'a [u8],
}

impl<'a> Grid<'a> {
    pub fn new(cells: &'a [u8]) -> Self {
        /* a } in a comment /* nested { */ */
        Self { cells }
    }

    fn private(&self) {}

    pub(crate) const SIZE: usize = 4;
}

impl fmt::Display for Grid<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "grid")
    }
}

pub mod nested {
    pub fn inner() {}

    fn not_listed() {}
}

mod private {
    pub fn not_listed_either() {}
}

pub use nested::{inner, self};

pub const fn constant() -> u8 { 1 }

pub static TABLE: [u8; 2] = [0; 2];

#[cfg(test)]
mod tests;
"##;

#[test]
fn a_rust_file_gives_its_public_items_and_impls_with_their_ranges() {
    assert_eq!(
        rust(RUST),
        [
            "pub fn draw  L7-L12",
            "pub struct Grid  L16-L18",
            "impl<'a> Grid<'a>  L20-L29",
            "  pub fn new  L21-L24",
            "  pub(crate) const SIZE  L28-L28",
            "impl fmt::Display for Grid<'_>  L31-L35",
            "pub mod nested  L37-L41",
            "  pub fn inner  L38-L38",
            "pub use nested::{inner, self}  L47-L47",
            "pub fn constant  L49-L49",
            "pub static TABLE  L51-L51",
        ]
    );
}

#[test]
fn raw_identifiers_bytes_and_lifetimes_do_not_end_an_item() {
    let src = "pub fn r#type<'a>(b: &'a u8) -> u8 {\n    let x = b'}';\n    let y = br\"}\";\n    'outer: loop { break 'outer; }\n    *b\n}\npub struct After;\n";
    assert_eq!(rust(src), ["pub fn type  L1-L6", "pub struct After  L7-L7"]);
}

const MARKDOWN: &str = "---\n# not a heading: front matter\n---\n\n# Title\n\nIntro.\n\n## First\n\nText.\n\n```text\n## in a fence\n```\n\n### Deeper ###\n\nMore.\n\n## Second\n\nLast.\n\n";

#[test]
fn a_markdown_file_gives_its_headings_to_the_next_of_their_level() {
    assert_eq!(
        markdown(MARKDOWN),
        [
            "# Title  L5-L23",
            "## First  L9-L19",
            "### Deeper  L17-L19",
            "## Second  L21-L23",
        ]
    );
}

#[test]
fn a_missing_path_and_another_file_have_no_outline() {
    let root = std::env::temp_dir().join("xtask-outline-test");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("folder")).unwrap();
    std::fs::write(root.join("a.toml"), "x = 1\n").unwrap();
    std::fs::write(root.join("folder/b.md"), "# B\n").unwrap();
    std::fs::write(root.join("folder/a.rs"), "pub fn a() {}\n").unwrap();
    std::fs::write(root.join("folder/c.png"), "").unwrap();
    let out = run(
        &root,
        &[
            "missing.rs".to_owned(),
            "a.toml".to_owned(),
            "folder/".to_owned(),
        ],
    );
    assert_eq!(
        out,
        "## missing.rs\n(no outline)\n\n## a.toml\n(no outline)\n\n\
         ## folder/a.rs\npub fn a  L1-L1\n\n## folder/b.md\n# B  L1-L1\n\n"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_file_with_no_public_item_gives_its_private_ones() {
    let src = "use std::io;\n\nmod helper;\n\nstruct State;\n\nimpl State {\n    fn go(&self) {}\n}\n\nfn main() {\n    State.go();\n}\n";
    assert_eq!(
        rust(src),
        [
            "struct State  L5-L5",
            "impl State  L7-L9",
            "  fn go  L8-L8",
            "fn main  L11-L13",
        ]
    );
}
