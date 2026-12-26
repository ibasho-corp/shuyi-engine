# Reloading a game's code: a rebuild that replays to the same moment, hot patching, a reloaded library, or scripts

Research for ticket 2905, measured **2026-11-29 and 30**. The choice it
leads to is [ADR-0177](../adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md).
This page holds the numbers.

**The question:** a developer changes a rule or a screen in the game's
Rust and wants to see the change in the running game, at the moment they
were at, not from the title. Bevy's homepage promises hot reload. Bevy
reloads assets (Shuyi does too, ADR-0071) and has experimental code hot
patching through Dioxus's `subsecond`. Shuyi has something most engines
don't: the whole game is deterministic (ADR-0002) and a debug build
records every input that reaches it at the platform boundary (ADR-0072,
ADR-0074). So a rebuild can start the new program and replay the
session's inputs to the same frame.

**In short:**

| Way | What the developer does | From a save to the change | What breaks it | Where it works | Our code |
| --- | ----------------------- | ------------------------- | -------------- | -------------- | -------- |
| 1. Rebuild and replay | `shuyi run --watch-code`, and saves | the rebuild (about 4 s) and the start (0.3–1 s), then the replay: 0.7 s a minute of play in `dev` | a long session (its replay grows with it); a change that plays differently only plays on from where it first did | every target that builds: Windows GNU, Linux, macOS, the web with the record kept across the page's reload | 2357's replay and hand-over, a watcher, a play-on mode of the replay |
| 2. Hot patching (`subsecond`) | `dx serve --hot-patch`, and saves | 0.4–0.9 s on Linux | **doesn't link on Windows GNU**; a changed struct's layout; the tip crate only; no web build of ours | Linux, macOS, Windows MSVC, the web through `dx` and `wasm-bindgen` | a `subsecond::call` in the loop, `dioxus-devtools` (94 crates in a small program) behind a feature, `dx` installed |
| 3. A library of the rules reloaded | builds the rules' crate on each save; the game reloads it | 1.3–2.0 s on Windows GNU, 1.0–1.2 s on Linux | everything a screen, a module or a rule keeps as a trait object; a changed layout; statics twice | the desktops; no web, no Playdate | every game's rules behind free functions of a fixed shape, which no game has |
| 4. Scripts (2145) | edits a `.rhai` file under `run --watch` | the next scan of the folder, then a compile of milliseconds | a rule the game didn't write as a script; Rust | everywhere the script runtime runs | 2145's `ScriptFile`, `RhaiFormat` and `HotScript` |

**The choice** (ADR-0177): way 1 is the engine's code reload, on every
target, built on 2357's replay. Way 4 covers rules written as scripts,
and 2145 builds it. Ways 2 and 3 are not adopted: way 2 doesn't link on
Nick's machine, and neither keeps the game deterministic.

## Method

- **The machine:** Nick's (Windows 11, Intel Core Ultra 9 275HX, 24
  cores), Rust 1.100.0 (`x86_64-pc-windows-gnu`, linking with MSYS2's
  `gcc`), the engine at `be801065`. Linux is Ubuntu 24.04 in WSL 2 on the
  same machine, with the same Rust and gcc 13 unpacked into the user's
  folder (no root).
- **Load:** other sessions shared the machine (112 `cargo` processes, the
  CPU at 85 %, measured on 2026-11-30 during the rebuilds). The rebuilds
  swung from 3.7 s to 51 s under it. The rebuild's figure is therefore the
  one `cargo xtask compile-times` measured at a quieter moment, and every
  other figure gives its range.
- **The template's game:** the `grid` game `cargo xtask compile-times`
  makes with `shuyi new` (the engine by path, the template's own setup
  from 2009: no debug info in `dev`, dependencies at `opt-level = 2`, no
  `dynamic` feature, MSYS2's `gcc` on Windows GNU and rustup's `rust-lld`
  on Linux, ADR-0049).
- **A 10-minute session:** recorded with `Harness::start_recording` from
  the game's real start, a key a second (`Right Down Left Up Enter`, then
  `wait(1.0)`), 600 times. Hello, Grid's: from the title to its stage,
  then `Up Right Enter Down Left Backspace`, 600 times.
- **Hot patching and the reloaded library** were tried on small programs
  of their own, outside the repository. A real game's code lives in
  trait objects (below), which neither tool handles, so the toolchain
  was the question to settle first.

## 1. Rebuild and replay

### What a record costs

| | Hello, Grid (engine at `opt-level = 0`, the engine's own repository) | The template's game (engine at `opt-level = 2`) |
| --- | --- | --- |
| Frames in 10 minutes | 37,826 | 37,802 |
| Its text | 513,656 bytes | about the same |
| Read back (`SessionRecord::from_ron`) | 15–19 ms | 16–27 ms |
| Replayed in `dev` (`Harness::from_session`, `play_all`) | 13.3 s | 6.76–7.04 s |
| Replayed in `dev`, the game's crates at `opt-level = 1` | | 1.93–2.17 s |
| Replayed in `release` | 0.99 s | 0.69–1.38 s |

So a minute of play replays in about 0.7 s in the template's `dev`
build: about 90 times faster than it was played. The game's own crates
are at `opt-level = 0` there, and most of the replay is theirs: at
`opt-level = 1` it is 3.5 times faster.

### From a save to the same frame

On the template's game, with the 10-minute record:

| Step | Time |
| ---- | ---- |
| The rebuild after a one-line change (`compile-times`: the median of 4.01, 2.37 and 5.10 s) | 4.0 s |
| A change in the rules' crate, under the load: the window's program | 3.7–8.1 s |
| The same, the tool program (it links the engine's tools too) | 7.4–11.0 s |
| The tool program's start, load and answer, with no record (`run --json`) | 1.0 s |
| `cargo shuyi run --session` with no change: cargo, the start, the replay, the answer | 8.0, 9.3, 8.5 s |
| `cargo shuyi run --session` after a comment in the rules, under the load | 24.0, 32.1, 35.1 s |
| The window's program, from its start to its window | 0.34–1.08 s |

What a developer at the desktop would wait for, from a save to the frame
they were at:

- **after a minute of play:** about 4 s to rebuild, 0.3–1 s to start,
  0.7 s to replay: **about 5–6 s**;
- **after ten minutes of play:** the same, with 6.8 s to replay: **about
  11–12 s**, or about 7 s with the game's crates at `opt-level = 1`
  (whose rebuild cost isn't measured here: the load hid it).

The replay grows with the session. 2357 measures the replay of a
10-minute session too, and writes the ticket for keyframes if it is over
a second: that ticket would shorten this one as much.

A record also has an end: recording stops at `MAX_SESSION_FRAMES`, an
hour at 60 frames a second, or at the first `App::frame_after`, and the
record says it is `truncated`. Its replay can't reach a frame after
that, so a reload after an hour of play can't bring the developer back
to where they are, only to where the record stopped. 3724 keeps the old
game running then and says so, as 2357's rewind refuses a target past a
truncated record. A session under an hour is not affected.

The record's stamp (`Made`) is the engine's version, the game's word for
its build and a fingerprint of its content. A change to the code alone
keeps all three, so the record replays with `Stamps::Check`: every
replay above did. A change to the game's files changes the content's
fingerprint, so a data reload replays with `Stamps::Ignore`.

### When the new code plays differently

The point of changing a rule is usually that the game then plays
differently. In the template's game, reversing the wanderer's pick
(`steps[steps.len() - 1 - pick]` for `steps[pick]`) made the replay of
the 10-minute record stop at **frame 318**, the first frame the wanderer
stepped. `cargo shuyi run --session` answered `ok: false` with
`first_difference: { frame: 318, recorded: "548881fca24a1a5a", played:
"c0b0af8cc3c61e08" }`, and played no frame after it. That is right for
what `Playback` is for (a desync is a bug), and useless for an edit: the
developer wanted frame 37,802.

So the replay after a code change needs a second way of playing a
record: **play on**. It plays every frame's input from the record, as it
was given, to the target frame. It notes the first frame whose hash
differs and every frame after it differs, and it stops nowhere. The
input is the platform's (keys, buttons, the clock), so it still means
something after a difference: a key held is held, a menu is walked as it
was. The game may now be somewhere the input wasn't meant for (a piece
moved by the new rule, a menu with a row more). That is what the
developer asked to see, and the first difference, its frame and its time
tell them where the new code first did something else. `Playback::next`
already goes on after a difference when it is asked again; only
`Harness::play_to` and the contract stop.

### The record, handed over

A debug build records its session from the first frame (ADR-0074), and
`shuyi-app` writes it when the game quits or the debug menu asks, into
the game's data folder (the newest ten stay). For a reload, the watcher
needs the record of the run in front of the developer, at once, and the
old program out of the way:

- **Windows won't let cargo relink a running program.** The MCP host
  already moves its own program aside so the next build can write a new
  one (`crates/cli/src/mcp/aside.rs`, ADR-0115). The watcher runs a
  copy of the game's program from a folder of its own, so the rebuild
  runs while the old game is still on the screen; it stays out of the
  shared `.shuyi-running/`, whose sweep deletes every file it can, so two
  watchers never delete each other's programs.
- **The hand-over** is a request and a file: the watcher asks the running
  game for its record, the game writes it and quits, and the new program
  starts from it. The replay to its last frame and the swap onto the
  window and the sound are 2357's (`App`'s rewind: a headless replay,
  then the clock restarted, the sound restarted and held input
  forgotten).

### The web

`shuyi web --serve` (2528, open) rebuilds the web build on a change and
reloads the page, and the game starts over: a page keeps nothing between
two loads, and 2519 gives the web's records only as a download. What can
hold the inputs across the reload:

- **the page's `sessionStorage`**, which survives a reload of the same tab
  and is dropped with it. 2528's dev script calls `location.reload()`
  when the build number moves; before it does, it asks the game for its
  record (a function of the wasm module, through a JS plugin of our own,
  since the web build has no `wasm-bindgen`) and keeps the text under a
  key of its own. A 10-minute record is about 0.5 MB, and a whole one
  (`MAX_SESSION_FRAMES`, an hour) about 3 MB, under the 5 MB a browser
  gives an origin's `sessionStorage`;
- after the reload, the shell hands the text to the game before its load,
  and the game plays it headless to its last frame and goes on.

The time to the same frame is 2916's web rebuild (1.3 s in `dev`, 0.2–0.5
s to fetch the page's files) and the replay in the browser, which isn't
measured here: 2528 isn't built, and a wasm32 replay is likely slower
than the native one. The web's ticket measures it.

### The MCP session

3414 (open) makes the MCP session record a fingerprint of the game's
code at `start` and mark a later answer `stale: true`. The same replay
serves it: a session's steps are already kept in order (2357 keeps them
in the host's `Live` for `seek`), so after a code change the server can
rebuild the host, start it and play the same steps headless on the new
build, answering where the scene first differs. That is a headless
replay with no window and no sound to hand over, and it needs the play-on
mode for the same reason the desktop does. Kept: a ticket of its own.

### A data reload that keeps the player's place

2269 (done) made a game on the short path reload its own part (a map,
dialogue) under `run --watch` by starting over at its first screen
(`Ctx::restart`, `BasicReload`, ADR-0164), so the player loses their
place. The rebuild and replay keeps it, with no rebuild at all: the game
is built again from its start with the new files, the session's record
plays on to the current frame, and the new game takes the old one's
place, as after a rewind. What it takes: 2357's replay and swap, the
play-on mode, and `BasicReload` asking for a replay where it now asks for
a restart. The record's content stamp differs after a data change, so the
replay ignores the stamp, and the record's `reloaded_at` limit is
answered by replaying from the first frame with the new files. Kept: a
ticket of its own.

## 2. Hot patching with `subsecond`

- **License:** `subsecond` 0.7.10, `dioxus-devtools` 0.7.10 and
  `dioxus-cli` 0.7.11 (and 0.8.0-alpha.4 of each) are MIT OR Apache-2.0
  (`cargo info`, 2026-11-29).
- **What it needs:** the `dx` command line (`cargo install --locked
  dioxus-cli --features disable-telemetry`: 4 min 15 s on Windows, 246 s
  on Linux, where it needs OpenSSL's headers), and in the program
  `subsecond::call` around what may change and
  `dioxus_devtools::connect_subsecond()` at its start. A program of
  twenty lines with those two depends on **94 crates** (`tokio`,
  `tungstenite` and the rest of the devtools' web socket). It works on
  the stable toolchain (1.100.0 here).
- **Windows GNU: it doesn't link.** `dx serve --hot-patch` passes
  `/SUBSYSTEM:WINDOWS` and `/ENTRY:mainCRTStartup` to the linker for a
  Windows desktop program, and MinGW's `ld` reads them as files ("cannot
  find /SUBSYSTEM:WINDOWS"). As a plain program (`--platform server`), the
  fat binary's own link passes `/OUT:`, MSVC's way to name the output,
  for every Windows target (`src/build/link.rs`, lines 247 and 1053 in
  0.7.11, lines 250 and 1113 in 0.8.0-alpha.4), and fails the same way.
  Nick's machine has no MSVC (`AGENTS.md`, *Environment*), so it can't be
  used there.
- **Linux: it works.** The first build and start took 23.9 s. A change to
  the patched function showed in the running program **0.42 s and 0.91 s**
  after the save; `dx` built each patch in 0.19–0.22 s.
- **The web build:** `subsecond` patches a wasm module through `dx`'s own
  web build and the devtools' web socket, which needs `wasm-bindgen`. Our
  web build uses macroquad's loader and no `wasm-bindgen` (`AGENTS.md`),
  so it would need `dx`'s web pipeline in place of ours.
- **Our `no_std` crates:** the call through the jump table is made from
  `std` code (the loop in `shuyi-app`). The crate docs (0.7.10) say it
  patches the "tip" crate only, the one with `main.rs`, and ignores
  changes to the others; `dx` 0.7.11's source replays changed workspace
  crates before the tip, which wasn't tried here. The template's rules
  are a crate of their own (`crates/rules`), so they are what the docs
  say it ignores.
- **What breaks it:** a struct whose layout or alignment changed crashes
  the program once a new function reads an old value (its docs, *Struct
  layout and alignment*), and a framework is to throw its state away
  then. Thread-locals in the tip crate reset on each patch. And the
  state the old code made stays: the game goes on from a state the new
  rules may never make. Its session record no longer replays, since its
  hashes came from two programs.

## 3. A library of the game's rules, reloaded

Tried as `hot-lib-reloader` 0.8.2 (MIT) does it: a rules crate built as
`["rlib", "dylib"]`, over `shuyi-core`, with one `#[no_mangle]` function
that steps a state the host owns; the host calls it through
`#[hot_module]` and reloads the library when cargo writes a new one.

- **It links and reloads on Windows GNU.** After a change, `cargo build
  -p rules` took 0.67–1.25 s, and the running host called the new code
  1.33–2.0 s after the save (the library's file is watched, then copied
  before it is loaded, since Windows locks a loaded one). On Linux: 0.42–
  0.66 s and 1.02–1.20 s. The host's state (a turn count) lived on.
  ADR-0049 found the engine itself builds as a dylib on both Windows
  toolchains, under the 65,535-symbol limit, and links no faster.
- **What survives:** only what the host owns and the library's functions
  are handed. A Shuyi game's code is trait objects, built by the game's
  crate: its screens (`Box<dyn Screen<G>>` on the stack), its rules
  (`TurnRules` impls), its modules. Their vtables would be in the
  library, so the old library can't be unloaded while one lives, and a
  value made by the old code is read by the new with no check of its
  layout. Each copy of the engine's crates (the host's and the
  library's) also has its own statics.
- **The cost in our code:** every game's rules behind free functions of
  a fixed shape, with state the host owns, which no game has and the
  engine has no shape for. It works on no web (a wasm32 module has no
  `dlopen`) and on no Playdate.

## 4. Scripts

A rule a game writes in its script runtime (2101, `shuyi-script`,
ADR-0093) needs no rebuild at all: the script is a file, and 2220's
reload hands it to the game. 2145 (open) builds it: `ScriptFile`, an
`AssetKind`, and `RhaiFormat`, its `Format`, in `shuyi-script`, and
`HotScript`, which compiles a script again after each reload with the
game's own runtime, from `Module::reloaded`. 2145 isn't done, so this is
answered from its text, as 2905 says to:

- **What the developer does:** edits the `.rhai` file under `cargo shuyi
  run --watch`.
- **The time to the new rule:** the watched folder's next scan, then a
  compile of the one file (Rhai compiles a rule in milliseconds), at the
  next frame. Nothing restarts, and the game's state stays.
- **Where it covers the need:** the rules a game writes as scripts (a
  modder's rule, a card's effect, a level's trigger). It doesn't reload
  the game's Rust, its screens or the engine's code, and a script's state
  made by the old rule stays.
- **Its ticket:** 2145. This research writes none for scripts.

## The code pad

2916 (done) chose a Codespace of the book's project as the code pad,
where the reader rebuilds the step's web build (ADR-0126,
`docs/research/2916-code-pad.md`, *4. The reader's own machine*: a `dev`
rebuild of step 2 takes 1.3 s). The rebuild and replay doesn't change
that recommendation. A Codespace has no window, so the reader there uses
the web build: once the web's ticket is built, a rebuild reloads the page
at the moment they were at, the step's game replayed to it, in place of
the step's first screen. Until then the page starts over, as 2528 says.

## Running it again

The programs and scripts live outside the repository. What each did:

- the long records and their replay: a test marked `#[ignore]` in the
  game's `tests/`, `Harness::start_recording(game::game().start())`, then
  the keys above, `session()` written with `to_ron`, then
  `Harness::from_session(start, &record, Stamps::Check)` and `play_all`,
  timed with `Instant`; run with `cargo test --test <it> -- --ignored`,
  with `--release`, and with `--config profile.dev.opt-level=1`;
- from a save to the frame: `cargo shuyi run --session long.session.ron
  --json` in the game's folder, three times as it is, three times after a
  comment appended to `crates/rules/src/lib.rs`, and once with the
  wanderer's pick reversed;
- the window: `Start-Process` on `target/debug/<game>.exe`, then
  `MainWindowHandle` read every 10 ms until it is set;
- hot patching: a crate of `subsecond` and `dioxus-devtools` 0.7.10 whose
  loop prints `rule(turn)` every 100 ms, under `dx serve --hot-patch
  --interactive false` (`--windows`, `--platform server`, `--platform
  linux`), the rule's factor changed and the time to the first line
  printed with it measured;
- the library: `rules` (`crate-type = ["rlib", "dylib"]`) and a `host`
  with `hot-lib-reloader`'s `#[hot_module(dylib = "rules", lib_dir = …)]`,
  the factor changed, `cargo build -p rules`, and the time to the host's
  "reloaded" line measured.
