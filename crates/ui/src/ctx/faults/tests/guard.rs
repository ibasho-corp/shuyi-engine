//! Guard: every text call goes through `check_key`, which a read of the
//! crate's sources shows, so it needs `std`.
#![cfg(feature = "std")]

use crate::prelude::*;

#[test]
fn the_missing_key_message_is_written_once() {
    // Guard: every text call goes through `check_key`.
    fn sources(dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a folder") {
            let path = entry.expect("an entry").path();
            let stem = path.file_stem().expect("a name").to_string_lossy();
            if path.is_dir() && stem != "tests" {
                sources(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") && !stem.ends_with("tests") {
                found.push(std::fs::read_to_string(&path).expect("a source"));
            }
        }
    }
    let mut found = Vec::new();
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    sources(&src, &mut found);
    let message = "text key not in the source text";
    let times: usize = found.iter().map(|text| text.matches(message).count()).sum();
    assert_eq!(times, 1);
}
