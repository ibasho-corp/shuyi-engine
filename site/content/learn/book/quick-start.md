+++
title = "Quick start"
description = "Install the tools, make a game with shuyi new, run it in a window and without one, and read what each file is for."
weight = 10

[extra]
part = "chapters"
chapter = 1
+++

This chapter installs what you need, makes a game, and runs it, both in a window
and with no window at all. Then it reads the code a new game starts with, so that
nothing in the later chapters comes from nowhere.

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
Codespace of its own: [open the book's project in a
Codespace](https://codespaces.new/ibasho-corp/shuyi-engine?devcontainer_path=.devcontainer/book/devcontainer.json&machine=basicLinux32gb).
It opens this book in the editor's preview, beside the project's folder, and each
step's game there is your own build of that step, built again each time you save a
change to its files. If the preview isn't open, the editor's *Ports* tab opens
the book in a tab of your browser, on port 4000. [The project's first
page](@/learn/book/box-pusher/_index.md) says how to use it.

## Install the tools

The engine's tools are one program, `shuyi`. On Linux or macOS, in a terminal:

{{ install_line(shell="sh") }}

On Windows, in PowerShell:

{{ install_line(shell="powershell") }}

The script downloads the `shuyi` of the engine's latest release for your system,
checks it against the release's list of SHA-256 sums, a fingerprint of each file,
and refuses it if they differ. It puts `shuyi` in your own folder of programs
(`~/.cargo/bin` if Rust is there, else `~/.local/bin`; on Windows
`%USERPROFILE%\.cargo\bin`, else `%LOCALAPPDATA%\shuyi\bin`), so it needs no
administrator, and says the line that adds that folder to your `PATH` if it isn't
on it. The `PATH` is the list of folders your terminal looks in for programs.
Until the engine's first release there is nothing to download yet: the script says
so, and you [build the tools from source](#build-the-tools-from-source) instead.

## Install Rust

A game is Rust code, so building one needs Rust and a C linker. `shuyi` installs
them:

```bash
shuyi setup --yes
```

{% newcomer(to="programming", topic="a linker") %}
Rust's compiler ends its work by calling a **linker**, the program that joins the
compiled pieces into one file you can run.
{% end %}

`shuyi setup` runs the checks of `shuyi doctor`, then installs each piece they find
missing, one command at a time, and checks it again. Without `--yes` it only lists
each piece with its command, and changes nothing. What it installs:

- **Rust**, with [rustup](https://rustup.rs), Rust's installer. A game names the
  version of Rust it builds with, in a file called `rust-toolchain.toml`, and in a
  game's folder setup installs that version.
- *On Linux*, the C linker and the system libraries a game's window and sound
  need, through your distribution's package manager. That needs `sudo`, so it may
  ask for your password.
- *On Windows*, MSYS2's C linker (`winget install -e --id MSYS2.MSYS2`, then its
  `pacman`), which a new game's `.cargo/config.toml` already links with, and Rust's
  GNU toolchain, which uses it. Visual Studio's build tools work too, with Rust's
  MSVC toolchain, but setup doesn't install them.
- *On macOS*, Apple's Command Line Tools bring the linker. Their installer
  opens a dialog, so setup says to run `xcode-select --install` and click Install.

Then open a new terminal, so that its `PATH` has what setup installed.

### Build the tools from source

The engine isn't on crates.io, Rust's public list of crates, yet. With Rust and a C
linker installed (above, or with [rustup](https://rustup.rs) by hand), you can
build its tools straight from its repository:

```bash
cargo install --locked --git https://github.com/ibasho-corp/shuyi-engine shuyi-cli
```

This takes some minutes. If it stops with ``linker `cc` not found``, or a similar
line about a linker, the linker is what's missing: `shuyi doctor` says how to
install it once `shuyi` is built. Before that, on Windows, the linker follows
Rust's toolchain: Visual Studio's C++ build tools with the MSVC one (rustup's
default), or MSYS2's GCC with the GNU one. For the GNU one, make it Rust's default
first, then install MSYS2's GCC:

```bash
rustup set default-host x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
winget install -e --id MSYS2.MSYS2
C:\msys64\usr\bin\pacman.exe -S mingw-w64-x86_64-gcc
```

with `C:\msys64\mingw64\bin` on your `PATH`.

Then ask the tools whether your machine has the rest:

```bash
shuyi doctor
```

`shuyi doctor` checks what a game needs, and says how to install each piece it
finds missing; `shuyi setup` installs them.

## Make a game

```bash
shuyi new moon-garden --template blank --name "Moon Garden"
cd moon-garden
```

`shuyi new` writes a new game in a new folder, and `cd` moves your terminal into
it. In a terminal it asks what the flags don't say, each question a list to pick from
with its default already picked, so Enter alone takes it: the game's id, the folder its
saves are kept in (the id, typed in for you), how its rules are written, which targets it ships on, and whether to include the engine skills'
*worked examples*, files that show each skill at work (`bots.rs`, `playtest.ron`…).
Yes keeps them for you and your coding agent to read, no leaves only the skills, and
the game runs the same either way (`--examples` or `--no-examples` answers it). Answers
that aren't built yet are shown greyed under a list, with the tickets that build them.
Then it asks whether to put the game on GitHub too: answer no and do it later ([On
GitHub](#on-github), below). A **template** is what the game starts from. `blank` is one screen, a title.
`grid` adds a turn-based grid game with its rules in a crate of their own, a bot and
records. [Chapter 5](@/learn/book/rules-as-commands.md) explains the rules.

Without `--template`, the flags pick the parts: `--perspective top-down-grid`, `--targets
desktop,web`, `--id io.github.<you>.moon-garden`, the game's unique id, and `--storage`,
the name of the folder your players' saves are kept in (the id without). An answer that isn't built yet is refused, with the tickets that build it.
`shuyi new moon-garden --questions` lists every question with its flag and what it takes
now, and makes nothing. At the end, `shuyi new` prints the one command that makes the
same game again with nothing asked, and keeps your answers in `shuyi.ron` under
`created_with`.

The game depends on the engine's repository at its latest commit, and `shuyi new`
says so. `--engine-rev <commit>` pins your game to one, so the engine can't change
under you.

{% newcomer(to="programming", topic="a commit") %}
A **commit** is one saved version of the repository's code.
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

On Linux, run the setup script the game came with before its first build. It
installs the C linker, `pkg-config`, the system libraries the window and sound
need, and the game's Rust, with `apt`, `dnf` or `pacman`:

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
new` has the same files in `crates/game/files/` and `crates/game/src/`.

## What it is made of

Now the code. You can skim this section and come back: every idea in it has a
chapter of its own. A new game is on the engine's **short path**, which means it
names only what the engine can't work out from its files, so its code is a handful
of short files.

`crates/game/src/lib.rs` says what the game is. A game's files can be built right
into the program it makes, so there's nothing to lose or to install. **Embedded**
like this, a player gets one program:

{{ snippet(file="src/quick_start.rs", anchor="files") }}

{% newcomer(to="rust", topic="comments, `static` and a macro") %}
`///` is a comment for the thing below it, and `//` an ordinary one. The
computer ignores both. `static` makes a value that
lasts as long as the program, and `Embedded`, an embedded folder, is its type.
`shuyi::files!` is a
[macro](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs), code that ends in `!`
and writes more code while compiling: here, code that holds your whole folder.
{% end %}

The engine's text check reads this `// check-text`, which tells it this isn't text
a player sees.

The game's **data** is what every screen shares. On the short path, it's the
engine's `BasicData`: the English text, the keys, the palette and the font, read
from those files, with the six moves of `UiAction` (`Up`, `Down`, `Left`, `Right`,
`Confirm` and `Cancel`) as the game's **actions**, the things a player can ask for. A
game's own part rides along. Here, that's the garden's plan, how many plots and how
many seeds. A new `blank` game has none, which is written `()`.

{{ snippet(file="src/quick_start.rs", anchor="data") }}

{% newcomer(to="rust", topic="`type`, generics and `pub`") %}
`type` gives another name to a type, so the rest of the code can say
`Data`. A **type** is what kind of thing a value is. The `<...>` are
[generics](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs), blanks in a type to
fill in: `BasicData` is written for any actions and any own part, and this fills in
which. `pub` means other files may use this. `()` is a value that holds nothing.
{% end %}

Who the game is, its name, its reverse-DNS id and its version, is written once, in
`shuyi.ron`'s `app` ([chapter 9](@/learn/book/targets-and-export.md)).
`cargo shuyi app-info` writes it as a constant in
`crates/game/src/app_info.rs`, which the window's title, the loading card and the
storage read. Never edit that file by hand.

{% newcomer(to="programming", topic="a reverse-DNS id") %}
A **reverse-DNS** id is a web address backwards, `com.example.moon-garden`, which
makes it unique to you.
{% end %}

{{ snippet(file="src/quick_start.rs", anchor="app") }}

{% newcomer(to="rust", topic="`const` and an attribute") %}
`const` is a value fixed while compiling. `#[...]` is a note to the
compiler or its tools, and this one tells the code formatter to leave the line
alone.
{% end %}

The player's settings are kept under the id, unless `shuyi.ron`'s `app` names another
folder (`storage`, which `shuyi new --storage` sets). A new game's id is a placeholder,
`com.example.moon-garden`, which `check --target` warns of. Set your own before you
hand out a build, since two games with one id share their saves.

And `game()` gives the rest, a `BasicGame`: who it is, its files, its first screen,
and every **screen** it can show (a screen is one thing the game shows, like a title
or a menu):

{{ snippet(file="src/quick_start.rs", anchor="game") }}

{% newcomer(to="rust", topic="a function, `let` and a method") %}
`fn` starts a function, a named list of instructions, and `->` says what
it gives back. `let` gives a value a name. The last line, with no `;`, is what the
function gives back. Each `.name(...)` after it is a method, a function called on
that value, and here each gives back the game with one more thing set.
{% end %}

{% newcomer(to="rust", topic="a closure, a `Box` and `&mut`") %}
`|_| Box::new(Title)` is a [closure](@/learn/book/box-pusher/01-new.md#what-the-game-is-lib-rs),
a small function with no name, and the `_` means it ignores what it's given. It
makes the first screen. `Box<dyn Screen<Data>>` means "[some type that is a
screen](@/learn/book/box-pusher/02-board.md#joining-it-up), kept in a box". The list holds
three different types, which only fit side by side once each is in a box. `vec![...]`
makes a list, a `Vec`. `&mut Ctx<Data>` lends the function the
[context](@/learn/book/games-and-screens.md#the-context), and `&mut` means it may
change it.
{% end %}

`crates/game/src/main.rs` runs it in a window, with `run_game`:

{{ snippet(file="src/quick_start.rs", anchor="main") }}

{% newcomer(to="rust", topic="`main`") %}
`main` is where every Rust program starts.
{% end %}

`crates/game/examples/tools.rs` is the game's **tool program**. The engine's tools
run your game inside this program, and `BasicTools` is what they need to know of a
game on the short path:

{{ snippet(file="src/quick_start.rs", anchor="tools") }}

{% newcomer(to="rust", topic="`Option`, `&` and an exit code") %}
`std::env::args().skip(1)` is the words after the program's name on the
command line. `Some(&tools)` is an
[`Option`](@/learn/book/box-pusher/01-new.md#what-it-shows), a value that may be there
(`Some`) or not (`None`). This one is there, and `&` lends it without giving it
away. `ExitCode` is the number a program hands back when it stops, where 0 means
all went well.
{% end %}

The rest of the folder:

| Path | What |
| ---- | ---- |
| `crates/game/src/title.rs` | The title, the first screen ([chapter 6](@/learn/book/games-and-screens.md)) |
| `crates/game/src/app_info.rs` | Who the game is, written by `cargo shuyi app-info` from `shuyi.ron` |
| `crates/game/files/` | The English text (`en.ron`), the keys (`keymap.ron`), the colors (`palette.ron`) and the font. **RON** is a simple text format for data |
| `crates/game/tests/` | The game played without a window, and through its tools ([chapter 8](@/learn/book/testing.md)) |
| `shuyi.ron` | The project file the tools read ([chapter 9](@/learn/book/targets-and-export.md)) |
| `AGENTS.md`, `.claude/skills/` | The rules a game on the engine keeps, and the engine's skills, for you and your coding agent ([chapter 10](@/learn/book/tools-for-agents.md)) |
| `.github/workflows/ci.yml` | The game's gates, run on every pull request, a proposed change on GitHub |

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

It also sets git's hooks to the game's `scripts/git-hooks`: on Windows, its
`post-checkout` hook compresses the build folder (`target/`) of each new worktree,
which takes about half the disk, no slower. In a clone of the game, set them once
with `git config core.hooksPath scripts/git-hooks`; `shuyi doctor` says when they
aren't set. A clone with hooks of your own (`core.hooksPath` naming another folder,
or a hook that isn't a `.sample` in git's own hooks folder) keeps them: `shuyi
repos`, `scripts/setup-linux.sh` and `shuyi doctor` leave it as it is and say that
the game's hooks don't run there until you move yours into `scripts/git-hooks`.

A coding agent that works in many worktrees makes many build folders, and each one's
first build compiles every dependency. Two commands of the game's tools help, and the
`shuyi-worktrees` skill in `.claude/skills/` says when to run them: `cargo shuyi
seed-target --into <worktree>`, run in the main checkout, starts a new worktree's build
from its own, so it compiles only the game's crates; `cargo shuyi trim-targets` deletes
the caches of the worktrees idle for days. Neither ever removes a worktree.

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

## Next

A rebuild after a one-line change takes about a second: [Fast
compiles](@/learn/book/fast-compiles.md) has the numbers and the setup behind it.
[Chapter 2](@/learn/book/frame-and-skins.md) says how a screen shows the garden: as plain
data, which a skin paints.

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
A new game's id is the placeholder `com.example.moon-garden`. Why set your own before
you hand out a build?

- [ ] The game doesn't build until the id is changed. — The placeholder builds and runs, and `check --target` only warns of it ([what it is made of](#what-it-is-made-of)).
- [ ] Players would see "com.example" as the game's name. — The name is separate from the id: `shuyi.ron`'s `app` holds the name, the id and the version ([what it is made of](#what-it-is-made-of)).
- [x] The player's settings are kept under the id, so two games with one id share their saves. — That's why `check --target` warns of the placeholder ([what it is made of](#what-it-is-made-of)).
{% end %}
