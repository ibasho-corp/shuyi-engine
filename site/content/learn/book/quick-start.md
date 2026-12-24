+++
title = "Quick start"
description = "Install the tools, make a game with shuyi new, run it in a window and without one, and meet the one idea the engine is built on."
weight = 10

[extra]
part = "chapters"
chapter = 1
+++

This chapter installs what you need, makes a game, and runs it, both in a window
and with no window at all. Then it says the one idea the whole engine is built on,
which every later chapter leans on.

The game this book talks about is *Moon Garden*: you walk along a row of plots
and plant seeds, some of which grow. When every plot grows you win, and when the
seeds run out you lose. It looks like this:

{{ try_it(name="book-title") }}

{% newcomer(to="rust", topic="Rust, Cargo and a crate") %}
A few words first, in case they are new. **Rust** is the programming language a
Shuyi game is written in. **Cargo** is the program that comes with Rust and turns
your code into a program you can run, a job called **compiling**. And a **crate**
is Rust's word for one package of code. [Before you
start](@/learn/book/before-you-start.md) says more about each, and about what a
terminal is, if you have never opened one.
{% end %}

## Try it with nothing installed

If you'd rather not install anything yet, [open the engine in GitHub
Codespaces](https://codespaces.new/ibasho-corp/shuyi-engine?quickstart=1). That gives
you a computer in your browser, a **container**, with Rust, a C linker and the
system libraries set up, and the engine's tools registered with the coding agents
it finds. Codespaces bills whoever opens it, from their own GitHub account's free
hours or plan. If its terminal says `cargo` isn't found, the setup didn't finish:
run `bash scripts/setup-linux.sh` there, then open a new terminal.

In it, `cargo shuyi new ../moon-garden --template blank` makes a game beside the
engine. The rest of this chapter works as written, but there's no window to open:
use the commands below that run the game with no window, which the engine calls
running **headless**.

The book's project, the box-pushing puzzle you build after this chapter, has a
Codespace of its own, which [the project's first
page](@/learn/book/box-pusher/_index.md) opens and says how to use.

## Install the tools

The engine's tools are one program, `shuyi`. On Linux or macOS, in a terminal:

{{ install_line(shell="sh") }}

On Windows, in PowerShell:

{{ install_line(shell="powershell") }}

The script downloads the `shuyi` of the engine's latest release for your system,
refuses it if its SHA-256 sum, a fingerprint of the file, isn't the release's, and
puts it in your own folder of programs, so it needs no administrator. If that
folder isn't on your `PATH`, the list of folders your terminal looks in for
programs, it says the line that adds it. If it finds no `shuyi` for your system, it
says so, and you [build the tools from source](#build-the-tools-from-source)
instead.

## Install Rust

A game is Rust code, so building one needs Rust and a C linker. `shuyi` installs
them:

```bash
shuyi setup --yes
```

`shuyi setup` runs the checks of `shuyi doctor`, then installs each piece they find
missing, one command at a time, and checks it again. Without `--yes` it only lists
each piece with its command, and changes nothing. Then open a new terminal, so
that its `PATH` has what setup installed.

{% newcomer(to="programming", topic="a linker, and what setup installs") %}
Rust's compiler ends its work by calling a **linker**, the program that joins the
compiled pieces into one file you can run.

What setup installs:

- **Rust**, with [rustup](https://rustup.rs), Rust's installer. A game names the
  version of Rust it builds with, in a file called `rust-toolchain.toml`, and in a
  game's folder setup installs that version.
- *On Linux*, the C linker and the system libraries a game's window and sound
  need, through your distribution's package manager. That needs `sudo`, so it may
  ask for your password. In a game whose `scripts/setup-linux.sh` is the engine's
  own, setup runs the engine's copy of that script, which installs the same
  packages; a script someone changed is never run, and setup says so.
- *On Windows*, MSYS2's C compiler and LLVM's lld linker (`winget install -e --id MSYS2.MSYS2`,
  then its `pacman`), which a new game's `.cargo/config.toml` already links with, and Rust's
  GNU toolchain, which uses them. Visual Studio's build tools work too, with Rust's
  MSVC toolchain, but setup doesn't install them.
- *On macOS*, Apple's Command Line Tools bring the linker. Their installer
  opens a dialog, so setup says to run `xcode-select --install` and click Install.
{% end %}

### Build the tools from source

The tools are the crate `shuyi-cli` on crates.io, Rust's public list of crates. With
Rust and a C linker installed (above, or by hand with [rustup](https://rustup.rs)),
Cargo downloads their source and builds them. They need Rust 1.98 or newer, so run
`rustup update stable` first:

```bash
cargo install --locked shuyi-cli
```

To build the engine's newest code instead, ahead of its latest release, take it from
its repository:

```bash
cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine shuyi-cli
```

Either takes some minutes. If it stops with ``linker `cc` not found``, or similar,
the linker is missing: `shuyi doctor` says how to
install it once built. Before that, on Windows, the linker follows Rust's
toolchain: Visual Studio's C++ build tools with the MSVC one (rustup's
default), or MSYS2's GCC with the GNU one. For the GNU one, make it Rust's default
first, then install MSYS2's GCC, and the lld a new game links with:

```bash
rustup set default-host x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
winget install -e --id MSYS2.MSYS2
C:\msys64\usr\bin\pacman.exe -S mingw-w64-x86_64-gcc mingw-w64-x86_64-lld
```

with `C:\msys64\mingw64\bin` on your `PATH`.

Then ask whether your machine has the rest:

```bash
shuyi doctor
```

`shuyi doctor` checks what a game needs, and says how to install each piece it
finds missing; `shuyi setup` installs them.

### Shuyi Crew and Shuyi Studio

For best results, use Shuyi Crew and Shuyi Studio beside the engine. Shuyi Crew
runs many coding agents on one game at once, and Shuyi Studio makes Claude Code
one pane for that work. Each is its own install, and no game needs them:

```bash
cargo install shuyi-crew --locked
claude plugin install shuyi-studio --marketplace ibasho-corp/shuyi-crew
```

Both live in [their own repository](https://github.com/ibasho-corp/shuyi-crew).

## Make a game

```bash
shuyi new moon-garden --template blank --name "Moon Garden"
cd moon-garden
```

`shuyi new` writes a new game in a new folder, and `cd` moves your terminal into
it. A **template** is what the game starts from: `blank` is one screen, a title, and
`grid` adds a turn-based grid game with its rules in a crate of their own, a bot and
records. In a terminal it asks what the flags don't say, each question a list with
its default already picked, so Enter alone takes it: the game's id, the folder its
saves are kept in, how its rules are written, which targets it ships on, and whether
to keep the engine skills' *worked examples*, files that show each skill at work.
Then it asks whether to put the game on GitHub too: answer no and do it later, as
[On GitHub](@/learn/book/targets-and-export.md#on-github) says. Each question has a
flag, which [Tools for agents](@/learn/book/tools-for-agents.md#the-mcp-server) lists.

The game depends on your `shuyi`'s own release of the engine. A `shuyi` built from the
repository follows its latest commit instead, and says so; `--engine-rev <commit>`
pins the game to one.

{% newcomer(to="programming", topic="a commit") %}
A **commit** is one saved version of the repository's code.
{% end %}

On Linux, run the setup script the game came with before its first build. It
installs what the game's window and sound need, and its Rust:

```bash
bash scripts/setup-linux.sh
```

## Run it

In a window:

```bash
cargo run
```

The first time, this takes a few minutes, because Cargo compiles the engine and
everything under it. After that, it only compiles what you changed: [Fast
compiles](@/learn/book/fast-compiles.md) has the numbers.

Without a window: inside your game's folder, `cargo shuyi` runs the engine's tools
on your game. The first one builds it.

```bash
cargo shuyi run --frames 30
```

{% newcomer(to="games", topic="a frame") %}
A **frame** is one trip round the game's loop, about 60 a second: read the input,
update the game, draw it.
{% end %}

`run` plays that many frames and answers in text, with the screen on top, and what
that frame shows, cell by cell. For Moon Garden, with
its empty rows left out here, the answer looks like this:

```text
run: 30 frame(s); top screen: title (title)
frame (its colours with --json):

                  Moon Garden

             made with Shuyi Engine

         Enter plant · Backspace leave
```

Being able to see the game as text is what lets a test, or a coding agent, play it.
You can give it keys to press, by the names of the game's default keys, and ask for
a picture of the frame, still with no window:

```bash
cargo shuyi run --script "Backspace"
cargo shuyi frame-png title.png
```

Every command answers for people, or with `--json` for a program. Then the
**gates**, the checks that must pass before a change counts, as the game's CI runs
them:

```bash
cargo test --workspace
cargo shuyi check
```

{% newcomer(to="programming", topic="CI") %}
**CI** is a service that runs the gates on each change you push to GitHub.
{% end %}

`cargo test` runs the game's tests, and each ends in `ok` if it passed. `cargo shuyi
check` reads every file the game reads, and says what's wrong with them. Both should
pass on a new game. If they don't, the message says which file and line, and
[chapter 8](@/learn/book/testing.md) has more.

## Change something

Your game's words are in a file, not in its code. Change one line and run it again:

{{ try_it(name="book-title-name") }}

{% newcomer(to="programming", topic="a diff") %}
The diffs in this book show a line with `-` as it was, and with `+` as it becomes.
{% end %}

Moon Garden's files are in `files/` and its code in `src/`. A game made by `shuyi
new` has the same files in `crates/game/files/` and `crates/game/src/`. Its code is
a handful of short files: `lib.rs` says what the game is, `main.rs` runs it in a
window, and `title.rs` is its first screen. Beside them are its tests in
`crates/game/tests/`, the tool program `cargo shuyi` runs in
`crates/game/examples/tools.rs`, and `shuyi.ron`, the project file the tools read.
The project's first step reads each of them line by line, starting from [the
folder, from the outside in](@/learn/book/box-pusher/01-new.md#the-folder-from-the-outside-in).

## The idea

One idea runs through the whole engine.

A game's state, everything true about it right now, changes only through
**commands**: plain data saying what a player asks for, such as "plant here" (in
a real-time game, the inputs of each step). The rules take the state and a command
and give the next state, and nothing else changes it: no clock, no window, and no
luck but what the game's **seed** draws. So the same seed and the same commands give the same game, step for step, on every
machine: the rules are **deterministic**. That is where the engine's replays, undo,
bots and the state's hash come from. A replay is the commands played again, undo
plays them again but the last, a bot plays by sending commands too, and the hash,
one number worked out from the state, shows at once the step where two runs part.
[Rules as commands](@/learn/book/rules-as-commands.md) builds it.

A screen works the same way round. It never draws: it says what it shows as plain
data, a **view**, such as "a title, and a menu with Play picked". A **skin** paints
the view, as letters in a grid of cells or as pictures, and another skin can paint
the same view another way. Tests read the view, not the pixels, so a new look
breaks no test of what happened. [The frame and skins](@/learn/book/frame-and-skins.md)
builds it.

Coming from another engine? [Coming from another
engine](@/learn/book/from-another-engine.md) maps Shuyi's words to Godot's, Unity's,
Bevy's, GameMaker's and PICO-8's.

## When it goes wrong

- *``error: no such command: `shuyi` ``* after `cargo shuyi`: you aren't in your
  game's folder. `cd` into it. `cargo shuyi` is defined by the game's own
  `.cargo/config.toml`, so it only works there.
- *``linker `cc` not found``*, or a linker error full of `.a` or `.lib` files: the
  C linker is missing or isn't on your `PATH`. [Install Rust](#install-rust) again,
  then run `shuyi doctor`.
- **A red `error[E0425]` or the like from `cargo run`:** that's Rust's compiler, and
  your game didn't build. Read the first error, not the last: it names the file and
  line, and it often says how to fix it. The others are often caused by the first.
- **`check: 1 error(s)`:** one of your files doesn't read. The line under it names
  the file, line and column, and a code such as `SH2001`. `cargo shuyi explain SH2001`
  says what it means.

## In the browser

Your game builds for the browser too:

```bash
cargo shuyi web
```

writes its page and the game, built for the web, to `dist/web/`. A browser won't load
a game from a file on the disk, so serve that folder over HTTP: with Python,

```bash
python -m http.server --directory dist/web
```

and open `http://localhost:8000`. [Chapter 9](@/learn/book/targets-and-export.md#the-web-build)
says how it works and how to hand it out. [Hello, Grid](@/examples/hello-grid.md), the
engine's example, plays in your browser on this site. This is its title:

{{ shot(example="hello-grid", name="title", alt="Hello, Grid's title: the game's name in a box, a line saying it is a small game made with Shuyi Engine, a menu of Play, Options, Profiles and Quit with Play picked, and a line at the bottom naming the keys that choose and pick") }}

## Next

The next chapter, [The frame and skins](@/learn/book/frame-and-skins.md), shows the
garden's view and the skin that paints it.

## Check yourself

{% check() %}
What does `cargo shuyi run --frames 30` do?

- [x] It plays 30 frames with no window, and answers in text with the top screen and what the frame shows, cell by cell. — Seeing the game as text is what lets a test or a coding agent play it ([run it](#run-it)).
- [ ] It opens the game's window for 30 frames, then closes it. — `cargo run` opens the window, and `cargo shuyi run` plays the game headless ([run it](#run-it)).
- [ ] It runs the game's tests 30 times over. — The tests are `cargo test --workspace`, and `run` plays the game itself ([run it](#run-it)).
{% end %}

{% check() %}
`cargo shuyi run` answers ``error: no such command: `shuyi` ``, though `shuyi doctor`
works. What is wrong?

- [ ] The engine's tools aren't installed. — `shuyi doctor` working means they are, and `cargo shuyi` comes from the game's folder, not from that install ([when it goes wrong](#when-it-goes-wrong)).
- [x] The terminal isn't in the game's folder. — `cargo shuyi` is defined by the game's own `.cargo/config.toml`, so it only works inside the game's folder ([when it goes wrong](#when-it-goes-wrong)).
- [ ] The C linker is missing. — A missing linker shows as ``linker `cc` not found`` or a linker error, not as an unknown command ([when it goes wrong](#when-it-goes-wrong)).
{% end %}

{% check() %}
Two players start Moon Garden with the same seed and press the same keys in the same
order. What happens?

- [ ] Their gardens may differ, since each machine's clock seeds the luck. — The rules never read a clock: their only luck is what the seed draws ([the idea](#the-idea)).
- [x] They get the same garden, step for step, and the same state's hash. — The state changes only through commands, so the same seed and commands replay the same game on every machine ([the idea](#the-idea)).
- [ ] The same garden only if both play in a window. — The rules don't know about the window: a headless run plays the same game ([the idea](#the-idea)).
{% end %}
