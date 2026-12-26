//! `wasm-opt` on machines made of a few files and answers: which library it
//! is given, what an error says, and that a broken one is known before the
//! build.

use std::cell::RefCell;

use super::*;

/// The status of a program that lacks a function in a library (as the wrong
/// `libstdc++-6.dll` ends `wasm-opt`), as an exit code.
const WRONG_LIBRARY: i32 = 0xC000_0139_u32.cast_signed();

/// Reading memory that isn't its own, as an exit code.
const ACCESS_VIOLATION: i32 = 0xC000_0005_u32.cast_signed();

/// A run that ended with the exit code `code`, having `printed`.
pub(crate) fn ended(code: i32, printed: &str) -> Ended {
    Ended {
        ok: code == 0,
        code: Some(code),
        status: format!("exit code: {code}"),
        printed: printed.to_owned(),
    }
}

/// A machine whose `wasm-opt` ends as its library makes it.
pub(crate) struct Machine {
    /// The library folder the tools find for it.
    library: Option<Library>,
    /// How it ends with that folder first on its `PATH`.
    with_it: Ended,
    /// How it ends with `PATH` as it is.
    without: Ended,
    /// What it writes when it succeeds.
    pub(crate) writes: Vec<u8>,
    /// The folder each of its runs was given.
    runs: RefCell<Vec<Option<PathBuf>>>,
}

impl Machine {
    /// One whose `PATH` leads to another compiler's library: `wasm-opt`
    /// works only with its toolchain's folder first.
    pub(crate) fn with_a_wrong_library_on_path() -> Self {
        Self {
            library: Some(Library {
                folder: "mingw64/bin".into(),
                instead_of: Some("ucrt64/bin".into()),
            }),
            with_it: ended(0, "wasm-opt version 133\n"),
            without: ended(WRONG_LIBRARY, ""),
            writes: EMPTY_MODULE.to_vec(),
            runs: RefCell::default(),
        }
    }

    /// One where nothing is found for `wasm-opt`, which ends so.
    pub(crate) fn ending(without: Ended) -> Self {
        Self {
            library: None,
            without,
            ..Self::with_a_wrong_library_on_path()
        }
    }

    /// Its toolchain's folder.
    pub(crate) fn toolchain(&self) -> PathBuf {
        self.library.clone().unwrap().folder
    }

    /// The folder each run so far was given.
    pub(crate) fn ran(&self) -> Vec<Option<PathBuf>> {
        self.runs.borrow().clone()
    }
}

impl WasmOpt for Machine {
    fn library(&self) -> Option<Library> {
        self.library.clone()
    }

    fn run(&self, args: &[OsString], first: Option<&Path>) -> io::Result<Ended> {
        self.runs.borrow_mut().push(first.map(Path::to_path_buf));
        let ended = if first.is_some() {
            &self.with_it
        } else {
            &self.without
        };
        if let (true, [.., _, output, _]) = (ended.ok, args) {
            fs::write(output, &self.writes)?;
        }
        Ok(ended.clone())
    }
}

/// A machine with no `wasm-opt`, or one the system won't start.
struct Unstarted(io::ErrorKind);

impl WasmOpt for Unstarted {
    fn run(&self, _args: &[OsString], _first: Option<&Path>) -> io::Result<Ended> {
        Err(self.0.into())
    }
}

/// What a broken `opt` is said to be.
fn why(opt: &impl WasmOpt) -> String {
    match try_out(opt) {
        Err(Fault::Broken(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_wrong_library_on_path_never_runs_when_the_toolchains_is_found() {
    let machine = Machine::with_a_wrong_library_on_path();
    let library = try_out(&machine).unwrap().unwrap();
    // In a console Windows holds the wrong one behind a dialog: it must not
    // even be tried.
    assert_eq!(machine.ran(), [Some(machine.toolchain())]);
    let said = library.said();
    assert!(said.contains("mingw64/bin first on its own PATH"), "{said}");
    assert!(
        said.contains("ucrt64/bin's, isn't its compiler's"),
        "{said}"
    );
    let found = look(&machine).unwrap().unwrap();
    assert!(
        found.starts_with("wasm-opt version 133, run with"),
        "{found}"
    );
}

#[test]
fn a_toolchains_library_that_does_not_fit_leaves_path_as_it_is() {
    let machine = Machine {
        with_it: ended(ACCESS_VIOLATION, ""),
        without: ended(0, ""),
        ..Machine::with_a_wrong_library_on_path()
    };
    assert_eq!(try_out(&machine), Ok(None));
    assert_eq!(machine.ran(), [Some(machine.toolchain()), None]);
    // Neither works: both are said.
    let neither = Machine {
        without: ended(WRONG_LIBRARY, ""),
        ..machine
    };
    let why = why(&neither);
    assert!(why.contains("0xC0000139"), "{why}");
    assert!(why.contains("Before that, with mingw64/bin first"), "{why}");
    assert!(why.contains("0xC0000005"), "{why}");
}

#[test]
fn wasm_opts_own_refusal_is_not_run_again() {
    let machine = Machine {
        with_it: ended(1, "Fatal: error validating input\n"),
        ..Machine::with_a_wrong_library_on_path()
    };
    let why = why(&machine);
    assert_eq!(machine.ran().len(), 1);
    assert!(why.contains("Fatal: error validating input"), "{why}");
    assert!(!why.contains("libstdc++"), "{why}");
}

#[test]
fn an_error_names_the_command_the_status_in_words_and_the_last_lines() {
    let printed = "1\n2\n3\n\n4\n5\nthe last line\n";
    let failed = why(&Machine::ending(ended(3, printed)));
    assert!(
        failed.starts_with(
            "it ended with exit code: 3. The last it printed:\n  2\n  3\n  4\n  5\n  the last \
             line\nThe command: `wasm-opt -Oz --strip-debug"
        ),
        "{failed}"
    );
    for (code, words) in [
        (0xC000_0135, "found no copy of a library"),
        (0xC000_0139, "is the wrong one"),
        (0xC000_007B, "another kind of processor"),
        (0xC000_0005, "crashed on memory"),
        (0xC000_0374_u32, "it crashed (status 0xC0000374)"),
    ] {
        let why = why(&Machine::ending(ended(code.cast_signed(), "")));
        assert!(why.contains(words), "{why}");
        assert!(why.contains(&format!("(status {code:#010X})")), "{why}");
        assert!(why.contains("). A wasm-opt that"), "{why}");
        assert!(why.contains("mingw-w64-x86_64-gcc"), "{why}");
    }
    // Elsewhere a signal ends it, and has no code.
    let signal = Ended {
        code: None,
        status: "signal: 11 (SIGSEGV)".to_owned(),
        ..ended(1, "")
    };
    let why = why(&Machine::ending(signal));
    assert!(why.contains("ended with signal: 11 (SIGSEGV)"), "{why}");
}

#[test]
fn a_missing_wasm_opt_is_told_from_one_that_does_not_start() {
    let missing = Unstarted(io::ErrorKind::NotFound);
    assert_eq!(try_out(&missing), Err(Fault::Missing));
    assert_eq!(look(&missing), None);
    let refused = why(&Unstarted(io::ErrorKind::PermissionDenied));
    assert!(refused.contains("it couldn't be started"), "{refused}");
    let said = Fault::Missing.refusal();
    assert!(said.starts_with(NO_WASM_OPT), "{said}");
    assert!(said.contains("`export.wasm_opt: optional`"), "{said}");
}

/// A folder of the test's own, with a `PATH` of folders in it.
struct Folders(PathBuf);

impl Folders {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("shuyi-dll-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        Self(root)
    }

    /// The folder `name`, holding `files` with their text.
    fn with(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let folder = self.0.join(name);
        fs::create_dir_all(&folder).unwrap();
        for (file, text) in files {
            fs::write(folder.join(file), text).unwrap();
        }
        folder
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What a program or a library built on each C runtime names.
const OLD: &str = "..libstdc++-6.dll..msvcrt.dll..";
const UCRT: &str = "..libstdc++-6.dll..api-ms-win-crt-heap-l1-1-0.dll..";

#[test]
fn the_library_is_the_toolchains_that_fits_unless_windows_takes_it_anyway() {
    let at = Folders::new("fits");
    let cargo = at.with("cargo", &[("wasm-opt.exe", OLD)]);
    let program = cargo.join("wasm-opt.exe");
    let mingw = at.with("mingw64", &[(LIBRARY, OLD), ("gcc.exe", "")]);
    let ucrt = at.with("ucrt64", &[(LIBRARY, UCRT), ("gcc.exe", "")]);
    let git = at.with("git", &[(LIBRARY, OLD)]);
    let gone = at.0.join("gone");
    let of = |path: &[&PathBuf], toolchain: &Path| {
        let path: Vec<PathBuf> = path.iter().copied().cloned().collect();
        library_for(&program, &path, toolchain)
    };
    let given = |instead_of: Option<&PathBuf>| {
        Some(Library {
            folder: mingw.clone(),
            instead_of: instead_of.cloned(),
        })
    };
    // Another runtime's or an older one first on PATH, or none at all.
    assert_eq!(of(&[&cargo, &ucrt, &git], &mingw), given(Some(&ucrt)));
    assert_eq!(of(&[&git, &cargo], &mingw), given(Some(&git)));
    assert_eq!(of(&[&cargo], &mingw), given(None));
    // A toolchain that is only on PATH, behind another library.
    assert_eq!(of(&[&git, &ucrt, &mingw], &gone), given(Some(&git)));
    // Windows takes the right one already.
    assert_eq!(of(&[&cargo, &mingw, &git], &mingw), None);
    // No toolchain has one that fits: Git's folder is no toolchain's.
    assert_eq!(of(&[&ucrt, &git], &gone), None);
}

#[test]
fn a_wasm_opt_that_needs_no_library_from_path_is_given_none() {
    let at = Folders::new("none");
    let mingw = at.with("mingw64", &[(LIBRARY, OLD), ("gcc.exe", "")]);
    let ucrt = at.with("ucrt64", &[(LIBRARY, UCRT), ("gcc.exe", "")]);
    let git = at.with("git", &[(LIBRARY, OLD)]);
    // A release's, with its library inside; and MSYS2's, with it beside.
    let release = at.with("release", &[("wasm-opt.exe", "..msvcrt.dll..")]);
    let msys = at.with("msys", &[("wasm-opt.exe", OLD), (LIBRARY, OLD)]);
    for folder in [release, msys] {
        let program = folder.join("wasm-opt.exe");
        assert_eq!(
            library_for(&program, std::slice::from_ref(&git), &mingw),
            None
        );
    }
    // One built with ucrt64's GCC keeps ucrt64's, which is on PATH.
    let built = at.with("built", &[("wasm-opt.exe", UCRT)]);
    let program = built.join("wasm-opt.exe");
    assert_eq!(
        library_for(&program, std::slice::from_ref(&ucrt), &mingw),
        None
    );
    let path = [git.clone(), ucrt.clone()];
    let library = library_for(&program, &path, &mingw).unwrap();
    assert_eq!((library.folder, library.instead_of), (ucrt, Some(git)));
    assert_eq!(library_for(&at.0.join("gone"), &path, &mingw), None);
}
