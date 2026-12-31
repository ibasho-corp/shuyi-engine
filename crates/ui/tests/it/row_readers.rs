//! Tests read a frame through [`GlyphBuffer`]'s own readers, `row_text`,
//! `text_at` and `rows`: no file of this crate writes its own.
//!
//! [`GlyphBuffer`]: shuyi_ui::frame::GlyphBuffer

use std::path::Path;

/// The names such a helper goes by.
const NAMES: [&str; 3] = ["row", "text", "glyphs"];

/// The names of the functions in `source` that are called one of [`NAMES`]
/// and take a `&GlyphBuffer` first.
fn readers(source: &str) -> Vec<&'static str> {
    NAMES
        .into_iter()
        .filter(|name| {
            source.split(&format!("fn {name}(")).skip(1).any(|after| {
                let first = after.split([',', ')']).next().unwrap_or_default();
                let kind = first.split_once(':').map_or("", |(_, kind)| kind.trim());
                kind.starts_with('&') && kind.ends_with("GlyphBuffer")
            })
        })
        .collect()
}

fn scan(dir: &Path, found: &mut Vec<String>, read: &mut u32) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.is_dir() {
            scan(&path, found, read);
        } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("row_readers.rs") {
            let source = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
            *read += 1;
            found.extend(
                readers(&source)
                    .into_iter()
                    .map(|name| format!("{}: fn {name}", path.display())),
            );
        }
    }
}

#[test]
fn no_file_of_the_crate_reads_rows_its_own_way() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut found, mut read) = (Vec::new(), 0);
    for dir in ["src", "tests"] {
        scan(&root.join(dir), &mut found, &mut read);
    }
    assert!(read > 100, "only {read} files read");
    assert!(
        found.is_empty(),
        "read the frame with GlyphBuffer's row_text, text_at or rows: {found:#?}"
    );
}

#[test]
fn a_row_reader_is_told_from_a_painter_and_a_method() {
    assert_eq!(readers("fn row(buf: &GlyphBuffer, y: i32) {}"), ["row"]);
    assert_eq!(
        readers("fn text(\n    b: &mut GlyphBuffer,\n) {}"),
        ["text"]
    );
    assert_eq!(
        readers("fn glyphs(b: &shuyi_ui::frame::GlyphBuffer) {}"),
        ["glyphs"]
    );
    for fine in [
        "fn text_x(buf: &GlyphBuffer, w: i32) {}",
        "fn glyphs(&self) {}",
        "fn row(y: i32, buf: &GlyphBuffer) {}",
        "fn text(lines: &[&str]) {}",
    ] {
        assert!(readers(fine).is_empty(), "{fine}");
    }
}
