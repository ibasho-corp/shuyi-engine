+++
title = "Targets and export"
description = "Each target says what its hardware can do, shuyi check --target holds a game to it, shuyi web builds the browser's page, and shuyi export packages the game for players."
weight = 90

[extra]
part = "chapters"
chapter = 9
+++

Sooner or later you want someone else to play your game. Your friend has a Mac, your
cousin has a Steam Deck with no keyboard, and a stranger only wants to click a link. Each
of those machines can do different things, and the worst time to find that out is after
you've built for it.

Each platform a game can ship on is a **target**, and each target has a **profile**: plain
data that says what its hardware can do. Its display (the sizes it shows, its colors, how
small text may be), its frame rate, its inputs (which buttons, a pointer, a keyboard), its
budgets of time and memory, and the **platform backend** that runs a game there, the part of
the engine that talks to that machine's window, files and sound. A game that needs more than
a target has doesn't export there, and the tools say why before anyone builds for it.

The profiles are the engine's
[`targets/`](https://github.com/ibasho-corp/shuyi-engine/tree/main/targets) folder: `desktop`
(Windows, Linux and macOS), `web` and `steam-deck` on the macroquad backend, and `playdate`
for its own backend, with phones and the Switch planned.

On the macroquad backend, sound plays through the engine's own mixer and its output on each
system. The engine's old sound library, quad-snd, is still there until it leaves the engine: a
game goes back to it by turning `shuyi`'s default features off and naming the rest
(`default-features = false, features = ["std", "app", "system-languages", "grid", "dialogue",
"cinematic", "bots"]`), and `default-features = false` on `shuyi-app` where it names it. While
both are in the engine, a game's root `Cargo.toml` keeps the `[patch.crates-io]` line of
`quad-alsa-sys` that `shuyi new` wrote, which lets the two share a build.

**Exporting** means making the package a player downloads. The order to work in is: list your
targets, check against them, and export.

## The targets a game ships on

A game lists its targets in its project file, `shuyi.ron`, which is written in RON and read
by the tools. Each has the size of its frame in pixels, how it scales (`integer`, whole
multiples so pixels stay crisp, or `fit`, as big as the window allows) and the height of its
smallest text:

{{ snippet(file="project/shuyi.ron", anchor="targets", language="ron") }}

The same game shows on each target's display. Here is Hello, Grid's stage on the
desktop, 384 by 384 pixels in its colours, and on the Playdate, 400 by 240 in black and
white, each colour of the palette drawn in the pattern its one-bit map gives it
([chapter 2](@/learn/book/frame-and-skins.md#on-a-target-s-screen)):

<div class="figure-pair">

{{ shot(example="hello-grid", name="stage", alt="Hello, Grid's stage in colour on the desktop: grey walls, a dark floor, the goal in yellow in the top right, your piece in blue and the foe in red", caption="The desktop") }}

{{ shot(example="hello-grid", name="playdate", alt="The same stage on the Playdate's display, wider and shorter, in black and white: the walls in a dotted pattern, the floor black, the text white", caption="The Playdate") }}

</div>

## Where the game runs

A running game knows its target: `ctx.platform` (`shuyi::ui::PlatformFacts`) holds the
target's id and what its profile says a game may do there. A screen asks it, never a `cfg!`,
Rust's way of asking while compiling, which would make the game a different program on each
machine, with a screen you couldn't test:

- `can_quit()` is false where the player leaves through the system (the web's tab, a console's
  home button): a title offers no Quit there.
- `windowed` is false on a device that is always full screen: the engine's options screen
  leaves out its Fullscreen row.
- `keyboard`, `pointer` and `touch` say what the player has.
- `can_drop_files()` is true where the player can drop a file on the game's window (the desktop) or
  its page (the web): a screen says "drop a file here" only there.
- `graphics` is the target's graphics tier (`GraphicsTier`): `Full` unless its profile says
  `graphics: Reduced` (the Playdate) or `Minimal`. A skin draws a moving look (a tile that loops
  through frames, particles, an effect over the screen) where `graphics.plays(lowest)` for the
  lowest tier the look plays at, and the look's still below it. A debug build on the desktop
  shows another tier when `SHUYI_GRAPHICS` names one (`SHUYI_GRAPHICS=reduced`), to see a lesser
  target's stills without the device.

  A look's data names its tier and stills as a `Motion` (`shuyi::assets::target`):
  `motion: (lowest: Reduced, stills: { Minimal: (show: FirstFrame) })`. A skin draws what
  `motion.drawn(tier)` says, and a content test hands every moving look to `target::check`,
  which reports a tier with no still.

A dropped file reaches the game's system hook (`Start::on_system`, or `BasicGame::on_system`
on the short path) as
`SystemEvent::FilesDropped`, each file with its `name()`, never the folders it came from, and its
`bytes()`. That is how a player brings what the game can't ship: a level they made, a mod, their
own copy of a file. `DroppedFile::layer(files)` makes a bundle layer named `dropped` of them, each
at its name, for the game to lay over its own files. The engine refuses a drop of more than 16
files, or a file of more than 256 MB, and logs why. A dropped folder, or a file the player
can't read, is left out, and the files dropped with it still come; a name comes whole in any
language (`niño.txt`). A test drops a file with `Harness::drop_file`,
and the tools with the `drop` step (`--drop level.txt`, from the game's folder), on any target.

The facts are the screens'. A game's rules never read them, so the same commands play the same
game on every target. A test runs a screen as a target with `Harness::as_target`, before the
screen opens:

{{ snippet(file="src/screens.rs", anchor="as_target") }}

{% newcomer(to="rust", topic="looking up by name, `.unwrap()` and `!`") %}
`&profiles["web"].profile` looks up the `web` entry by its name, and lends its
`profile`. `.unwrap()` opens a `Result`, and stops the test on an error. `assert!(!x)` fails
unless `x` is false, as `!` means "not".
{% end %}

## Who the game is

Every target gets the same name, id and version, written once in `shuyi.ron`'s `app`:

{{ snippet(file="project/shuyi.ron", anchor="app", language="ron") }}

- `name` is the name players see, and `id` is **reverse-DNS**, a web address backwards: two or
  more parts between dots, of letters, digits and `-`, each starting with a letter. The player's
  saves are kept under the id (or under `storage`, when the part sets one), so it never changes
  after a release.
- `version` is **semver**, three numbers like `1.4.2` that say how big a change was; without it,
  the crate's version. `build`, a number that only grows, and `publisher` are for the targets
  that ask.
- `cargo shuyi app-info` writes the part into `code` as the game's `APP`, a
  `shuyi::platform::AppInfo` the binary reads; `--check` fails when the file is out of date.
- `icon` is the game's one picture: a square PNG, 512 pixels a side or more. The tools make every
  size a target asks from it, never at run time: `app-info` writes the window's icons, 16, 32 and
  64 pixels, into `window_icons`, and `APP` carries them (`window_icon`), so the window shows it.
  Each size is the mean of the pixels it covers, weighed by how opaque they are, so a transparent
  edge doesn't darken the color beside it, and the same picture gives the same files on every
  computer.
- `icon_sizes` draws window icons by hand, for pixel art that a mean turns to mud: `{ 16:
  "art/icon-16.png", 32: "art/icon-32.png" }`. Each file is a square PNG of its key's side, and
  `app-info` uses its pixels as they are. The sizes it doesn't name still come from `icon`, and so
  do the packages' icons.

## Checking them

```bash
cargo shuyi check --target all
```

checks, for each target the game lists, that:

- its frame at its scale fits the target's display, inside its safe area (the part of a display
  sure to be visible), and its smallest text is as tall as the target asks;
- every screen's required actions bind to distinct inputs the target has
  ([chapter 4](@/learn/book/actions.md)). A target with no keyboard (a Steam Deck) plays with the
  buttons of the keymap file's table named after it, `targets: { "steam-deck": { … } }`; when the
  actions don't fit, the screen changes, since the engine never folds actions onto fewer buttons.
  A game that [takes no controller](@/learn/book/actions.md#a-game-that-takes-no-controller) has
  no buttons to check, and fails on a target with no keyboard;
- on a one-bit target, every palette role has a pattern;
- the `app` part keeps its rules, its icon is a square PNG of 512 pixels or more, and the files
  `app-info` writes are up to date. An id under `com.example.` is a warning: two games with it share
  their saves.

Each problem names its target, the setting in `shuyi.ron` and the numbers. `--target <id>` checks
one.

## The web build

The web is the easiest way to hand someone your game: a link, and nothing to install. `cargo shuyi
web` builds the game's binary for the browser (`wasm32-unknown-unknown`, the name of that target to
Rust, which `cargo shuyi doctor` checks rustup has) and writes it with the page it runs in to a
folder. A game made with `shuyi new` has what it needs already. Its `rust-toolchain.toml` lists
that target, so rustup fetches it with the pinned Rust, and its `shuyi.ron` has a `web` part, which
says what to build and where:

{{ snippet(file="project/shuyi.ron", anchor="web", language="ron") }}

Its binary links with `--allow-undefined` on the web, so the page's own scripts (the player's
storage, controllers) are found when it loads. A link argument reaches a binary only from its own
**build script**, a small Rust program Cargo runs before compiling, and the new game has one,
`crates/game/build.rs`:

{{ snippet(file="build.rs", anchor="build") }}

{% newcomer(to="rust", topic="`std::env::var` and a build script's output") %}
`std::env::var(...)` reads an environment variable, which Cargo sets here to the
machine being built for. It gives back a `Result`, and `.as_deref()` lets it be compared with
`Ok("wasm32")` as plain text. `println!` prints a line, and a build script's lines starting
`cargo:` are instructions to Cargo.
{% end %}

Then:

```bash
cargo shuyi web --release
```

writes `dist/web/`: `index.html`, the game's `.wasm` (the compiled game, in the form a browser
runs), the engine's scripts, and `NOTICES.txt`, the licenses of every crate and file the build
carries, with the game's own texts that `shuyi.ron`'s `notices` names. `--release` builds it
optimized, as you would for players. Serve that folder over HTTP and open it in a browser; a page
opened from the disk can't load its `.wasm`. The engine's examples on this site are such folders.

The folder belongs to the build. Each build replaces everything in it, so a file from an older
build can't ship, and keep nothing of your own there: `web.dist` that holds your project or a
repository is refused. A server already running in the folder keeps serving the new build.

## Export

```bash
cargo shuyi export windows --release
```

makes the package players download. It runs the target's check first (`windows`, `linux` and
`macos` all check `desktop`) and builds nothing if the check finds an error. Then it builds the
game for the target and writes into `dist/export/<target>/`:

- `playdate`: a `.pdx` and its zip, for sideloading (installing by hand, with no store): the game's
  library built without `std`, Rust's standard library, its pack baked one-bit, its sounds and music
  baked to ADPCM from what its tools' `GameTools::audio` names. A game adds a `playdate` feature and
  says how it starts with `shuyi_playdate::main!`, where `report = RunReport::new()` makes every run
  say in the console how its start went and how fast it runs ([the Playdate's
  page](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/targets/playdate.md#the-run-report));

- `windows`: a zip of the `.exe`;
- `linux`: a `tar.gz` that runs on any Linux with glibc 2.31 or newer and ALSA's library
  (`libasound.so.2`, on every desktop Linux and SteamOS; a bare container or server may lack it).
  Players start `<bin>`, a launcher that runs the program `<bin>.bin` beside it, or, where a library
  it needs is missing, names the library and the package to install, in a dialog too;
- `macos`: a folder with one `.app` for Macs with Apple silicon (the M1 and later) on macOS 14.2 or
  newer, signed ad hoc; Intel Macs aren't supported;
- `web`: the web build's folder and a zip of it, `index.html` at its root, as itch.io takes it. A
  file in it that the build didn't make is refused by its path.

Each desktop package builds on its own system: Windows on Windows, Linux on Linux, macOS on a Mac
(CI has all three). Every package carries `NOTICES.txt`. The Windows and macOS ones also carry
`HOW-TO-OPEN.txt`: they aren't signed by a developer, so a player opens them once by hand.

Each desktop package also says who the game is, from `shuyi.ron`'s `app` part: its name, id,
version, build, publisher and icon. The `.exe` shows the icon, and its Properties show the name, the
version and the publisher. The `.app` is named after the game and holds its id, versions and icon.
The Linux package holds a desktop entry and the icon at each size a desktop asks for, which a player
copies into `~/.local/share`. Every size comes from your one icon, or from a picture `icon_sizes`
draws for it. Without an `app` part the packages carry none of this, and the export says so.

With `--release`, the build carries nothing of the machine it was made on: its paths are renamed,
and a program that still holds one is refused. Nor does it carry what only you need: the program
has no symbol table (the names of its functions), and a build without debug tools leaves out its
log's info and debug lines. On Windows and Linux, `<package>.debug` beside the package keeps the
symbols and line tables for reading crash reports, and is never shipped. A release `web` export needs
Binaryen's `wasm-opt`, which makes the `.wasm` smaller; without it the export says how to install it,
unless the `export` part says `wasm_opt: optional`.
`export-report.json` beside it gives the version, the sizes, the check's warnings and the signing,
and `--run` runs the package.

A release build of the desktop or the web also ships the game's files as one *pack* beside the
program, `<package>.pack`: every file of `files/`, its text read and stored in a binary form, so the
game loads faster and its program holds none of your files as text. The export bakes it with the
game's tools (`cargo shuyi bake`), checks that every asset in it reads the same as from its file, and
builds the program with the `packed` feature a new game has, which reads the pack in place of the files
it would embed. In a `.app` the pack is in `Contents/Resources`. On the web the page fetches the pack
and the game's `.wasm` together, starts the game once the pack's index has arrived, and streams the
rest to it in the order the bake laid it, so name the folders your first frame reads with
`Bake::first` and let your load wait for them ([the pack](@/learn/book/assets-and-formats.md#the-pack)). Any web
host serves it, even `python -m http.server`. On the default sound, it plays sound from an HTTPS page
or one on `localhost` or a loopback address (`127.0.0.1`) only: the engine's sound in a browser needs
what browsers give those pages alone, so a page opened over plain HTTP from another machine runs
silent, and its log says why. `cargo run` and `cargo shuyi run` still embed the files,
so you never need a pack to play. A player who copies the program without its pack sees why the game can't start. On
desktop the program opens its pack by its index, so it starts without checking every file first: a
file of the pack damaged after the export reads as missing when the game first asks for it, and the
game's load says which.

A game whose build needs a feature, or whose soundtrack ships as loose files, says so in the `export`
part of `shuyi.ron`:

```ron
export: (
    features: ["licensed-art"],
    beside: [(path: "music"), (path: "voice", optional: true)],
),
```

Each desktop and web build turns the features on, and each package holds those files and folders
under their own names (`name` gives another). In a `.app`, a folder goes in `Contents/Resources`,
where the engine's music and voices look for it, and a file goes beside the `.app`. A path that isn't
there refuses the export, unless it is `optional`. `--without <feature>` leaves a feature off one
build, and `--with <feature>` turns on one more that the package has, for a measuring build say. A
debug feature is never turned on: `link`, `debug-tools`, `capture` or the sound probe in the list
refuses the export, naming it.

Naming one isn't the only way to turn it on. The debug build's live link (`link`, which `cargo
shuyi attach` talks to), the debug tools (`debug-tools`: the debug menu, `SHUYI_PERF` traces and
session recording), the capture mode and the sound probe can each be turned on by a `default =
["debug-tools"]`, a `devtools = ["link"]` the export lists, or a dependency that asks for
`shuyi-ui/debug-tools` or `shuyi-app/capture` under any name. So before it prepares or builds
anything, the export asks Cargo what each of its builds turns on, for that build's target and with
its own features, and refuses one that has a debug feature on, the game's own or the engine's
(`shuyi-app/link`, `shuyi-platform/link`, `shuyi-ui/debug-tools`, `shuyi-app/capture`,
`shuyi-platform/capture` and `shuyi-app`'s probe), naming each feature and the packages it was
reached through. A dev-dependency doesn't count, nor a dependency only for another target, since
neither is in the program shipped. `--without devtools` passes only when nothing else turns the
feature on: take it out of `default` or the dependency's `features` instead. When Cargo can't
answer, the export stops with its error rather than guess.

A game split into packages gives a target its own package and features in `targets`, each replacing
the part's for that target. The Playdate builds the `game` part's package and takes nothing else of
the `export` part, so a game whose Playdate library is a package of its own names it there:

```ron
export: (
    package: "jumper-app",
    targets: {
        "playdate": (package: "jumper-playdate", features: ["demo"]),
    },
),
```

## What a package gives away

A menu that hides a level doesn't hide its file: a player can open a package and read what is in it.
So every export reads its final package back, after every copy its target makes, and writes down what
is there in `exposure-report.json` beside it: each file with its kind, its source, its size and its
SHA-256 (a kind of hash, a fingerprint of the file), each file of each pack, whether the file is a pack
or a program embeds one, the debug file, the features and what it was built from. The same input gives
the same report.

To hold a package to a list, add a `disclosure` part to `shuyi.ron`:

```ron
disclosure: (
    // Files of the game beside what the exporter writes.
    allowed_files: ["music/title.ogg"],
    // Files a pack may hold.
    allowed_pack_entries: ["maps/first.ron", "palette.ron"],
    // Paths nothing may hold, as a file, in a pack or as a program's text.
    forbidden_paths: ["maps/final-boss.ron"],
    // Texts nothing may hold: put one in each file of what isn't out yet.
    canaries: ["ACT-THREE-CANARY"],
),
```

A path matches whole, with no pattern, and the part is the same for every target: list each target's
names together. What the exporter writes itself (the program, `NOTICES.txt`, the web page) needs no
line. A file or a pack's file the part doesn't name, a forbidden path, a canary, or a file beside the
package that this export didn't make refuses the export with `SH3012`. It names each file and where it
came from, and leaves the report and no package, and for the web an empty `web.dist`. The report and the
error name a canary by its place in the list and never by its text, so they can be shared.

This finds what is written plainly: in a file, in what a pack unpacks to, or as UTF-8 or UTF-16 in a
program. It can't find what your code compresses itself, or say that a rule isn't in the machine code.
What a game must not give away, leave out of the build.

Shipping it packed or hidden doesn't change that. Whatever the game decodes, draws, plays or simulates
on the player's machine can be taken from that machine as it runs, by tools anyone can download, and
no setting of the engine changes that
([the research](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2917-reverse-engineering-angles-not-yet-covered.md#5-runtime-extraction-on-desktop-defeats-any-at-rest-protection)).

## A public demo

A demo that hides the rest of the game behind a menu still ships the rest of the game. A web demo is
a published copy of every file and rule it was built with: anyone can open it, and every file is a
download its page already makes
([the research](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2917-reverse-engineering-angles-not-yet-covered.md#4-the-web-build-is-the-cheapest-extraction-surface)).
So a demo is built from
less, as an *edition* of the game: `shuyi.ron`'s `editions` name each one, and `export --edition <name>`
builds it, on any target.

```ron
editions: {
    "public-demo": (
        default_features: false,
        never_features: ["full"],
        content: "crates/game/files-demo",
        disclosure: (canaries: ["CHAPTER-TWO-IS-NOT-OUT"]),
    ),
    "full": (default_features: true, content: "crates/game/files"),
},
```

An edition says, before anything is compiled:

- `content`: the folder of files its program embeds. The export hands it to the build as
  `SHUYI_CONTENT`, and a new game's `build.rs` points `shuyi::files!` at it, so the demo's program holds
  only that folder. Without it, the build embeds `files/`, as `cargo run` does. A release build's pack
  is baked from that folder too.
- `default_features`, always written: whether the build keeps the package's `default` features. The full
  game's code can sit behind a feature that is on by default, so `cargo run` plays all of it; the demo
  says `false`, and that code isn't compiled in.
- `never_features`: features its build must never have on. Cargo turns a feature on through a default,
  another feature or a dependency, so each build is resolved before it is compiled, and one that turns
  on `full` anyway is refused with `SH1002`, naming how it got there.
- `features`, `package` and `bin`: what it turns on and builds, in place of the `export` part's.
- `beside` and `disclosure`: the files it ships beside the program and what its packages may hold, in
  place of the project's.

The package goes in `dist/export/<edition>/<target>/`, named
`<program>-<version>-<edition>-<target>`, and both reports name the edition; `exposure-report.json`
gives its package, features and content root too. Put a canary in each file of what isn't out yet, and
give the demo a `disclosure` part that lists them: if the demo is ever built from the wrong folder, the
export finds one and is refused.

On the Playdate the edition's `content` folder is what its pack is baked from: the game's tool program
is built again with the folder as `SHUYI_CONTENT` and bakes it, so the `.pdx` holds the demo's files and
no others (`cargo shuyi bake --target playdate --content <folder>` shows you that pack). The same
program bakes its sounds and music, so they are the folder's too; music your tools read from the
project's own `music/` folder is in every edition. A Playdate edition keeps no default features.

## Size and speed

A target's budgets are the most frame time, heap (the memory a program asks for as it runs) and start-up
it allows. `cargo shuyi run --perf` measures each frame headless, and the engine's perf traces say where
a frame's time and memory go; the `shuyi-perf` skill
([chapter 10](@/learn/book/tools-for-agents.md#the-skills)) walks through them.

A frame's time changes from one run to the next, so it can't be a test. `cargo shuyi bench` measures
what doesn't: it plays your benchmark scenarios, files named `<name>.bench.ron` with the start, the
steps and the frames to measure, and counts each frame's instructions (with Valgrind, on Linux), the
heap's peak and the package's size. It compares each with the budgets of every target your `shuyi.ron`
lists, and fails naming the scenario, the frame and the target when one is over:

```ron
(
    format_version: 1,
    about: "the stage's map, idle",
    start: [(flag: "--stage")],
    frames: 60,
)
```

Write one for each of your game's heaviest moments: its biggest battle, its fullest menu, its longest
dialogue.

A leak shows only over hours: a cache that grows with each map, a sound never stopped. A long scenario,
a file named `<name>.long.ron`, plays its script many times, and `cargo shuyi bench --long` checks that
the memory your game holds and the sounds it keeps playing stay flat from the first quarter of the run to
the last, naming what grew. With `--twice` it plays the run again in a second process and checks that
every sampled frame came out the same:

```ron
(
    format_version: 1,
    about: "the whole loop: title, play, back",
    script: (steps: [keys("Enter"), wait(1.0), keys("Escape"), wait(0.3)]),
    repeat: 2000,
    warm_up: 20000,
    sample_every: 5000,
)
```

Make its script a loop that ends where it began, through as much of the game as you can.

On the web, the package's size is what a player waits for before the game starts: the page and the
program, not the `web.music` and `web.voice` folders, which the game fetches when it first plays a track
or a line. The table shows the whole zip beside it, the size of your upload.

A slow device loads slowly too. The Playdate reads a game's data hundreds of times slower than your
computer, and its system ends a game whose frame runs for 10 seconds. A game whose load could take that
long there starts with `Start::in_steps` instead of `Start::new`. You give it a function that takes the
`Setup` and gives back a step, which the engine calls again and again. Each call does one small part (a
file, a check) and gives `Progress::More`, until the last gives `Progress::done` with the game. On a PC or
the web every step runs in one frame. On the Playdate a second's worth runs each frame, the loading card
on the screen, and the [run report](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/targets/playdate.md#the-run-report)
says how long each frame took.

A step can also say how far the load is: `Progress::Of { done, of }` means `done` of `of` units are done,
where a unit is whatever your load counts, such as a file read. The card then shows a bar under its line
or picture, in its ink, that long, and keeps it until a step gives another count; `Progress::More` is a
unit with no count. Count work, never time: a slow device takes longer over the same files and shows the
same bar. `of` may grow as the load finds more to read. Hello, Grid counts its seven files this way
(`examples/hello-grid/src/loading.rs`).

A step that needs something the platform hasn't given yet, such as a file the web page is still
fetching, gives `Progress::Wait`. The engine runs no more steps in that frame, shows the card, and calls
the same step again in the next frame. Without it a step on the web, where every step runs in one frame,
would wait forever. A run recorded while its load waited plays back in a test, where nothing waits: the
record counts the frames the load waited in as one.

## On GitHub

When you want your game on GitHub, with its CI running the gates on every change,
the tools set it up with [`gh`](https://cli.github.com), GitHub's own command-line
tool, signed in to your account (`gh auth login`):

```bash
cargo shuyi repos --dry-run
cargo shuyi repos
```

The first says what it would make and changes nothing. The second makes it: a
repository on your account named from the game (Moon Garden's is `moon-garden`),
public unless you say `--visibility private`, since GitHub's CI is free for a public
one, and it pushes the game there. A game with private files also gets their
private repository, with a README and a folder for each kind of file, the game
pinned to it, and the read-only key and secret its CI reads them with. Anyone you
give write access to the game's repository can read the private one too, since a
workflow they push runs with that key. It creates these on your account, so a coding agent should ask you before running it. Run it
again if a step fails: it makes only what isn't there. `shuyi doctor` lists `gh`
and `ssh-keygen` as optional, since only this command needs them.

It also sets git's hooks to the game's `scripts/git-hooks`, which [Fast
compiles](@/learn/book/fast-compiles.md#many-worktrees) says more of.

`shuyi new` asks the same when you make the game, and runs it for you: whether to
put the game on GitHub, whether its repository is public, and which kinds of files
(writing, sprites, sounds, music, data, or folders you name) go in a second, private
repository, `<you>/moon-garden-assets`. Each answer has its flag (`--github`,
`--no-github`, `--visibility`, `--private sprites,music` or `--private none`,
`--private-folder files/levels`), and `--no-github` asks none of these. If a step fails, the
game is still written: fix what it says, and run `cargo shuyi repos` in its folder.

{% newcomer(to="programming", topic="a repository") %}
A **repository** is a project's folder with the history of every change, kept by
git. On GitHub, others can read it, and its CI runs on each change you push.
{% end %}


A game whose writing, art or sounds must not be copied from its public code (a
story not out yet, art you bought) keeps them in a second, private repository.
`--set private-files=yes --private-url https://github.com/<you>/<repo>.git` adds
that part: `cargo shuyi private-assets` checks the private files out into
`private/files/`, and the build lays them over the game's own files, a private
file in place of the public one at its path. Without access, the game still builds
and runs on its public files. The game's `AGENTS.md` says the rest, and its
`shuyi-private-files` skill the steps of a change to them: a pull request in the
private repository first, then one in the game's moving the commit it builds with.
`cargo shuyi check-leaks`, which the game's CI runs, fails on a public file that
quotes a line of the private scripts or a row of the private maps, naming the
places but never the text, and on a CI job with the private files that caches its
build or uploads it.

## Releasing

Your machine builds the packages its own system can. The others come from CI: a game made with
`shuyi new` has `.github/workflows/release.yml`, and pushing a tag `vX.Y.Z` releases it. CI runs the
gates, builds each package on its own system, and makes a GitHub Release of the tag with every
package and `SHA256SUMS`.

It publishes nowhere until you say where. The release is a **draft**: only people who can change
the game see it, and you press Publish when you want it public, or download its files for a store.
To publish every release on GitHub as a free download, set the repository variable
`PUBLISH_ON_GITHUB` to `true`. The debug files go in a draft of their own, `v0.1.0-debug`, which
nothing publishes: `gh release download v0.1.0-debug` fetches them when a player's crash report
comes in (*When a player's game crashes*, below). A game whose writing and art are kept private
hands its packages between CI's jobs sealed, so nobody else can download them from the run.

What it builds is the game's own target list, `shuyi.ron`'s `targets`. Ask before you tag:

```bash
cargo shuyi export --plan --tag v0.1.0
```

It lists each package and where CI builds it, and fails unless the tag is `v` and the game's
version (`app.version`, else the workspace's in `Cargo.toml`). A target with no exporter yet is
checked but not packaged. The Playdate is checked only: its SDK can't be downloaded in CI, so you
export it on a machine that has it. To release:

1. set the version, run `cargo shuyi app-info`, and commit;
2. `git tag -a v0.1.0 -m "What changed"`, the message being the release's notes;
3. `git push origin v0.1.0`.

A version with a pre-release part (`1.2.0-beta.1`) is a prerelease. Run the Release workflow from
the repository's Actions tab for a dry run: the packages are built, and nothing is published.

To push each release to itch.io, set the repository variable `ITCH_GAME` to `user/game` and the
secret `BUTLER_API_KEY` to a key of your account. Each package goes to its channel (`windows`,
`linux`, `macos`, `web`); on the game's itch.io page, set the `web` file to be played in the browser
once. A prerelease isn't pushed.

The macOS app is signed ad hoc, with no Developer ID, so macOS stops it the first time: the player
opens it from System Settings, Privacy & Security, as its `HOW-TO-OPEN.txt` says. On a public
repository each file is attested, and `gh attestation verify <file> --repo <owner>/<repo>` says
your repository's release built it.

To let a few people play before the game is public, the stores' own tools are a controlled preview at
no cost: a Steam Playtest with limited signup, or release override keys and a password-protected beta
branch, or an itch.io page set to Restricted with download keys. What they don't give: an NDA, a key
you can take back from one person alone, or a way to tell who leaked a copy
([the research](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2917-reverse-engineering-angles-not-yet-covered.md#8-what-steam-and-itchio-already-give-for-free)).
For the last, [*Closed builds*](#closed-builds) below marks each person's copy: a deterrent, not
proof.

## Before the reveal

The day you first show the game in public, its idea can be copied from the footage alone: a
clone needs no build of yours. Nothing stops that. Once a build is out, agents now port whole games from shipped
programs as a matter of routine, so assume someone can rebuild yours from its files
([the research](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2917-reverse-engineering-angles-not-yet-covered.md#6-attacker-capability-has-moved-whole-game-ports-are-routine)).
Tools that add noise to pictures to spoil an AI's copy of a style are unproven on small sprites with
few colors, so don't count on them for pixel art
([the research](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2917-reverse-engineering-angles-not-yet-covered.md#10-art-style-cloning-and-asset-side-protection)).
What helps later is evidence: which pictures
and clips are yours, which build made them, which store page is the real one, and when each
existed. The **reveal kit** keeps that, made before the first trailer or screenshot goes out.

List the approved captures and the store page in a `reveal` part of `shuyi.ron`:

```ron
reveal: (
    store_url: "https://store.steampowered.com/app/123/Moon_Garden/",
    keywords: ["moon", "garden"],
    captures: [
        (file: "preview.png", what: "the walk to the well",
         encodes: ["shots/preview-steam.webp"]),
    ],
),
```

A capture is the file as you made it (with `frame-png`, or recorded), and `encodes` are the
same capture as a platform re-encoded it. A store page with no demo needs nothing more; a
release's `SHA256SUMS` (`sums`) and any dated receipt (`receipts`) go in too when there are some.
Then:

```bash
cargo shuyi reveal prepare
cargo shuyi reveal verify dist/reveal
```

`prepare` copies each file whole into `dist/reveal` and writes `reveal.ron`, which names the
SHA-256 of every file: a fingerprint that changes if one byte changes. The fingerprint of
`reveal.ron` itself is the kit's **digest**, in `reveal.ron.sha256`. `verify` checks a copy of the
folder anywhere, with no project: a changed frame, a changed line of `reveal.ron`, or a file added,
and it fails, naming the file.

The kit's own date is your computer's clock, which anyone can set. So publish the digest where
someone else records the date: a commit or a tag pushed to your repository, or a release's notes.
`verify --digest <digest>` then checks a copy against the one you published.

`CHECKLIST.md` in the kit lists what to do before the footage goes out: check the store page shows
the approved captures, publish the digest, and consider registering the copyright of the art, music
and text. In the US, registering before an infringement, or within three months of first
publication, is what makes statutory damages possible (17 U.S.C. 412); the fee is about US$65.
Whether to register is your decision: the kit only reminds, and none of this is legal advice.

To show later something you haven't shown yet, a design note or a level, `cargo shuyi reveal
commit <file>` keeps a **salted commitment**: a fingerprint of the file mixed with a random salt,
which the next kit records. Anyone can see the fingerprint and learn nothing from it; later, the
file and its salt open it (`cargo shuyi reveal open <file>`), and a file changed by one byte
doesn't. Keep the salts file private and backed up, out of any public repository: without it,
nothing opens.

## Closed builds

**What this can't do, first.** A mark in a copy is circumstantial evidence, never proof. It says
which copy leaked, not who leaked it: a copy can be stolen, or passed on. Two recipients who
compare their copies find every mark and can remove them all, and changing a copy removes some of
them. It deters a casual leak. It doesn't stop a determined one
([the research](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2917-reverse-engineering-angles-not-yet-covered.md#7-fingerprinting-the-build-artifact-to-trace-a-leak)).

A press, playtest or publisher build is a **closed build**: a copy you give one person before the
public has the game. Make each recipient's copy from your release build, which needs the reveal
kit (`dist/reveal`, above) and an SSH key of yours kept outside the repository:

```bash
cargo shuyi export windows --release --recipient press-jane --label "Jane, Example Magazine" --signing-key ~/.ssh/id_ed25519
```

The export makes the ordinary package first, the same one a release publishes. Then it copies it
into `dist/recipients/press-jane/windows/` and writes the recipient's *code* (8 characters, such
as `7K2Q9MXA`) into three places, each holding the whole code:

- the program, which reserves a field for it: `shuyi::app::recipient()` gives the code in a copy
  and `None` in the public build, for a faint line your game may draw in a corner;
- the pack beside the program, in the order of its files and the bytes between them;
- the lowest bits of one picture, which `shuyi.ron`'s `export` part names, never the player's text.
  Each of its colors changes by at most 3 in 255, and it keeps exactly as many colors:

```ron
export: (
    overlay_picture: "tiles.png",
),
```

The picture needs at least seven colors. The copy goes through the same disclosure check as the
public package. Then `dist/recipients.ron`, beside the kit, gets a line: who, under what label,
when, the code, and the fingerprints of the public package and of the copy. It is signed with your
key, in `recipients.ron.sig`. The game is the same in every copy: the same rules, the same play,
the same files but for that picture's lowest bits.

When a copy turns up somewhere, ask what it holds:

```bash
cargo shuyi export --detect-recipient leaked/game-0.1.0-windows.zip
```

It reads a package, a folder, a program, a pack or a picture. It says which marks it found, the
code each holds, and whom your ledger gave that code, and whether the ledger's signature still
holds. On the public build it says "no mark found". Its answer calls a match circumstantial evidence
every time.

What each change to a copy leaves, measured on Hello, Grid:

| What was done to the copy | The program | The pack | The picture |
| ------------------------- | ----------- | -------- | ----------- |
| nothing | names them | names them | names them |
| the program's field overwritten or cut out | no mark | names them | names them |
| the pack repacked | names them | no mark | names them |
| the picture saved again at a lower quality | names them | no mark | no mark |
| the picture cropped, every color kept | | | names them |
| the picture cropped to half its tiles | | | no mark |

Saving the picture again inside the pack means repacking it, which removes the pack's mark too.
Two copies compared differ in 10 bytes of the program, the order of the pack's files, and one
picture's lowest bits: every mark. Give each recipient a Steam key of their own as well. It names
the account that played, which no mark in a file can.

## When a player's game crashes

If the game panics, the engine writes a crash report beside its saves: `crash-<when>.ron` in its
data folder on a computer, and in the browser's storage on the web. It holds the panic's message and
place, the versions, the frame, the screen on top and the log's last lines, never the player's
settings or saves, and it stays on the player's machine. The player sends it to you; the game's
version in it is `shuyi.ron`'s `app.version`. On Windows and Linux its `frames` are the stack as
offsets into the program, which that version's debug file turns into functions, files and lines:
`cargo shuyi crash crash-<when>.ron --symbols <package>.debug`, with the debug file kept for that
release ([crash-reports.md](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/crash-reports.md#reading-the-frames)).

Beside the reports, in the `logs` folder, the game keeps its log: `latest.log` of the last run
and `previous-1.log` to `previous-3.log` of the three before, a line each for its warnings, its errors
and a panic's message. A Windows release build has no console, so this is where they go: ask a player
for the folder along with the report. Chasing a bug yourself, set `SHUYI_LOG` before you start the game
for more detail: `SHUYI_LOG=debug` keeps every line of the engine's, and
`SHUYI_LOG=warn,audio=debug,gilrs=info` the audio's and the controller library's, and they go to
the terminal too ([the filter](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/platform-backends.md#logs)).
A log names files, and a file's path may name the player's
account, so a game asks before it sends one anywhere ([the
logs](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/platform-backends.md#logs)).

At the next start the game's load hears of it once, in `Setup::last_crash`: whether the player sees
anything, and in what words, is up to the game. A panic the game survived, like a sound library's on a
machine with no sound card, keeps its report but isn't offered as a crash. A game that gives `Start::crash_record` a function
writing its record of play (the record its `replay` reads) gets that in the report too, on a computer,
so a crash can be replayed to the panic; a game on the short path gives it to `BasicGame::crash_record`.
A release build adds the record only if the game asks, with `CrashReports::with_record_in_release` or
`BasicGame::crash_record_in_release`: a record anyone can make a shipped game write is a picture of its
state for anyone who wants one.
A game made with `shuyi new --template grid` already does: its report holds the open stage's record,
the command its rules were applying included. To try it, run a debug build of the game with
`SHUYI_PANIC_AT_FRAME=3`: it panics at its third frame on purpose and exits with code 101.

## When it goes wrong

The point of `check --target` is that these show up before you build anything. These are its
real answers.

**A frame too big for the display.** A game of 384 × 384 pixels, listed for the Playdate, whose
display is 400 × 240. The answer names the target, the setting and the numbers:

```text
check --target playdate: 2 error(s), 1 warning(s) (targets/playdate.ron)
  error: playdate: targets."playdate".frame: frame 384 × 384 at scale 1 is larger than the display 400 × 240
  error: playdate: keymap targets."playdate": the keymap file has no buttons for playdate, which has no keyboard: give it a table in `targets` ("playdate")
```

The second error there is the other common one: a target with no keyboard needs its own table of
buttons in the keymap file.

**A game that takes no controller, on a target with no keyboard.** The game said
`no_controller`, and `shuyi.ron` lists the Playdate:

```text
check --target playdate: 1 error(s), 0 warning(s) (targets/playdate.ron)
  error: playdate: targets."playdate": the game takes no controller, and playdate has no keyboard: nothing there plays it
check: error[SH3027]: The game takes no controller, and the target has no keyboard
  help: take the target out of shuyi.ron's `targets`, or let the game take a controller (drop its `no_controller`) and give the target a table of buttons in the keymap file
  see: shuyi explain SH3027
```

**A target the game doesn't list.**

```text
check: error[SH3003]: shuyi.ron's `targets` has no "gameboy" (it lists desktop, web): a game lists the targets it ships on
  help: name a target the message lists, or fix the target profiles' files
  see: shuyi explain SH3003
```

**The placeholder id.** It's a warning, so nothing stops you, but fix it before you hand out a build:

```text
  warning: desktop: app.id: "com.example.box-pusher" is a placeholder: two games with this id share their saves on one computer and on one web origin; set your own before you hand out a build, and before the first release, since the save folder follows it
```

**Passing isn't everything.** A check also says what it didn't look at, under `limits`. Read those
lines: a display that takes any size, for instance, says its frame fits whatever you gave it.

```text
limits:
  - desktop's display takes any size: its frame fits, and its text is checked at scale 1
```

**A web page that stays blank.** If you opened `index.html` by double-clicking it, that's the rule
above: the page must be served over HTTP. If `cargo shuyi web` itself fails to build, run `cargo shuyi
doctor`, which checks that rustup has the `wasm32-unknown-unknown` target.

## Check yourself

{% check() %}
A title screen should offer no Quit on the web, where the player leaves by closing the tab. How does it decide?

- [x] It asks `ctx.platform.can_quit()`. — The running game knows its target through `ctx.platform`, and a test can run the screen as the web with `Harness::as_target` ([where the game runs](#where-the-game-runs)).
- [ ] It asks `cfg!(target_arch = "wasm32")`. — That asks while compiling, which makes the game a different program on each machine, with a screen you couldn't test ([where the game runs](#where-the-game-runs)).
- [ ] The rules read the platform and leave the command out. — A game's rules never read the platform's facts, so the same commands play the same game on every target ([where the game runs](#where-the-game-runs)).
{% end %}

{% check() %}
You ran `cargo shuyi web --release` and double-clicked `dist/web/index.html`. The page stays blank. Why?

- [ ] The release build has no symbol table, so the browser can't start it. — Leaving out the symbols makes a smaller program, and it still runs ([export](#export)).
- [x] A page opened from the disk can't load its `.wasm`: the folder has to be served over HTTP. — Serve that folder and open it in a browser ([the web build](#the-web-build), and [when it goes wrong](#when-it-goes-wrong)).
- [ ] The files from an older build were left in the folder. — Each build replaces everything in the folder, so an old file can't stay there ([the web build](#the-web-build)).
{% end %}

{% check() %}
A public web demo must not hold chapter two. What keeps it out?

- [ ] A menu in the demo that hides chapter two. — A menu that hides a level doesn't hide its file: anyone can open a package and read what is in it ([what a package gives away](#what-a-package-gives-away)).
- [ ] A `disclosure` part, which removes the files it forbids from the package. — `disclosure` removes nothing: a forbidden path or a canary refuses the whole export with `SH3012` ([what a package gives away](#what-a-package-gives-away)).
- [x] An edition with its own `content` folder and a `never_features` list, built with `export --edition`. — The demo is built from less, so the rest of the game's files and code are never compiled in ([a public demo](#a-public-demo)).
{% end %}

{% check() %}
You prepared a reveal kit on 2026-11-13. What shows a stranger it existed on that day?

- [ ] The `prepared` date in `reveal.ron`. — That is your computer's clock, which anyone can set ([before the reveal](#before-the-reveal)).
- [x] The kit's digest in a commit you pushed that day, and `reveal verify --digest` passing on the kit. — Someone else recorded the date of the digest, and the digest names every byte of the kit ([before the reveal](#before-the-reveal)).
- [ ] `reveal verify` passing on the kit. — That shows the folder agrees with itself; a folder made later agrees with itself too ([before the reveal](#before-the-reveal)).
{% end %}
