use std::fs;
use std::path::{Path, PathBuf};

use super::{
    Entry, Error, Table, gone_is_none, kind_of, matches, paths_source, same_but_case, skips_folder,
    table_source, walk,
};

/// An empty folder of its own for test `name`.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-embed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// Writes `text` at `path` under `root`, making its folders.
fn put(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{}: {e}", parent.display()));
    }
    fs::write(&file, text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
}

fn paths(walk: &super::Walk) -> Vec<&str> {
    walk.files.iter().map(|entry| entry.path.as_str()).collect()
}

#[test]
fn paths_are_sorted_and_slash_separated_at_any_depth() {
    let root = scratch("sorted");
    put(&root, "zebra.txt", "zebra");
    put(&root, "data/levels/one.ron", "one");
    put(&root, "data/alpha.ron", "alpha");
    put(&root, "Big.txt", "big");
    let walk = walk(&root, &[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        paths(&walk),
        [
            "Big.txt",
            "data/alpha.ron",
            "data/levels/one.ron",
            "zebra.txt"
        ]
    );
    for entry in &walk.files {
        assert!(!entry.path.contains('\\'), "{}", entry.path);
        assert!(entry.file.is_absolute(), "{}", entry.file.display());
        assert!(entry.file.is_file(), "{}", entry.file.display());
    }
    assert_eq!(
        walk.folders,
        [root.clone(), root.join("data"), root.join("data/levels")]
    );
}

#[test]
fn an_empty_folder_is_an_empty_table() {
    let root = scratch("empty");
    fs::create_dir_all(root.join("nothing/here")).unwrap_or_else(|e| panic!("{e}"));
    let walk = walk(&root, &[]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(walk.files, []);
    assert_eq!(table_source(&walk.files), "&[\n]");
}

#[test]
fn a_missing_folder_or_a_file_is_an_error_naming_it() {
    let root = scratch("missing");
    let missing = root.join("gone");
    let error = walk(&missing, &[]).err().map(|e| e.to_string());
    assert!(
        error.as_deref().is_some_and(|e| e.contains("gone")),
        "{error:?}"
    );
    put(&root, "file.txt", "file");
    assert!(matches!(
        walk(&root.join("file.txt"), &[]),
        Err(Error::NotAFolder(_))
    ));
}

#[test]
fn skip_patterns_match_whole_paths() {
    assert!(matches("README.md", "README.md"));
    assert!(!matches("README.md", "data/README.md"));
    assert!(matches("**/README.md", "README.md"));
    assert!(matches("**/README.md", "data/deep/README.md"));
    assert!(!matches("**/README.md", "data/README.md.bak"));
    assert!(matches("*.wav", "beep.wav"));
    assert!(!matches("*.wav", "sounds/beep.wav"));
    assert!(matches("sounds/*.wav", "sounds/beep.wav"));
    assert!(matches("sounds/**", "sounds/loud/beep.wav"));
    assert!(matches("sounds/**", "sounds/beep.wav"));
    assert!(!matches("sounds/**", "music/beep.wav"));
    assert!(matches("level-?.ron", "level-2.ron"));
    assert!(!matches("level-?.ron", "level-10.ron"));
    assert!(matches("*", "anything"));
    assert!(!matches("*", "two/parts"));
}

#[test]
fn skipped_files_are_left_out_and_listed() {
    let root = scratch("skip");
    put(&root, "README.md", "notes");
    put(&root, "data/README.md", "notes");
    put(&root, "data/one.ron", "one");
    let skip = ["**/README.md".to_owned()];
    let walk = walk(&root, &skip).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(paths(&walk), ["data/one.ron"]);
    assert_eq!(walk.skipped, ["README.md", "data/README.md"]);
}

#[test]
fn a_file_gone_before_it_is_read_is_left_out_not_an_error() {
    let root = scratch("vanished");
    // A path its folder listed, deleted by a build running beside the walk.
    let gone = root.join("target/debug/out/build_script_build.o");
    assert!(matches!(kind_of(&gone), Ok(None)), "{:?}", kind_of(&gone));
    put(&root, "here.txt", "here");
    assert!(kind_of(&root.join("here.txt")).is_ok_and(|kind| kind.is_some_and(|k| k.is_file())));
}

#[test]
fn any_other_read_error_still_fails_naming_the_path() {
    // A NUL in a path is refused by every host, and isn't "not found".
    let bad = Path::new("bad\0name");
    match kind_of(bad) {
        Err(Error::Read { path, error }) => {
            assert_eq!(path, bad);
            assert_ne!(error.kind(), std::io::ErrorKind::NotFound);
        }
        other => panic!("{other:?}"),
    }
    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(gone_is_none::<()>(Err(denied)).is_err());
    let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert!(matches!(gone_is_none::<()>(Err(missing)), Ok(None)));
}

#[test]
fn a_folder_a_pattern_skips_whole_is_neither_entered_listed_nor_watched() {
    let root = scratch("skip-folder");
    put(&root, "step/src/main.rs", "fn main() {}");
    put(&root, "step/target/debug/out/a.o", "object");
    put(&root, "target/b.rs", "built");
    let skip = ["**/target/**".to_owned()];
    let walk = walk(&root, &skip).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(paths(&walk), ["step/src/main.rs"]);
    assert_eq!(walk.skipped, Vec::<String>::new());
    assert_eq!(
        walk.folders,
        [root.clone(), root.join("step"), root.join("step/src")]
    );
}

#[test]
fn a_table_watches_nothing_in_a_folder_it_skips_whole() {
    let game = scratch("table-skip-folder");
    put(&game, "files/one.rs", "one");
    put(&game, "files/target/debug/two.rs", "two");
    let written = Table::new("files")
        .skip("**/target/**")
        .write_to(&game, &game)
        .unwrap_or_else(|e| panic!("{e}"));
    let files = game.join("files");
    assert_eq!(written.watched, [files.clone(), files.join("one.rs")]);
    let table = fs::read_to_string(&written.table).unwrap_or_default();
    assert!(!table.contains("two.rs"), "{table}");
    let skipped = fs::read_to_string(&written.skipped).unwrap_or_default();
    assert_eq!(skipped, "&[\n]");
}

#[test]
fn a_folder_a_pattern_skips_only_in_part_is_still_entered() {
    let root = scratch("skip-part");
    put(&root, "art/one.png", "picture");
    put(&root, "art/one.ron", "data");
    let skip = ["**/*.png".to_owned(), "art/*".to_owned()];
    let walk = walk(&root, &skip).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(walk.skipped, ["art/one.png", "art/one.ron"]);
    assert_eq!(walk.folders, [root.clone(), root.join("art")]);
}

#[test]
fn which_patterns_skip_a_folder_whole() {
    assert!(skips_folder("**/target/**", "target"));
    assert!(skips_folder("**/target/**", "04-push/target"));
    assert!(skips_folder("sounds/**", "sounds"));
    assert!(skips_folder("**", "anything/at/all"));
    assert!(!skips_folder("**/target/**", "targets"));
    assert!(!skips_folder("**/target/**", "target-old"));
    assert!(!skips_folder("sounds/**", "music"));
    assert!(!skips_folder("sounds/*", "sounds"));
    assert!(!skips_folder("**/*.png", "art"));
    assert!(!skips_folder("target", "target"));
}

#[test]
fn two_paths_differing_only_by_case_are_an_error_with_both() {
    let paths = ["data/Hero.png", "data/hero.png", "other.png"];
    let error = same_but_case(paths.into_iter())
        .err()
        .map_or_default(|e| e.to_string());
    assert!(
        error.contains("`data/Hero.png`") && error.contains("`data/hero.png`"),
        "{error}"
    );
    assert!(same_but_case(["data/hero.png", "data/hero2.png"].into_iter()).is_ok());
}

#[test]
fn a_folder_with_files_differing_only_by_case_fails_where_the_disk_allows_them() {
    let root = scratch("case");
    put(&root, "Hero.png", "upper");
    put(&root, "hero.png", "lower");
    // On a disk that ignores case (Windows, macOS) the second write was the
    // first file: there is one file, and nothing to refuse.
    if fs::read_dir(&root).map_or(0, Iterator::count) < 2 {
        return;
    }
    let error = walk(&root, &[]).err().map_or_default(|e| e.to_string());
    assert!(
        error.contains("`Hero.png`") && error.contains("`hero.png`"),
        "{error}"
    );
}

/// A file name that isn't UTF-8, where the disk allows one.
#[cfg(unix)]
fn not_utf8() -> std::ffi::OsString {
    use std::os::unix::ffi::OsStringExt as _;
    std::ffi::OsString::from_vec(vec![b'b', b'a', b'd', 0xff])
}

/// A file name that isn't UTF-8 (a lone surrogate), which NTFS allows.
#[cfg(windows)]
fn not_utf8() -> std::ffi::OsString {
    use std::os::windows::ffi::OsStringExt as _;
    std::ffi::OsString::from_wide(&[u16::from(b'b'), 0xd800])
}

#[cfg(any(unix, windows))]
#[test]
fn a_name_that_is_not_utf8_is_an_error_naming_it() {
    let root = scratch("utf8");
    fs::create_dir_all(root.join("data")).unwrap_or_else(|e| panic!("{e}"));
    let file = root.join("data").join(not_utf8());
    // A disk that refuses the name (macOS's APFS) has nothing to refuse.
    if fs::write(&file, "bytes").is_err() {
        return;
    }
    match walk(&root, &[]) {
        Err(Error::NotUtf8(path)) => assert_eq!(path, file),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_sources_are_rust_with_absolute_escaped_paths() {
    let files = [Entry {
        path: "data/one \"quoted\".ron".to_owned(),
        file: PathBuf::from(r"C:\game\files\data\one.ron"),
    }];
    assert_eq!(
        table_source(&files),
        "&[\n    (\"data/one \\\"quoted\\\".ron\", \
         include_bytes!(\"C:\\\\game\\\\files\\\\data\\\\one.ron\") as &[u8]),\n]"
    );
    assert_eq!(
        paths_source(&["README.md".to_owned()]),
        "&[\n    \"README.md\",\n]"
    );
}

#[test]
fn a_table_writes_its_two_files_and_watches_everything() {
    let game = scratch("table");
    let out = game.join("out");
    fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{e}"));
    put(&game, "files/data/one.ron", "one");
    put(&game, "files/README.md", "notes");
    let written = Table::new("files")
        .skip("**/README.md")
        .write_to(&game, &out)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(written.table, out.join("shuyi_embed_files.rs"));
    assert_eq!(written.skipped, out.join("shuyi_embed_files_skipped.rs"));
    let table = fs::read_to_string(&written.table).unwrap_or_default();
    assert!(
        table.contains("(\"data/one.ron\", include_bytes!("),
        "{table}"
    );
    assert!(!table.contains("README"), "{table}");
    let skipped = fs::read_to_string(&written.skipped).unwrap_or_default();
    assert_eq!(skipped, "&[\n    \"README.md\",\n]");
    let files = game.join("files");
    assert_eq!(
        written.watched,
        [
            files.clone(),
            files.join("README.md"),
            files.join("data"),
            files.join("data/one.ron"),
        ]
    );
}

#[test]
fn a_table_reads_the_folder_it_is_given() {
    let game = scratch("dir");
    put(&game, "assets/one.ron", "one");
    let written = Table::new("art")
        .dir("assets")
        .write_to(&game, &game)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(written.table, game.join("shuyi_embed_art.rs"));
}

#[test]
fn a_table_name_that_cannot_be_a_file_name_is_refused() {
    let game = scratch("name");
    for name in ["", "two words", "../up", "dots.rs"] {
        assert!(
            matches!(
                Table::new(name).dir(".").write_to(&game, &game),
                Err(Error::BadName(_))
            ),
            "{name:?}"
        );
    }
}

#[test]
fn a_table_name_may_hold_underscores_dashes_and_digits() {
    let game = scratch("good-name");
    put(&game, "files/one.ron", "one");
    let written = Table::new("my_files-2")
        .dir("files")
        .write_to(&game, &game)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(written.table, game.join("shuyi_embed_my_files-2.rs"));
}

#[test]
fn only_a_read_error_has_a_source() {
    use std::error::Error as _;
    let root = scratch("source");
    let read = walk(&root.join("gone"), &[]).err();
    assert!(
        read.as_ref().is_some_and(|e| e.source().is_some()),
        "{read:?}"
    );
    assert!(Error::NotAFolder(root.clone()).source().is_none());
    assert!(Error::BadName("two words".to_owned()).source().is_none());
}

#[test]
fn writing_reports_a_rerun_line_for_each_watched_path() {
    let game = scratch("report");
    put(&game, "files/one.ron", "one");
    let mut out = Vec::new();
    let report = Table::new("files").write_and_report(&game, &game, &mut out);
    assert_eq!(report, Ok(()));
    let files = game.join("files");
    let expected = format!(
        "cargo::rerun-if-changed={}\ncargo::rerun-if-changed={}\n",
        files.display(),
        files.join("one.ron").display()
    );
    assert_eq!(String::from_utf8(out).unwrap_or_default(), expected);
}

#[test]
fn a_failed_write_names_the_table_and_reports_nothing() {
    let game = scratch("report-fails");
    let mut out = Vec::new();
    let report = Table::new("files").write_and_report(&game, &game, &mut out);
    let error = report.err().unwrap_or_default();
    assert!(error.starts_with("shuyi-embed: table `files`: "), "{error}");
    assert!(error.contains("files"), "{error}");
    assert_eq!(out, Vec::<u8>::new());
}

/// A game's folder with a cut list, for `Table::cut`.
fn farm(name: &str, list: &str) -> PathBuf {
    let game = scratch(name);
    put(&game, "files/crops.ron", "[\"turnip\", \"melon\"]");
    put(&game, "files/maps/farm.ron", "(size: 3) // small");
    put(&game, "files/maps/town.ron", "(size: 9)");
    put(&game, "files/readme.txt", "// a farm");
    fs::write(game.join("files/sky.png"), b"\xff\x00").unwrap_or_else(|e| panic!("{e}"));
    put(&game, "demo.cut", list);
    game
}

/// Each path in a written table, and its file.
fn table_of(written: &super::Written) -> Vec<(String, PathBuf)> {
    let table = fs::read_to_string(&written.table).unwrap_or_default();
    let entries = table.lines().filter_map(|line| {
        let (path, file) = line.trim().split_once(", include_bytes!(\"")?;
        let path = path.trim_matches(['(', '"']).to_owned();
        let file = file.split_once("\")")?.0.replace("\\\\", "\\");
        Some((path, PathBuf::from(file)))
    });
    entries.collect()
}

#[test]
fn a_cut_table_differs_only_in_what_its_list_names() {
    let list = "maps/\n+ maps/farm.ron\nkeep crops.ron: turnip\n";
    let game = farm("cut", list);
    let whole = Table::new("files").write_to(&game, &game);
    let whole = whole.unwrap_or_else(|e| panic!("{e}"));
    let table = Table::new("files").skip("readme.txt").cut("demo.cut");
    let demo = table.write_to(&game, &game);
    let demo = demo.unwrap_or_else(|e| panic!("{e}"));
    let text = |file: &PathBuf| fs::read(file).unwrap_or_default();
    let held: Vec<(String, Vec<u8>)> = table_of(&demo)
        .iter()
        .map(|(path, file)| (path.clone(), text(file)))
        .collect();
    assert_eq!(
        held,
        [
            ("crops.ron".to_owned(), b"[\n\"turnip\",\n]".to_vec()),
            ("maps/farm.ron".to_owned(), b"(size: 3) ".to_vec()),
            ("sky.png".to_owned(), b"\xff\x00".to_vec()),
        ]
    );
    let sky = table_of(&demo).pop().map(|(_, file)| file);
    assert_eq!(sky, Some(game.join("files/sky.png")), "no copy of it");
    let skipped = fs::read_to_string(&demo.skipped).unwrap_or_default();
    assert_eq!(
        skipped,
        "&[\n    \"maps/town.ron\",\n    \"readme.txt\",\n]"
    );
    let mut watched = whole.watched;
    watched.push(game.join("demo.cut"));
    watched.sort();
    assert_eq!(demo.watched, watched, "the files, not their copies");
}

#[test]
fn a_cut_list_at_fault_fails_the_build_with_its_lines() {
    for (list, why) in [
        ("x y\nkeep z", "line 1: not a path"),
        ("x y\nkeep z", "demo.cut: line 2: no `:`"),
        ("\nquests/", "demo.cut: line 2: `quests/` names no file"),
        (
            "maps/\nkeep maps/farm.ron: a",
            "demo.cut: line 2: `maps/farm.ron` is cut",
        ),
        (
            "keep crops.ron: corn",
            "demo.cut: line 1: crops.ron: `corn` is no entry",
        ),
        (
            "swap readme.txt: b => c",
            "demo.cut: line 1: readme.txt: `b` is there 0",
        ),
    ] {
        let game = farm("cut-fault", list);
        let mut out = Vec::new();
        let table = Table::new("files").cut("demo.cut");
        let error = table.write_and_report(&game, &game, &mut out).err();
        let error = error.unwrap_or_default();
        assert!(error.contains(why), "{list}: {error}");
        assert_eq!(out, Vec::<u8>::new());
    }
    let error = Table::new("files").cut("gone.cut");
    let error = error
        .write_to(&farm("cut-gone", ""), &scratch("cut-out"))
        .err();
    assert!(matches!(&error, Some(Error::Read { path, .. }) if path.ends_with("gone.cut")));
}

#[test]
fn a_games_rule_cuts_a_table_on_top_of_its_list() {
    #[derive(Debug)]
    struct NoPictures;
    impl super::cut::Rule for NoPictures {
        fn left_out(&self, path: &str, _: &super::cut::Plan) -> Option<bool> {
            path.starts_with("sky").then_some(true)
        }

        fn rewrite(
            &self,
            _: &str,
            _: &str,
            _: &super::cut::Plan,
        ) -> Result<Option<String>, String> {
            Ok(None)
        }
    }
    let game = farm("cut-rule", "maps/");
    let table = Table::new("files").cut_with("demo.cut", NoPictures);
    let written = table
        .write_to(&game, &game)
        .unwrap_or_else(|e| panic!("{e}"));
    let paths: Vec<String> = table_of(&written)
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(paths, ["crops.ron", "readme.txt"]);
}

#[test]
fn a_games_rule_trims_a_file_by_what_the_list_keeps_of_another() {
    use super::cut::{Plan, Rule, keep_entries};
    #[derive(Debug)]
    struct Descriptions;
    impl Rule for Descriptions {
        fn left_out(&self, _: &str, _: &Plan) -> Option<bool> {
            None
        }

        fn rewrite(&self, path: &str, text: &str, list: &Plan) -> Result<Option<String>, String> {
            if path != "about.ron" {
                return Ok(None);
            }
            keep_entries(text, None, "crop", |crop| {
                list.keeps_entry("crops.ron", crop) != Some(false)
            })
            .map(Some)
        }
    }
    let game = farm("cut-entries", "keep crops.ron: turnip");
    let about = "[(crop: \"turnip\"), (crop: \"melon\")]";
    put(&game, "files/about.ron", about);
    let table = Table::new("files").cut_with("demo.cut", Descriptions);
    let written = table
        .write_to(&game, &game)
        .unwrap_or_else(|e| panic!("{e}"));
    let held = table_of(&written)
        .into_iter()
        .find(|(path, _)| path == "about.ron")
        .map(|(_, file)| fs::read_to_string(file).unwrap_or_default());
    assert_eq!(held.as_deref(), Some("[\n(crop: \"turnip\"),\n]"));
}

#[test]
fn an_error_of_a_cut_file_has_a_source() {
    use std::error::Error as _;
    let game = farm("cut-source", "keep crops.ron: corn");
    let error = Table::new("files")
        .cut("demo.cut")
        .write_to(&game, &game)
        .err();
    assert!(error.is_some_and(|e| e.source().is_some()));
}
