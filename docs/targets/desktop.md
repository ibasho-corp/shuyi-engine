# The desktop packages

What `shuyi export windows`, `linux` and `macos` make, what each runs
on, and how to make the Linux one by hand. All three run the `desktop`
target profile ([`targets/desktop.ron`](../../crates/assets/targets/desktop.ron)):
there is no profile per system or per processor, and `export` runs
`check --target desktop` before it builds any of them. The operation
itself is in [`contract.md`](../contract.md) (`export`).

Each package builds on its own system: its linker, its libraries and its
tools are that system's. On another one, `export` says where it builds.

| Target | Package | Built with | Runs on |
| ------ | ------- | ---------- | ------- |
| `windows` | `<game>-<version>-windows.zip`: the `.exe` (its icon and version inside), `NOTICES.txt`, `HOW-TO-OPEN.txt` | `x86_64-pc-windows-gnu`, linked by MSYS2's mingw-w64 GCC, with LLVM's lld when the game's `.cargo/config.toml` selects it (a new game's does) | 64-bit Windows 10 and 11 (Rust's support for this target); Windows on Arm runs it through Windows 11's Prism emulation, untested |
| `linux` | `<game>-<version>-linux.tar.gz`: `<bin>`, the launcher players start, the program `<bin>.bin` beside it, `NOTICES.txt` and, with an `app` part, `share/` (its desktop entry and icons) | `x86_64-unknown-linux-gnu`, in the Steam Linux Runtime 3.0 ("sniper") SDK | 64-bit x86 Linux with glibc 2.31 or newer (Debian 11, Ubuntu 20.04, SteamOS 3 and later), with ALSA, libudev, X11 and OpenGL |
| `macos` | `<game>-<version>-macos/`: the `.app` (named after the game), `NOTICES.txt`, `HOW-TO-OPEN.txt` | `aarch64-apple-darwin` alone, with `MACOSX_DEPLOYMENT_TARGET` 14.2 | Macs with Apple silicon (the M1 and later) on macOS 14.2 and later; no Intel Macs ([decision of 2026-11-29](../decisions.md#2026-11-29-macs-from-the-m1-on-no-older-macs)) |

The profile's 10 px minimum and 12 px recommended are what
`check --target desktop` holds the smallest text's capitals to
(`capital_px`), or without it the font's cell (`text_px`), at scale 1.

## What each package holds

- **The program.** Built with the features of `shuyi.ron`'s `export` part
  (below), and none without one; never a debug feature (`link`,
  `debug-tools`, `capture` or the sound gates' probe).
- **The pack**, in a release build of a package with a `packed` feature
  (a new game has one): `<package>.pack` beside the program, in a `.app`
  in `Contents/Resources`, the game's files baked for the `desktop`
  profile and proven equal to them; the program is built with `packed` and
  reads it in place of embedding the files
  ([ADR-0110](../adr/0110-desktop-and-web-exports-ship-a-baked-pack-beside-the-program.md),
  [`formats.md`](../formats.md#the-pack-a-release-ships)). `export-report.json`'s
  `pack` names it.
- **`NOTICES.txt`**: every crate compiled in, as Cargo resolves the
  package's build (its features, and its defaults only when the edition
  keeps them), the engine's data compiled
  in with it (the controller database `gilrs` carries, under Zlib), and
  the game's own texts its `shuyi.ron`'s `notices` names, then each
  license text once.
- **`HOW-TO-OPEN.txt`**, in the Windows and macOS packages: the packages
  aren't signed by a developer, so players open them once by hand. On
  Windows, SmartScreen's More info, then Run anyway. On macOS 15 and
  later, open the app once, then System Settings > Privacy & Security >
  Open Anyway.
- **On macOS**, the `.app` has an `Info.plist` and an ad-hoc signature,
  made inside out: the program, then the bundle. Apple silicon runs only
  signed code, and a bundle signed as a whole is offered Open Anyway
  instead of being called damaged. Its `LSMinimumSystemVersion` is 14.2,
  the floor, which every M1 runs, so an older Mac says the app needs a newer macOS rather than failing
  to start it.

## Who the game is

Each desktop package says who the game is, from `shuyi.ron`'s `app` part
(ticket 3049, `crates/cli/src/export/identity.rs`). Every size of the icon
is the picture `app.icon_sizes` draws for it, else downscaled from
`app.icon` ([ADR-0061](../adr/0061-a-games-icon-one-square-picture-downscaled-in-integers-by-the-tool-and-the-windows-icon-in-appinfo.md)).
A project without an `app` part exports as before, and the report warns
"no identity: shuyi.ron has no `app`".

- **Windows:** the `.exe` carries the icon (16, 24, 32, 48, 64 and 256
  pixels) and a version resource: `FILEVERSION` and `PRODUCTVERSION`
  `major,minor,patch,build`, and the strings `CompanyName` (the
  publisher, when it has one), `FileDescription` and `ProductName` (the
  name), `FileVersion` and `ProductVersion` (the version),
  `InternalName` and `OriginalFilename`. The export writes `app.ico`
  and a UTF-8 `app.rc` in `target/shuyi-export/<package>/`, compiles
  them with binutils' `windres` (`x86_64-w64-mingw32-windres` if found,
  else `windres`; MSYS2's mingw-w64 GCC brings it, and `shuyi doctor`
  checks it), and links the object into the game's program alone with
  `cargo rustc … -- -C link-arg=<object>`: the game needs no build
  script. A version number or build over 65535 refuses the export,
  naming `app.version` or `app.build`.
- **macOS:** the `.app` is named after the name (a `/` or `:` as `-`).
  Its `Info.plist` has `CFBundleIdentifier` (the id), `CFBundleName` and
  `CFBundleDisplayName` (the name), `CFBundleShortVersionString`
  (`major.minor.patch`), `CFBundleVersion` (the build),
  `CFBundleExecutable`, `CFBundleIconFile` (`AppIcon`, with an icon),
  `NSHighResolutionCapable` and `LSApplicationCategoryType` (games).
  `Contents/Resources/AppIcon.icns` holds the icon from 32 to 1024
  pixels; an icon under 1024 leaves out the biggest, and the report
  warns. Both are written before the signature, which covers them.
- **Linux:** the `tar.gz` holds `share/applications/<id>.desktop` and
  the icon at `share/icons/hicolor/<n>x<n>/apps/<id>.png` for 16, 32,
  48, 64, 128, 256 and 512. A player who runs the program from its folder
  needs neither. To see the game in the desktop's menu, they copy
  `share/` into `~/.local/share`, and either put the program on their
  `PATH` or set the entry's `Exec` to its full path.

## What a Linux package needs to start

The program names `libasound.so.2` (ALSA) in its `DT_NEEDED`, beside
glibc's own libraries and `libgcc_s.so.1` (CI's `sound-parity` job checks
ALSA's; 3071 audits the whole list), so the system's loader refuses to
start it where one is missing, before any of the game's code runs. Every
desktop Linux and SteamOS has them, and Steam's runtime carries them; a
bare container or server may lack ALSA's. The
sound's output links ALSA, and doesn't load it at run time ([ADR-0142](../adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md)).
It stays so: a Linux game doesn't start silent without ALSA's library
([decision of 2026-12-03](../decisions.md#2026-12-03-a-linux-game-needs-alsas-library-and-tells-the-player-when-its-missing)).
So the package says it first ([ADR-0193](../adr/0193-a-linux-package-starts-through-a-launcher.md)).
Its `<bin>` is a launcher, a POSIX `sh` script the export writes, and the
program is `<bin>.bin` beside it, in the same folder, so the pack, the
music and voice folders and the files shipped beside it are found as
before. The desktop entry's `Exec`, Steam's launch option and `./<bin>`
start the launcher. It asks the loader the program names, in its trace
mode (`LD_TRACE_LOADED_OBJECTS=1`, as `ldd` does), which runs nothing of
the game, which libraries it can't find:

- none: it starts the program in its place, with the player's arguments;
  the exit code, signals and output are the program's;
- one or more: it doesn't start it, and says, on standard error and, with
  a desktop, in a dialog (`zenity`, else `kdialog`, else `xmessage`),
  the game's name, each missing library and the package that brings it.
  It exits 127, as the loader does. For ALSA's:

  ```text
  Hello, Grid can't start: this system lacks a library it needs. Install it with the system's package manager, then start the game again.

  libasound.so.2, in the package:
    Debian 13, Ubuntu 24.04 and later: libasound2t64
    Debian 12, Ubuntu 23.10 and earlier: libasound2
    Fedora: alsa-lib
    Arch: alsa-lib
  ```

  `libudev.so.1` names `libudev1` and `systemd-libs`; another library is
  named alone. A system without glibc's loader is told that instead.

The libraries come from the program each time, so one added to its
`DT_NEEDED` later is named without a change to the launcher. The words
are the engine's: a game doesn't change them. To run a Linux game in a
container, install the library as above. CI runs the package's launcher
in Debian's slim image, which lacks ALSA's library, and on a runner with
it (`tools/export-check/launcher.sh`).

CI exports a fixture game, Lune Café (`tools/export-check/lune-cafe`,
with an icon and a name outside ASCII), on each desktop leg and reads its
identity back (`tools/export-check/identity.sh`).

## A release build

`--release` builds what players get:

- **Nothing of the build machine.** The build's paths are renamed: the
  workspace to the game's package name, a crate read by a path
  outside it (the engine, named by `path = "…"`) to its own name,
  Cargo's home to `/cargo`,
  rustup's to `/rustup`, the target folder to `/target`. A panic then
  names `/cargo/registry/…`, not the builder's home folder. The program
  is then searched for the home folder, Cargo's home and the game's
  folders, and so is the pack beside it: its index, and every file it
  unpacks to; one found refuses the package (`SH3009`). The renaming goes
  through `CARGO_ENCODED_RUSTFLAGS`, after the flags already in it or in
  `RUSTFLAGS`, so a game's `rustflags` in `.cargo/config.toml` don't
  reach these builds, but for its choice of linker: a Windows build whose
  configuration selects lld (`-C link-arg=-fuse-ld=lld`, as a new game's
  does) keeps those flags, before the renaming, unless `RUSTFLAGS` already
  chooses a linker. `shuyi doctor` checks that MSYS2's `ld.lld.exe` is
  installed when the configuration names it.
- **No symbol table.** The shipped program names none of its functions.
  On Windows and Linux the program is built with its symbols and line
  tables and kept whole as `<game>-<version>-<target>.debug` beside the
  package, never in it. The package's copy is stripped of both with
  `objcopy --strip-all` (MSYS2's binutils on Windows, the system's on
  Linux; `shuyi doctor` checks it on Windows), which moves no code, so a
  crash's addresses in the shipped program name the same functions and
  lines in the debug file (`addr2line -f -e <the .debug file> <address>`).
  Keep the debug file for each release, and never ship it: a game's
  release from a tag keeps CI's in the draft `<tag>-debug` (ADR-0133). On
  macOS the program is built
  stripped (`strip = true`, whatever the game's profile says).
- **No debug surfaces.** Without debug tools a build drops its log's info
  and debug lines, doesn't read `SHUYI_PERF`, and writes no record of play
  into a crash report unless the game asks
  ([crash-reports.md](../crash-reports.md)).

`export-report.json` beside the package names the debug file, with the
version, the target, the sizes, what shipped beside the program, the check's
warnings and the signing.
`exposure-report.json` lists what the package holds and is held to the game's
`disclosure` part (the book's [Targets and
export](../../site/content/learn/book/targets-and-export.md)). A Windows
program carries a fixed time, not the time of its build, so the same input
gives the same report.

## The log file

Every desktop build writes its log to a file a player can send:
`latest.log`, in the `logs` folder beside the game's saves and crash
reports (`shuyi_app::storage::log_dir`):

- **Windows:** `%APPDATA%\<storage name>\logs\`, or
  `<Documents>\My Games\<folder>\logs\` for a game whose
  `AppConfig::desktop_folder` is `DesktopFolder::MyGames(<folder>)`;
- **macOS:** `~/Library/Application Support/<storage name>/logs/`;
- **Linux and the Steam Deck:** `$XDG_DATA_HOME/<storage name>/logs/`, or
  `~/.local/share/<storage name>/logs/` without it.

The storage name is `shuyi.ron`'s `app.storage`. `previous-1.log` to
`previous-3.log` beside it are the three runs before, oldest last: a
player whose game misbehaved and who started it again sends
`previous-1.log` too, or the whole folder. A release build on Windows has
no console, so the file is where its warnings, its errors and a panic's
message go. A build without debug tools writes warnings and errors alone.
The last line of each file says why the run ended, and how long it was: a
file without one is of a run that was killed or lost its power, or is still
open (and the next start warns of it).
What a line holds, which lines pass and the caps are in
[platform-backends.md](../platform-backends.md#logs).

## A start without a window

`cargo shuyi try-package <archive or folder>` starts a package on its own
system as players get it, with no window and no sound
([ADR-0259](../adr/0259-a-start-without-a-window.md)). It runs what a player
starts for a minute at most, prints the report and exits as the program did.
`--frames <n>`, `--script <file.ron>` and `--saves <folder>` go through.

It works through variables that every desktop build reads, a shipped one
too, so a release job without the tools can set them itself:

| Variable | What it says |
| --- | --- |
| `SHUYI_START_CHECK` | the report's file; without it the game opens its window as always |
| `SHUYI_START_CHECK_FRAMES` | the frames to play after the load: 60 unless said, 3,600 at most |
| `SHUYI_START_CHECK_SCRIPT` | a file of the player's input, played from the first of them: `(steps: [act("Confirm"), wait(0.5), keys("Enter"), pad("South")])`, and no other kind of step |
| `SHUYI_START_CHECK_SAVES` | a folder of saves the game reads: copied into memory first, never written |

The game loads from its real files, the pack beside the program included,
and plays with its storage in memory. The player's own folder is not looked
for, and what was played is thrown away. The log goes to standard error, and
the report is a few lines:

```text
shuyi start check 1
result: failed
why: 1 file(s) of the pack refused
game: Hello, Grid
version: 0.1.0
target: desktop (windows x86_64)
pack: hello-grid.pack, stamp hello-grid 0.1.0
frames: 60 of 60
screen: title
warnings: 1
errors: 0
log: frame 2 WARN assets: …
not checked: the window, the graphics, the sound device and the controllers
```

| Exit code | When |
| --- | --- |
| 0 | the game loaded and played its frames, and logged no error |
| 1 | it didn't load, a file of its pack was refused, it logged an error, or it quit before its last frame |
| 2 | the run couldn't be made: too many frames, a script or a folder that doesn't read |
| 101 | it panicked; the report has the message |

A file of the pack that the game reads in none of those frames is not checked. A panic before `run_app` leaves an empty report or none. A game's own work
outside the engine, such as a server its code dials, isn't held back. CI tries Hello, Grid's
package on each desktop system (`tools/export-check/ci.sh`).

## Full screen on Windows

A game that fills the screen is shown through the desktop's composition, as
a window is, so an overlay, a notification or Alt+Tab changes nothing in how
its frames are shown (ticket 4647). There is no setting. The snipping
tool (Win+Shift+S or Print Screen) still shows a picture about 0.1 s old as it
opens: that is its own screenshot, over any program, and the engine leaves it
alone. The cost of being composed: a frame
may reach the screen a little later than in a window the graphics driver
owns alone, and on one laptop's Intel chip a bare test window at 2560 × 1600
drew 120 to 240 frames a second where the driver's own mode kept 240. What
the backend does: [`platform-backends.md`](../platform-backends.md#the-window-and-the-cursor-desktop).

## A game's features and the files beside its program

`shuyi.ron`'s `export` part names what a build turns on and what its package
holds besides the program and its notes:

```ron
export: (
    features: ["bought-art"],
    beside: [
        (path: "music"),
        (path: "voice", optional: true),
        (path: "files/licenses", name: "licenses"),
    ],
),
```

- **`package`**, if the program that ships isn't in the `game` part's package
  (a game whose tool program is a package of its own), names it.
- **`features`** go to the build's `--features`, on every desktop target and
  the web, and to `NOTICES.txt`. A debug feature is refused, by name:
  `link` (the live link), `debug-tools` (the debug menu, `SHUYI_PERF`
  traces and session recording), `capture` and the sound gates' probe;
  so is one the build reaches another way, the package's own or the
  engine's (`shuyi-ui/debug-tools`, `shuyi-app/capture` and the rest), by
  a `default` list, a feature that lists it or a dependency, which Cargo
  is asked before anything is built. `--without <feature>` leaves one off
  a build, as a build with no access to a feature's files needs, and `--with <feature>` turns on another the
  package has, for that build only.
- **`targets`** gives one target, by its id, a `package` and `features` of
  its own, each replacing the part's for that target: `targets: {
  "linux": (package: "jumper-linux") }`. The Playdate reads its entry here
  too, and nothing else of the part ([playdate.md](playdate.md)). An id with
  no exporter is refused.
- **`wasm_opt`**, `required` until said, is for the web: a release web export
  fails when Binaryen's `wasm-opt` didn't run (`SH1003`, before the game is
  compiled, when it isn't there or doesn't work), and after it runs, when the
  binary still holds a `name` or `producers` section. `wasm_opt: optional`
  makes a missing or broken one a warning, and the binary ships as the build left it (built stripped).
- **`beside`** copies each file or folder under its own name, or `name`. A
  path that isn't there refuses the export, naming it, unless it is
  `optional`; a name the package already holds is refused too.
- **Windows, Linux and the web:** they go next to the program. The web build
  already ships its `web.music` and `web.voice` folders, so a row naming one
  adds nothing there. A folder a row ships *under* such a path (`(path:
  "private/music", name: "music")`) is where the web build, `shuyi web`'s too,
  copies its tracks or voices from, once. Refused: two folders under that
  name, a name differing by case alone, and a track or voice file in the
  project's own folder that the shipped one doesn't hold alike.
- **macOS:** a folder goes in the `.app`'s `Contents/Resources`, before it is
  signed. The backend's `music` and `voice` folders look there as well as next
  to the program, so a game reads them the same way on each system. A file
  goes beside the `.app`, where a player finds it.

The Playdate's package takes none of this: a `.pdx` has its own build and its
own files.

A game with a `disclosure` part names these files in its `allowed_files` too:
the part is the list a package is held to, and `beside` doesn't widen it.

## Which graphics chip

A laptop with two graphics chips picks one when a program starts, and
often the slower one, which saves the battery. `export.gpu` in `shuyi.ron`
says whether the game asks for the fast one:

```ron
export: (gpu: fast),
```

`any`, the default, asks nothing: the package is as it was before the
setting. `fast` suits a game with heavy graphics, and costs battery and
fan noise, so a light game keeps `any`. It holds for debug and release
exports.

- **Windows:** the program exports `NvOptimusEnablement`
  ([NVIDIA's page](https://archive.docs.nvidia.com/gameworks/content/technologies/desktop/optimus.htm))
  and `AmdPowerXpressRequestHighPerformance`
  ([AMD's](https://gpuopen.com/learn/amdpowerxpressrequesthighperformance/)),
  each a 32-bit 1. The export writes `gpu.s` in
  `target/shuyi-export/<package>/`, assembles it with binutils' `as`
  (`x86_64-w64-mingw32-as` if found, else `as`; `shuyi doctor` checks it
  for a project that says `fast`) and links the object into the game's
  program alone.
- **Linux:** the desktop entry says `PrefersNonDefaultGPU=true`. The
  desktop reads it when the game is started from its menu, so it needs an
  `app` part and the entry copied into `~/.local/share` (below); a player
  who runs the program from its folder isn't asked. Without an `app` part
  the export warns.
- **Elsewhere nothing is asked:** macOS's floor is Apple silicon, which
  has one chip, a browser picks for the web, and `cargo run` follows the
  system's settings.

It is a request. A player's own choice for the program in Windows'
Settings (System > Display > Graphics), or in the driver's control panel,
wins. `export-report.json`'s `gpu` says `fast` where the package asks.

## The Linux package by hand

The Linux package is built inside Valve's sniper SDK image, so the
program asks for no glibc newer than the image's (2.31). Built on a
newer system, it may not start on an older one. With `docker` (or
`podman`, the same arguments), from the game's folder:

```bash
docker run --rm -it -v "$PWD:/game" -w /game registry.gitlab.steamos.cloud/steamrt/sniper/sdk:3.0.20261007.263965
```

then, inside it:

```bash
bash scripts/setup-linux.sh
. "$HOME/.cargo/env"
cargo shuyi export linux --release
```

A game made with `shuyi new` has `scripts/setup-linux.sh`, which
installs Rust and the libraries; the package lands in
`dist/export/linux/` on the host. The engine's CI pins the same image
by its digest (`.github/workflows/ci.yml`, the `export-linux` job).

## Budgets

Its row of ADR-0008 §6's table; *prov.* marks a starting guess. What the
budgets are and how `shuyi bench` checks them is in
[`README.md`](README.md).

| Target | Frame time on device | `frame_instructions` | `peak_heap_bytes` | `package_bytes` | `startup_ms` | Also |
| ------ | -------------------- | -------------------- | ----------------- | --------------- | ------------ | ---- |
| `desktop` | p99 ≤ 16.7 ms | 20 M (prov.) | 512 MB | — | 2 000 | — |

Not yet measured on a device: no ticket covers the desktop yet.

## Hello, Grid's numbers

From CI's `bench` job on 2026-11-05 (ticket 3008's pull request): the
heaviest of Hello, Grid's eight scenarios
([`examples/hello-grid/bench/`](../../examples/hello-grid/bench/)), on an
x86-64 Linux runner. They are proxies, not a device's frame times, and
the budgets above stay as they are until a device is measured.

| Measure | Hello, Grid | Budget |
| ------- | ----------- | ------ |
| Instructions in its heaviest frame | 394,501 (`idle-map-tiles`, the map drawn with its tileset) | 20,000,000 |
| Instructions per frame, mean, its heaviest scenario | 377,524 (`idle-map-tiles`) | — |
| Heap's peak | 158.5 KB (`idle-map-tiles`) | 512 MB |
