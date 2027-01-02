# Crash reports

When a game on `shuyi-app` panics, the engine writes a crash report to the
player's machine, beside the game's saves. At the game's next start the game
hears of it once, and decides what its player sees. Reports stay on the machine:
nothing is sent anywhere. The design is
[ADR-0079](adr/0079-crash-reports-one-panic-hook-per-backend-writing-through-the-games-storage-offered-once-and-the-games-record-added-on-native.md);
a backend's side is [`platform-backends.md`](platform-backends.md), *Panics*.

## Turning it on

It is on for every game. Give it the game's version:

- **On the short path** (`shuyi_app::run_game`), the report names the game's
  `AppInfo::version` (`shuyi.ron`'s `app.version`). Nothing to do.
- **With an `AppConfig` of its own**, a game assigns its field:

  ```rust
  let mut config = AppConfig::new(WINDOW, APP.storage, files, FONT_PNG, sounds);
  config.crash = CrashReports::new(APP.version);
  ```

  `CrashReports::off()` writes no report. `keep` is how many are kept, the
  newest: 5 on desktop, 1 on the web.

## What a report holds

A report is RON (`shuyi_platform::crash::CrashReport`):

| Field | What it is |
| ----- | ---------- |
| `version` | The report's version: 1 |
| `when` | Milliseconds since 1970 |
| `message` | The panic's message, up to 4 KiB |
| `fatal` | Whether the panic ended the game: `true` on the thread that runs it, `false` on another (below). A report without it reads as `true` |
| `location` | Where it panicked: `file:line:column` |
| `thread` | The thread's name: `main`, or the music's worker |
| `backtrace` | The standard library's backtrace, up to 32 KiB. A release build is stripped, so its frames are `<unknown>` |
| `frames` | The stack as offsets into the program, innermost first, up to 128: `(offset: Some(n))`, or `(offset: None)` for a frame in a system library. On Windows and Linux; empty on macOS and the web ([below](#reading-the-frames)) |
| `engine`, `game` | The engine's version and the game's |
| `target` | The OS, the processor and the build: `windows x86_64 release` |
| `frame` | The frame that was running, counted from 1 |
| `top_screen` | The name of the screen on top |
| `log` | The log's last 200 lines, `f{frame} {level} {category}: {text}`: in a build without debug tools, its warnings and errors only |
| `record` | The game's record of its play, if it gives one, in a build with debug tools or one the game asks for it in (below), up to 1 MiB |

It never holds the player's settings, saves or keymap. It holds what the player
typed only if the game's record does.

`CrashReport::parse` reads one back.

## The log's last line

A player who says the game was gone sends the logs. Each file's last line
says why its run ended (`the run ended: the game quit`, `the window was asked
to close`, `the system ended it (a sign-out, a shutdown or a signal)` or `a panic`) and how long it was; a file without one is of a run
that was killed, lost its power or is still open. How it reads:
[platform-backends.md](platform-backends.md#logs).

## Where it lands

Each report is the storage key `crash-<when>`:

- **Windows:** `%APPDATA%\<storage name>\crash-<when>.ron`, or
  `<Documents>\My Games\<folder>\crash-<when>.ron` for a game whose
  `AppConfig::desktop_folder` is `DesktopFolder::MyGames(<folder>)`
  ([ADR-0109](adr/0109-a-desktop-keeps-its-storage-in-the-folder-the-game-names-my-games-on-windows-the-old-folder-moved-there-once.md));
- **macOS:** `~/Library/Application Support/<storage name>/crash-<when>.ron`;
- **Linux and the Steam Deck:** `$XDG_DATA_HOME/<storage name>/crash-<when>.ron`,
  or `~/.local/share/<storage name>/` without it;
- **the web:** the browser's storage (`localStorage`, or the IndexedDB database
  `shuyi-saves` once the game's saves moved there), under the key `<storage name>/crash-<when>`.

The storage name is `AppConfig::storage_name` (`shuyi.ron`'s `app.storage`), and
`shuyi_app::storage::desktop_dir` gives the folder. The log's files are beside
the reports, in its `logs` folder (`shuyi_app::storage::log_dir`): `latest.log`
of the last run, and `previous-1.log` to `previous-3.log` of the three before
([platform-backends.md](platform-backends.md#logs)). The panic's message is a
line of them too. A player who reports a crash sends the newest `crash-*.ron`
and the logs folder: once the game has started again, the crashed run's log is
`previous-1.log`.

## Reading a report

`shuyi crash` reads a report, in `shuyi` itself, with no game and no project
([contract.md](contract.md#crash)):

```text
cargo shuyi crash crash-1700000000123.ron --json
```

It answers the panic's `message` and `location`, `fatal`, the `thread`, `when`,
the `engine`, `game` and `target` versions, the `frame`, the `top_screen`, the
`log`, std's `backtrace`, and `has_record`: whether the report holds the game's
record, which `replay --crash` replays, and `frames`, the stack: offsets, or
named from the build's debug file with `--symbols` ([below](#reading-the-frames)).
A file that can't be read is `SH3004`, one that isn't a crash report `SH3018`.

## Reading the frames

A release build is stripped, so its `backtrace` names nothing. Its `frames` say
where each call was, as an offset from the start of the program in memory
(the program loads at another address each run). The debug file of the same
build (`<game>-<version>-<target>.debug`, kept beside the package by `shuyi
export --release`: [targets/desktop.md](targets/desktop.md)) names them.
A game's release from a tag keeps each CI-built debug file in the draft
release `<tag>-debug`, which only people who can change the game see and
nothing publishes
([ADR-0133](adr/0133-a-release-publishes-nowhere-by-default-debug-files-in-a-draft-sealed-packages.md)):

```bash
gh release download v1.2.0-debug --repo <owner>/<game> --pattern '*-windows.debug'
```

Keep each release's debug file as long as players may run that release: a
report's offsets only mean something in its own build's file. Put it beside
the report and give it to `shuyi crash`:

```text
cargo shuyi crash crash-1700000000123.ron --symbols my-game-1.2.0-windows.debug
```

Each of the answer's `frames` then has its `function`, `file` and `line`,
innermost first:

```text
frames:
  0000000000208b2e frame_or_crash<my_game::Game> at /cargo/git/checkouts/shuyi-engine-.../crates/app/src/lib.rs:705
  00000000001b9e4d run_app<my_game::Game> at /cargo/git/checkouts/shuyi-engine-.../crates/app/src/lib.rs:570
  000000000020da26 main at my-game/src/main.rs:57
  0000000000001157 __tmainCRTStartup
  in another module
```

A function inlined into another is a frame of its own, at the same offset,
before the function it was inlined into. A name comes from the debug
information, or from the symbol table where it has none (the C runtime's
start, above, has no file or line). Files are named as the release build
named them: `shuyi export --release` remaps its paths, so the engine's and
the crates' are under `/cargo/registry/...` or `/cargo/git/...`, the
standard library's under `/rustc/<commit>/library/...`, and the game's own
under its package's name. A frame with no offset is in a system library. If
the answer's `limits` says frames fall outside every function, the debug
file is likely from another build. A debug file that isn't a program (a
zip, a PDB file, a macOS program) is `SH3020`.

Without `shuyi export --release`, a debug file is made by hand. Build the
release with its symbols and line tables, keep that program as the debug
file, and ship a copy stripped of both: stripping after the link moves no
code, so the offsets agree. This build keeps the machine's own paths in its
file names, which `export --release` remaps.

```bash
# Windows; on Linux the program has no `.exe`.
CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
  cargo build --release -p my-game
cp target/release/my-game.exe my-game.debug
objcopy --strip-all target/release/my-game.exe my-game.exe   # the one to ship
```

By hand, with binutils instead of `shuyi crash`:

```bash
# The image base the debug file was linked at: Windows has one, Linux 0.
base=$(objdump -p game.debug | awk '/^ImageBase/ {print "0x" $2}')
base=$((${base:-0}))
grep -o 'offset: Some([0-9]*)' crash-1700000000123.ron | grep -o '[0-9]\+' |
  while read -r offset; do printf '0x%x\n' $((base + offset - 1)); done |
  addr2line -f -C -i -p -e game.debug
```

Each offset is where its call returns to, so 1 is taken off to land on the
call's line, as debuggers do. `addr2line` and `objdump` are binutils
(MSYS2's mingw-w64 on Windows). A frame with `None` is in a system library, not the program. How the
stack is walked: `crates/app/src/crash/frames.rs` (ticket 2598).

## Telling the player

The game's load gets `Setup::last_crash`: the newest report of a panic that ended
the game (`fatal: true`) it hasn't been offered, once (the key `crash-offered`
remembers which; if that key can't be read, nothing is offered until a launch
reads it). It holds `when`,
`message`, `location` and the report's `key`. What the player sees is the
game's: a line on its title screen, a screen of its own, or nothing. A line in
the game's own words might read: *The game closed unexpectedly last time. A
report was saved in the game's data folder.* The message itself is for the
developer, not the player.

```rust
let start = Start::new(card, look, |setup| {
    let crashed = setup.last_crash.is_some();
    let mut ctx = setup.ctx(my_ctx()?);
    ctx.game.crashed_last_time = crashed;
    Ok(Game::new(ctx, Box::new(Title), GameHooks::default()))
});
```

## The game's record

A report can hold the game's record of its play, so a crash can be replayed
without asking the player anything. Give `Start` a function that writes it, as
text in the format the game's tools' `replay` reads:

```rust
pub fn crash_record(game: &Game<MyGame>) -> Option<String> {
    ron::to_string(&game.screen::<StageScreen>()?.record()?).ok()
}

let start = Start::new(card, look, load).crash_record(crash_record);
```

A game on the short path (ADR-0036) has no `Start` of its own: it gives the
same function to its `BasicGame` (`.crash_record(crash_record)`), which passes
it on in `BasicGame::start`. A game made with `shuyi new --template grid` does,
through its generated `stages::crash_record` and its stage's
`top_down_grid::crash_record`; the blank template gives none.

It returns `None` when there is nothing to record (no stage open). A turn game
that keeps the command its rules are applying until they return (hello-grid's
and the grid template's `StageScreen::pending`) has it in the record, so a panic inside its rules is
replayed to the panic. Keep what the player typed (a name) out of the record.

### Replaying it

`shuyi replay --crash` runs the record a report holds, once, by the game's
rules, in the game's tool program as `replay` does:

```text
cargo shuyi replay --crash crash-1700000000123.ron --json
```

A panic in the rules (`replay::turns` catches it) stops the run at its step,
whose `panic` holds the message and place. The answer's `crash` sets the
report's panic (`reported`) beside the replay's (`replayed`, at `step`), and
`same_place` says whether they are at the same line and column of the same
file, its path compared by its last three parts with `\` read as `/`: a report
from a player's Windows build, or one whose paths `shuyi export --release`
remapped, matches a replay on Linux.

It is `ok: false` while the record panics, and `ok: true` once it plays to its
end: fix the rules, replay, until it passes. Only the rules are replayed: a
panic in a screen, a skin or the platform doesn't run there, and the limits say
so when the record plays through. A record stamped by another build or with
other content is refused (`SH3007`) unless `--any-stamp`, as `replay`'s are. A
report with no record (a web report, a panic before a stage was open, a game
that gives no `crash_record`) is `SH3019`. Without `--crash`, `replay` answers a
record that panics the same way: not ok, the step's `panic`, and a limit naming
the step.

### In a release build

A build with debug tools (a debug build, or one with the `debug-tools` feature)
adds the record. A release build without them doesn't, and doesn't read
`SHUYI_PANIC_AT_FRAME` either: together they would write a shipped game's state
on demand, for anyone who runs it. Its report keeps the rest, the backtrace and
the log's warnings and errors among it. A game that wants its players' records
asks for them:

```rust
config.crash = CrashReports::new(APP.version).with_record_in_release();
```

On the short path, `BasicGame::crash_record_in_release()` does the same.

On desktop the engine catches the panic, asks for the record, adds it to the
report, and closes the game with exit code 101. The game's system hook is not
called, so a game in a broken state never saves over a good save. On the web a
panic stops the page at once, so a web report has no record.

## What makes no report

Stack overflows, aborts, running out of memory and faults in native code end
the game without a panic, and write nothing. A panic the engine catches on
purpose (the game's own record failing as it is asked for) is not a crash.

A panic the game survives still writes a report, but it isn't offered as a
crash. One on another thread (a worker of the game's own, a library's) leaves
the game running: its report, `fatal: false` and naming its `thread`, says why,
and the next start's `last_crash` skips it
([ADR-0083](adr/0083-a-crash-report-says-whether-the-panic-ended-the-game-and-only-those-are-offered.md)).
A panic on the thread that runs the game ends it, so its report is fatal. A game
that catches a panic of its own on purpose runs it in `shuyi_app::crash::quiet`,
which writes no report.

## Trying it

`SHUYI_PANIC_AT_FRAME=<n>` panics at frame `n` on purpose, on desktop, in a
build with debug tools (and a release build whose game asked for its record):

```text
SHUYI_PANIC_AT_FRAME=3 cargo run -p hello-grid
```

It exits with 101 and writes a report whose message is `a panic on purpose
(SHUYI_PANIC_AT_FRAME)`, with `fatal: true`.
