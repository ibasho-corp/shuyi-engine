//! The move to a new folder: whole, cut at every step, and by two launches.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::rc::Rc;
use std::sync::Barrier;
use std::thread;
use std::time::Duration;

use super::disk::{Handle, Kind, StdDisk};
use super::*;
use std::fs;

thread_local! {
    static LOG: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
}

fn catch(level: Level, line: &str) {
    LOG.with(|log| log.borrow_mut().push((level, line.to_owned())));
}

fn logged() -> Vec<String> {
    LOG.with(RefCell::take)
        .into_iter()
        .map(|(_, line)| line)
        .collect()
}

/// The warnings logged since the last call, and nothing else.
fn warnings() -> Vec<String> {
    let mut lines = LOG.with(RefCell::take);
    lines.retain(|(level, _)| *level == Level::Warn);
    lines.into_iter().map(|(_, line)| line).collect()
}

/// The files under `dir` and their text, by their paths from `dir`
/// with `/` between folders.
fn tree(dir: &Path) -> Vec<(String, String)> {
    let mut files = Vec::new();
    if dir.exists() {
        list_files(&StdDisk, dir, Path::new(""), &mut files).unwrap();
    }
    let mut tree: Vec<_> = files
        .iter()
        .map(|file| {
            let text = fs::read_to_string(dir.join(file)).unwrap();
            (file.to_string_lossy().replace('\\', "/"), text)
        })
        .collect();
    tree.sort();
    tree
}

/// A start of the game, and the folder it uses.
fn start(old: &Path, new: &Path) -> PathBuf {
    settle(Some(old.to_owned()), Some(new.to_owned()), catch).unwrap()
}

fn write(dir: &Path, file: &str, text: &str) {
    let path = dir.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// An old folder with keys, backups and an export, and a new one that
/// isn't there yet.
fn places() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let old = tmp.path().join("AppData").join("a-game");
    let new = tmp.path().join("Documents").join("My Games").join("A Game");
    write(&old, "settings.ron", "(volume: 3)");
    write(&old, "slot-1.ron", "(gold: 2)");
    write(&old, "slot-1.ron.bak", "(gold: 1)");
    write(&old, "exports/slot-1.ron", "(gold: 2)");
    (tmp, old, new)
}

fn the_old_files() -> Vec<(String, String)> {
    [
        ("exports/slot-1.ron", "(gold: 2)"),
        ("settings.ron", "(volume: 3)"),
        ("slot-1.ron", "(gold: 2)"),
        ("slot-1.ron.bak", "(gold: 1)"),
    ]
    .map(|(file, text)| (file.to_owned(), text.to_owned()))
    .to_vec()
}

#[test]
fn the_first_launch_moves_every_file_and_the_second_finds_them_there() {
    let (_tmp, old, new) = places();
    let found = settle(Some(old.clone()), Some(new.clone()), catch);
    assert_eq!(found.as_deref(), Some(new.as_path()));
    assert_eq!(tree(&new), the_old_files());
    assert!(!old.exists(), "the emptied old folder is removed");
    assert_eq!(logged().len(), 1);
    let again = settle(Some(old.clone()), Some(new.clone()), catch);
    assert_eq!(again.as_deref(), Some(new.as_path()));
    assert_eq!(tree(&new), the_old_files());
    assert_eq!(logged(), Vec::<String>::new());
}

#[test]
fn a_new_folder_with_keys_is_used_as_it_is_and_the_old_left_alone() {
    let (_tmp, old, new) = places();
    write(&new, "slot-1.ron.bak", "(gold: 9)");
    let found = settle(Some(old.clone()), Some(new.clone()), catch);
    assert_eq!(found.as_deref(), Some(new.as_path()));
    assert_eq!(tree(&old), the_old_files());
    assert_eq!(
        tree(&new),
        [("slot-1.ron.bak".to_owned(), "(gold: 9)".to_owned())]
    );
    // The old folder's settings are in neither the new folder nor a move.
    let warnings = warnings();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    for folder in [&old, &new] {
        let folder = folder.display().to_string();
        assert!(warnings[0].contains(&folder), "{warnings:?}");
    }
}

#[test]
fn a_move_that_fails_keeps_the_old_folder_whole_and_writes_over_nothing() {
    let (_tmp, old, new) = places();
    // A file in the new folder, but no key: the move goes ahead and
    // stops at the export of the same name.
    write(&new, "exports/slot-1.ron", "(gold: 7)");
    let found = settle(Some(old.clone()), Some(new.clone()), catch);
    assert_eq!(found.as_deref(), Some(old.as_path()));
    assert_eq!(tree(&old), the_old_files());
    assert_eq!(
        tree(&new),
        [("exports/slot-1.ron".to_owned(), "(gold: 7)".to_owned())]
    );
    let log = logged();
    assert_eq!(log.len(), 1);
    assert!(log[0].contains("couldn't move"), "{log:?}");
    // It is so at every start, until nothing is in the way.
    assert_eq!(start(&old, &new), old);
    fs::remove_file(new.join("exports/slot-1.ron")).unwrap();
    assert_eq!(start(&old, &new), new);
    assert_eq!(tree(&new), the_old_files());
}

#[test]
fn with_nothing_to_move_the_new_folder_is_used() {
    let tmp = tempfile::tempdir().unwrap();
    let old = tmp.path().join("never-made");
    let new = tmp.path().join("new");
    let found = settle(Some(old), Some(new.clone()), catch);
    assert_eq!(found, Some(new.clone()));
    assert!(!new.exists(), "nothing is made before the first write");
    assert_eq!(logged(), Vec::<String>::new());
}

#[test]
fn a_missing_folder_falls_back_to_the_other() {
    let a = PathBuf::from("a");
    assert_eq!(settle(Some(a.clone()), None, catch), Some(a.clone()));
    assert_eq!(settle(None, Some(a.clone()), catch), Some(a.clone()));
    assert_eq!(settle(Some(a.clone()), Some(a.clone()), catch), Some(a));
    assert_eq!(settle(None, None, catch), None);
}

#[test]
fn the_data_folder_is_the_data_dir_and_my_games_is_in_documents_on_windows() {
    assert_eq!(
        desktop_dir("a-game", DesktopFolder::Data),
        data_dir("a-game")
    );
    let my_games = desktop_dir("a-game", DesktopFolder::MyGames("A Game"));
    if cfg!(windows) {
        let dir = my_games.unwrap();
        assert!(
            dir.ends_with(Path::new("My Games").join("A Game")),
            "{dir:?}"
        );
        let documents = dir.parent().and_then(Path::parent).unwrap();
        assert!(documents.is_dir(), "{documents:?}");
    } else {
        assert_eq!(my_games, data_dir("a-game"));
    }
}

/// What happens at the one call a [`CutDisk`] is cut at.
#[derive(Clone)]
enum Cut {
    /// The process ends: that call and every later one fails.
    Ends,
    /// That call fails, and no other.
    Fails,
    /// This runs just before the call, which works.
    Runs(Rc<dyn Fn()>),
}

/// A disk whose first `left` calls work, with a [`Cut`] at the next one.
/// A write that fails there leaves the first half of its bytes.
#[derive(Clone)]
struct CutDisk {
    left: Rc<Cell<u32>>,
    cut: Rc<Cell<bool>>,
    how: Cut,
    /// The calls that change the disk, in order.
    changes: Rc<RefCell<Vec<&'static str>>>,
}

impl CutDisk {
    fn after(calls: u32, how: Cut) -> Self {
        Self {
            left: Rc::new(Cell::new(calls)),
            cut: Rc::new(Cell::new(false)),
            how,
            changes: Rc::default(),
        }
    }

    fn call(&self) -> io::Result<()> {
        let now = self.left.get() == 0 && !self.cut.get();
        self.cut.set(self.cut.get() || now);
        self.left.set(self.left.get().saturating_sub(1));
        match &self.how {
            Cut::Runs(run) if now => run(),
            Cut::Fails if now => return Err(io::Error::other("the call failed")),
            Cut::Ends if self.cut.get() => return Err(io::Error::other("the process is gone")),
            _ => {}
        }
        Ok(())
    }

    /// A [`call`](Self::call) that changes the disk.
    fn change(&self, name: &'static str) -> io::Result<()> {
        self.changes.borrow_mut().push(name);
        self.call()
    }

    fn handle(&self, file: Box<dyn Handle>) -> Box<dyn Handle> {
        let disk = self.clone();
        Box::new(CutHandle { file, disk })
    }
}

impl Disk for CutDisk {
    fn entries(&self, dir: &Path) -> io::Result<Vec<(OsString, Kind)>> {
        self.call()?;
        StdDisk.entries(dir)
    }

    fn len(&self, path: &Path) -> io::Result<Option<u64>> {
        self.call()?;
        StdDisk.len(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.call()?;
        StdDisk.read(path)
    }

    fn open(&self, path: &Path) -> io::Result<Box<dyn Handle>> {
        self.call()?;
        Ok(self.handle(StdDisk.open(path)?))
    }

    fn create_new(&self, path: &Path) -> io::Result<Box<dyn Handle>> {
        self.change("create")?;
        Ok(self.handle(StdDisk.create_new(path)?))
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.change("remove")?;
        StdDisk.remove_file(path)
    }

    fn remove_folder(&self, dir: &Path) -> io::Result<()> {
        self.change("remove folder")?;
        StdDisk.remove_folder(dir)
    }

    fn make_folder(&self, dir: &Path) -> io::Result<()> {
        self.change("make folder")?;
        StdDisk.make_folder(dir)
    }
}

struct CutHandle {
    file: Box<dyn Handle>,
    disk: CutDisk,
}

impl Handle for CutHandle {
    fn try_lock(&self) -> bool {
        self.file.try_lock()
    }

    fn lock(&self) -> io::Result<()> {
        self.disk.call()?;
        self.file.lock()
    }

    fn read(&mut self) -> io::Result<Vec<u8>> {
        self.disk.call()?;
        self.file.read()
    }

    fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        let was_cut = self.disk.cut.get();
        let call = self.disk.change("write");
        if call.is_ok() {
            self.file.append(bytes)
        } else {
            if !was_cut {
                self.file.append(&bytes[..bytes.len() / 2])?;
            }
            call
        }
    }

    fn truncate(&mut self, len: u64) -> io::Result<()> {
        self.disk.change("cut")?;
        self.file.truncate(len)
    }

    fn sync(&self) -> io::Result<()> {
        self.disk.change("flush")?;
        self.file.sync()
    }
}

/// [`places`], with a log and a kept session in the old folder.
fn full_places() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let places = places();
    write(&places.1, "logs/last.log", "started");
    write(&places.1, "sessions/one/session.ron", "(steps: 4)");
    places
}

/// Starts the game once for each call the move makes, over new folders
/// from `places`, with the cut `how` makes of them at that call, and hands
/// `check` the calls made, the two folders, the old one's files and the
/// folder that start used.
fn at_every_call(
    places: impl Fn() -> (tempfile::TempDir, PathBuf, PathBuf),
    how: impl Fn(&Path, &Path) -> Cut,
    check: impl Fn(u32, &Path, &Path, &[(String, String)], &Path),
) {
    for calls in 0.. {
        let (_tmp, old, new) = places();
        let files = tree(&old);
        let disk = CutDisk::after(calls, how(&old, &new));
        let used = settle_on(&disk, Some(old.clone()), Some(new.clone()), catch).unwrap();
        if !disk.cut.get() {
            assert!(calls > 3, "the whole start is only {calls} calls");
            assert_eq!(used, new);
            return;
        }
        check(calls, &old, &new, &files, &used);
    }
}

/// What a power cut asks for: each step is flushed before the next one
/// counts on it.
#[test]
fn every_step_is_flushed_before_the_next() {
    let tmp = tempfile::tempdir().unwrap();
    let (old, new) = (tmp.path().join("old"), tmp.path().join("new"));
    write(&old, "slot-1.ron", "(gold: 2)");
    let disk = CutDisk::after(u32::MAX, Cut::Ends);
    settle_on(&disk, Some(old), Some(new), catch);
    let list = ["make folder", "create", "cut", "write", "flush"];
    let copy = ["make folder", "create", "write", "flush"];
    let done = ["write", "flush"];
    let old_gone = ["remove", "remove folder"];
    let steps = [&list[..], &copy, &done, &old_gone, &["remove"]].concat();
    assert_eq!(*disk.changes.borrow(), steps);
}

/// The guard of the class: the process ends at any call, and the next start
/// has every save in the one folder it uses.
#[test]
fn a_move_cut_off_at_any_call_is_finished_at_the_next_start() {
    at_every_call(
        full_places,
        |_, _| Cut::Ends,
        |calls, old, new, files, _| {
            for next in ["the next", "the one after"] {
                assert_eq!(start(old, new), new, "{calls} calls, {next}");
                assert_eq!(tree(new), files, "{calls} calls, {next}");
            }
            assert_eq!(warnings(), Vec::<String>::new(), "{calls} calls");
        },
    );
}

/// The same with the start that finishes the move cut off in its turn.
#[test]
fn a_move_cut_off_again_as_it_is_finished_is_finished_at_the_third_start() {
    for first in (20..).step_by(50) {
        let whole = Cell::new(false);
        let cut_once = || {
            let (tmp, old, new) = full_places();
            let disk = CutDisk::after(first, Cut::Ends);
            settle_on(&disk, Some(old.clone()), Some(new.clone()), catch);
            whole.set(!disk.cut.get());
            (tmp, old, new)
        };
        let _ = cut_once();
        if whole.get() {
            assert!(first > 40, "the whole move is only {first} calls");
            return;
        }
        at_every_call(
            cut_once,
            |_, _| Cut::Ends,
            |calls, old, new, _, _| {
                let files = tree(&full_places().1);
                assert_eq!(start(old, new), new, "{first}, then {calls} calls");
                assert_eq!(tree(new), files, "{first}, then {calls} calls");
            },
        );
    }
}

/// One call fails and the game goes on: the folder that start uses has
/// every save already.
#[test]
fn a_start_whose_move_fails_at_any_call_uses_a_folder_with_every_save() {
    at_every_call(
        full_places,
        |_, _| Cut::Fails,
        |calls, old, new, files, used| {
            let mut there = tree(used);
            there.retain(|(file, _)| file != MARKER);
            assert_eq!(there, files, "{calls} calls");
            assert_eq!(start(old, new), new, "{calls} calls");
            assert_eq!(tree(new), files, "{calls} calls");
        },
    );
}

/// A file of the player's own in the new folder is never changed nor
/// removed, wherever the move beside it is cut.
#[test]
fn a_file_of_the_players_in_the_new_folder_outlives_every_cut() {
    let mine = ("exports/mine.ron".to_owned(), "(gold: 7)".to_owned());
    at_every_call(
        || {
            let places = full_places();
            write(&places.2, &mine.0, &mine.1);
            places
        },
        |_, _| Cut::Ends,
        |calls, old, new, files, _| {
            assert!(tree(new).contains(&mine), "{calls} calls");
            assert_eq!(start(old, new), new, "{calls} calls");
            let mut all = files.to_vec();
            all.push(mine.clone());
            all.sort();
            assert_eq!(tree(new), all, "{calls} calls");
        },
    );
}

/// And one in the way of a copy stops the move at every start, cut or not,
/// with both folders as they were.
#[test]
fn a_file_of_the_players_in_the_way_outlives_every_cut_too() {
    let theirs = [("exports/slot-1.ron".to_owned(), "(gold: 7)".to_owned())];
    for calls in 0..30 {
        let (_tmp, old, new) = full_places();
        let files = tree(&old);
        write(&new, &theirs[0].0, &theirs[0].1);
        let disk = CutDisk::after(calls, Cut::Ends);
        settle_on(&disk, Some(old.clone()), Some(new.clone()), catch);
        assert_eq!(start(&old, &new), old, "{calls} calls");
        assert_eq!(tree(&old), files, "{calls} calls");
        assert_eq!(tree(&new), theirs, "{calls} calls");
    }
}

/// After *done* no copy is removed, whichever old files are gone.
#[test]
fn a_move_cut_off_once_done_removes_no_copy() {
    let (_tmp, old, new) = places();
    let listed: Vec<PathBuf> = tree(&old).iter().map(|(file, _)| file.into()).collect();
    for (file, text) in tree(&old) {
        write(&new, &file, &text);
    }
    let marker = [&marker::list(&listed).unwrap(), DONE].concat();
    for gone in [None, Some("settings.ron"), Some("slot-1.ron")] {
        fs::write(new.join(MARKER), &marker).unwrap();
        if let Some(file) = gone {
            fs::remove_file(old.join(file)).unwrap();
        }
        let left = tree(&old);
        assert_eq!(start(&old, &new), new, "{gone:?}");
        assert_eq!(tree(&new), the_old_files(), "{gone:?}");
        assert_eq!(tree(&old), left, "an old file still there is left");
    }
}

/// A listed copy whose old file is gone is the only one there is.
#[test]
fn the_only_copy_of_a_save_is_kept_in_a_move_that_is_not_done() {
    let (_tmp, old, new) = places();
    let listed: Vec<PathBuf> = tree(&old).iter().map(|(file, _)| file.into()).collect();
    write(&new, "slot-1.ron", "(gold: 2)");
    write(&new, "settings.ron", "(vol");
    fs::write(new.join(MARKER), marker::list(&listed).unwrap()).unwrap();
    fs::remove_file(old.join("slot-1.ron")).unwrap();
    assert_eq!(start(&old, &new), new);
    assert_eq!(tree(&new), the_old_files());
}

/// An old file is removed only for a copy that is there.
#[test]
fn an_old_file_whose_copy_went_away_is_left() {
    let kept = Cell::new(0);
    at_every_call(
        places,
        |_, new| {
            let copy = new.join("slot-1.ron");
            Cut::Runs(Rc::new(move || {
                let _ = fs::remove_file(&copy);
            }))
        },
        |_, old, _, _, _| {
            let left = logged()
                .iter()
                .any(|line| line.contains("its copy changed"));
            assert_eq!(old.join("slot-1.ron").exists(), left);
            kept.set(kept.get() + u32::from(left));
        },
    );
    assert!(
        kept.get() > 0,
        "no cut came between the commit and a removal"
    );
}

/// Another start makes its whole move between any two calls of this one:
/// both use the new folder, and every save is in it.
#[test]
fn another_start_that_moves_everything_between_any_two_calls_loses_nothing() {
    at_every_call(
        full_places,
        |old, new| {
            let (old, new) = (old.to_owned(), new.to_owned());
            Cut::Runs(Rc::new(move || {
                // While this start has the lock, the other one waits.
                let free = match StdDisk.open(&new.join(MARKER)) {
                    Ok(marker) => marker.try_lock(),
                    Err(_) => true,
                };
                if free {
                    assert_eq!(start(&old, &new), new);
                }
            }))
        },
        |calls, _, new, files, used| {
            assert_eq!(used, new, "{calls} calls");
            assert_eq!(tree(new), files, "{calls} calls");
        },
    );
}

/// A start that finds a move going on waits for its end, and reads the
/// folders again then.
#[test]
fn a_start_waits_for_the_move_of_another() {
    let (_tmp, old, new) = full_places();
    let files = tree(&old);
    let listed: Vec<PathBuf> = files.iter().map(|(file, _)| file.into()).collect();
    fs::create_dir_all(&new).unwrap();
    let mut marker = StdDisk.create_new(&new.join(MARKER)).unwrap();
    assert!(marker.try_lock());
    marker.append(&marker::list(&listed).unwrap()).unwrap();
    write(&new, "settings.ron", "(volume: 3)");

    let second = {
        let (old, new) = (old.clone(), new.clone());
        thread::spawn(move || start(&old, &new))
    };
    thread::sleep(Duration::from_millis(200));
    assert!(!second.is_finished(), "it waits");

    for (file, text) in &files {
        write(&new, file, text);
    }
    marker.append(DONE).unwrap();
    fs::remove_dir_all(&old).unwrap();
    fs::remove_file(new.join(MARKER)).unwrap();
    drop(marker);
    assert_eq!(second.join().unwrap(), new);
    assert_eq!(tree(&new), files);
}

#[test]
fn starts_at_the_same_moment_all_use_the_new_folder_with_every_save() {
    for round in 0..20 {
        let (_tmp, old, new) = full_places();
        let files = tree(&old);
        let gate = Barrier::new(4);
        thread::scope(|scope| {
            let starts: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        gate.wait();
                        (start(&old, &new), logged())
                    })
                })
                .collect();
            for one in starts {
                let (used, lines) = one.join().unwrap();
                assert_eq!(used, new, "round {round}: {lines:?}");
            }
        });
        assert_eq!(tree(&new), files, "round {round}");
        assert!(!old.exists(), "round {round}");
    }
}

/// A marker that can't be opened: the old folder while it has files, which
/// may be the only ones, and the new one once it has none.
#[test]
fn a_marker_that_cannot_be_opened_hides_no_save() {
    let (_tmp, old, new) = places();
    fs::create_dir_all(new.join(MARKER)).unwrap();
    assert_eq!(start(&old, &new), old);
    assert_eq!(tree(&old), the_old_files());
    write(&new, "slot-1.ron", "(gold: 3)");
    assert_eq!(start(&old, &new), old);
    fs::remove_dir_all(&old).unwrap();
    assert_eq!(start(&old, &new), new);
}

/// An engine before the marker could leave a part of the saves in the new
/// folder; a finished move that left an old file does not count.
#[test]
fn only_a_new_folder_that_lacks_an_old_save_is_warned_of() {
    let (_tmp, old, new) = places();
    write(&new, "settings.ron", "(volume: 3)");
    assert_eq!(start(&old, &new), new);
    assert_eq!(warnings().len(), 1);
    assert_eq!(tree(&old), the_old_files());
    // A backup is its key's as the save is.
    write(&new, "slot-1.ron", "(gold: 2)");
    assert_eq!(start(&old, &new), new);
    assert_eq!(logged(), Vec::<String>::new());
}
