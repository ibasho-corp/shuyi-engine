//! A start without a window, in a process of its own: each test runs this
//! test binary again with `SHUYI_START_CHECK` set, where [`child`] calls
//! `run_app` as a game's `main` does. A pack is written beside the binary,
//! where a shipped game has its own.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use shuyi_app::storage::DesktopFolder;
use shuyi_app::{AppConfig, CrashReports, Window, pack_beside_program, pack_file_name, run_app};
use shuyi_assets::audio::{Bytes, Files};
use shuyi_assets::bundle::Bundle;
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::pack::{Content, Index, PackInfo, write};
use shuyi_platform::{Card, Look, Setup, Start};
use shuyi_ui::toy::{self, Home, Lobby, Toy};
use shuyi_ui::{Game, GameHooks};

/// Which game [`child`] runs; unset, it is a test that does nothing.
const CHILD: &str = "START_CHECK_CHILD";
/// The pack's name for [`child`] to open.
const PACK: &str = "START_CHECK_PACK";
/// The game's storage: a folder of the player's.
const STORAGE: &str = "start-check-toy";
/// A word of the game's file, and one of its save.
const IN_FILE: &str = "xylophone";
const IN_SAVE: &str = "marzipan";

fn look(toy: &Toy) -> Look<'_> {
    static FONT: OnceLock<FontAtlasDef> = OnceLock::new();
    let font = FONT.get_or_init(|| FontAtlasDef::new(8, 16, BTreeMap::default(), 16));
    Look::new(font, &toy.images)
}

fn no_file(_: &str) -> Option<Cow<'static, [u8]>> {
    None
}
fn no_sound(_: &str) -> Bytes {
    None
}
fn shown(name: &str) -> String {
    name.to_owned()
}
fn not_left_out(_: &str) -> bool {
    false
}

/// The game: its first screen is the lobby with a save, and home without.
fn load(mut setup: Setup, kind: &str) -> Result<Game<Toy>, String> {
    assert!(kind != "panics", "the setup broke");
    if let Ok(name) = std::env::var(PACK) {
        let pack = pack_beside_program(&name, "toy 1").map_err(|e| e.to_string())?;
        let bundle = Bundle::new(vec![pack.into_layer("files")]);
        let read = bundle.bytes("a.ron");
        assert!(kind != "needs its file" || read.is_some(), "no a.ron");
    }
    let saved = setup.storage.read("slot").map_err(|e| e.to_string())?;
    // Written to the storage in memory alone.
    let wrote = setup.storage.write("slot", "(played: true)");
    wrote.map_err(|e| e.to_string())?;
    let ctx = toy::ctx().with_storage(setup.storage);
    let hooks = GameHooks::default();
    Ok(if saved.is_some() {
        Game::new(ctx, Box::new(Lobby::new()), hooks)
    } else {
        Game::new(ctx, Box::new(Home::default()), hooks)
    })
}

/// A logger of the game's own, which keeps the engine's out.
struct NoLogger;

impl log::Log for NoLogger {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        false
    }
    fn log(&self, _: &log::Record<'_>) {}
    fn flush(&self) {}
}

/// Not a test of its own: the game's `main`, when a test asks for it.
#[test]
fn child() {
    let Ok(kind) = std::env::var(CHILD) else {
        return;
    };
    let sounds = Files::new(&no_sound, &shown, &not_left_out, "music");
    let window = Window::new("Toy", 320, 240);
    let mut config = AppConfig::new(window, STORAGE, no_file, "atlas.png", sounds);
    config.crash = CrashReports::new("1.2.0");
    config.desktop_folder = DesktopFolder::MyGames("Start Check Toy");
    if kind == "has a logger" {
        ok(log::set_logger(&NoLogger));
    }
    let start = Start::new(Card::text("Toy"), look, move |setup| load(setup, &kind));
    run_app(config, start);
    unreachable!("a start without a window exits");
}

/// `result`'s value, or a panic with its error.
fn ok<T, E: std::fmt::Display>(result: Result<T, E>) -> T {
    result.unwrap_or_else(|e| panic!("{e}"))
}

/// A run of [`child`]: a folder of its own, which is also the player's.
struct Run {
    dir: tempfile::TempDir,
    command: Command,
}

impl Run {
    fn new(kind: &str) -> Self {
        let dir = ok(tempfile::tempdir());
        let mut command = Command::new(ok(std::env::current_exe()));
        command
            .args(["--exact", "child", "--nocapture"])
            .env(CHILD, kind)
            .env("SHUYI_START_CHECK", dir.path().join("report.txt"))
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY");
        for home in ["APPDATA", "HOME", "XDG_DATA_HOME"] {
            command.env(home, dir.path().join("player"));
        }
        Self { dir, command }
    }

    fn set(mut self, name: &str, value: impl AsRef<std::ffi::OsStr>) -> Self {
        self.command.env(name, value);
        self
    }

    /// The exit code and the report.
    fn run(&mut self) -> (Option<i32>, String) {
        let output = ok(self.command.output());
        let report = std::fs::read_to_string(self.dir.path().join("report.txt"));
        (output.status.code(), report.unwrap_or_default())
    }
}

/// A pack beside this binary, removed when dropped.
struct Pack {
    name: String,
    path: PathBuf,
}

impl Pack {
    /// A pack of one file, stamped `stamp`; `change` flips a byte of it.
    fn new(name: &str, stamp: &str, change: bool) -> Self {
        let mut info = PackInfo::default();
        stamp.clone_into(&mut info.stamp);
        let text = format!("({IN_FILE}: 1)").into_bytes();
        let files = BTreeMap::from([("a.ron".to_owned(), Content::Raw(text))]);
        let mut bytes = write(&info, &files);
        if change {
            let range = ok(Index::read(&bytes, stamp)).file_range("a.ron");
            let range = range.unwrap_or_else(|| panic!("no a.ron"));
            bytes[ok(usize::try_from(range.start))] ^= 1;
        }
        let name = format!("start-check-{name}-{}", std::process::id());
        let exe = ok(std::env::current_exe());
        let path = exe.with_file_name(pack_file_name(&name));
        ok(std::fs::write(&path, bytes));
        Self { name, path }
    }
}

impl Drop for Pack {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Every file under `dir` and its bytes.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in ok(std::fs::read_dir(dir)) {
        let path = ok(entry).path();
        if path.is_dir() {
            files.extend(tree(&path));
        } else {
            let bytes = ok(std::fs::read(&path));
            files.insert(path, bytes);
        }
    }
    files
}

#[test]
fn a_game_starts_from_its_pack_and_the_report_holds_no_text_of_it() {
    let pack = Pack::new("whole", "toy 1", false);
    let (code, report) = Run::new("plays").set(PACK, &pack.name).run();
    assert_eq!(code, Some(0), "{report}");
    for line in [
        "shuyi start check 1",
        "result: passed",
        "version: 1.2.0",
        "frames: 60 of 60",
        "screen: home",
        &format!("pack: {}.pack, stamp toy 1", pack.name),
    ] {
        assert!(report.lines().any(|l| l == line), "{line}: {report}");
    }
    assert!(!report.contains(IN_FILE), "{report}");
}

#[test]
fn a_pack_missing_of_another_stamp_or_changed_fails_and_the_report_says_which() {
    let (code, report) = Run::new("plays").set(PACK, "start-check-none").run();
    assert_eq!(code, Some(1), "{report}");
    assert!(
        report.contains("start-check-none.pack, aren't beside the program"),
        "{report}"
    );

    assert!(report.contains("errors: 1\n"), "{report}");
    // The same where the game has a logger of its own.
    let mut run = Run::new("has a logger").set(PACK, "start-check-none");
    let (code, report) = run.run();
    assert_eq!(code, Some(1), "{report}");
    assert!(report.contains("errors: 1\n"), "{report}");

    let other = Pack::new("other", "toy 0", false);
    let (code, report) = Run::new("plays").set(PACK, &other.name).run();
    assert_eq!(code, Some(1), "{report}");
    assert!(
        report.contains("toy 0") && report.contains("bake it again"),
        "{report}"
    );

    let changed = Pack::new("changed", "toy 1", true);
    let (code, report) = Run::new("plays").set(PACK, &changed.name).run();
    assert_eq!(code, Some(1), "{report}");
    assert!(
        report.contains("why: 1 file(s) of the pack refused"),
        "{report}"
    );
    assert!(report.contains("a.ron: "), "{report}");

    // A game that panics without the file: the report still says which.
    let mut run = Run::new("needs its file").set(PACK, &changed.name);
    let (code, report) = run.run();
    assert_eq!(code, Some(101), "{report}");
    assert!(report.contains("why: a panic: no a.ron"), "{report}");
    assert!(
        report.contains("why: 1 file(s) of the pack refused"),
        "{report}"
    );
}

#[test]
fn a_panic_in_the_setup_exits_101_with_its_message_in_the_report() {
    let (code, report) = Run::new("panics").run();
    assert_eq!(code, Some(101), "{report}");
    assert!(report.contains("why: a panic: the setup broke"), "{report}");
}

#[test]
fn the_players_folder_and_the_saves_given_are_left_as_they_were() {
    let saves = tempfile::tempdir().unwrap();
    std::fs::write(saves.path().join("slot.ron"), format!("({IN_SAVE}: 1)")).unwrap();
    let mut run = Run::new("plays").set("SHUYI_START_CHECK_SAVES", saves.path());
    // The player's data folder, which a windowed start would move to `My
    // Games` on Windows, with a save in it.
    let mac = if cfg!(target_os = "macos") {
        "Library/Application Support"
    } else {
        ""
    };
    let player = run.dir.path().join("player").join(mac).join(STORAGE);
    std::fs::create_dir_all(&player).unwrap();
    std::fs::write(player.join("slot.ron"), "(marker: 1)").unwrap();
    let before = (tree(&run.dir.path().join("player")), tree(saves.path()));
    let (code, report) = run.run();
    assert_eq!(code, Some(0), "{report}");
    // The save given is the one read, and nothing of it is told.
    assert!(report.contains("screen: lobby\n"), "{report}");
    assert!(!report.contains(IN_SAVE), "{report}");
    let after = (tree(&run.dir.path().join("player")), tree(saves.path()));
    assert_eq!(before, after);
}

#[test]
fn a_run_that_cannot_be_made_exits_2() {
    let refused = |run: Run, says: &str| {
        let mut run = run;
        let (code, report) = run.run();
        assert_eq!(code, Some(2), "{report}");
        assert!(report.contains("result: not run\n"), "{report}");
        assert!(report.contains(says), "{report}");
    };
    refused(
        Run::new("plays").set("SHUYI_START_CHECK_FRAMES", "3601"),
        "3601 frames",
    );
    refused(
        Run::new("plays").set("SHUYI_START_CHECK_SAVES", "no/such/folder"),
        "no/such/folder",
    );
    for step in [r#"debug("grid")"#, r#"drop("a.txt")"#] {
        let run = Run::new("plays");
        let script = run.dir.path().join("script.ron");
        std::fs::write(&script, format!("(steps: [{step}])")).unwrap();
        refused(run.set("SHUYI_START_CHECK_SCRIPT", &script), "step 1: ");
    }
    // A report that can't be written leaves only the exit code.
    let nowhere = Run::new("plays").set("SHUYI_START_CHECK", "no/such/folder/report.txt");
    assert_eq!({ nowhere }.run().0, Some(2));
}
