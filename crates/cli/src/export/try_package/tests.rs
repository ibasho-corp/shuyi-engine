//! The command on small packages whose program is a stand-in, compiled
//! once: it does what the file `does.txt` in the package's folder says.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// The stand-in: writes a report of what it was given, then exits, sleeps
/// or says nothing.
const STAND_IN: &str = r#"
fn main() {
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    // On macOS it starts three folders down, in the `.app`.
    let does = std::fs::read_to_string("does.txt")
        .or_else(|_| std::fs::read_to_string("../../../does.txt"))
        .unwrap();
    if does == "silent" {
        return;
    }
    let report = format!(
        "frames {}\nscript {}\nsaves {}\n",
        var("SHUYI_START_CHECK_FRAMES"),
        var("SHUYI_START_CHECK_SCRIPT"),
        var("SHUYI_START_CHECK_SAVES"),
    );
    std::fs::write(var("SHUYI_START_CHECK"), report).unwrap();
    if does == "sleeps" {
        std::thread::sleep(std::time::Duration::from_secs(600));
    }
    std::process::exit(does.parse().unwrap());
}
"#;

/// The stand-in's bytes.
fn stand_in() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let dir = Folder::new();
        let (source, program) = (dir.path().join("toy.rs"), dir.path().join("toy.exe"));
        fs::write(&source, STAND_IN).unwrap();
        let status = Command::new("rustc")
            .args(["--edition", "2024", "-o"])
            .args([&program, &source])
            .status()
            .unwrap();
        assert!(status.success());
        fs::read(program).unwrap()
    })
}

/// A folder of a test's own, removed when dropped.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("shuyi-try-package-{}-{n}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A folder with the archive of a package for `system` in it, and the
/// archive's name.
fn packed(system: System, program: &[u8], does: &str) -> (Folder, Asked) {
    let dir = Folder::new();
    let tree = dir.path().join("tree");
    let programs: &[&str] = match system {
        System::Windows => &["toy.exe"],
        System::Linux => &["toy", "toy.bin"],
        System::MacOs => &["Toy.app/Contents/MacOS/toy"],
    };
    let programs = programs.iter().map(|&name| (name, program));
    for (name, bytes) in programs.chain([("does.txt", does.as_bytes())]) {
        let path = tree.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    let entries = archive::entries(&tree, "toy-1.0.0/", &|_| false).unwrap();
    let name = if system == System::Linux {
        "toy.tar.gz"
    } else {
        "toy.zip"
    };
    if system == System::Linux {
        archive::tar_gz(&dir.path().join(name), &entries).unwrap();
    } else {
        archive::zip(&dir.path().join(name), &entries).unwrap();
    }
    let asked = Asked {
        package: name.into(),
        ..Asked::default()
    };
    (dir, asked)
}

/// A package of this system's whose stand-in does `does`.
fn here(does: &str) -> (Folder, Asked) {
    packed(System::here().unwrap(), stand_in(), does)
}

fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|&arg| arg.to_owned()).collect()
}

#[test]
fn the_arguments_name_one_package_and_what_to_play() {
    let all = parse(&args(&[
        "a.zip", "--frames", "5", "--script", "s.ron", "--saves", "old",
    ]));
    let expected = Asked {
        package: "a.zip".into(),
        frames: Some("5".to_owned()),
        script: Some("s.ron".into()),
        saves: Some("old".into()),
    };
    assert_eq!(all, Ok(expected));
    for wrong in [&[][..], &["a", "b"], &["a", "--frames"], &["a", "--window"]] {
        assert!(parse(&args(wrong)).is_err(), "{wrong:?}");
    }
    let nowhere = Folder::new();
    assert_eq!(main(nowhere.path(), &args(&[]), "shuyi"), 2);
}

#[test]
fn the_programs_report_and_its_exit_code_are_passed_on() {
    for code in [0, 1, 2, 101] {
        let (dir, mut asked) = here(&code.to_string());
        asked.frames = Some("7".to_owned());
        asked.saves = Some("old".into());
        let (report, exit) = tried(dir.path(), &asked, TIME_LIMIT).unwrap();
        let saves = dir.path().join("old");
        let expected = format!("frames 7\nscript \nsaves {}\n", saves.display());
        assert_eq!((report, exit), (expected, code));
        // What was unpacked is gone.
        let left = entries(&dir.path().join("target/try-package")).unwrap();
        assert_eq!(left, Vec::<PathBuf>::new());
    }
}

#[test]
fn a_program_that_never_ends_is_ended_and_one_with_no_report_fails() {
    let (dir, asked) = here("sleeps");
    let (text, exit) = tried(dir.path(), &asked, Duration::from_secs(3)).unwrap();
    assert_eq!(exit, 1);
    assert!(text.contains("still running after 3 seconds"), "{text}");
    let (dir, asked) = here("silent");
    let (text, exit) = tried(dir.path(), &asked, TIME_LIMIT).unwrap();
    assert_eq!(exit, 1);
    assert!(text.contains("wrote no report"), "{text}");
}

#[test]
fn a_package_for_another_system_is_refused_by_its_name() {
    for system in [System::Windows, System::Linux, System::MacOs] {
        let (dir, asked) = packed(system, b"no program", "0");
        if Some(system) == System::here() {
            continue;
        }
        let (code, e) = tried(dir.path(), &asked, TIME_LIMIT).unwrap_err();
        assert_eq!(code, codes::TOOLCHAIN);
        assert!(e.contains(system.name()), "{e}");
    }
}

#[test]
fn what_is_no_package_is_refused() {
    let dir = Folder::new();
    let refused = |package: &str| {
        let asked = Asked {
            package: package.into(),
            ..Asked::default()
        };
        tried(dir.path(), &asked, TIME_LIMIT).unwrap_err().1
    };
    assert!(refused("gone.zip").contains("gone.zip"));
    fs::create_dir_all(dir.path().join("empty")).unwrap();
    assert!(refused("empty").contains("is no windows, linux or macos package"));
    fs::create_dir_all(dir.path().join("two")).unwrap();
    for name in ["a.exe", "b.exe"] {
        fs::write(dir.path().join("two").join(name), "").unwrap();
    }
    assert!(refused("two").contains("a.exe, b.exe"));
    // A name that climbs out of the folder it is unpacked into.
    let file = dir.path().join("two/a.exe");
    let out = [archive::Entry {
        name: "../out.exe".to_owned(),
        path: file,
        executable: false,
    }];
    archive::zip(&dir.path().join("out.zip"), &out).unwrap();
    assert!(refused("out.zip").contains("leads out of it"));
}

#[test]
fn a_program_that_cannot_start_is_an_error_at_once() {
    let from = Instant::now();
    let limit = Duration::from_secs(20);
    assert!(run(&mut Command::new("no/such/program"), limit).is_err());
    assert!(from.elapsed() < limit);
}

/// Linux starts no program another process holds open for writing.
#[cfg(target_os = "linux")]
#[test]
fn a_program_still_held_open_is_started_once_it_is_let_go() {
    let dir = Folder::new();
    let program = dir.path().join("toy");
    crate::test_exe::write_executable(&program, b"#!/bin/sh\nexit 3\n", 0o755);
    let held = fs::OpenOptions::new().append(true).open(&program).unwrap();
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(held);
    });
    let ended = run(&mut Command::new(&program), TIME_LIMIT).unwrap();
    assert_eq!(ended.and_then(|status| status.code()), Some(3));
    letting_go.join().unwrap();
}
