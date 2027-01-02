//! The line, the levels, the rotation, the cap, the first line and the
//! web's console calls, on a temporary folder: no logger is installed (it
//! is global; `tests/log_sink.rs` installs one in a process of its own).

use super::*;

/// The lines of `dir`'s file called `name`.
fn lines_of(dir: &Path, name: &str) -> Vec<String> {
    let text = fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    text.lines().map(ToOwned::to_owned).collect()
}

/// The files in `dir`, sorted.
fn files_in(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{e}"));
    let mut names: Vec<String> = entries
        .map(|e| {
            e.unwrap_or_else(|e| panic!("{e}"))
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// A temporary folder.
fn temp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"))
}

/// Opens a file in `dir` whose first line is `run`.
fn start(dir: &Path, run: &str) -> LogFile {
    LogFile::open(dir, run).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_line_names_its_time_frame_level_and_target() {
    set_frame(4);
    let line = format_line(
        12.5,
        frame(),
        LogLevel::Warn,
        "storage",
        "settings: not ron",
    );
    assert_eq!(line, "   12.500 f4 WARN  storage: settings: not ron");
    set_frame(0);
    assert_eq!(
        format_line(0.0, 0, LogLevel::Error, "panic", "boom"),
        "    0.000 f0 ERROR panic: boom"
    );
    assert_eq!(
        format_line(1.0, 9, LogLevel::Debug, "gilrs", "x"),
        "    1.000 f9 DEBUG gilrs: x"
    );
}

#[test]
fn levels_map_both_ways_and_trace_is_debug() {
    for level in LogLevel::ALL {
        assert_eq!(level_of(log_level(level)), level);
    }
    assert_eq!(level_of(log::Level::Trace), LogLevel::Debug);
    assert_eq!(log_filter(LogLevel::Warn), log::LevelFilter::Warn);
}

#[test]
fn the_sink_lets_through_what_its_filter_allows_per_target() {
    use log::Log;
    let sink = Sink {
        filter: LogFilter::default(),
        stderr: false,
        start: 0.0,
        file: Mutex::new(None),
    };
    let at = |target: &str, level: log::Level| {
        sink.enabled(&log::Metadata::builder().target(target).level(level).build())
    };
    assert!(!at("gilrs", log::Level::Debug));
    assert!(at("gilrs", log::Level::Warn));
    assert_eq!(at("audio", log::Level::Info), KEEPS_EVERY_LEVEL);
    assert!(!at("audio", log::Level::Debug));
    assert!(!at("audio", log::Level::Trace));
    assert!(at(PANIC_TARGET, log::Level::Error));
}

#[test]
fn the_filters_text_is_read_and_a_bad_one_gives_the_default_and_why() {
    assert_eq!(filter_of(None), (LogFilter::default(), None));
    assert_eq!(
        filter_of(Some("warn,audio=debug")),
        (
            LogFilter::new(LogLevel::Warn).with(shuyi_ui::log::LogCategory::Audio, LogLevel::Debug),
            None
        )
    );
    let (filter, refused) = filter_of(Some("audio=loud"));
    assert_eq!(filter, LogFilter::default());
    assert_eq!(
        refused.as_deref(),
        Some(
            "SHUYI_LOG ignored, the default filter used: `audio=loud`: `loud` is not a level \
             (error, warn, info or debug)"
        )
    );
}

#[test]
fn a_build_without_debug_tools_keeps_warnings_and_errors_only() {
    assert!(kept_in_this_build(LogLevel::Error));
    assert!(kept_in_this_build(LogLevel::Warn));
    assert_eq!(kept_in_this_build(LogLevel::Info), KEEPS_EVERY_LEVEL);
    assert_eq!(kept_in_this_build(LogLevel::Debug), KEEPS_EVERY_LEVEL);
}

#[test]
fn each_start_keeps_the_last_three_runs_oldest_last() {
    let dir = temp();
    let logs = dir.path().join("logs");
    for (earlier, files) in [
        (0, vec!["latest.log"]),
        (1, vec!["latest.log", "previous-1.log"]),
        (2, vec!["latest.log", "previous-1.log", "previous-2.log"]),
        (
            3,
            vec![
                "latest.log",
                "previous-1.log",
                "previous-2.log",
                "previous-3.log",
            ],
        ),
        (
            4,
            vec![
                "latest.log",
                "previous-1.log",
                "previous-2.log",
                "previous-3.log",
            ],
        ),
    ] {
        drop(start(&logs, &format!("run {earlier}")));
        assert_eq!(files_in(&logs), files, "after {earlier} earlier runs");
    }
    // Run 4 is this one; runs 1 to 3 the earlier ones, oldest last.
    assert_eq!(lines_of(&logs, "latest.log"), ["run 4"]);
    assert_eq!(lines_of(&logs, "previous-1.log"), ["run 3"]);
    assert_eq!(lines_of(&logs, "previous-2.log"), ["run 2"]);
    assert_eq!(lines_of(&logs, "previous-3.log"), ["run 1"]);
}

#[test]
fn past_the_cap_only_errors_go_in_up_to_their_room() {
    let dir = temp();
    // Lines of 9 bytes and their ends: 10 bytes each.
    let open = |cap, room| {
        LogFile::open_capped(dir.path(), "first....", cap, room).unwrap_or_else(|e| panic!("{e}"))
    };
    let mut file = open(30, 25);
    file.write_line(1.0, LogLevel::Info, "info.....");
    file.write_line(1.0, LogLevel::Warn, "warn.....");
    // 30 bytes: the cap. Past it, the note, then errors alone, 25 bytes.
    file.write_line(2.0, LogLevel::Warn, "warn-cut.");
    file.write_line(2.0, LogLevel::Error, "error-1..");
    file.write_line(2.0, LogLevel::Warn, "warn-cut.");
    file.write_line(2.0, LogLevel::Info, "info-cut.");
    file.write_line(2.0, LogLevel::Error, "error-2..");
    file.write_line(2.0, LogLevel::Error, "error-3..");
    file.write_line(2.0, LogLevel::Error, "e");
    file.write_line(2.0, LogLevel::Error, "e22");
    drop(file);
    let lines = lines_of(dir.path(), LATEST);
    assert_eq!(
        lines[..3],
        ["first....", "info.....", "warn....."],
        "up to the cap, any line"
    );
    // Its frame is whatever another test set last.
    assert!(lines[3].starts_with("    2.000 f"), "{}", lines[3]);
    assert!(
        lines[3].ends_with(" WARN  platform: the log was cut here: errors alone from now on"),
        "{}",
        lines[3]
    );
    assert_eq!(
        lines[4..],
        ["error-1..", "error-2..", "e"],
        "then errors alone, as they fit the room"
    );
}

#[test]
fn the_real_caps_are_two_mib_and_a_quarter_more() {
    assert_eq!(LOG_FILE_CAP, 2 * 1024 * 1024);
    assert_eq!(LOG_FILE_ERROR_ROOM, 256 * 1024);
}

#[test]
fn the_first_line_names_the_engine_the_system_the_build_and_the_game() {
    let line = first_line("a-game", "1.2.3");
    assert!(
        line.starts_with("    0.000 f0 INFO  platform: Shuyi Engine "),
        "{line}"
    );
    assert!(line.contains(env!("CARGO_PKG_VERSION")), "{line}");
    assert!(line.contains(std::env::consts::OS), "{line}");
    assert!(line.contains(std::env::consts::ARCH), "{line}");
    let build = if cfg!(debug_assertions) {
        " debug,"
    } else {
        " release,"
    };
    assert!(line.contains(build), "{line}");
    assert!(
        line.contains("storage a-game, game version 1.2.3"),
        "{line}"
    );
    assert!(first_line("a-game", "").ends_with("game version unknown"));

    let dir = temp();
    drop(start(dir.path(), &line));
    assert_eq!(lines_of(dir.path(), LATEST), [line]);
}

#[test]
fn a_folder_that_cant_be_made_is_an_error() {
    let dir = temp();
    let blocked = dir.path().join("a-file");
    fs::write(&blocked, "not a folder").unwrap_or_else(|e| panic!("{e}"));
    assert!(LogFile::open(&blocked.join("logs"), "x").is_err());
}

#[test]
fn each_level_has_its_console_call_and_a_nul_is_replaced() {
    assert_eq!(console_of(LogLevel::Error), Console::Error);
    assert_eq!(console_of(LogLevel::Warn), Console::Warn);
    assert_eq!(console_of(LogLevel::Info), Console::Info);
    assert_eq!(console_of(LogLevel::Debug), Console::Debug);
    assert_eq!(console_text("a\0b\0"), "a\u{FFFD}b\u{FFFD}");
    assert!(!console_text("a\0b").contains('\0'));
    assert!(matches!(
        console_text("plain"),
        std::borrow::Cow::Borrowed("plain")
    ));
}

#[test]
fn warnings_and_errors_are_heard_and_counted_past_those_kept() {
    // Nothing is heard until asked for.
    hear(LogLevel::Error, "game", "early");
    *lock(&HEARD) = Some(Heard::default());
    hear(LogLevel::Info, "game", "said");
    hear(LogLevel::Warn, "assets", "odd");
    for _ in 0..HEARD_LINES {
        hear(LogLevel::Error, "game", "bad");
    }
    let heard = take_heard();
    assert_eq!((heard.warnings, heard.errors), (1, 100));
    assert_eq!(heard.lines.len(), HEARD_LINES);
    assert!(heard.lines[0].ends_with(" WARN assets: odd"), "{heard:?}");
    assert!(heard.lines[1].ends_with(" ERROR game: bad"), "{heard:?}");
    assert_eq!(take_heard(), Heard::default());
}

/// A first line that promises a last one.
fn promising(run: &str) -> String {
    format!("{run}{HAS_LAST_LINE}")
}

/// A sink that writes `file`, whose filter passes nothing but errors of
/// `panic`: the last line goes in whatever it says.
fn sink_of(file: Option<LogFile>) -> Sink {
    let filter = LogFilter::parse("panic=error").unwrap_or_else(|e| panic!("{e}"));
    Sink {
        filter,
        stderr: false,
        start: crate::pacing::seconds(),
        file: Mutex::new(file),
    }
}

/// The last line of `dir`'s latest file.
fn last_line(dir: &Path) -> String {
    lines_of(dir, LATEST).pop().unwrap_or_default()
}

#[test]
fn a_file_ends_in_the_last_line_only_when_it_is_whole() {
    let end = b"    1.000 f2 INFO  platform: the run ended: the game quit\n";
    assert!(ends_with_the_last_line(end));
    assert!(ends_with_the_last_line(
        &[b"an earlier line\n", &end[..]].concat()
    ));
    for not in [
        &b""[..],
        b"\n",
        b"one line\n",
        &end[..end.len() - 1],
        &end[..end.len() - 20],
        &[&end[..], b"a line after it\n"].concat(),
        b"    1.000 f2 WARN  render: the run ended: no\n",
    ] {
        assert!(
            !ends_with_the_last_line(not),
            "{}",
            String::from_utf8_lossy(not)
        );
    }
}

#[test]
fn each_way_a_run_ends_is_said_in_its_last_line_and_the_next_start_is_quiet() {
    for (why, said) in [
        (End::Game, "the game quit"),
        (End::Window, "the window was asked to close"),
        (
            End::System,
            "the system ended it (a sign-out, a shutdown or a signal)",
        ),
        (End::Panic, "a panic"),
    ] {
        let dir = temp();
        let first = start(dir.path(), &promising("run 1"));
        assert!(!first.last_run_silent, "the first start");
        sink_of(Some(first)).end(why);
        let line = last_line(dir.path());
        let want = format!("INFO  platform: the run ended: {said}");
        assert!(line.ends_with(&want), "{line}");
        assert!(
            !start(dir.path(), &promising("run 2")).last_run_silent,
            "{said}"
        );
    }
}

#[test]
fn a_run_that_wrote_no_last_line_is_told_at_the_next_start() {
    let dir = temp();
    // Only its first line, as a run killed as it started leaves.
    drop(start(dir.path(), &promising("run 1")));
    assert!(start(dir.path(), &promising("run 2")).last_run_silent);

    // Ended, then cut by hand inside the last line.
    let file = start(dir.path(), &promising("run 3"));
    sink_of(Some(file)).end(End::Game);
    let latest = dir.path().join(LATEST);
    let mut text = fs::read(&latest).unwrap_or_else(|e| panic!("{e}"));
    text.truncate(text.len() - 5);
    fs::write(&latest, text).unwrap_or_else(|e| panic!("{e}"));
    assert!(start(dir.path(), &promising("run 4")).last_run_silent);

    // A run that is no player's doesn't look.
    assert!(!start(dir.path(), "a capture").last_run_silent);
}

#[test]
fn a_file_from_before_the_last_line_says_nothing() {
    let dir = temp();
    drop(start(dir.path(), "Shuyi Engine 0.1.0, game version 1"));
    assert!(!start(dir.path(), &promising("run 2")).last_run_silent);
    assert!(!ended_without_word(&dir.path().join("no-such.log")));
}

#[test]
fn a_long_file_is_read_from_its_end() {
    let dir = temp();
    let mut file = start(dir.path(), &promising("run 1"));
    for _ in 0..200 {
        file.write_line(
            1.0,
            LogLevel::Warn,
            "a line of fifty bytes or so, over and over",
        );
    }
    sink_of(Some(file)).end(End::Window);
    assert!(!start(dir.path(), &promising("run 2")).last_run_silent);
}

#[test]
fn a_log_filled_to_its_cap_still_ends_in_the_last_line_once() {
    let dir = temp();
    let mut file = LogFile::open_capped(dir.path(), &promising("run"), 200, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    for _ in 0..20 {
        file.write_line(1.0, LogLevel::Error, "a line that fills the file");
    }
    let sink = sink_of(Some(file));
    sink.end(End::Game);
    sink.end(End::Panic);
    let lines = lines_of(dir.path(), LATEST);
    let ends = lines.iter().filter(|l| l.contains(RUN_ENDED)).count();
    assert_eq!(ends, 1, "{lines:?}");
    assert!(
        last_line(dir.path()).ends_with("the game quit"),
        "{lines:?}"
    );
    assert!(lock(&sink.file).is_none(), "nothing goes after it");
}

#[test]
fn a_file_that_promised_no_last_line_gets_none() {
    let dir = temp();
    let sink = sink_of(Some(start(dir.path(), "a capture")));
    sink.end(End::Game);
    assert_eq!(lines_of(dir.path(), LATEST), ["a capture"]);
    assert!(lock(&sink.file).is_some());
}

#[test]
fn the_quit_causes_have_their_last_lines() {
    for (cause, by_system, end) in [
        (QuitCause::Window, false, End::Window),
        (QuitCause::Window, true, End::System),
        // A game that had quit by itself when the system's word came.
        (QuitCause::Game, true, End::Game),
        (QuitCause::Game, false, End::Game),
    ] {
        assert_eq!(End::of(cause, by_system), end, "{cause:?} {by_system}");
    }
}

/// The one test of the process's installed sink: it is set once.
#[test]
fn the_loops_guard_writes_why_it_was_left_and_nothing_without_one() {
    let sink: &'static Sink = Box::leak(Box::new(sink_of(None)));
    assert!(INSTALLED.set(sink).is_ok());
    let dir = temp();
    let open = || *lock(&sink.file) = Some(start(dir.path(), &promising("run")));

    open();
    drop(crate::LastLine(None));
    assert_eq!(lines_of(dir.path(), LATEST).len(), 1);
    drop(crate::LastLine(Some(End::Window)));
    assert!(last_line(dir.path()).ends_with("the window was asked to close"));

    open();
    let unwound = std::panic::catch_unwind(|| {
        let _guard = crate::LastLine(None);
        panic!("out of the loop");
    });
    assert!(unwound.is_err());
    assert!(last_line(dir.path()).ends_with("the run ended: a panic"));

    open();
    end(End::Game);
    assert!(last_line(dir.path()).ends_with("the game quit"));
}
