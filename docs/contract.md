# The tool contract

The operations an agent, CI or a person runs on a game, each with a
typed input and a typed answer
([ADR-0005](adr/0005-ai-native-tooling-one-contract-three-surfaces-and-visual-scripting-as-a-view-over-text.md),
[ADR-0022](adr/0022-the-tool-contract-answers-with-limits-schemas-by-version-and-a-session-over-the-harness.md)).
They are library functions in `shuyi_cli::contract`
(`crates/cli/src/contract.rs`), and `shuyi <op>` runs them on the
command line. The MCP server, `shuyi mcp` ([below](#the-mcp-server)),
is another way to reach them. Both reach an op through one function,
`shuyi_cli::contract::dispatch::dispatch`: the command line reads its
flags into the op's input and calls it, as the server does with a
tool's arguments, so the two answer alike. A test drives every op both
ways and compares the answers (ticket 4010).

## The operations

Each op's details are in its section under
[Each operation](#each-operation); every op also takes `--json`, which
answers JSON ([The answer](#the-answer)).

| Op | Does | Needs |
| -- | ---- | ----- |
| `new` | Makes a game from the engine's template ([more](#new)). | nothing |
| `check` | Validates the game's content, or its fit to a target ([more](#check)). | the game; with `--target`, the project file, and the game for the controls and the patterns |
| `lint` | Finds what is wrong with the shape of the game's code ([more](#lint)). | the project file and cargo |
| `modules` | The engine's catalog, and the modules the game has on ([more](#modules)). | the game's `Cargo.toml` and its engine |
| `add` | Turns a module of the engine on, or writes the rules crate ([more](#add)). | the game's `Cargo.toml` and its engine |
| `run` | Plays the game headless and answers what happened ([more](#run)). | the game |
| `scene` | Plays the game headless and answers its scene ([more](#scene)). | the game |
| `replay` | Re-runs a record, or a crash report's ([more](#replay)). | the game |
| `clip` | Plays the game headless and writes a span of its frames as a GIF ([more](#clip)). | the game |
| `compare` | Plays one replay with two values of a setting, side by side in one GIF ([more](#compare)). | the game |
| `verify` | Plays the scenarios of the game's `play.ron` and judges them, or answers its play guide ([more](#verify)). | the game |
| `playtest` | The game's bots play, and its checks judge them ([more](#playtest)). | the game |
| `autobalance` | Changes a stage's knobs until each bot meets its checks ([more](#autobalance)). | the game |
| `import` | Reads a file as every kind that knows it ([more](#import)). | the game's kinds, or the engine's |
| `patch` | Edits a data file by RFC 6902 ops, checked against its hash and the game's formats, and answers the ops that undo it ([more](#patch)). | the game's kinds, or the engine's |
| `bake` | Bakes the game's sources into one pack, or checks one ([more](#bake)). | the game; with `--content`, the game's tool program and cargo |
| `export` | Packages the game for a target, or plans or marks a release ([more](#export)). | the project file and cargo; the game for the check's controls ([more](#export)) |
| `crash` | Reads a crash report and names its frames ([more](#crash)). | nothing |
| `doctor` | Checks the tools the engine builds with ([more](#doctor)). | nothing |
| `blender` | Runs a game's Blender script headless, as an outside program ([more](#blender)). | Blender |
| `sfx` | A sound effect from a preset or a file ([more](#sfx)). | nothing |
| `voice` | The game's voice clips made by Qwen3-TTS, an outside program, and its voice manifest ([more](#voice)). | the game, and Qwen3-TTS (`voice setup`) |
| `explain` | Every problem code, or one code's page ([more](#explain)). | nothing |
| `docs` | Searches the engine's docs ([more](#docs)). | nothing |
| `changes` | What changed in the engine since the game's pin, from the change feed ([more](#changes)). | a `Cargo.lock`, or `--from`; the network, or `--feed` |
| `attach` | Plays and reads a debug build running in its window ([more](#attach)). | a running build |
| `schema` | The contract's JSON schemas ([more](#schema)). | nothing |

### Steps

A step is `--script "Enter Up"` (or `--keys`: each key chord pressed and
released in turn), `--pad "South"` (controller buttons, by position),
`--act Confirm` (the game's action by name, pressed by the player's
primary key for it, or its primary button when it has no key), `--wait
0.5` (seconds, played as frames at 60 a second, rounded up: 0.5 is 30
frames, 0.51 is 31, 0 is none) or `--crank -30` (the crank winds that
many degrees in one frame, backwards negative; `frame-png`, `run` and
`scene` only, the live link refuses it). Every operation that plays steps
reads the same ones, and in JSON they are `{"keys": "Enter Up"}`,
`{"pad": "South"}`, `{"act": "Confirm"}`, `{"wait": 0.5}` and
`{"crank": -30}`. One more step plays no frame: `{"debug": "grid"}` turns
debug tools on, and the debug view's channels of those comma-separated
ids (`"all"`: every channel), from there on, and draws the frame again
(headless only, as the crank; ADR-0085). `frame-png --debug grid` puts it
first, so the picture shows the channels a person would see. `--drop
levels/one.txt` (`{"drop": "levels/one.txt"}`) drops that file, from the
game's folder, on the window in one frame: the game's system hook hears
it by its name, as the player's drop (`frame-png`, `run`, `scene`,
`clip`, `compare`, `step`, `verify` and `bench`, the live link and
capture plans refuse it). The file is the project's, whatever folder the
tools run in: a relative path is read from the project's folder, and
one that isn't there, or that leads outside the folder (through a link,
or as an absolute path), is refused before anything plays (`SH0001`).
Key and button names are the Harness's test-script
names. An action the game has no key or button for is refused before
anything plays (`SH0001`), and the error lists the game's actions. A
step that can't play only as it comes (a dropped file that can't be
read, an action that a layout a step before it switched to binds to
nothing) is answered `SH0001` too, naming the step (`step 2: drop:
levels/one.txt: …`), with the frame it stopped on in `limits`: the steps
before it played, and over MCP the session's game stands there, its
`step` answering what they played ([the session's `expect`](#the-mcp-server);
`verify` fails that scenario with both instead); one
wait is at most 33.3 seconds headless (the Harness's 2000 frames) and
half an hour over the live link. The game's own start options (`frame-png --help` lists them, such
as Hello, Grid's `--stage` and `--seed`) go to `run`, `scene`,
`playtest` and `autobalance` too.
An option the game doesn't offer, one missing its value and one given a value it
doesn't take are refused with `SH0001` on every path, MCP's `start` among them.

Steps also hold and use the pointer. `{"down": "Right"}` and `{"up":
"Right"}` hold keys until let go (`pad_down`, `pad_up`, `act_down`,
`act_up` likewise); they take no frame but join the next one, so
`down`, `wait`, `act`, `up` holds across the steps between. `{"hold":
{"keys": "Right", "seconds": 0.5}}` (or `pad`, or `act`) is down for that
long, then up. `{"point": {"x": 8, "y": 16}}` moves the pointer (console
pixels), `{"click": {"x": 8, "y": 16}}` clicks there, `{"click_text":
{"text": "Play"}}` clicks the words shown, and `{"click_hit": {"widget": 0,
"item": 2}}` clicks a widget's item, for what has no text (the error for
none lists the frame's hit areas). Each click takes `"right": true` or
`"double": true`. `{"wheel": -1}` turns the wheel, `"leave_pointer"` moves
the pointer off, and a drag is `point`, `"pointer_down"`, `point`,
`"pointer_up"`. What a script leaves down, also one stopped by a step that
can't play, is let go in one more frame, and the answer's limits name it;
letting go of what isn't down is an error. The flags are `--down`,
`--up`, `--hold Right:0.5` (`pad:South:0.5`, `act:Jump:0.5`),
`--point X,Y`, `--click X,Y`, `--click-text Play`, `--click-hit 0:2`,
`--right`, `--double`, `--wheel N`, `--pointer-down`, `--pointer-up` and
`--leave-pointer`. The live link plays all but `click_text`; a capture
plan all but `click_text` and `click_hit`.

Every command answers `--help` and `-h`, anywhere among its arguments,
with its usage (the one its `SH0001` carries) and exit 0, and does nothing
else (ticket 3747).

From a game's folder, `cargo shuyi <op>` runs them (the alias the
templates write in `.cargo/config.toml`, or the engine's for its own
examples).

Some commands of `shuyi` act on what lies outside the game, so they are
the CLI's only: never operations of the contract, nor tools of the MCP
server (`shuyi --help` lists them under *commands*, and each has its
`--help`). `repos` makes the game's repositories on the developer's
GitHub account, and `reveal` its reveal kit. Two act on the other
worktrees of the game's git repository, each with `--json` (an answer
`{ok, result, code, error, help}`, and `limits` when it has any) and never
removing a worktree (ticket 3403):

- `trim-targets [--idle-days N] [--dry-run] [--stale-hashes] [--merged]`
  deletes the `incremental` folders of the idle worktrees' `target/`
  (no build in N days, 3 by default): in `debug`, `release`, a triple's
  `<triple>/<profile>` and the web build's, never in a folder holding
  cargo's `.rustc_info.json` (another build's target folder).
  `--stale-hashes` also deletes the older hashes of a crate (in `deps/`,
  or its units' folders `build/<package>/<hash>/` of cargo 1.100's
  build-dir layout), and `--merged` all of `target/` of a merged
  branch's worktree. A profile folder of either layout is read, and its
  last build is its newest fingerprint (ticket 3457).
  `result` is a line per worktree (`worktrees`), the counts (`idle`,
  `kept`, `freed` in bytes, `skipped`, `stale`), `dry_run`, `notes` and
  `summary` ([ADR-0121](adr/0121-a-worktrees-build-output-kept-compressed-and-trimmed.md)).
  In a game in no git repository there is nothing to trim: it passes,
  with no `result` and a limit that says why (ticket 3747).
- `seed-target --into <worktree>`, run in the warm checkout, starts the
  new worktree's `target/debug/` from this one's (ticket 2078), in the
  layout this one was last built in (ticket 3461): `result`
  names the `donor` and `into`, and counts what was `linked`, `copied`,
  `rewritten` and `kept`, with the units left to rebuild (`rebuilt`).
  It refuses a folder that is no worktree of the repository (`SH0007`),
  the worktree it runs in (`SH0008`), a donor with no build or no
  third-party units in it (`SH1011`), a build running in either
  (`SH3016`) and another volume (`SH3017`). It never rewrites the
  donor's `Cargo.lock`: `cargo metadata` runs with `--locked`.

Both refuse a game in no git repository of its own (`SH1010`).

## Each operation

### `new`

```text
shuyi new <dir> [flags]
```

A new game in `dir` from the engine's template
([`templates.md`](templates.md)), its parts picked by the answers. It
keeps the template, its version, the engine, the names and every answer in
the game's `shuyi.ron` under `created_with`.

Flags:

- `--template grid` or `--template blank`: the template, by its short name.
- `--answers <file.ron>`: a file of answers.
- `--set <question>=<answer[,answer]>`: one question's answer.
- `--perspective`, `--bodies`, `--online`, `--world-drawing`, `--kind`,
  `--scripting`, `--state` and `--targets`: the wizard's questions.
- `--examples` and `--no-examples`: the engine skills' worked examples,
  as `--set examples=yes|no` does.
- `--name`: the game's name.
- `--id`: the game's reverse-DNS id.
- `--storage`: the name of the folder its saves are kept in.
- `--engine-main`, `--engine-rev <commit>`, `--engine-path <dir>` or
  `--engine-release <version>@<its tag's commit>`: the engine the game
  depends on. Without one it is the engine the `shuyi` that makes the game
  was built as: a release's `shuyi` names its version on crates.io (a
  requirement cargo also meets with a later compatible release), any other
  follows `main`
  ([ADR-0261](adr/0261-a-game-on-the-engine-from-crates-io.md)).
- `--private-url https://github.com/<owner>/<repo>.git`: for a game with
  private files (`--set private-files=yes`,
  [ADR-0111](adr/0111-a-games-private-files-a-second-repository-laid-over-its-files-whenever-checked-out.md)).
- `--questions` (the input's `questions`, so the MCP `new` tool's too):
  makes nothing and answers the questions instead, for the answers given
  so far.
- `--force`: writes into a folder that isn't empty, listing what it
  wrote over.
- The terminal's own, never the contract's: `--no-input`, `--github`,
  `--no-github`, `--owner`, `--visibility`, `--assets-visibility`,
  `--private <kinds>` and `--private-folder`. The CLI's `new` in a
  terminal also asks whether to put the game on GitHub and runs `shuyi
  repos` after it ([`templates.md`](templates.md#making-a-game)); `--json`
  and the MCP `new` tool ask nothing and make no repository, and `--private <kinds>` adds the private part only with
  `--private-url`.

Answers: the files made, the parts, the modules turned on, the stages,
the engine's skills it copied into `.claude/skills/` and `command`, the
one command that makes the same game again with nothing asked (each word
quoted for PowerShell and a POSIX shell alike). With `--questions`
(`new.questions.json` in the schemas; through MCP the GitHub questions
come at their defaults, `github` at `no`): each question with who asks
it, what it takes, its answers with their status and tickets, its
default, its flag and why it is `skipped` if it isn't asked
([`templates.md`](templates.md#the-wizards-questions)).

Refuses:

- an answer that isn't ready (building, planned or parked), with its
  tickets;
- `--set private-files=yes` without `--private-url`, and `--private-url`
  without it;
- `--github` with `--json` or through MCP.

### `check`

```text
shuyi check [--baked | --target <id | all>]
```

Loads the game's content through every validator. Once the content
loads without errors, every character of the game's text
(`GameTools::lang`) its font atlas (`GameTools::font_atlas`) can't draw
is an error too, one per language and character; a combining mark
(U+0300 to U+036F) always is. A `play.ron` that doesn't read is an
error too, with its line ([`verify`](#verify)).

A file the engine refused while the content loaded is an error too, though
the game dropped the error and its `check` doesn't list it
(`shuyi_assets::refused::recording`): its file, line and code. And every
`.ron` file of the game (`GameTools::bake`'s bundle, each the copy its top
layer gives) is searched for a key written twice in one map (`SH2009`),
whether the game reads it or not: `check` plays nothing, so it never meets
a file that only a screen reads. Nothing else is said of such a file: a
wrong type or a syntax error in a file neither `check` nor a scenario of
`verify` reads isn't found, as it may not be meant to be read. A file read
as one shape and, when that fails, well as another is fine, and so is one
asked for that isn't there.

Once the content loads, each screen the game lists
(`GameTools::draw_screens`; on the short path,
`BasicGame::every_screen`) is drawn once, headless. A key the source
text lacks (`SH2014`), a `{name}` nothing fills (`SH2015`) and a plural
or selectordinal given no number, or a number as text (`SH2016`), are
errors, each listed once with the screens that drew it. A character that
a text run's font and its fallbacks can't draw (`SH2017`) is a warning. A
screen that panics is a warning too: it may need state it wasn't given. A game that
lists no screen gets a line in `limits`. Not seen: a key asked for only
after some play, such as a card's name not in the first hand, and a text
filled with no `Ctx` (`text::fill`, `fill_values`, `fill_styled`) or
shown raw from `Ctx::text`.

Flags:

- `--baked`: bakes the game's pack too, and every asset read from it
  must equal the one read from its source.
- `--target <id | all>`: whether the game fits a target instead
  ([below](#check---target)).

Answers: every error, with file, line and message, and in `warnings`,
every problem the game's `check` marked as a warning
(`ContentError::as_warning`), the same way: a warning doesn't fail the
check, and the text prints each as `warning: <file>: <message>` after
the errors. The answer passes when `errors` is empty, and the font atlas
is checked when the content's list holds warnings alone. An error for a
character names its file under the languages' folder (`ru/ui.ron`,
`ch01.dlg`; `en` for English's screen and data text), no line, and a
message naming the character, its code point, the first key using it
and how many more keys do. A game whose tools don't offer the atlas, or
whose content has errors, gets a line in `limits` instead, and so does one
whose tools don't offer its files (`GameTools::bake`).

Refuses:

- an atlas or a text that doesn't load.

#### `check --target`

Whether the game's frame at its scale fits a target's display inside its
safe area, and its smallest text is as tall as the target asks (ADR-0008
§1; a `fit` scale placed as the window places it, ADR-0140). The height
measured is `capital_px`, that of the smallest text's capital letters
(problems of `targets."<id>".capital_px`); without it, `text_px`, the
font's cell, and a line of `limits` says so, naming the height of the
font atlas's capitals where the game's tools give one
(`GameTools::font_atlas`). A `capital_px` over `text_px` is an error. With the
game's tools, that its `scale` is the one the game draws until the player
picks (`GameTools::scale`; a problem of `targets."<id>".scale`), unless
both give the frame the same scale on every size of a display of fixed
sizes; that each screen's required actions fit the target's inputs
(ADR-0025; for a game that takes no controller, only that the target has
a keyboard,
[ADR-0246](adr/0246-a-game-may-take-no-controller.md)), and on a one-bit target that every palette role has patterns
and the roles of a `distinct` group stay apart (ADR-0026, each problem
with its `roles`). On every target, who the game is, `shuyi.ron`'s `app`
(ADR-0059): its name, id, version, build and storage's name by their
rules, its `icon` a PNG file, square and 512 pixels a side or more
(ADR-0061), `window_icons` set when the icon and `code` are, and the
files `app-info` writes (the Rust file, and the window's 16, 32 and 64
pixel icons downscaled from the icon) up to date, each problem with its
setting `app.<field>` and the check `app`.

Answers: each problem with its target, its setting in `shuyi.ron`'s
`targets` and the numbers. An id under `com.example.` is a warning, and a
project with no `app` gets a line in `limits` instead; a warning doesn't
fail it. A failed answer carries the code `SH3027` when a problem is that
the game takes no controller and the target has no keyboard (the
problem's setting is `targets."<id>"`), and no code otherwise.

### `lint`

```text
shuyi lint
```

Everything wrong with the shape of the game's code, the rules crate's
fence ([ADR-0032](adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md)
§4) on each package `shuyi.ron`'s `rules` names (one name or a list).

Flags: none.

Answers: each finding with its file, line, problem code and what to do. A
part `shuyi.ron` lacks is a limit.

Finds:

- `SH2101`: `check-keys`' findings.
- `SH2102`: `check-text`'s, every literal when there are more than
  `check_text.max_literals`, and every data name a screen reads.
- `SH2105`: the screen split (`screen_skin: (dir, skip, logic, names,
  hint)`): an `impl Screen`'s `draw` that is more than one call,
  `paint(ctx, &self.view(ctx), buf);` (or `self.held.draw(ctx, buf);`),
  and a logic file (one with a
  screen, or in `logic`) naming a frame type (`names`, by default `Rgb`,
  `EngineColor`, `Rect`, `BoxStyle`, `Cell`).
- `SH2103`: `cargo clippy` read for `disallowed_types`,
  `disallowed_methods` and `float_arithmetic`, with clippy's reason and
  the column.
- `SH2104`: `cargo tree` for a screen, device or tool crate or outside
  luck under it, with the `cargo tree -i` that shows the way in.

### `modules`

```text
shuyi modules
```

The catalog of the engine the game builds with
([`modules.md`](modules.md)), by concern.

Flags: none.

Answers: each answer, who gives it (`default` or a module's crate), its
status (`ready`, `building`, `planned` or `parked`) and its tickets; every module the engine builds, with its feature
of `shuyi` and its metadata (what it answers, serves and sits beside);
and the modules the game has on, from its `Cargo.toml`. `engine` is the
folder read: the engine's checkout, or, for an engine from crates.io, the
copy of the catalog in the `shuyi` package cargo resolved for the game.

Refuses: nothing.

### `add`

```text
shuyi add <module>
shuyi add rules
```

Turns a module of the engine on (`physics` or `shuyi-physics`): its
feature of `shuyi` in the game's `Cargo.toml`, its layout kept; its skill
copied into `.claude/skills/` if the game keeps one.

`shuyi add rules` is no module: it writes the fenced rules crate,
`crates/rules`, into a game without one, adds it to the workspace, makes
`crates/game` depend on it (a `use` line in its `lib.rs`, too) and names
it in `shuyi.ron`'s `rules`. The
fence's files are the grid template's, and `lib.rs` is a small
`TurnRules` state with a test. The answer lists what it wrote
(`written`). A second run changes nothing (`changed: false`).

Flags: none.

Answers: its README's first paragraph. It warns of an alternative already
on, with the README's section on using both; gives the line to add if the
game's code never installs `shuyi::enabled_modules`, and the line for its
`formats()` if the module adds formats. A second run changes nothing
(`changed: false`).

Refuses:

- `SH0003`: a name that isn't built, with the names that are.
- `rules`, with nothing written: `SH3004` for a `crates/rules` it didn't
  wire, or uncommitted changes in a git checkout; `SH1002` for a game not
  laid out as `shuyi new` makes one.

### `run`

```text
shuyi run [steps] [--frames N] [--perf] [--perf-out <file.jsonl>] [--session <file> [--any-stamp]] [options]
```

Starts the game headless, plays the steps, runs N frames more.

Flags:

- Steps: `--script` (or `--keys`), `--pad`, `--act`, `--wait` and
  `--drop` ([steps](#steps)), and the held and pointer ones: `--down`, `--up`, `--pad-down`,
  `--pad-up`, `--act-down`, `--act-up`, `--hold`, `--point`, `--click`,
  `--click-text`, `--click-hit`, `--right`, `--double`, `--pointer-down`,
  `--pointer-up`, `--leave-pointer`, `--wheel`.
- `--frames N`: then runs N frames (1/60 s each) with no input.
- `--perf`: measures each frame and answers a summary of the times,
  `perf`.
- `--perf-out <file.jsonl>`: also writes every kept frame as a JSON line,
  from the project's folder, and implies `--perf`
  ([Perf traces](#perf-traces)).
- `--session <file>`: starts from a session record instead of the game's
  start options ([Session records](#session-records)).
- `--any-stamp`: plays a record another build or other content made too.
- `--watch`: `run --watch`, alone, is no operation of the contract: it
  starts the game's program in its window in a debug build, the folder
  `shuyi.ron`'s `assets` names (`assets` until it says) laid over its
  embedded files, and a file changed there reloads
  ([`formats.md`](formats.md#hot-reload)); it answers nothing and ends
  with the window.

Answers: the top screen, the screens, the scene, the frame as text, what
happened, the sounds, and the [log](#the-log);

- `dropped`: the plays the cue rules dropped, each one's frame, cue and
  why: `gap`, less than its cue's `min_gap_ms` after its last play that
  sounded; `copies`, while its cue's `max_copies` copies sounded;
  `voices`, while the manifest's `max_voices` copies sounded, each of a
  higher priority; `cut`, a copy that was sounding, stopped to make room
  for another play, under the cut copy's cue
  ([ADR-0139](adr/0139-cue-rules-decided-once-in-app-before-every-backend.md)).
  Each is under the sounds too, as the game asked for it; left out when
  there are none.
- `sounds_added`: the sounds the game added at run time and hadn't
  removed at the end, in cue order: each one's cue, rate, channels,
  frames and milliseconds, never its samples; left out when there are
  none.
- The modules the game installed with the hooks each declared
  (`before_update`, `draw_over`, `reloaded`), its state's types and its
  debug menu entries.

Refuses: `--json` with `--watch`.

### `scene`

```text
shuyi scene [steps] [--frames N] [--path <pointer>] [--shape] [--session <file> [--any-stamp]] [options]
```

As `run`, with another answer.

Flags:

- Steps, `--frames`, `--session` and `--any-stamp`: as `run`'s
  (`--script`, `--keys`, `--pad`, `--act`, `--wait`, `--drop`, `--down`, `--up`, `--pad-down`,
  `--pad-up`, `--act-down`, `--act-up`, `--hold`, `--point`, `--click`,
  `--click-text`, `--click-hit`, `--right`, `--double`, `--pointer-down`,
  `--pointer-up`, `--leave-pointer`, `--wheel`).
- `--path <pointer>`: answers one value of the scene's data instead, at
  that JSON Pointer (`/hero/x`).
- `--shape`: answers its data's JSON Schema
  ([The scene's data](#the-scenes-data)).

Answers: the scene or stage on screen, and the log.

Refuses: nothing.

### `replay`

```text
shuyi replay <record> [<other>] [--any-stamp]
shuyi replay --crash <report> [--any-stamp]
```

Re-runs a record by the game's rules. A record stamped with what made it
(`made`: the engine's version, the game's word for its build, the
fingerprint of its content) is checked against this build before
anything is compared. A record with no stamp, or a game whose tools give
none, runs with a limit saying so.

Flags:

- `--any-stamp`: runs a record another build stamped anyway, with a limit
  that a difference may come from the stamp.
- `--crash <report>`: replays a crash report's record instead
  ([below](#replay---crash)).

Answers: a state hash per step, and the first step where two runs
differ. The text shows each record's stamp. A panic in the rules stops
the run at its step instead of the program: the step has `panic` (its
`message` and `location`, `file:line:column`), its hash is the state as
the panic left it, the run has no `outcome`, and the answer is not ok,
with a limit `the rules panicked at step N of <record>: <message>`.

Refuses:

- `SH3007`: a record stamped by another build, naming each part that
  differs.

#### `replay --crash`

Replays the record of play a crash report holds
([crash-reports.md](crash-reports.md), its `record`) once, by the same
path and stamp check as `replay`: one run, no `first_difference`. `crash`
sets the report's panic (`reported`) beside the replay's (`replayed`, at
`step`), with `same_place`: the same line and column, in files whose
paths agree in their last three parts (`\` read as `/`), so a report from
a Windows build or a remapped one matches a replay on Linux. It is ok
when the record plays to its end without a panic, with the limit that
only the rules were replayed.

Refuses:

- `SH0001`: a second record, a wrong argument.
- `SH3018`: a file that isn't a crash report.
- `SH3019`: a report with no record.

### `clip`

```text
shuyi clip [<out.gif>] [steps] [--frames N] [--from N] [--to N] [--stride N] [--scale N] [--max-frames N] [--max-bytes N] [options]
```

Plays a replay with no window and writes the frames of a span of it as a
GIF that loops (ticket 3713). The replay is what `run` plays: the game
started headless as its start options say (its `--seed`, if it takes
one), the steps, then N idle frames. A headless run is exact, so the same
replay gives the same bytes. Each frame is painted as `frame_png` paints
one (`Session::play_painting`, the game's `Headless::with_picture`), and
the GIF's palette is exact: at most 256 colours a frame, never
quantized. It writes `clip.gif` in the project's folder if no
`<out.gif>` is given.

Flags:

- Steps, `--frames`: as `run`'s (`--script`, `--keys`, `--pad`, `--act`,
  `--wait`, `--drop`, `--down`, `--up`, `--pad-down`,
  `--pad-up`, `--act-down`, `--act-up`, `--hold`, `--point`, `--click`,
  `--click-text`, `--click-hit`, `--right`, `--double`, `--pointer-down`,
  `--pointer-up`, `--leave-pointer`, `--wheel`).
- `--from N`: the first frame painted, as `run` counts frames (`frames` in
  its answer); the run's first frame if it is earlier.
- `--to N`: the last frame that may be painted; the run's last if not
  given.
- `--stride N`: paints every N frames from the first, 1 to 600; each
  picture is shown for N frames' time, so the GIF plays at the game's
  speed.
- `--scale N`: pixels per console pixel, 1 to 8; the game's by default.
- `--max-frames N`: paints at most N frames, 1 to 600 (120 by default);
  the clip is cut there, and a limit names the first frame left out
  (`cut_at`). The cap is lowered so that the pictures held while it plays
  stay under 512 MiB (`compare` holds four of each frame's size), and the
  limit then says so.
- `--max-bytes N`: refuses a GIF over N bytes, at most 64 MiB (8 MiB by
  default), and writes nothing.

Answers: the GIF's file, size in pixels and bytes, `digest` (the SHA-256
of its bytes), the frames painted and the stride, `cut_at`; the frames
the run ran, and its top screen at the end.

Refuses:

- `SH0001`: a number out of its range, `--to` before `--from`, a span
  that holds no frame of the run, or a GIF over `--max-bytes`.
- `SH3001`: a game whose session paints no picture (no
  `Headless::with_picture`).
- `SH3004`: frames a GIF can't show exactly (more than 256 colours, or
  pixels not opaque), or a file that can't be written.

### `compare`

```text
shuyi compare [<out.gif>] --file <path> --field <name> --a <ron> --b <ron> [steps] [clip flags] [options]
```

Plays one replay twice, as `clip` does, one field of one of the game's
RON files set to `--a`, then to `--b`, before the game loads, and writes
the two clips side by side in one GIF, `a` on the left, 4 black pixels
apart (`compare.gif` if no `<out.gif>`). The runs start from the same
start options and play the same steps, so they differ only by the value:
the same value twice gives two identical halves. The field is set with
`shuyi_assets::ron_text::set_field`, which keeps the rest of the file's
text as it is, and the file is laid over the game's files
(`GameTools::session_edited`).

Flags:

- `--file <path>`: the RON file, its path in the game's files
  (`data/hero.ron`).
- `--field <name>`: the field, its structs' field names from the file's
  root joined by `.` (`hero.jump`, or `jump` at the root); a field that is
  missing is added.
- `--a <ron>`, `--b <ron>`: its two values, each one RON value (`3`,
  `(x: 1, y: 2)`).
- Steps (`--script`, `--keys`, `--pad`, `--act`, `--wait`, `--drop`, `--down`, `--up`, `--pad-down`,
  `--pad-up`, `--act-down`, `--act-up`, `--hold`, `--point`, `--click`,
  `--click-text`, `--click-hit`, `--right`, `--double`, `--pointer-down`,
  `--pointer-up`, `--leave-pointer`, `--wheel`),
  `--frames`, `--from`, `--to`, `--stride`, `--scale`, `--max-frames`
  and `--max-bytes`: as `clip`'s, in the input's `clip`.

Answers: the GIF as `clip` answers it; `same_pictures`, whether the two
runs painted the same pictures on every frame; and `numbers`, each number
of the scene's data at the end of each run by its JSON Pointer (`/hero/y`),
`a`'s and `b`'s, and whether they differ, those that differ first, at
most 200 (`differing` counts them all). With no scene at the end, the
numbers are empty and a limit says why.

Refuses: as `clip`, and `SH3002` for a file that isn't in the game's
files or isn't RON, or a value that isn't one RON value; `SH3001` for a
game whose tools don't offer `session_edited`.

### `verify`

```text
shuyi verify [--scenario <name>]... [--guide] [--complete]
```

Plays the scenarios of the game's play guide, `play.ron` at its root
(beside `shuyi.ron`; ticket 3475), each in a fresh headless game
(`GameTools::session`): its start options, then its steps, then each of
its expectations (`shuyi_cli::expect`) read at a JSON pointer into what
`run` would answer (`/top_screen`, `/screens`, `/scene/data/...`,
`/events`, `/frame`, `/log`). So whether the game does what it must is
the engine's verdict, which a CI step running `verify` judges again.

```ron
(
    about: "Eat food, grow, don't hit a wall or yourself.",
    win: [],                          // what holds once won; empty: never
    lose: [Is("/scene/data/over", "true")],
    scenarios: [
        (name: "starts at three cells", steps: [act("Confirm")],
         expect: [Is("/scene/data/length", "3"), Is("/top_screen", "stage")]),
        (name: "a wall ends it", steps: [act("Confirm"), wait(5.0)],
         expect: [Is("/scene/data/over", "true")]),
    ],
)
```

- A scenario's `start` is the game's start options
  (`[(flag: "--stage")]`), and its `steps` are a script's, as RON writes
  them ([Steps](#steps)): `keys("Enter Up")`, `pad("South")`,
  `act("Confirm")`, `wait(0.5)`.
- An expectation is `Is(pointer, value)` (a string without its quotes,
  anything else as the JSON it reads as: `3`, `true`, `null`),
  `Has(pointer)` (there, and not `null`), `Exists(pointer)` (there,
  `null` too) or `Holds(pointer, value)` (an array with that item, or a
  string with that text: an event, a word on the frame).
- `until` is reserved for ticket 3469's condition: a scenario with one
  fails, saying so. Wait with a `wait` step meanwhile.
- The controls are never written here: `--guide` lists them from the
  game's keymap.

Flags:

- `--scenario <name>` (`scenarios`): only that scenario, any number of
  times; every one if none.
- `--guide`: the guide as text instead (`guide`): `about`, each screen's
  actions with their default keys and buttons, from the keymap file
  (`GameTools::controls`, `Controls::listed`), how the game is won and
  lost, and each scenario in words. An agent reads it first.

Answers: each scenario played, in the file's order, with its `name`,
whether it `passed`, its `outcome` (`won` when `win` held at its end,
`lost` when `lose` did) and, for a failure, its first expectation that
didn't hold as the file writes it, why, the value `found` at its pointer,
and the `frame`'s characters, and the `limits` of its run, as `run`
says them (the frames after the game asked to quit, the log's dropped
lines, no scene). A scenario that couldn't play (an action the game
hasn't, a start option it doesn't take, a step that can't play, `until`)
fails with why and no expectation, and so does one in which the game
panicked, with the panic. A file of the game the engine refused while a
scenario played fails it, whatever its expectations say and whatever the
game did with the error: `why` names the file, line, code and message, then
what else failed. As for [`check`](#check), a file that also read well, or
isn't there, is no refusal; nor is a file the scenario's own `drop` step
hands the game, which is the player's. A game that asked to quit fails its scenario
unless an expectation reads `/quit` (`Has("/quit")` for a scenario about
quitting). A `drop` step's file is the project's, whatever folder the
tools run in, as for every operation ([Steps](#steps)), and one that
leads outside it through a link fails its scenario; a `play.ron` that is
such a link doesn't read. Over MCP, a client with tasks gets a task for
it, as for `playtest`. Ok only when every scenario
passed. A game with no `play.ron` passes with a line in `limits`.

`--complete` (`complete`; ticket 4002) plays every scenario, then checks
the game against its **ship bar**: each part a finished game has, read
through the game's tools (a fresh `session`, the scenarios' outcomes,
`controls`' screens, the audio manifest in the bundle `bake` gives,
`lang`, `export web`), never its code. `play.ron`'s `ship:` gives only the
game's own facts, each with a default; a file without it still reads.

```ron
ship: (
    title: "title",                  // the screen a fresh game opens on
    play: [act("Confirm")],          // from the title into play: actions, with a Confirm
    pause: [act("Cancel")],          // in play, these open...
    pause_screen: "pause",           // ...this screen (the engine's pause menu)
    pause_at: "/scene/data/paused",  // or the scene says so: a pause in place (none by default)
    settings: "options",             // the settings screen...
    rebinding: "key_bindings",       // ...and the one that rebinds the keys
    hud: ["/scene/data/score"],      // the HUD's values, in play
    restart: [act("Confirm")],       // once a scenario has ended a run, these start one
    levels: (at: "/scene/data/levels", min: 3),
    credits: "credits",              // the credits' screen
    not_ours: { win: "endless" },    // parts the game has none of, and why
    audio_file: "audio.ron",         // the audio manifest, in the game's files
    web_release: false,              // true: the web part is `export web --release`
),
```

Its parts, in the answer's `ship` in this order, each with `item`,
`passed` and, failed, its `code` and `why`: `title` (`SH2201`), `menus`
(`SH2202`), `pause` (`SH2203`), `settings` (`SH2204`), `hud` (`SH2205`),
`win` and `lose` (`SH2206`, `SH2207`: written, and a scenario ends so),
`restart` (`SH2208`: after the first scenario that ends, lost first,
neither end holds and the title isn't on top), `levels` (`SH2209`: a
number, or a list's length), `audio` (`SH2210`: `audio_file` names a music
cue and a sound cue), `credits` (`SH2211`), `placeholder` (`SH2212`: no
text of the game's languages, nor `about`, holds `{{` or `TODO`) and
`web` (`SH2213`: `export web` into `target/shuyi/verify/web` builds, a
release build with `web_release`, which needs `wasm-opt`).

`not_ours` waives what a game has none of: `win`, `lose`, `restart`,
`levels` or `rebinding`, as bare names, each with a reason. A waived part
isn't checked: it has `passed: true` and `waived: [{part, reason}]`.
`rebinding` waives only that screen of `settings`, which still needs
`ship.settings`. `verify --guide` prints them.

Ok only when every scenario passed and every part held. A part that plays
the game fails for a refused file too, as a scenario does. A failed part is
no error of the answer: its code is the part's, and `shuyi explain`
describes it.
`menus` takes actions, waits and clicks, with a Confirm or a click.

Refuses:

- `SH2001`: a `play.ron` that isn't a readable file of text, doesn't
  read (an unknown field, a step or an expectation misspelled), names a
  scenario twice or none, has a step that doesn't check (a key or button
  it doesn't know, a wait under 0), or drops a file outside the game's
  folder (an absolute path, a `..`): with its file and the scenario's
  line. `check` fails on it too. What only playing finds, a dropped file
  that isn't there or an action the game hasn't, fails that scenario
  instead, and `check` doesn't look.
- `SH0001`: a `--scenario` that names none of the file's;
  `--complete` with `--scenario` or `--guide`.
- `SH2214`: a `ship.not_ours` naming any other part, one with an empty
  reason, or `rebinding` while `ship.rebinding` names another screen.
  `check` fails on it too.
- `SH2001` too for a `ship:` whose steps don't check, or whose `hud` or
  `levels.at` isn't a JSON pointer.
- `SH3001`: a game whose tools don't offer a game to play
  (`GameTools::session`).

### `playtest`

```text
shuyi playtest [--stage <id> | --every-stage] [--entrant <name>]... [--tries N] [--seed N] [--turns N] [--threads N] [--time <seconds>] [--part <i>/<n>] [--report <file>] [--history <dir> | --no-history] [--brief] [options]
shuyi playtest --merge <report>... [--report <file>] [--history <dir> | --no-history] [--brief]
```

Each of the game's named bots (its entrants) plays N tries from the same
seeds; the game's checks say per bot whether it succeeded as often as its
band wants, judged with the share's 95% interval (`band 50–75% · 95%
40–58%`; ✓, ✗ too hard or ⚠ too easy when the whole interval is out, ~
maybe too hard or ~ maybe too easy when only the share is), compare
medians between bots, and check that one bot's share is at most so many
points over another's (a gap, ✓ or ✗, which never fails the run), and
check that a measure's `q`-th percentile (nearest rank) is within a band
(a quantile, which fails the run out of it). The
tries run on every core, each timed. The report never depends on the
thread count. It fails only when a bot falls under a check's floor or
out of a quantile's band. A
plan with no checks is a plain bot run (the grid template's, one bot): it
judges nothing, passes when every try played, and its text adds each
bot's outcomes counted and the spread of its turns and measures after the
line per try. A game that steps in time plays pilots, one a seat
(`shuyi_core::bots::tick`), each try's turns its steps, so `--turns 3600`
is a minute; a try's commands are its steps and its record a
`TickRecord`.

Flags (a number not given is the game's default: 100 tries from seed 0,
to turn 200, unless it says):

- `--stage <id>`: picks one of the game's stages (needed when it has
  several).
- `--every-stage`: plays each in turn, a report each.
- `--entrant <name>`: picks entrants or a group of them (the game's
  choice by default, all of them if it has none).
- `--tries N`, `--seed N` and `--turns N`: the tries, the first seed and
  the turn each stops at (a tick game's: the steps).
- `--threads N`: the cores the tries run on.
- `--time <seconds>`: stops after that many seconds with the seeds
  every entrant finished, in order, so the report is the one that many
  `--tries` give; `tries_played` says how many, and a limit says the
  time ran out (how many depends on the machine). With `--every-stage`,
  the stages it doesn't reach aren't played, and a limit names them.
- `--report <file>`: also writes the JSON answer to a file.
- `--history <dir>`: the history's folder.
- `--no-history`: keeps none.
- `--brief`: leaves out the line per try.
- `--part <i>/<n>` (`part`: `"2/3"`): plays the `i`-th of
  `n` equal parts of each stage's tries, for `--merge` to judge
  ([ADR-0299](adr/0299-a-playtests-part-leaves-its-job-as-a-report.md)).
  It passes when it played them, a floor missed or not, keeps no history,
  and its report has no try's `record`; `asked` has its own seed and
  tries, and `part`.
- `--merge <report>...`: plays nothing. It reads the `--report` files of
  one run's parts (`--part 1/3`, `2/3` and `3/3`, or seed ranges:
  `--seed 0 --tries 50`, then `--seed 50 --tries 50`), of one stage or
  `--every-stage`, and judges each stage's tries once, in seed order, by
  the first file's checks, so the checks, counts and `blocked` are those
  of one run. The summary items come from the game's plan, a try's time
  is weighted by each part's tries, `seconds` is summed, and `asked`
  has the first seed, all the tries and the first file's date and
  commit. It is one history record a stage, its `--report` merges again, and
  only the last part may be one `--time` cut: a limit says what it lacks.
  Give it no flag that says how to play.

Answers: `asked`, how the run was asked for (`turns`, `seed`, `tries`,
the game's `start` options, `date` and `commit`); every entrant's seconds per try, to the microsecond, and each
stage's wall time (`seconds`, to the millisecond) and `tries_played`:
the times change with the machine, and are never part of the report.
Each entrant's line carries the
plan's summary items (`won 83/100 · turns median 12`, its `summary`).
A plan may add lines of its own: `notes` on the stage, under its title,
and each entrant's `lines`, worked out from its tries, under its line
(`--brief` keeps both). Each is split at line breaks, and one equal to a
stage's title fails with `SH3002`. A merge makes them again from the
joined tries, and refuses parts whose `notes` differ.
Every run is kept as a JSON line in a history file per stage, entrants
and game options (`<stage>-<entrants joined by +>[-<options>].jsonl` in
`target/playtest-history/` under the project, or `--history`'s folder),
and the next run says what the last one found: after each entrant's line
`· was 47/100 succeed` (its first rate check, else its first summary
item, then each quantile check whose value moved, `· was p90 of turns
120`; `was` in JSON) and a line `previous <date> · commit <hash>`
(`previous`). In JSON each entrant has `outcomes` (its tries counted by
the outcome's name, its `Debug` up to its fields, `unfinished` for those
the turn limit stopped), `turns` and `measures` (each a `min`, `max`,
`total` and `mean`), `quantiles` (each measure's `[p10, p50, p90]` over the
tries that have it, nearest rank: the value at rank `ceil(q × n / 100)`),
and `tries`: each try's `seed`, `commands` (how
many were applied) and `record`, in the game's record format for
`replay`, left out when the game's plan keeps none. The history keeps no
try's `commands` or `record`. A plan that sets `keep_commands` to
`false` (a try of millions of turns) keeps each try's count of commands
and no record.

Refuses:

- `SH0001`, for `--merge`, naming the part (its number and file): a file
  that isn't a playtest report, has no result, no `asked` (an older
  `shuyi`: run it again), no stage or one twice, or tries other than it
  says it ran; parts that differ in the contract's version, the
  stage, the entrants, the turn cap, the start options, the checks or the
  commit; a stage one part has and another lacks; a seed in two parts;
  seeds no part has; a `--part` missing, which it names. Reports that all
  failed with one code fail the merge with it.
- `SH0001`, for `--part`: no such part, more parts than tries, or `--time`
  beside it.
- `SH3004`: a history folder that can't be written, or a report `--merge`
  can't read.

### `autobalance`

```text
shuyi autobalance [--stage <id>] [--entrant <name>]... [--tries N] [--quick N] [--budget N] [--time <seconds>] [--seed N] [--turns N] [--threads N] [--apply] [options]
```

The game's knobs change one of its stages, never its bots, until each of
its entrants succeeds as often as its checks' bands want
(`shuyi_core::autobalance_beating`). Each setting's tries run on every core and are judged once in seed order, so
what it finds never depends on `--threads`. The entrants whose tries cost
fewest commands play first, and once their rates alone put a setting no
nearer its bands than the best one, the others don't play it: it can't
win. It fails while a rate is outside its band.

Flags:

- `--stage <id>`, `--entrant <name>`, `--seed N`, `--turns N` and
  `--threads N`: as `playtest`'s.
- `--tries N`: the tries of the stage as authored and the one found.
- `--quick N`: the search's own runs (a fifth of `--tries`).
- `--budget N`: stops at N evaluations (100).
- `--time <seconds>`: stops after that many seconds, with the best
  setting seen: a limit says so, since that depends on the machine.
- `--apply`: has the game write the changed stage to its files.

Answers: the smallest change the search finds, each in the knob's own
words, why it stopped, and the reports before and after; with `--apply`,
the files written. The answer's `seconds` is the search's wall time, to
the millisecond, and `seconds_per_try` the time a try took on average
over every try the search played, to the microsecond.

Refuses: nothing.

### `import`

```text
shuyi import <file> [--kind K] [--print]
```

Reads a file through the format registry as every kind that knows it.

Flags:

- `--kind K`: reads it as that kind.
- `--print`: prints it.

Answers: what each kind read, or its errors.

Refuses: nothing.

### `patch`

```text
shuyi patch <file> [--ops <json | @file.json>] [--base <hash>] [--dry-run] [--print]
```

Edits a data file (3773): the one write path an agent, the editor and
`shuyi upgrade` share. The ops are a JSON list of RFC 6902 objects whose
`path` and `from` are JSON Pointers into the file's RON tree and whose
`value` is RON text, one value (`docs/formats.md`, *Editing a RON file*):

```json
[{"op": "replace", "path": "/hero/x", "value": "3"},
 {"op": "add", "path": "/items/-", "value": "\"key\""},
 {"op": "remove", "path": "/foe"},
 {"op": "move", "from": "/a", "path": "/b"}]
```

`copy` and `test` are refused by name. The file is from the project's
root, inside it. The ops are applied in order through
`shuyi_assets::ron_text::apply`; the new text is read as every kind that
read the old one, through the importers `import` uses, and a kind that
read it and doesn't now refuses the patch. A file no kind reads is only
checked to parse as RON, and `limits` says so. A kind reads a file on its
own, so what needs more stays `check`'s job: an `en.ron` placeholder that
names no action, the glyphs the font atlas must have, and rules across
files. The file is written to a
new temporary file beside it (made with `create_new`, never through a
link already there) that takes the file's permissions (its mode or
read-only flag; not its owner or its own access lists, which a new file
takes from its folder), its hash is
checked once more, and the temporary file is renamed over it. The second
check narrows the race with another writer to the moment between it and
the rename, which no file system closes for a rename: two patches of one
file at the same instant can both pass it.

A `.map` or `.dlg` file isn't RON: its kind reads it as a value
(`GridMap`, `DialogueFile`), and `patch` edits that value (3783, ADR-0084
§5). The value is printed as RON on one line (`ron::to_string`), the ops
apply to that text, and the kind reads the result back as its value and
writes it into the file's text, rewriting only what changed and keeping
its comments (`MapText::write_back`; `dialogue::write_scene` and
`remove_scene`, by each scene's id); the text written is then read as
above. So the pointers address the value, as `ron` prints it: a map's
`/name`, `/tiles/cells/12`, `/legend/names/'.'`, and a feature by its
tile as a struct, `/features/(x:1,y:8)`, not `(1, 8)` as the file writes
it; a dialogue's `/scenes/0/scene/steps/2/text`. With `--print` or
`--dry-run`, `value` answers the value the new text reads as (printed
too as a `value:` line), so a tool can read
the pointers' shape (with no ops, the value as it is). A dialogue's
`file`, `story`, `var_lines` and each scene's `file`, `line` and `lines`
follow from its text: an edit of them alone is refused, and with a
scene's content they are read from the text written. A dialogue's scenes
keep their order: a scene of a new id in the place of a scene gone
(the scene after the last one kept) is taken as that scene renamed, as
the patch's ops aren't read, only the value they give: it keeps its
lines and comments, its `@scene` line naming the new id, so a scene
replaced by another there keeps the comments of the one it replaced; a new scene is written after the scene
before it; a scene moved is refused. A scene removed goes with the
comments inside it, as a RON value removed does; its undo puts the scene
back without them. The undo of a value edited gives a file that reads
as the same value, but for what its text decides (a dialogue's line ids,
a scene's `line` and `lines`: a first scene removed and put back stands
a line lower), and its bytes where the writer kept the lines: a
dialogue line continued over several lines that changed is written on
one, and its undo writes it back on one; keep a copy of the file where
its layout matters. An edit whose undo wouldn't apply to the value
written, and be written back, is refused before anything is written
(an edit of a dialogue's `lines` beside its content). A value its kind
doesn't read or write is refused
(`SH0001`: a name that isn't a string, a field the kind doesn't have,
which would be dropped, a feature off the map, a legend whose names and
terrains disagree). The
engine's dialogue kind is edited so; a game's map kind is when it is
added with `Importers::map_kind` (unless the registry has a `map` format
already: that one reads its maps, and they aren't edited through their
value), and any kind of a game's whose text
isn't RON with `Importers::kind_written_back` and its own writer. The
engine's importers alone know no map kind (a map's terrains are the
game's), so outside a game a `.map` is refused as not RON (`SH3004`).
Through MCP, a `project` given that isn't found is refused, never
read as the session's folder (a `project` written as the session folder's
own path, as an omitted one is filled in, counts as none given; one that
reaches it another way, `sub/..`, counts as named), and a patch that wrote its file is never
sent again to a fresh server when the engine moved under the session.

Flags:

- `--ops <json | @file.json>`: the ops, or a file of them from the
  project's root; none answers the file's hash and writes nothing, a
  tool's way to get its `base`.
- `--base <hash>`: the hash of the bytes the tool read, the 64-bit
  `fnv::Hasher::sized` of the file as 16 lowercase hex digits (an
  answer's `hash`). A file whose hash isn't `base` is refused with
  nothing written. With none, the ops apply to the file as it is, and
  `limits` says no base was checked.
- `--dry-run`: writes nothing, and answers the new text.
- `--print`: answers the new text too.

Answers: `file`; `base` (the hash before) and `hash` (after); `changed`;
`written`; `kinds`, each kind that read it; `inverse`, the ops that undo
it, in the input's shape: a patch of its own, sent with `base` set to
`hash` (for `replace` ops alone on a RON file, the same bytes back; otherwise a file
that reads as the same value; it names the file by its path and its
bytes, not by its checkout, so a restored copy holding the same bytes
passes its `base` check too, though that copy's kinds may still refuse
its values); `text` with `--print` or `--dry-run` (with
no ops, only for a file a kind reads, or a `.ron` file that is RON);
`value`, for a file edited through its value, the value the new text
reads as, printed as RON, with `--print` or `--dry-run`; and
`errors`, a refused kind's problems with their lines (`ok` is false, and
nothing was written). When the new text reads as a kind the old didn't,
`limits` says that `inverse` may be refused by that kind.

Refuses:

- `SH0001`: a path outside the project, a link (give the file it
  names), a `shuyi.ron` (the project file, edited by hand), a file that
  isn't data (neither named `.ron` nor read by a kind of the game's
  formats: JSON reads as RON, and `.mcp.json` says what to run), a `base` that isn't a hash, an op `copy` or `test`, an op that
  fails (`op 1: …`, its index first).
- `SH1002`: a project file that is there and doesn't load, or a
  `shuyi.ron` between the folder and its project that isn't a file the
  lookup reads (a folder, a link that leads nowhere, one it may not look
  at): never read as "no project", or as the project above, either of
  which would make another folder the root.
- `SH3004`: a file that can't be read, that this process may not write,
  or that isn't RON.
- `SH3021`: a file whose hash isn't `base`, before the edits or just
  before the write.

### `bake`

```text
shuyi bake [--target <id>] [--out <file>] [--sheet <file>] [--content <folder>] [--audio <folder>] [--check]
```

Bakes the game's sources into one pack
([`formats.md`](formats.md#the-pack)); refuses sources with errors.

Flags:

- `--target <id>`: bakes for a target's profile.
- `--out <file>`: the pack's file.
- `--sheet <file>`: writes a PNG of each dithered picture beside its
  source.
- `--content <folder>`: bakes a folder of the project (an edition's
  content root) in place of the files the game's tools embed: the game's
  tool program (`shuyi.ron`'s `game`) is built with it as
  `SHUYI_CONTENT`, in the Cargo profile `shuyi-content`, and bakes; its
  answer is the answer, with a line in `limits` naming the folder
  (ADR-0101).
- `--audio <folder>` (with `--target`): writes there the sounds and music
  the game ships on the target (`GameTools::audio`), baked as the Playdate
  plays them, under `audio/` and `music/`, and `audio_files` counts them;
  no folder is made when the game's tools offer no audio. The folder is
  emptied first, so it must be new, empty, or one an earlier bake made
  (it holds `.shuyi-bake-audio`), neither is nor holds the project, a
  `.git` or a `Cargo.toml`, and is not named through a link and a `..`
  after it. With `--content`, the program built with the
  folder writes them (ADR-0102).
- `--check`: bakes nothing: it reads the pack at `--out` (or the default
  file) and proves it equal to the sources, every asset it bakes read
  equal from both and every other file the same bytes (`Bake::check`);
  with `--content`, against that folder's files.

Answers: what went in, the sizes, how long baking and loading took. For a
one-bit target, the pictures it dithered (`dithered`, for an artist to
check) and those the target's own files replaced (`replaced`). `spans`
names each folder the game lays first (`Bake::first`), in the order
named, with where its bytes start in the pack and how many they take
([`formats.md`](formats.md#the-pack)).

Refuses:

- `SH3004`: a `--content` folder that isn't one of the project; a sound
  that can't be read or decoded; with `--check`, a file that isn't there
  or isn't a pack of the game's stamp.
- `SH1002`: `--content` in a project with no `game` part.
- `SH3005`: a program that gives no answer.
- `SH0001`: `--audio` without `--target`.
- `SH3004`: an `--audio` folder that isn't to be emptied (see above).
  Nothing is removed until the arguments are checked, and `--check`
  removes nothing.
- `SH2007`: with `--check`, each difference, an error naming its file:
  the answer isn't `ok`, and no pack is made.

### `export`

```text
shuyi export <windows | linux | macos | web | playdate> [--out <dir>] [--release] [--run] [--edition <name>] [--without <feature>] [--with <feature>] [--recipient <id> [--label <text>] [--signing-key <file>]]
shuyi export --plan [--tag <tag>]
shuyi export --detect-recipient <file>
```

`--plan` needs cargo only when `app.version` isn't set; `--recipient` also needs the reveal
kit and `ssh-keygen`; `--detect-recipient` the ledger, and `ssh-keygen`
to check its signature.

#### Packaging

Runs `check --target` with the target's profile (`desktop` for
`windows`, `linux` and `macos`, `web` for `web`, `playdate` for
`playdate`) and refuses on any error; then builds the game's program with
the target's Rust triple and `shuyi.ron`'s `export.features`, and writes
its package into `--out`: `windows` a zip, `linux` a `tar.gz`, `macos` a
folder with one universal `.app` signed ad hoc, `web` the web build's
folder and its zip with `index.html` at the root. `export.targets.<target>`
replaces the package, the features and `beside` for one target, and is all the
`playdate` target reads of the part; a `beside` there is refused, as a `.pdx`
ships nothing beside. An edition's `beside` wins over a target's.

Every package carries `NOTICES.txt`, the `windows` and `macos` ones
`HOW-TO-OPEN.txt` for players, and each but `playdate`'s what
`export.beside` or its own target's `beside` names. A folder it ships under `web.music`'s or
`web.voice`'s path is where `web` copies those files from, once. The
desktop packages say who the game is, from
`shuyi.ron`'s `app` part: `windows` links the icon and a version resource
into the program (compiled by `windres` in `target/shuyi-export/`, never
shipped), the `.app` of `macos` is named after `app.name` and holds an
`Info.plist` with the id, the versions and the icon, and
`Contents/Resources/AppIcon.icns`, and `linux`'s `tar.gz` holds
`share/applications/<id>.desktop` and the icon at
`share/icons/hicolor/<n>x<n>/apps/<id>.png`. Without an `app` part they
carry none of it, and the report warns "no identity: shuyi.ron has no
`app`".

With `export.gpu: fast` (`any` by default), the `windows` program exports
the names NVIDIA's and AMD's drivers read and `linux`'s desktop entry says
`PrefersNonDefaultGPU=true`, so a laptop with two graphics chips runs the
game on the fast one
([what that costs](targets/desktop.md#which-graphics-chip)). The result's
`gpu` says `fast` where the package asks, and is absent where it doesn't.

Flags:

- `--out <dir>`: from the game's folder; `dist/export/<target>` by
  default.
- `--without <feature>`: leaves out one of `export.features` (or of an
  edition's list).
- `--with <feature>`: adds one the package has.
- `--edition <name>`: builds one of `shuyi.ron`'s `editions` instead, on
  any target: its `package` and `bin`, its `features` in place of the
  part's and the target's list, `--no-default-features` unless it says
  `default_features: true` (it always says), its `content` folder handed
  to the build as `SHUYI_CONTENT` (a build of no such edition runs
  without the variable), its `beside` and its `disclosure` in place of
  the project's; into `dist/export/<edition>/<target>` by default, named
  `<program>-<version>-<edition>-<target>`. On `playdate` an edition's
  `content` is the folder its pack is baked from (`bake --content`).
- `--release`: packed, remapped and stripped (below).
- `--run`: runs the package after writing it, on its own system.
- `--recipient`, `--label` and `--signing-key`: a recipient's copy
  ([below](#export---recipient)).

A `--release` export of `windows`, `linux`, `macos` or
`web` whose package has a `packed` feature ships the game's files baked
into one pack beside the program, `<package>.pack` (ADR-0110): before the
build it bakes the pack for the target's profile with the game's tools
(`bake --target <profile>`, of the edition's `content` if it has one),
proves it equal to its sources (`bake --check`), and builds the program
with `packed` on, which reads the pack in place of embedding the files;
the pack goes beside the program (in a `.app`, in `Contents/Resources`;
on `web`, beside `index.html`, which fetches it before the game starts),
`export-report.json`'s `pack` names it with its size, and the exposure
report lists it as one file of kind `pack` with each of its files, each
held to `disclosure` as a pack's file is. A debug export turns `packed`
on, and so bakes, only when its features name it. `--release` remaps the
build's paths; on `windows` and `linux` it keeps `<package>.debug` beside
the package, its symbols and line tables, and ships a copy stripped of
both (`objcopy --strip-all`); on `macos` and `web` the program is built
stripped. A release `web` export runs `wasm-opt`, and tries it on an
empty module before it bakes and compiles the game; with
`export.wasm_opt: optional`, one that is missing or fails is a warning,
and the binary ships as it was built. On Windows, a `wasm-opt.exe` that
would load another compiler's `libstdc++-6.dll` from `PATH` is run with
the folder of the GCC toolchain it fits (MSYS2's `mingw64`, else one on
`PATH`) first on its own `PATH`, and the export says so. A desktop target
builds on its own system.

Answers: `export-report.json` beside the package holds the answer's
result: the target, the profile, the version (`shuyi.ron`'s
`app.version`, else the package's), the sizes, what `export.beside`
copied, the check's warnings, the signing (`none`, or `ad-hoc` for
`macos`), the debug file and the edition. `exposure-report.json` beside
it (its shape is `export.exposure.json` in the schemas) lists what the
final package holds, read back after every copy: each file with its
kind, source, size and SHA-256, each file of each pack, the debug file,
whatever else is beside the package, the features and what it was built
from (the edition and its content root among it), with whether the
shipped program has no symbol table (`stripped`) and what a panic does
in it (`panic`: `unwind`, or `abort` on `playdate`).

Refuses:

- `SH3008`: an error of the check, listing them.
- `SH1002`: a debug feature, the package's (`link`, `debug-tools`,
  `capture`, the sound gates' probe) or the engine's (`shuyi-app/link`,
  `shuyi-platform/link`, `shuyi-ui/debug-tools`, `shuyi-app/capture`,
  `shuyi-platform/capture`, `shuyi-app`'s probe), in the arguments, or
  on in the build Cargo resolves before anything is prepared (`cargo
  tree`, its package, target and feature flags, normal and build
  dependencies) by a `default` list, a feature or a dependency, naming
  each, what it is and how it was reached; a resolution that fails; an
  id with no exporter, a `--with` the package lacks or a `--without` the
  list lacks; an export folder inside `web.dist`; a version number or
  build over 65535 on `windows`, naming `app.version` or `app.build`; an
  icon that can't be read, naming its file; a missing `export.beside`
  file, by its path, unless `optional`; on `web`, two files that would ship
  under one name of the music or voice folder, or names differing by case; a line of `disclosure` that can't
  match, before any build; with `--edition`, an edition it doesn't have,
  a content root that isn't a folder of the project, a `bin` the package
  lacks, a feature it both turns on and lists in `never_features`, or a
  build in which Cargo turns on one of its `never_features` (by a
  default, a feature or a dependency, naming it and how it was reached,
  before anything is built), and on `playdate`, whose library never keeps
  its default features, an edition with `default_features: true`; with
  `--release` packed, a project with no `game` part.
- `SH3011`: a file the build didn't make, by its path; with `--release`
  packed, a bake that fails, or a pack not equal to its sources, naming
  the first difference and how many there are; a release `web` binary
  that still holds a `name` or `producers` section.
- `SH3012`: with a `disclosure` part in `shuyi.ron`, a file or a pack's
  file it doesn't allow, a path it forbids, one of its canaries, or a
  file beside the package this export didn't make, naming each with its
  source; the package is removed.
- `SH3009`: with `--release`, a program that still holds one of the
  build machine's paths, and a pack whose index or any file it unpacks to
  holds one.
- `SH1003`: a missing Rust target or tool, with how to install it;
  without `wasm-opt`, with how to install it; with one that fails on the
  empty module, the command, how it ended in words, the last lines it
  printed and what to do. One that fails on the game's binary is `SH3011`.
- `SH3010`: `--run` on a target with no run step, as a target with no
  exporter does
  ([`targets-and-export`](../site/content/learn/book/targets-and-export.md)).

#### `export --plan`

Builds nothing: the packages a release of the game makes, and where CI
builds them
([ADR-0114](adr/0114-a-games-release-from-a-tag-one-plan-one-export-workflow.md)).
It takes no target and no other option, and runs no check. The
templates' `release.yml` reads its `build` entries as its matrix.

Flags:

- `--tag <tag>`: the release's tag.

Answers: `version` is the version the packages carry (`shuyi.ron`'s
`app.version`, else the package's, as `export-report.json`) and
`prerelease` whether it has a pre-release part (`1.2.0-beta.1`).
`exports` lists, for each target of `shuyi.ron`'s `targets` sorted by
id, each exporter that checks it in the order they are registered: its
`exporter`, its `profile`, the `host` it builds on in CI (`linux`,
`linux-arm64`, `windows`, `macos`), its `container` image or `null` (the
Steam Linux Runtime's for `linux`), and `ci`, `build` or `check-only`
with `why` (`playdate`: its SDK's license keeps it out of CI). A target
no exporter builds (`switch`) is a line in `limits`, not an error.

Refuses:

- `SH0001`: with `--tag`, a tag that isn't `v` and the version, naming
  both.
- `SH1002`: a version that isn't semantic.

#### `export --recipient`

A closed build's copy for one recipient
([ADR-0118](adr/0118-a-closed-builds-recipient-overlay-three-marks-a-signed-ledger-never-proof.md)):
a deterrent with circumstantial evidence, never proof. The package is
made and checked as without it; then it is copied into
`dist/recipients/<id>/<target>` (`<edition>/<target>` for an edition)
and the recipient's code (8 characters of Crockford's base 32: 32 bits
drawn from the key's SSH signature over the id and the package's
SHA-256, and a CRC-8) is written into the program's reserved field
(`shuyi::app::recipient`), the pack's layout (its files' order and the
bytes between them) and the picture's two lowest bits of each color,
keeping its palette. The copy is packaged again (on `macos`, signed
again there), held to `disclosure` as the package is, with its own
`export-report.json` and `exposure-report.json`, and an entry is added to
`recipients.ron` beside the kit, signed with the key in
`recipients.ron.sig` (`ssh-keygen -Y sign -n shuyi-recipients`).

Flags:

- `--recipient <id>`: the recipient.
- `--label <text>`: the recipient's label in the ledger.
- `--signing-key <file>`: from the game's folder, else
  `SHUYI_SIGNING_KEY`.

Answers: `recipient` names the id, the code, the copy's folder and
package, the SHA-256 of the package (`build`) and of the copy
(`overlay`), the marks, the ledger and a `note` that a mark is
circumstantial evidence.

Refuses:

- `SH1002`, before anything is built: a build that isn't `--release` or isn't packed (a `packed`
  feature); a target other than `windows`, `linux`, `macos` and `web`; a
  project whose `export` part names no `overlay_picture` (a picture in
  the pack, with at least seven colors); an id that isn't 1 to 64
  letters, digits, `.`, `_` and `-`; a signing key that isn't there; a
  reveal kit (its `reveal` part's `out`, else `dist/reveal`) that doesn't
  verify; `--label` or `--signing-key` without `--recipient`; and
  later a picture with too few colors, and a ledger that doesn't verify
  or that another key signed.
- `SH1003`: signing a `macos` copy elsewhere than on `macos`; no
  `ssh-keygen`.

#### `export --detect-recipient`

Builds nothing: reads a file from the game's folder (a package's zip,
`tar.gz` or folder, a program, a pack or a PNG) for a recipient's marks.
It takes no target and no other option.

Flags:

- `--detect-recipient <file>`: the file to read.

Answers: `marks` lists each it read (`mark`: `program`, `pack` or
`picture`; `file`; `code`, or `null`; `said`); a picture whose pixels
are the game's own (`assets`/`overlay_picture`) holds none. `codes` are
the codes they name, `recipients` the ledger's entries for them,
`ledger` the ledger read, `signed` whether its signature verifies
against its `signer` (`null` with no signature), `verdict` "no mark
found" or the code the marks name (or that they name several), and
`note` that a match is circumstantial evidence, never proof.

Refuses: nothing.

### `crash`

```text
shuyi crash <report> [--symbols <file>]
```

Reads a crash report (the `crash-<when>.ron` a game's panic hook writes,
[crash-reports.md](crash-reports.md)), in `shuyi` itself.

Flags:

- `--symbols <file>` (`symbols`): names the frames from the debug file of
  the report's build (`<package>.debug`, from the same folder): each
  frame's `function` (from its debug information, else its symbol
  table), `file` (by the build's remapped names: `/cargo/registry/...`,
  the package's name) and `line`, looked up 1 byte before its return
  address, an inlined function a frame of its own before its caller at
  the same offset.

Answers: its message, place, thread, time, the engine's, the game's and
the target's versions, the frame, the top screen, the log, std's
backtrace, `has_record` (whether `replay --crash` can replay it), and
`frames`, the stack innermost first, each an `offset` into the program
(sixteen hex digits; none in another module). Ok when the report reads;
`limits` says when there is no `--symbols` (the frames are offsets), how
many frames fall outside every function (the debug file may be from
another build), and when a report has no frames (macOS, the web, older
than them).

Refuses:

- `SH3004`: a report or debug file that can't be read.
- `SH3018`: a file that isn't a crash report.
- `SH3020`: a debug file that isn't a program (PE or ELF).

### `doctor`

```text
shuyi doctor
```

Checks Rust, Cargo, rustup's targets, MSYS2's linker, `windres` (for
`export windows`, the program's icon and version resource;
`x86_64-w64-mingw32-windres` if found, else `windres`) and `objcopy`
(for `export --release`) on the Windows GNU toolchain, on Linux the C
linker, `pkg-config` and the system libraries the backend links and
opens, on macOS Apple's Command Line Tools (`xcode-tools`), and the web
target.

Flags: none.

Answers: how to fix each (`help`), and for a failed check that isn't
optional the one command that installs it (`install`, or null): rustup's
installer with the working folder's `rust-toolchain.toml` toolchain,
`rustup target add`, MSYS2 through `winget` and its `pacman`, the
game's `scripts/setup-linux.sh` or the distribution's package manager,
or `xcode-select --install`. `shuyi setup` lists them, and with `--yes`
runs them in order (ticket 3582). The script is the Linux rows' command
only when the working folder's copy is the engine's own (the template's,
its line endings made `\n`); any other file, or one that can't be read,
gets the package manager's line, and `shuyi setup` says it passed over
the script. With `--yes`, setup runs the engine's copy this `shuyi`
embeds, never the file it compared, so a script changed after the check
never runs with `sudo` (ticket 3591). Every `pacman` that setup runs
refreshes and upgrades with its install (`-Syu --needed --noconfirm`),
as pacman supports no partial upgrade; on MSYS2 it runs `-Syu
--noconfirm` twice first, the second run finishing an update of MSYS2's
own core. On apt, both the script and the
package manager's command go on when one apt source fails its
`apt-get update`, and the install says what is really missing (ticket
3952). As optional checks (`optional`)
that never fail it: `gh`, which only `shuyi repos` needs, `ssh-keygen`,
which it and `export --recipient` need, `blender`, which only `blender
run` needs (found as `blender run` finds it, without `shuyi.ron`, with
its version), `wasm-opt`, which only a release web export needs (run on
an empty module as the export runs it: missing, broken with why, or its
version and the folder it needs first on its `PATH`), and, in a git
checkout, the disk
its worktrees take: `git-hooks`, whether `core.hooksPath` names the
checkout's `scripts/git-hooks` when it has one (its help gives the
`git config` line only where the rule of `crates/cli/src/git_hooks.rs`
would set it, and else says the developer's hooks are kept, ticket
3975), and on Windows
`target-compression`, whether its `target/` carries NTFS compression (it
reads the attribute and compresses nothing; the help is the `compact`
line the template's `post-checkout` hook runs).

Refuses: nothing.

### `blender`

```text
shuyi blender run <script.py> [--out <dir>] [--seed <n>]
```

Runs a game's Blender Python script in Blender, headless, as an outside
program: Blender is GPL, so the engine never links it and ships no
script that calls its API; the script is the game's own file
([ADR-0227](adr/0227-blender-runs-outside-the-engine.md)). Blender is
`shuyi.ron`'s `blender:` (a path from the project's root), else
`blender` on `PATH`, else the usual install folders (on Windows each
`Blender Foundation\Blender <version>`, the newest first, then Steam's;
on macOS `/Applications/Blender.app`; on Linux `/snap/bin` and
`/opt/blender`). It runs `--background --factory-startup
--python-exit-code 1 --python <script> -- --out <dir> --seed <n>` with
`PYTHONHASHSEED=0`, from the working folder: the script reads its
folder and seed after `--` in `sys.argv`.

A script promises each file it writes with a line `# shuyi-output:
<file>`, a path under `--out`. The run removes those files first, so
one left by an earlier run never passes.

Flags:

- `--out <dir>`: the folder the script writes into, made if missing;
  the script's folder unless given.
- `--seed <n>`: the seed the script reads; 0 unless given.

Answers: the Blender it ran (`blender`) and its version, the arguments
(`args`), its `exit_code`, each promised file written (`outputs`: its
path, `bytes` and `sha256`, so two runs compare by their hashes), the
log's tracebacks (at the script's line they last went through) and
error lines as `problems`, its warning lines (`warnings`) and its last
200 lines (`log`). A promised `.glb` or `.gltf` is checked for glTF 2.0
(the GLB header, `asset.version`); until the engine loads meshes
(ticket 3102) that is all, and a limit says so. A script that promises
nothing gets a limit too.

Refuses:

- `SH0001`: a command other than `run`, no script, or a promise that
  names no file under `--out`.
- `SH1012`: no Blender found, or `blender:` names a file that isn't
  there.

Fails (`ok: false`, with the answer): `SH3024` when Blender exits with a
failure or its log has an error line, `SH3025` when a promised file
wasn't written, `SH3026` when a glTF isn't glTF 2.0.

### `sfx`

```text
shuyi sfx <preset | file.sfx.ron> [--seed N] [--out <file.sfx.ron>] [--wav <file.wav>]
```

A sound effect (`.sfx.ron`, [formats](formats.md#sound-effects-sfxron))
from one of the engine's presets, or read from a file.

Flags:

- `--seed N`: varies a preset.
- `--out <file.sfx.ron>`: writes its text, making its folder.
- `--wav <file.wav>`: writes its render, making its folder.

Answers: its text (`text`, in the form the engine writes, a preset's with
a line naming it), how long it plays (`length_ms`), its samples and its
loudest one (`peak`), every preset's name, or a file's problems with
their lines (`ok: false`, nothing written); what it wrote, in `written`.

Refuses:

- `SH0001`: an unknown name, listing the presets.

### `voice`

```text
shuyi voice make [--only <clip>]
shuyi voice setup [--yes] [--cuda]
```

The game's voice clips, made by Qwen3-TTS run as a separate program on
this machine ([ADR-0228](adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md)).
`make` runs on the game: its tools give the clips' folder, the manifest's
name and the clips its plan wants, each with its cast voice
(`GameTools::voices`, built with `GameVoices::from_plan` over the game's
`Cast<VoiceSettings>` and `voice::plan`). It runs the program once for
each clip whose words, direction, voice (its name, settings or sample)
or model changed, or whose file is gone; removes the clips it made that
the plan no longer wants; and writes `made.ron`, its record, and the
game's voice manifest beside the clips.

Flags:

- `--only <clip>`: makes this clip again, up to date or not: its file
  from the clips' folder, or its line id for each of the line's clips.
  Nothing is removed.
- `--yes` (`setup`): the person's yes to the download, which `setup`
  otherwise asks for at a terminal and refuses without one.
- `--cuda` (`setup`): installs PyTorch's build for CUDA 12.8 first.

`setup` is the CLI's alone and needs no project: it says what it
downloads (the model at its pinned revision, about 4.5 GB, and the
Python packages) and where it installs them, outside any project
(`SHUYI_VOICE_HOME`, else the system's cache folder). `doctor`'s
optional `voice-model` check says whether it is installed.

Answers: the model and its revision, the clips' folder, the clips made
with why (`new`, `asked`, `words`, `voice`, `model`, `gone`), how many
were up to date (`kept`), the files removed and the two files written.
The MCP tool is marked destructive: it replaces clips and removes the
ones it made, inside the game's voice folder.

Refuses:

- `SH0001`: `--only` names no clip the plan wants.
- `SH1003`: Qwen3-TTS isn't installed at the pinned revision (run
  `shuyi voice setup`), or the voice program failed on a clip: the clips
  before it are kept and recorded.
- `SH3001`: the game's tools don't give `voices`.
- `SH3004`: a sample, the record or the manifest can't be read or
  written.

### `explain`

```text
shuyi explain [<code>]
```

Every problem code, or one code's page: what it means and how to fix it
([below](#problem-codes)).

Flags: none.

Refuses: nothing.

### `docs`

```text
shuyi docs <words…> [--limit N] [--kind learn|skill|example|code|guide|module]
shuyi docs --read <path>[#anchor]
```

Searches the engine's docs as this `shuyi` embeds them
([below](#searching-the-docs)).

Flags:

- `--limit N`: the best N hits (8; at least 1, at most 50).
- `--kind learn|skill|example|code|guide|module`: only hits of those kinds.
- `--read <path>[#anchor]` (`read`): instead of a query, the file at a
  hit's `path`, or with `#anchor` its section, from its heading to the
  next of its level or higher ([below](#searching-the-docs)).

Answers: each hit with its `kind`, `title`, `path` in the engine's
repository, `anchor`, the Learn page's twin `url`, an integer `score` and
an `excerpt`, and the rows of the "how do I" table the query asks
(`how`), three at most. With `read`, `text` alone holds the file or
section; without it `text` is null. No hit passes, with a limit line; so does a weak
match, with one that names the words it lacks.

Refuses:

- `SH0001`: an empty query, or one of common words alone; `read` with a
  query, `limit` or `kinds`; a `read` of no path or anchor, naming the
  nearest three.

### `changes`

```text
shuyi changes [--from <sha | X.Y.Z>] [--to <sha | X.Y.Z>] [--feed <file | URL>] [--max-bytes <n>]
```

What changed in the engine since the game's pin, from the
[change feed](change-feed.md)
([ADR-0171](adr/0171-a-game-reads-the-change-feed-with-curl-from-its-pin.md)),
in `shuyi` itself: no game program is needed.

Flags:

- `--from <sha | X.Y.Z>` (`from`): the engine the game has. Without it,
  the engine's pin in the `Cargo.lock` of the first folder from here up
  that has one: a sha (`git+` sources) or a release (`registry+`,
  `sparse+`). A sha, or a prefix of 7 hex digits at least, is found in
  every entry's `commits`; a version `X.Y.Z` is the commit tagged
  `vX.Y.Z`.
- `--to <sha | X.Y.Z>` (`to`): the engine to move to, found the same way;
  without it, the feed's newest commit.
- `--feed <file | URL>` (`feed`): the feed, a file from here or a URL;
  without it, `https://shuyi.dev/changes/changes.json`,
  fetched with `curl -fsSL --compressed`, given up on after 30 seconds
  under 1 kB a second (or to connect). A `curl` that can't decompress is
  asked again without `--compressed`.
- `--max-bytes <n>`, 2000 or more: the most bytes the text may have,
  the limits after it included (below). The JSON, and MCP's answer, are
  always whole.

Answers: `from` (the pin's full sha), `to`, `quiet` (the entries of the
range with nothing a game sees, counted and not listed) and `entries`,
oldest first: each entry after the one holding the pin up to the one
holding `to`, and the pin's own when the pin isn't its last commit
(`partial: true`). Each has its `from`, `to`, `version`, `prs` (of its
commits in the range), `subjects` (the commit's subject, `[2001] …
(#10)`, of each ticket its lines and migrations name), `api`, `breaking`, `behaviour`, `migrations` and
`defaults`,
each migration with `found`: every place one of its `find` strings occurs
at word boundaries (an end of the string that is `_`, a letter or a digit
has none beside it) in the game's `rs`, `toml`, `ron`, `dlg`, `map`, `sh`,
`ps1`, `yml`, `yaml`, `js` and `html` files of UTF-8 and up to 1 MB
(`file` from the root, `/`-separated, 1-based `line` and `column` in
characters, and the line's `text`; `*.rs` and `*.toml` files first; `target/`, folders starting with `.` but `.cargo/` and `.github/`,
and a folder with its own `[workspace]` are skipped). The text says a
migration with no `find` string wasn't searched. An entry's `defaults` are
the lines of the game's `Cargo.toml` files that turn a crate's default
features off and don't name a feature a `Behaviour:` line says those
gained (`` default features gain `x` ``, ticket 3798): each the `file`, the
`line` of `default-features = false`, the `crate` and the `feature`, in
`[workspace.dependencies]` and every `dependencies` table (a member's
`workspace = true` counts the features it adds, and the site is the
workspace's line). A sha in no entry is placed by asking GitHub's
compare API of the feed's `repo` (ADR-0219), through `curl` with
`GITHUB_TOKEN` as a header on its input when set, sent to
`api.github.com` only: ahead of the feed's newest commit and on `main`,
it is past the feed's end (`SH3022`); behind its first commit, older
than the feed, and a `from` there lists every entry, with a limit;
anything else is off `main` (`SH0001`); no answer is `SH3023`. Ok when no
listed entry has a `breaking` or `behaviour` line, an API line or a call
site; a limit says the API's lines carry no call sites, and an answer
without `to` has a limit naming the feed's end (`the feed ends at
d67df23f5df3, 2026-12-05`). The text is Markdown: a first line `the engine: <from> to <to>, N
entries (M quiet)`, then, over every entry, what the game must act on
first ([ADR-0338](adr/0338-changes-says-breaks-first-in-a-limit.md)): the
`Breaking:` lines, the `defaults`, the migrations with a call site, the
`Behaviour:` lines and the other migrations, each pull request's lines
under its number and subject; then `## API`, where derived and automatic
impls and repeated lines are one count per crate. With `--max-bytes`, the
first lines and migrations that fit are kept, each whole, and the end says
how many of each kind were left out and the command that prints them.

Refuses:

- `SH0001`: a pin the lock can't give (a path checkout, engine crates at
  two pins, no lock), each naming `--from`; a `--from` or `--to` of
  neither shape, or a release the feed has no commit for; a sha GitHub
  finds off `main` or off its first-parent line (naming the merge commit
  to give); a `--to` older than the feed (naming its first commit) or
  than the pin.
- `SH3022`: a sha on `main` past the feed's newest commit (the pin,
  `--from` or `--to`), naming that commit, its date and how far past it
  the sha is. Nothing is listed until the site publishes.
- `SH3023`: a sha in no entry that GitHub couldn't place (no network, a
  rate limit, a sha it has no commit for, a `repo` not on GitHub),
  naming the argument and the feed's first and newest commits; its help
  says what to check.
- `SH3004`: a feed that can't be fetched (naming the URL) or read; one
  whose `schema` isn't 1 says to update the engine's tools.

### `attach`

```text
shuyi attach <host:port> --token <t> [steps] [--frames N] [--screenshot <file.png>] [--log-since N] [--perf-since N] [--perf-follow <file.jsonl> [--for S]] [--perf-snapshot]
```

Reaches a debug build already running in its window
([below](#attaching-to-a-running-build)), its steps played as a
player's input.

Flags:

- `--token <t>`: the build's token.
- Steps: `--keys` (or `--script`), `--pad`, `--act`, `--wait` and
  `--crank` ([steps](#steps)), and `--down`, `--up`, `--pad-down`,
  `--pad-up`, `--act-down`, `--act-up`, `--hold`, `--point`, `--click`,
  `--click-text`, `--click-hit`, `--right`, `--double`, `--pointer-down`,
  `--pointer-up`, `--leave-pointer`, `--wheel`.
- `--frames N`: then lets N frames pass.
- `--screenshot <file.png>`: writes the window's picture.
- `--log-since N`: its [log](#the-log) lines numbered N or more.
- `--perf-since N`: adds its frames' records numbered N or more, `perf`,
  with `perf_next` and `perf_summary`.
- `--perf-follow <file.jsonl>`: writes each new frame's record to the
  file as the build runs, and answers their summary
  ([Perf traces](#perf-traces)).
- `--for S`: follows for S seconds (10).
- `--perf-snapshot`: a heap snapshot with the records.
- `--serve`: runs the bridge a web build's page dials instead (below).

Answers: its frames, phase, screens, top screen, whether it is
suspended, focused or quit, its frame as text, its log lines, each with
its `seq`, and `log_next`, the next `--log-since`.

Refuses: nothing.

```text
shuyi attach --serve [--port P] [--origin <url>]
```

The bridge a web build's page dials out to
([below](#a-web-build)): it listens on `127.0.0.1:P` (0, the default,
takes a free port), prints the hash to open the page with first, then a
line when the page or a client comes or goes, until it is stopped. It
answers no operation and has no `--json`.

- `--origin <url>`: one more origin the page may be served from, beside
  `http://127.0.0.1` and `http://localhost` at any port.

### `schema`

```text
shuyi schema [<name> | --out <dir>]
```

The contract's JSON schemas ([The schemas](#the-schemas)).

Flags:

- `--out <dir>`: writes them all to a folder.

Answers: every schema, or the one named.

Refuses: nothing.

## The answer

Every operation answers with the same shape, `Answer<T>`:

```json
{
  "contract": 62,
  "op": "scene",
  "ok": false,
  "result": { "frames": 0, "top_screen": "title", "scene": null, "log": [], "session": null },
  "error": null,
  "code": null,
  "help": null,
  "limits": ["no scene: no stage is open (the top screen is `title`)"]
}
```

- `contract` is the contract's version: it rises only on a break
  ([What the version promises](#what-the-version-promises)).
- `ok` is the verdict: nothing found by `check`, two runs that agree, a
  game made, a toolchain complete, a scene found. `run` passes when it
  ran.
- `result` is what the operation found or made. It is absent when the
  operation could not run, and `error` says why ("the game's tools don't
  offer playtest (GameTools::playtest_plan)").
- `code` is the error's problem code (`SH3001`), and `help` how to fix
  it ([Problem codes](#problem-codes)). An answer that ran and failed on
  the setup has them too (`doctor` with a failed check: `SH1003`). A
  problem in a file (`check`'s and `import`'s `errors`) has its own
  `code` and `help` when its class has one.
- `limits` says what the operation could not determine: frames after the
  game quit, a stage that isn't open, a record that ran twice in one
  process only, a kind printed without a writer of our text format.

`shuyi <op>` prints the answer for people; `--json` prints it as one JSON
document. The exit code is 0 when `ok`, else its code's class's: 1 when
it ran and failed, 2 for wrong arguments, 3 for a setup to fix (with
`--json`, a failed answer with the error, its code and its help).

## The log

`run` and `scene` answer with the game's log, `log`: what the engine
and the game logged while it ran (settings it couldn't read, a voice
manifest it refused, a game's own lines), oldest first. Each line is:

```json
{ "frame": 0, "level": "warn", "category": "storage", "text": "settings: unreadable: …, using the defaults" }
```

- `frame` is the frame it was logged in. Frames count from 1; 0 is
  before the first (what the game logged as it started).
- `level` is `error`, `warn`, `info` or `debug`; the log keeps `info`
  and more serious.
- `category` is what it is about: `assets`, `audio`, `input`,
  `screens`, `storage`, `platform`, or `game` for the game's own lines.
- `text` is English, never translated.

The log keeps the last 500 lines. When it dropped older ones, `limits`
says how many. For people, `shuyi run` and `shuyi scene` print the
warnings and errors.

## The scene's data

`run` and `scene` answer the scene on screen, `scene`: its `screen`, its
`kind` (`grid map`), its `text` (a grid map's tiles, units and cursor,
for people and snapshots) and its `data`, the value the game names as
serde writes it, by default its stage's whole state
([ADR-0084](adr/0084-one-description-of-a-games-types.md)
§8). Hello, Grid's, after `--script "Enter"`:

```json
{
  "map": { "width": 12, "height": 10, "cells": [1, 1, 1, "…"] },
  "goal": { "x": 10, "y": 1 }, "hero": { "x": 1, "y": 8 }, "foe": { "x": 9, "y": 7 },
  "side": "Hero", "turn": 1, "rng": { "state": 11161317672047027862, "inc": 109 },
  "outcome": null, "commands": 0
}
```

An enum is written as serde writes it: `"side": "Hero"`, and an ended
stage's `"outcome": { "Won": { "turn": 3 } }`.

- `scene --path <pointer>` answers only the value at that JSON Pointer
  (RFC 6901) in the data, `value`: `--path /hero/x` answers `1`, and
  `/outcome/Won/turn` the turn a won stage ended on. The answer leaves
  the scene out. A pointer that names nothing fails with `SH0005`, and
  its message names the pointer and the keys of the deepest object it
  reached (``no value at `/hero/z`: /hero has the keys x, y``). On the
  command line, a pointer that Git Bash rewrote into a path under Git's
  folder is read back, and the answer's `limits` says so
  ([SH0005](../crates/cli/errors/SH0005.md)).
- `scene --shape` answers the data's JSON Schema, `shape`, in serialize
  mode, as the game derived it (`schemars::JsonSchema`): every key the
  data may hold, and each enum's variants. A game that builds its data
  without `Scene::with_data` answers no shape, and the limits say so.

Both work with the other options of `scene` and with `--json`, and
MCP's session `scene` takes them as `path` and `shape`. `run` takes
neither: it answers the whole scene.

A game names its data with `Scene::new(screen, kind, text).with_data(&value)`,
where `value` is `Serialize` and `JsonSchema`. To add what lives on its
screen and not in its state, it names a small struct of its own that
holds the state with `#[serde(flatten)]` beside them (Hello, Grid's
`StageData` adds `commands`). Its types derive `JsonSchema` under its
`tools` feature, which turns on `shuyi/schema`, so a shipped game builds
no schema.

## Perf traces

A debug build measures each frame: how long its parts took, the spans
the game marked around its own code with `ctx.span("ai", |ctx| …)`, and
the heap. The last 600 frames are kept. Agents read them four ways, as JSON
lines: `run --perf`, MCP's `perf`, a running build's frames over the
live link (`attach`, and MCP's session attached to it), and a running
build's trace file.

Each line of a trace is one object, tagged by `kind`: a `frame`, a heap
`snapshot` or a `diff` ([What holds the heap](#what-holds-the-heap)).
Most lines are frames:

```json
{"kind":"frame","frame":12,"times":{"update_us":310,"draw_us":420,"paint_us":610,"present_us":15800,"frame_us":17200},"spans":[{"name":"ai","start_us":40,"us":250,"depth":0}],"spans_dropped":0,"heap":{"live_bytes":4194304,"peak_bytes":4521984,"allocs":12},"input_us":16900}
```

- `frame` is the frame's number: frames count from 1.
- `times` are whole microseconds: `update_us` the input, the modules'
  `before_update` and the screens' update; `draw_us` the drawing;
  `paint_us` painting the frame into the window; `present_us` the time
  from the end of the last frame to the start of this one (the buffer
  swap and the wait for vsync, 0 on the first frame measured);
  `frame_us` all of it, never less than the four.
- `spans` are the game's `ctx.span` calls that ended in the frame, in
  the order they ended (an inner one before its outer one): `name`,
  `start_us` from the frame's start, `us` long, and `depth`, how many
  spans it was inside. A frame keeps 64; `spans_dropped` counts the rest.
- `heap` is the heap at the frame's end, in bytes the program asked for
  (never the allocator's own overhead): `live_bytes` allocated and not
  yet freed, `peak_bytes` the most at once since the program started
  (exact while one thread allocates and frees in a frame; with more,
  within 64 KiB for each thread that does, ADR-0263),
  and `allocs` the allocations and reallocations in this frame. It is
  left out where the heap isn't counted.
- `input_us` is the input latency of the frame before, left out unless
  that frame read input: from its start, when it read the input, to the
  start of this one, when the swap that showed it was over. What the input
  waited before a frame read it isn't in it: at most the time between two
  frames.

**The heap is counted in every debug build** of a game and of its tool
program, by a counting allocator the engine turns on, and in no release
build. It counts the whole program, every thread's allocations; the
limits say so when the tool program ran another thread beside the game.
A release tool program, or a game that opted out, has no `heap`, and
the limits say "the heap isn't counted". A game with a
`#[global_allocator]` of its own opts out (a program has one) in its
`.cargo/config.toml`:

```toml
[target.'cfg(all())']
rustflags = ["--cfg", "shuyi_no_heap_count"]
```

`cfg(all())` is every target: Cargo adds these flags to those a new
game's file has for Windows, where it would leave out the flags under
`[build]`. A `RUSTFLAGS` variable replaces them all.

**Times are this machine's**, and from an unoptimized build unless it
says otherwise: compare two runs on the same machine, never numbers
across machines. A build without debug tools measures nothing, and the
answer's `limits` say so. A time never changes what the game does: a run
plays the same with perf on and off.

**`run --perf`** answers `perf`, a summary of the kept frames: `frames`,
`dropped` (older frames no longer kept), a spread each (`p50`, `p99`,
`worst` and `mean`, in microseconds) for `frame`, `update`, `draw`,
`paint` and `present`, and for `input` (the frames' `input_us`; null where
no frame read input), the five `spans` with the most time (`name`,
`count`, `total_us`, `mean_us`, `worst_us`), and `heap`, where it was
counted: `peak_bytes` (the most over the kept frames), `live_bytes` (at
the last frame's end) and `allocs`, a spread of the allocations per
frame. With `--perf-out perf.jsonl` it writes every kept frame as a
line, oldest first, and `file` is the file's absolute path. For people
it prints one line: `perf: 600 frames, frame p50 1.2 ms p99 3.4 ms worst
8.0 ms; input p50 16.9 ms worst 51.2 ms; span ai 0.8 ms mean; heap peak 4.1 MB`.

**A session, as a stream.** MCP's `start` measures every session. After
each `step`, `perf` with the last answer's `next` as `since` answers the
frames since the last read. After `reset` or a new `start` the numbers
start again: a `since` past the session's last frame answers no records,
`next` 0 and the limit "read from 0".

**A running build, over the link.** A build listening for `attach`
([Attaching to a running build](#attaching-to-a-running-build)) answers
its frames' records by number too:

- `attach … --perf-since 0` adds `perf`, the kept records (at most
  600), `perf_next`, the `--perf-since` of the next read, and
  `perf_summary`, their summary as `run --perf` answers it; when older
  frames were no longer kept, the limits say how many.
- `attach … --perf-follow perf.jsonl --for 30` follows the build
  instead: every 100 ms it reads the frames since its last read (from
  `--perf-since`, or else from the build's next frame) and appends each
  to the file, written afresh, as a `frame` line, flushed after each
  read. It stops after `--for` seconds (10 by default, 1 to 3,600) or
  when the build quits, and only then answers: `perf_summary` over every
  frame written (its `file` the file's absolute path), and `follow`,
  with `file`, `lines`, `dropped` and `closed` (the build quit). Run it
  in the background and read the file as it grows. A build that runs
  more than 600 frames between two reads loses the frames between, and
  the limits say "N frame(s) were dropped between reads". A relative
  path is from the folder `shuyi` runs in.
- `--perf-snapshot` takes a heap snapshot after the frame with the
  records: with `--perf-since`, `perf_snapshot`; with `--perf-follow`,
  one as it starts and one as it ends, written as the file's last three
  lines (the two `snapshot`s and their `diff`), and the summary's
  `heap_tags` and `heap_growth`.

MCP's session attached to a build answers `perf` as a headless session
does, over the link; it keeps the snapshots it takes, for `diff_from`.

**A running build's own file.** A running build (desktop, debug) writes
its own trace while it runs, with no client attached, when `SHUYI_PERF`
names a file: `SHUYI_PERF=perf.jsonl cargo run`. It
logs the file's name, and after each frame appends that frame's line
and flushes, so `tail -f perf.jsonl`, or reading the file again from
the last line read, follows it. It also writes a heap snapshot on its
first frame and every 600 frames after, each after the first followed
by its diff from the one before, so the file shows what grows as a
person plays. A build without debug tools logs why and writes nothing.

### What holds the heap

Where the heap is counted, it is counted by **memory tag** too: each
block of memory counts under the tag current when it was allocated, or
last grown (a list that grows in `update` counts in `update`). A tag has
a class and a name:

- `phase`, a part of the frame: `load` (the game's load; in a tool
  program, the session's start), `update`, `draw`, `paint` (painting
  the frame), `perf` (the frame's record), and `app` for the rest of
  the engine's frame;
- `span`, a span the game marked: `ctx.span("ai", …)` counts what the
  closure allocates under `ai`;
- `asset`, an asset kind being decoded: `image`, `palette`, …;
- `other`: `other`, what is allocated outside any tag (before the
  game starts, or by another thread), and `overflow`, which every name
  past the first 254 shares.

A **snapshot** is what holds the heap at a frame:

```json
{"kind":"snapshot","frame":600,"live_bytes":1146880,"peak_bytes":1523712,"tags":[{"class":"phase","name":"load","live_bytes":524288,"live_blocks":40,"allocated_bytes":524288,"peak_bytes":524288},{"class":"phase","name":"update","live_bytes":98304,"live_blocks":6,"allocated_bytes":475136,"peak_bytes":475136}],"overflowed":0}
```

- `frame` is the frame it was taken after (0 is before the first);
  `live_bytes` and `peak_bytes` are the whole heap's.
- `tags` has a row for each tag with bytes live or ever allocated
  under it, the most live bytes first (then by class, then by name):
  `live_bytes` and `live_blocks` live now, `allocated_bytes` ever
  allocated under it (a block grown adds its new size), and
  `peak_bytes` the most live at once, as exact as a frame's.
- `overflowed` counts the names that shared `overflow`.

A **diff** is what grew and shrank between two snapshots:

```json
{"kind":"diff","from":1,"to":600,"live_bytes":126976,"tags":[{"class":"phase","name":"update","live_bytes":98304,"live_blocks":6},{"class":"asset","name":"image","live_bytes":24576,"live_blocks":3},{"class":"span","name":"ai","live_bytes":4096,"live_blocks":1}]}
```

It has the tags whose live bytes or blocks changed (a tag missing from
one snapshot counts as 0 there), the largest change first, less than 0
for fewer.

**To find what grows,** take two snapshots and read their diff:

- `run --perf` takes one once the game has started, before the steps,
  and one after the last frame. Its `perf` adds `heap_tags`, the last
  snapshot's first 10 rows, and `heap_growth`, the diff with its first
  10 rows; `--perf-out` ends the file with the two `snapshot` lines and
  their `diff`. For people it prints a line: `heap grew 124.0 KB from
  frame 0 to 600: update +96.0 KB, image +24.0 KB, ai +4.0 KB`.
- In an MCP session, `perf` with `snapshot` takes one now; the session
  keeps the last 8, by frame, and every answer lists their frames in
  `kept`. `perf` with `diff_from` (a kept frame) answers the `diff`
  from it to the snapshot taken now, or to the newest kept without
  `snapshot`. A frame that isn't kept is wrong arguments (`SH0001`), and
  the error lists the kept frames.
- In a test, the Harness takes them: `h.heap_snapshot()` twice, and
  `first.diff(&later)`.

A tag says where the bytes were allocated, not who holds them. To give
suspect code's bytes a tag of their own, mark it with a span. Where the
heap isn't counted there is no snapshot, and the limits say why.

## Attaching to a running build

`run` and `scene` start the game headless. `attach` reaches a build
that is already running in its real window: the renderer players see,
its keys pressed the way a player presses them, and its log. It is for
checking what only the window shows; the headless operations stay the
way to test a change.

- **The build.** A debug build (or one with the `debug-tools` feature)
  of a game whose backend has its `link` feature on, started with
  `SHUYI_LINK=<port>` (`0` takes a free port): `SHUYI_LINK=0 cargo run
  --features link` for a game made by `shuyi new`. A release build, an
  export, or a build without the feature never listens.
- **The token.** It listens on `127.0.0.1` only, and logs one line:
  `shuyi link: listening on 127.0.0.1:<port>, token <token>`. The
  token is 128 random bits, new each start, unless `SHUYI_LINK_TOKEN`
  sets it (16 characters or more). A connection that doesn't start with
  the right token is closed (`SH0004`), so a web page can't use it.
- **One client at a time.** A second one is told the link is busy
  (`SH3006`).
- **What it reads:** the screens, the frame as text, the window's
  picture, the log by number (`--log-since` the last `log_next` reads
  on from there), and the frames' records by number, read once or
  followed into a file as the build runs ([Perf
  traces](#perf-traces)). Waits are counted in the build's own frames, at
  60 a second, rounded up as headless; the steps wait while the build
  loads or is suspended, and `limits` says so.
- **What it never does:** change the game any way but a player's input
  (no settings, no files, no commands), or start, stop or reset it.
  Nothing is built or run: start the build yourself, then attach.

`attach` with no build listening answers `SH1005` (exit code 3), and a
build of another engine `SH1006`.

### A web build

A page can't listen, so a web build's link dials out to a bridge,
`shuyi attach --serve`, which `attach` then reaches as it reaches a
native build
([ADR-0190](adr/0190-the-live-link-for-the-web-page-and-the-lan.md)):

1. Build the game for the web with its `link` feature, debug:
   `cargo shuyi web --link` (its `shuyi.ron`'s `web` part lists `link`
   among its `features`), and serve `dist/web` on `127.0.0.1` or
   `localhost`.
2. Start the bridge: `shuyi attach --serve`. Its first line is the hash,
   `#link=127.0.0.1:<port>&token=<token>`.
3. Open the page with the hash after its address
   (`http://127.0.0.1:8000/#link=127.0.0.1:<port>&token=<token>`). The
   bridge prints `page attached: <game>`, and the browser's console
   `shuyi link: open to ws://127.0.0.1:<port>/`.
4. `shuyi attach 127.0.0.1:<port> --token <token> …`, or MCP's `start`
   with `link`, as for a native build. `--screenshot` writes the canvas's
   picture.

The bridge listens on `127.0.0.1` only. It takes a page from
`http://127.0.0.1` or `http://localhost` at any port, or from the one
origin `--origin` names, with the token; one page and one client at a
time, a second of either told the link is busy (`SH3006`). A client
with no page attached is told to open the page (`SH3006`), and the
client of a page that closes is closed. Without the hash, or with a bad
one, the page opens no link; if its link fails or closes it logs why in
the console and doesn't dial again: reload the page. A release web
build, or `shuyi export web`, has no link.

MCP's session attaches to a running build too, and keeps the link
between calls: `start` with `link` ([The MCP server](#the-mcp-server)).

## Problem codes

Every error the contract gives has a stable code, `SH` and four digits
([ADR-0028](adr/0028-problem-codes-a-stable-code-by-class-a-help-line-a-page-and-exit-code-3-for-the-setup.md)).
Its first digit is its class, and the class sets the exit code:

| Class | Codes | Exit code | Means |
| ----- | ----- | --------- | ----- |
| usage | `SH0nnn` | 2 | the arguments or the input are wrong: change the command |
| setup | `SH1nnn` | 3 | the project file or the toolchain needs fixing: fix it, then run the same command again |
| content | `SH2nnn` | 1 | a file of the game's content has a problem |
| operation | `SH3nnn` | 1 | the operation failed on something else: the game's tools, a target, a file it reads or writes |

An answer without a code that isn't `ok` exits 1: it ran and found
something (`check`'s errors, two runs that differ). No exit code means
"retry as it is".

For people, an error reads:

```text
check: error[SH1002]: shuyi.ron names no game tool program (`game`), and check runs the game
  help: fix shuyi.ron as the message says, then run the same command again
  see: shuyi explain SH1002
```

and a problem `files/stage.ron:3:4: error[SH2001]: Expected comma`, with
one `help[SH2001]: …` line after the list per code used.

`shuyi explain` lists every code; `shuyi explain SH2003` (or its name,
`missing-file`) prints its page, from
[`crates/cli/errors/`](../crates/cli/errors/). The table is
`shuyi_cli::contract::codes::TABLE`; the content codes of the game's
files are `shuyi_assets::error::codes`, and those of its code, `SH21nn`
(`lint`), are the table's.

A code is never reused or renumbered: a retired one keeps its row and
its page. **A new error gets a new code, its row and its page in the
same PR**; a test fails on a page with no row, a code twice, or a row no
source uses.

## Searching the docs

`shuyi docs <query>` ([ADR-0154](adr/0154-the-docs-search-bm25-over-an-embedded-corpus-at-the-pinned-revision.md),
[ADR-0293](adr/0293-the-docs-search-answers-a-plain-question.md))
searches the text this `shuyi` embeds, at the engine's revision it was
built from, so a game's own `cargo shuyi docs` answers for the engine
the game pins. Nothing goes over the network. The corpus is cut into
chunks:

- each Learn page (`site/content/learn/`), cut at its `##` and `###`
  headings, read as its [Markdown twin](../site/content/learn/book/tools-for-agents.md)
  is: a `snippet` is the code it shows, the bodies of `newcomer`,
  `check` and `exercise` are kept, a `shot` is its picture's alt text
  and caption, `try_it` is left out. Each row of the glossary's tables
  and of *Coming from another engine*'s is a chunk of its own;
- each direction guide (`docs/guides/`), cut the same way, titled with its
  status: `Isometric (planned)`;
- each module that is built, from [`docs/modules.ron`](modules.ron): what
  it answers, and the `cargo shuyi add` that turns it on;
- each skill's `SKILL.md`, cut the same way, its description at its
  start, and each of its other Markdown files whole;
- each example's `.rs` file, as its `//!` comment and the names after
  `pub fn`, `pub struct`, `pub enum` and `impl` (`shuyi` embeds the file
  whole, for `read`), and each `.md` file whole;
- each problem code's page (`crates/cli/errors/`).

A query and a chunk are read as words: lowercased, split at anything but
a letter, a digit or `_`, a `snake_case` or `CamelCase` word kept whole
and split too (`add_sprite` is `add_sprite`, `add` and `sprite`), a
plural as its singular, and `the`, `a`, `of`, `to`, `is`, `and`, `in` and
`it` left out, with the words a question is asked with (`how`, `do`, `my`,
`what`…, `QUESTION` in `contract/docs/index.rs`). A chunk is
scored by BM25 (k1 = 1.2, b = 0.75), its title's words counted twice; a
hit's `score` is that in thousandths, and ties go by path, then
position, so the same query answers the same JSON on every machine. A
problem code's page comes first when the query names the code, ranks with
the rest when it quotes the error, and comes after them otherwise. An
`excerpt` is 400 bytes of the chunk, from the line where it first holds
the query's rarest word when that is further in, with `…` where it was
cut.

`read` opens what a hit names, from the embedded text alone, never a
file on disk: a Learn page or a guide as `# <title>`, then its text as
it is searched; a skill's or an example's file as it is in the repository
(LF line ends); a problem code's page; `docs/modules.ron`, or with
`#<crate>` that module's chunk. Each hit's text for people ends with the
command that opens it.

`how` lists the rows of the "how do I" table,
[`site/data/how-do-i.toml`](../site/data/how-do-i.toml), whose task the
query asks: a row matches when the query holds every word of one of its
phrases (`play a sound`). The row with the most words asked is first, then
the table's order, and three are answered at most. A row's `note` says
what of the job the engine can't do yet. Its test fails a row whose place
the corpus doesn't hold.

When no row is asked and the best hit lacks more of the query than it
holds, by the words' rarity, a `limits` line says it is a weak match and
names what it lacks. The questions the search is held to are
[`evals/discovery.ron`](../evals/discovery.ron): a test fails one whose
page isn't in the first three hits, nor a row's.

## Session records

`run` and `scene` take `--session <file>`, from the project's folder (a file from
a debug build's `sessions/` folder has an absolute path): a session record, which
plays from the game's real start with no start options, to its end. The script
and `--frames` then go on from there, and the `limits` say what no longer comes
from the record. `session` in the answer holds the `file`, the `frames` played,
the frames it holds (`of`) and the `first_difference`.

- A frame that plays differently stops it there: `ok` is false with no `code`, and
  `exit 1`. `first_difference` holds its `frame` and both hashes (`recorded`,
  `played`, as hex text), the script and `--frames` don't play, and the answer's
  `frames`, `top_screen`, `frame` and `scene` are that frame's.
- A record stamped by another build, or with other content, is refused (`SH3007`)
  unless `--any-stamp`: it may then differ for that reason alone, and the `limits`
  say so.
- A file that can't be read or isn't a record is `SH3004`, naming the file. A game
  whose tools give no `GameTools::session_from` answers `SH3001`.

The session's `start` takes the same record as `session`, and keeps the game on
the differing frame to look at, with `ok` false.

## The schemas

Each operation's input and answer has a JSON schema, generated from the
types and checked in under
[`crates/cli/schemas/`](../crates/cli/schemas/): `run.input.json`,
`run.output.json` and so on. `shuyi schema run.output` prints one. Each output schema's `op` is a
`const` of its own operation's name, so adding an operation changes no
other operation's schema. Two answers have a schema of their own beside
them: `export.exposure.json`, the exposure report `export` writes, and
`new.questions.json`, `new --questions`' answer.

[`versions.json`](../crates/cli/schemas/versions.json) has a line for
each raise of the contract's version, with the fingerprint of the schemas
that raised it ([ADR-0320](adr/0320-only-a-raise-of-the-contract-adds-a-version-line.md);
up to 62, one for each set of schemas). A test fails when the checked-in
schemas are not what the types generate, and when the last line is not the
contract's version.

### What the version promises

`contract` rises by one only when a change breaks a client
([ADR-0150](adr/0150-the-contracts-version-rises-only-on-a-break.md)).
Between two engine versions whose answers carry the same `contract`:

- an answer only gains: its fields stay, with their types, and a field
  that was always there stays always there; it may gain fields, values
  of a list (an event's `kind`, a verdict), tagged variants and
  operations, and never renames a value;
- an input only gains optional fields, values and variants: what a
  client sent is still taken, and means what it meant;
- a client ignores a field it doesn't know, and treats a value or a
  variant it doesn't know as unknown, never as an error. The schemas say
  `additionalProperties: false`: they describe one set exactly, so a
  client meant to span engine versions validates only the fields it
  reads.

A changed default, an error's text or a new problem code is not shape:
it is a `Behaviour:` line, not a raise. Nothing is promised across
versions before 62.

A break of the contract is a breaking release of `shuyi-cli`: its ticket
has a `Breaking: shuyi-cli: contract: <operation>: <what a client
changes>` line and its `migration` block (ADR-0038). Make a change
additive when it can be: a field beside the old one, which stays until a
break gathers several.

### Changing an input or an answer

1. change the type;
2. `cargo shuyi schema --out crates/cli/schemas` from the repository's
   root;
3. `cargo xtask contract` lists what in the new schemas breaks a client
   against `origin/main`'s: a field, value, variant or schema file gone;
   in an answer, a field that may now be absent or a type it can now have
   (`null` among them); in an input, a new required field or a type it no
   longer takes;
4. nothing breaks: keep `contract::VERSION`, and leave `versions.json`
   alone;
5. something breaks: raise `contract::VERSION` by one over `main`'s,
   after merging `main` last, add the line the schemas' test asks for to
   `versions.json`, and write the `Breaking:` line.

CI's `api` job runs the same comparison against its base: it fails a
break that keeps the version, a raise with no break, a raise of more
than one (ticket 2052), a raise without its one line in `versions.json`
and a line without a raise, and asks for the `Breaking:` line naming
`shuyi-cli`.

## The MCP server

`shuyi mcp` serves the contract over MCP, on stdin and stdout. Each
operation is a tool: its input is the operation's input schema
(`run.input.json`), and its result is the operation's answer, as
structured content and as JSON text. An answer that isn't `ok` is an
error result, with its `code` and `help` as they are: branch on the
`code`. The tools that run the game, and `lint`, take `project`, the
game's folder from the session's folder (the session folder's own
project if it is left out). `lint` runs in the server, not the game's
tool program.

**What `tools/list` sends**: a client puts the list in the
model's context, so it is kept small.

- **Annotations.** Every tool has MCP's `annotations`: a `title` and all
  four hints, from one table (`access` in `crates/cli/src/mcp.rs`, a row
  per tool):

  | Hint | Tools |
  | ---- | ----- |
  | `readOnlyHint: true` | `check`, `lint`, `modules`, `run`, `replay`, `crash`, `import`, `doctor`, `explain`, `docs`, `changes`, and the session's `scene`, `frame_png`, `events`, `perf` |
  | writes, `destructiveHint: false` | `new`, `add`, `blender` (Blender's files under `out`), `playtest` (its history), `step` |
  | `destructiveHint: true` | `autobalance` (`apply` writes the stage's files), `export` (replaces its `out`), `patch` (writes over a data file; its undo may be refused), `clip` and `compare` (write their GIF over one of the same name), `bake` (writes its pack and sheet over theirs, and empties its `audio` folder first), `sfx` (`out` and `wav` written over), `attach` (`screenshot` written over, `perf_follow` emptied, and a player's keys), `start`, `reset`, `stop` (the running game is lost) |
  | `idempotentHint: true` | the read-only tools but `frame_png` (with `every`, each call plays on), `add` (`changed: false` the second time), `bake`, `blender` (the same script gives the same files), `sfx`, `clip`, `compare`, `stop` |
  | `openWorldHint: true` | `changes` alone (it fetches the change feed); `new` never makes a repository through MCP |

  `frame_png` with `every` plays idle frames, so it isn't read-only then:
  its description says so.
- **Output paths stay inside.** Through the MCP server, a path a tool
  writes, empties or removes (`clip`'s `out`, `compare`'s `clip.out`,
  `bake`'s `out`, `sheet` and `audio`, `sfx`'s `out` and `wav`,
  `attach`'s `screenshot` and `perf_follow`, `export`'s `out`,
  `playtest`'s `history`, `run` and `scene`'s `perf_out`, `blender`'s
  `out`, `patch`'s `file`) is written from its folder and stays inside
  it: an empty, absolute (`/x`, `\x`, `C:/x`, `\\host\x`) or `..`
  path, or one with an empty, `.` or `:` part, is refused with
  `SH0001` naming the field, and nothing runs. `/` and `\` both
  separate its parts. An agent's input may come from a page or a file
  it read; a person's shell is theirs, so the CLI keeps a path as
  given (`--out ../x.pack`). Every text field of every tool's input is
  classed as a path written, a path read, `new`'s folder (where the
  call asks for it) or no path (`path_fields` in
  `crates/cli/src/mcp/outputs.rs`), and a test fails on a field with
  no class.
- **Compact answer schemas.** A tool's `outputSchema` keeps what
  validates `structuredContent` (`type`, `properties`, `required`,
  `$defs`, `$ref`, `enum`, `const`, `items`, `anyOf`, `oneOf`,
  `additionalProperties`, `minimum`) and leaves out every `description`,
  `title`, `default` and `format` below its top level; a property of any
  of those names stays. The words stay
  in the checked-in schemas, which `shuyi schema <name>` prints
  (`session.step.output`). The input schemas are whole. Neither keeps
  its top's `$schema` (MCP reads a schema without one as 2020-12, the
  dialect of ours) or `title` (the Rust type's name): the files do.
- **A budget.** The old protocol's `tools/list` result, compact JSON, is
  at most `TOOLS_LIST_BUDGET` bytes (`crates/cli/src/mcp.rs`): 155,648,
  set at 155,412 measured with `voice` listed and the formats left out
  (ticket 4006), from 264,746 before the schemas were compacted. It only goes down, and its test fails when the list is 4 KiB
  or more under it, naming the size.
- **Groups.** `shuyi mcp --tools <groups>` (or `SHUYI_MCP_TOOLS`; the
  flag wins) lists only the groups named, comma-separated, and answers
  only their tools; `all`, the default, lists every one:

  | Group | Tools |
  | ----- | ----- |
  | `play` | the session's tools, `attach` |
  | `look` | `docs`, `explain`, `modules`, `check`, `lint`, `changes` |
  | `make` | `new`, `add`, `import`, `patch`, `sfx`, `voice`, `blender`, `bake` |
  | `test` | `run`, `replay`, `clip`, `compare`, `crash`, `playtest`, `autobalance` |
  | `ship` | `export`, `doctor` |

  A call of a tool left out is `-32602`, its message naming the tool's
  group and the groups listed; on 2026-07-28 it makes no task. A
  forwarded server is started with the same groups in `SHUYI_MCP_TOOLS`
  (`all` too), a `--tools` in its own entry left out, and its list is cut
  to them too (a tool this server doesn't know is that server's to list).
  `shuyi mcp install --tools <groups>` writes `--tools <groups>` after
  `mcp` in each agent's entry, `all` too, so it wins over the
  environment. An unknown group is refused, naming the groups.

**Two generations of the protocol**, chosen per request
([ADR-0156](adr/0156-the-mcp-server-speaks-2026-07-28-beside-the-old-protocol.md)):

- **The old protocol**, 2024-11-05 to 2025-11-25: a client that starts
  with `initialize` (Codex, older Claude Code). `ping`, `resources/list`,
  `resources/read`, `tools/list` and `tools/call`.
- **2026-07-28**: a request whose `params._meta` holds
  `io.modelcontextprotocol/protocolVersion` `"2026-07-28"` (Claude Code
  v2, which sends `server/discover` first to find out). No
  `initialize`; `server/discover` answers `supportedVersions:
  ["2026-07-28"]`, the capabilities (`tools: { listChanged: true }`,
  `resources`, and the extensions),
  the instructions, `ttlMs` (an hour) and `cacheScope: "public"`. Each
  result carries `resultType` and `_meta["io.modelcontextprotocol/serverInfo"]`;
  `tools/list` the same tools in the same order, with `ttlMs: 0` and
  `cacheScope: "private"` where its list follows the session's folder
  (an hour and `"public"` in a forwarded server). Another version in
  `_meta` is `-32022`, its `data` saying `supported` and `requested`.
  `ping` and `notifications/roots/list_changed` are gone.

**Tasks** ([ADR-0159](adr/0159-the-mcp-servers-long-tools-run-as-tasks.md)):
on 2026-07-28, `server/discover`'s capabilities hold `extensions:
{ "io.modelcontextprotocol/tasks": {} }`, and a call of `start` (without
`link`), `playtest`, `autobalance`, `bake` or `export` from a client
whose `clientCapabilities.extensions` hold the same answers a task at
once, `resultType: "task"`: `taskId` (`shuyi-1`, `shuyi-2`, … in the
process), `status`, `createdAt` and `lastUpdatedAt` (ISO 8601, UTC),
`ttlMs` (`null` while it works; once it ends, the time it ran and an
hour) and `pollIntervalMs` (2,000 for `start`, 10,000 for the others).
`tasks/get` (`{ taskId }`) answers it as it stands: `working`;
`completed` with `result`, the result the call answers without tasks (a
failed tool's error result too, its `code` kept); `failed` with
`error`, a JSON-RPC error; or `cancelled`. `tasks/cancel` stops a
working task (the game's tool program and its build are killed, with
every process they started: on Unix the host runs in a process group of
its own, ended whole) and answers an empty result, also for a task that
ended. A cancelled call's outcome is unknown: what it wrote before it
stopped (a `bake`'s pack, an `autobalance`'s stage with `apply`) may be
there, and `check` or the files say what is. An unknown task,
or one an hour past its end, is `-32602`; `tasks/get` and
`tasks/cancel` from a client without the extension `-32021`. A session
tool called while `start`'s task works answers `SH0002`, its `error`
naming the task, and a second `start` cancels the first. A call
forwarded to another workspace's server is a task the same way
([ADR-0162](adr/0162-forwarded-mcp-calls-run-as-tasks.md)): `working`
while that server builds, its call sent once it is ready, and
`completed` with the result the call answers without tasks; a `start`
there makes the session that server's once it completes, and
`tasks/cancel` stops that server and its build (the next call starts it
again). A client without tasks, every other tool and a call on the old
protocol answer as before: the client waits on the call.

**Progress** (ticket 3785): a working task's `statusMessage` says what
it is doing and how long it has run: a build by cargo's messages, as the
units done and the time (`building: 212 units done, 3m10s`, since cargo
plans no total), then `playtest` by its tries (`tries 120/500`),
`autobalance` by its evaluations (`evaluation 14/100, best distance 3`),
`verify` by its scenarios (`scenario 3/7: <name>`), and `bake` and
`export` by their stages (`bake: writing the pack (3/5)`). A call with
`_meta.progressToken` hears each new step as `notifications/progress`:
`progress` (always more than the last, a stage that counts from 0 again
going on from there), `total` where it is known, and the step's
`message`, without the time. A long tool's call with a `progressToken`
from a client that asked for no task, on either protocol, is answered
the same way: the server goes on answering other requests, sends the
notifications, and sends the call's response when it ends;
`notifications/cancelled` with its `requestId` stops it as `tasks/cancel`
stops a task (a forwarded one with its server, whose other calls answer
`SH3005`), and a `start` that a later `start` replaces is answered then,
`SH0002` saying so. Such a call is no task: `tasks/get` and
`tasks/cancel` don't know its id. A call forwarded to a server that was
since replaced is answered `SH3005`, never with the new server's reply;
the call the server makes to a fresh server of its own after the engine
moved answers, then, the server's own answer, with the limit saying why
the fresh one didn't answer. A forwarded call says the steps of the
server that answers it, and `starting the project's own server` while
that one builds. `start`'s answer has `build_seconds` (whole seconds,
rounded up) and `cold_build` (it compiled crates that aren't the game's
own, as a fresh worktree's first build does, for minutes; later builds
redo what changed, in seconds), left out when nothing was built. A
forwarded `start` that came while its server was still starting has
`server_seconds` too: how long that server took from its launch to its
first answer, its own build (`cargo run` of its `command`) included,
which `build_seconds` doesn't count. A server already built starts in a
second or two; minutes mean it was built, cold in a fresh worktree.
Cargo's messages of that build aren't read (a `command` may run it
quietly), so the server's coldness is read from the time alone. It is
left out when the tool list the server follows is an older engine's,
whose `start` schema doesn't name it.

The session (`start` … `stop`) is the process's on both: one client has
a server on stdio, so no tool takes a session handle.

A client we didn't write checks the server: CI's `mcp-client` job runs
the official MCP Python SDK's client (`tools/mcp-check/check.py`,
pinned by hash) over stdio in Hello, Grid, on 2025-11-25 (`start`,
`step`, `scene`) and on 2026-07-28 (`roots/list` answered, `start` as a
task polled to `completed`, then `step`), and fails naming the call
(ticket 3462).

Every flag of an operation is a field of its input, the tool's too
(`--any-stamp` is `any_stamp`; `--entrant` is `entrants`, a step such as
`--keys` is one of `script`'s, a wizard's flag of `new` one of `set`'s),
except the CLI's own flags, which MCP never gets:
[`contract/flags.rs`](../crates/cli/src/contract/flags.rs) lists them
with why, and its test fails on a flag that is in neither (ticket 3429).
They are `--json` (an MCP tool always answers JSON); `playtest`'s
`--report` and `--brief` (output only); `run --watch` (the game in its
window, not headless); and `new`'s `--no-input` and its repository step (`--github`, `--no-github`, `--owner`, `--visibility`,
`--assets-visibility`, `--private`, `--private-folder`), which MCP refuses.
The `new` tool's `dir` and `answers` are from the session's folder, and
its answer's `result` is the game made, or with `questions` the questions
(its output schema names both).

The server serves the engine's docs to read whole, as it embeds them at
the engine's revision it was built from
([`mcp/resources.rs`](../crates/cli/src/mcp/resources.rs), ticket 3434):

- **Skills**, on 2026-07-28: MCP's skills extension
  (`io.modelcontextprotocol/skills`, SEP-2640). `server/discover`
  declares `resources: {}` and the extension as `{}` (no
  `directoryRead`). `skills/list` answers every skill of the pack in
  name order, in one page (a `cursor` is `-32602`): its `uri`,
  `skill://<name>/SKILL.md`; its `frontmatter`, the YAML between its
  `---` lines as JSON, every field as written; and `resources`, the
  manifest of its files, each `{ uri, digest, size }` with
  `skill://<name>/<path>`, `sha256:<hex>` and its size in bytes.
  `skills/get` (`{ uri }`, a `SKILL.md`'s) answers the same entry in
  `skill`; another URI is `-32602`. Both carry `ttlMs` (an hour) and
  `cacheScope: "public"`. Claude Code lists them as `shuyi:<name>`.
- **Resources**, on both protocols (`initialize` declares
  `resources: {}`): `resources/list` lists each Learn page as
  `shuyi://learn/<path>`, its path under `site/content/learn/` (its
  `title`, its front matter's), in path order, then each direction guide
  as `shuyi://guides/<file>` (its `title` with its status), then each
  schema as
  `shuyi://schema/<name>`, the names `shuyi schema` lists. On the old
  protocol it lists each skill's `SKILL.md` first, for a client without
  the extension. `resources/read` (`{ uri }`) answers `contents: [{ uri,
  mimeType, text }]`: a skill's file as its bytes are, the ones its
  digest was taken of (`text/markdown` for `.md`, `text/plain` for the
  rest); a page as `# <title>`, a blank line, then the page as its
  Markdown twin reads it, its shortcodes read (`text/markdown`); a
  guide as its file is written (`text/markdown`); a page's or a guide's
  URI with `#<anchor>` as that section, as `docs`'s `read` answers it; a
  schema as `shuyi schema <name>` prints it (`application/json`).
- **Errors**: a read with no `uri` is `-32602`; an unknown URI is
  `-32602` on 2026-07-28 and `-32002` on the old protocol, with the URI
  in `data` both ways.

They change only with the engine: no subscriptions and no `listChanged`.
A server whose session folder is in another workspace asks that
workspace's server first, once it is ready (whether or not its tools
differ), with the request as it came, and answers its response when it
has a `result`, so the skills are the game's pinned engine's; otherwise
its own: while that server builds, while it answers a task's call (a
request would wait for the call), or when it is older than this and
answers `-32601`. A server that follows the session's folder answers
these on 2026-07-28 with `ttlMs: 0` and `cacheScope: "private"`, as its
`tools/list`, since the folder's engine may change. A game made with `shuyi
new` holds a copy of the pack in `.claude/skills/` too, for agents without
the extension, so a client with it lists each skill twice; the served
ones are the pinned engine's (ticket 2578 keeps the copy the same text).

The **session's folder** is the client's first root: a client that
declares `roots` in `initialize` gets a `roots/list` request after
`notifications/initialized` (Claude Code lists the session's working
folder, a worktree's in a worktree session). Without roots it is the
server's working folder. When the client sends
`notifications/roots/list_changed` the server asks again and takes the
new first root as the folder, following that folder's server's tools (or
its own, back in its own workspace); a session game keeps running where
it runs. On 2026-07-28, where the server asks the client nothing itself,
the first `tools/call` of a client whose `clientCapabilities` hold
`roots` is answered `resultType: "input_required"`, `inputRequests: {
"shuyi-roots": { "method": "roots/list" } }`; the client sends the call
again with the roots in `inputResponses["shuyi-roots"]`, and it is
answered from the first. That is asked once: a retry without the roots,
and every later call, is answered from the folder the server has, and
the roots are read again only if a request carries them.

A **session** keeps one game running headless between calls:

| Tool | Input | Does |
| ---- | ----- | ---- |
| `start` | `project`, `start` (the game's start options), or `session` (`file`, `any_stamp`) in their place | builds the game's tool program and starts its game; the answer lists the options it offers. From a [session record](#session-records), the game is on the frame it stopped on, and `reset` plays the record again. A game already running is stopped |
| `step` | `script`, `frames`, `answer` (`all`), `expect`, `until`, `max_frames` | plays the script, then idle frames; answers as `run` does, for everything since the start, or with `answer: "new"` only what is new ([What is new](#what-is-new-since-the-last-answer)). A script naming an action the game can't press is refused (`SH0001`), and the game keeps running. `until: { path, equals }` with `max_frames` runs frames between the script and the idle frames until the scene's data at `path` (a JSON Pointer, as `scene`'s) equals `equals`, at most `max_frames` (100 000 at most); the answer's `until` says whether it was `met` and the `frame` it stopped at. The value is read before each frame and after the last, so one already equal runs none. A path that named no value on any frame read answers what ran with `SH0005`, naming it; `max_frames` without `until`, or the other way round, is refused (`SH0001`). Over the live link, which carries no scene, `until` is refused |
| `scene` | `path` (a JSON Pointer), `shape` (false), `answer` (`all`) | the scene on screen now, and the log, as `scene` answers; `path` answers one value of its data instead, and `shape` its data's JSON Schema ([The scene's data](#the-scenes-data)) |
| `frame_png` | `scale` (1 to 8), `every` (seconds), `count` (1 to 64), `columns`, `expect` | a picture of the frame now, as an image, with its size. With `every` and `count`, frames over time: one sheet of `count` frames, the first now and then one every `every` seconds (whole frames, `every` × (`count` − 1) at most 2 000), `columns` in a row, each under its time since the first (`+50ms`); `cells` gives each one's `millis`, `frame` and `top_screen`. The session runs `every` idle frames between two and stays after the last |
| `events` | `answer` (`all`) | what happened since the start, the sounds, and the sounds the game added and hasn't removed (`sounds_added`, as `run`'s) |
| `perf` | `since` (0), `max` (120, 1 to 600), `snapshot` (false), `diff_from` | the frames' records numbered `since` or more, at most `max`: `records`, `next` (the `since` of the next read), `dropped`, and the `summary` of the records answered; with `snapshot`, a heap snapshot taken now, `snapshot`; with `diff_from`, a kept snapshot's frame, the `diff` from it; and `kept`, the frames of the snapshots the session keeps ([Perf traces](#perf-traces)) |
| `reset` | nothing | the game started again as `start` started it |
| `stop` | nothing | the game stopped |

#### What is new since the last answer

Every session answer but `stop`'s has `run` and `new_problems` in its
`result` (ticket 3467):

- **`run`** rises by one at each `start` and `reset` (the server counts,
  over the link too). With `frames`, it is the revision of what the
  answer read.
- **`new_problems`** counts the log's `warn` and `error` lines since the
  last answer that carried the log (`step` and `scene`, whatever their
  `answer`), and `limits` names the first when it is over 0: an agent
  hears of a problem without reading the log.

**`answer: "new"`** on `step`, `scene` and `events` (`"all"` by default,
the answers as before) answers only what is new since the last answer
that carried it. Each kind has its own cursor: the events (the frames'
ones and the game's own apart), the sounds, the dropped plays and the
log's lines answered. Every answer that carries a kind moves its cursor,
an `all` one too; `start` and `reset` set them back, so the first `new`
answer after one carries everything.

- `events`, `sounds`, `dropped` and `log` hold the ones after the
  cursor, and `since` says the frames at the last answer that carried
  them (for `step`, the earlier of the events' and the log's).
- The scene, beside the last one an answer carried (`step`'s or
  `scene`'s): left out with `scene_unchanged: true` when its screen,
  kind, text and data are the same. On the same screen and of the same
  kind, with its data or text changed, it is left out too, and answered
  as `scene_patch` and `scene_text` (ticket 3723):
  - `scene_patch` holds the changes from the last scene's data, as RFC
    6902 operations (`add`, `remove`, `replace`), to apply in order to
    the data the client holds. Objects are compared key by key; arrays
    index by index, a longer one adding at its end and a shorter one
    removing from its last index down; anything else is replaced. Keys
    are escaped as RFC 6901 says (`~0`, `~1`). It is empty when only
    the text changed.
  - `scene_text` is the scene's whole text, only when it changed.

  Another screen or kind, a scene that appears or goes, is the whole
  `scene` (`null` when none is open). `scene` with `path` or `shape`
  answers what it did. `shuyi_cli::contract::diff` makes and applies
  the patch (`json_patch`, `apply`). A patch is from the last answer
  that carried the scene, whoever read it: a client that lost an answer
  holds stale data, and reads `scene` with `answer: "all"` to start
  again from the whole scene.
- `step`'s `frame` is empty with `frame_unchanged: true` when it is the
  last `step` answer's, and its `modules` are empty (an `all` answer
  lists them).

Over the link, `answer: "new"` changes only the log: the link carries
no scene or events.

**`expect: { run, frame, unframed }`** (any of them) on `step` and
`frame_png` is refused with `SH0009` when the session's `run`, frames or
`unframed` differ, naming them, and nothing plays: a plan made from one
answer never plays on a game that a `reset`, a second `start` or another
call moved. Every session answer says `unframed`: the changes to the
game no frame counts since the run started. It rises by one at each
`step` whose script played a `debug` step (channels turned on and the
frame drawn again, with no frame passing, ADR-0085), or stopped at a
step that can't play (ticket 3794). Such a stopped `step` answers
`SH0001` with what the steps before it played as its `result` (the
frames, `unframed`, the scene and the news, as any `step` answers them,
no idle frame or `until` run), and the limit naming the frame it stopped
on: a client goes on from it with no `scene` first. The server checks
`run`, the game's tool program the frame and `unframed`; a refusal names
the frames and `unframed` of the last answer, a stopped `step`'s too.
The server the client talks to counts the runs, of a session that
another workspace's server runs too, and sends that server the call
without `expect.run`. It reads `expect.run` on its own, so an `expect`
with a field it doesn't know still has its run checked, and refuses one
it can't read (`SH0001`). Over the link only `run` is checked: the build
runs on in its window, its frame moving between any two calls, and its
answers carry no `unframed`.

**A session over the link.** `start` with `link` (`{ "address":
"127.0.0.1:7357", "token": "…" }`, from the build's log line) attaches
the session to a build already running in its window, as `attach`
reaches one, instead of building and starting the game headless.
`project` isn't needed. It answers as `start` does, with the build's
`game` (its window's title), no `project` and no options; a game
already running in the session is stopped first. A wrong token, no
build and another link version answer `attach`'s codes (`SH0004`,
`SH1005`, `SH1006`). Then:

| Tool | Over the link |
| ---- | ------------- |
| `step` | plays the script as a player's input (waits in seconds, played as the build's frames at 60 a second, rounded up; an action pressed as the build's keymap says), then `frames` as a wait; answers as `run` does from the build's screens, frame and log, with no scene, events or sounds |
| `scene` | the frame's text in place of a scene (`kind` `frame`), and the log |
| `frame_png` | the window's picture, at the window's size; `scale`, `every`, `count` and `columns` are refused (one picture at a time over the link) |
| `events` | none: the limit says so |
| `perf` | the build's frames' records, as a headless session answers them: the same input and answer; the heap snapshots it takes are kept by the session, for `diff_from` |
| `reset` | refused (`SH0001`): the link never changes a running build |
| `stop` | detaches, and leaves the build running |

The answers' `limits` say what the link doesn't carry (`no scene over
the link`, `no events over the link`). A link that is lost answers
`SH3006` and ends the session.

Their schemas are `session.<tool>.input.json` and
`session.<tool>.output.json`. The one-off `scene` is the session's here:
`run` answers with a one-off run's scene. A session tool with no game
running answers `SH0002`. The game runs in the game's tool program
(`cargo run`, as `shuyi mcp-host`), which `start` builds, so call
`start` again after changing the game's code. A program that doesn't
build, or stops, answers `SH3005` with the last of its output, and ends
the session. A game paints the session's frame with
`Headless::with_picture`.

`shuyi mcp install` registers the server with the agents it finds, in
the project's folder: Claude Code's `.mcp.json` always, and Cursor's,
VS Code's and Gemini CLI's files where it finds them. It shows the
changes and asks before writing, and keeps each file it changes as
`<file>.bak`. `--yes` doesn't ask; `--dry-run` writes nothing and prints
each file as it would write it (Claude Code's is also what `claude
--mcp-config <file>` reads). The entry runs `--command`'s words and
`mcp`: the project's `command` (`cargo shuyi` in a new game) unless
given. For Claude Code it also sets `MCP_TIMEOUT` to 5 minutes in the
project's `.claude/settings.json`, so Claude Code waits for the server's
first build to finish. After writing, it runs that entry with `--ready`
and says how long the build took.

On Windows the server, and the game's tool program it starts, move their
own program into `.shuyi-running/` beside it as they start, and leave a
copy in its place, so a build while they run writes a fresh program
instead of waiting for them to stop. The copy is one file under the
program's name and its twin's, as cargo leaves them, so a `cargo run`
that finds the program fresh touches neither. The twin is found in
either of cargo's layouts: `deps/`, or the build-dir layout of Rust 1.100
(`build/<package>/<hash>/out/`). A cargo build whose twin isn't found
(a `build-dir` outside the target folder) says so on stderr: its program
stays held while the server runs.

The entry builds the server from the project's own engine (a game's
moves with its pin). `<command> mcp --ready` builds the server and the
game's tool program and prints `mcp: ready (contract N)`, so a first
connection doesn't wait for a build.

**Each project gets its own server.** A client may start the server in
another checkout than the session's: Claude Code's desktop app starts a
worktree session's server in the repository's main checkout. So each
call's project is looked up to its cargo workspace (`cargo
locate-project --workspace`, once per project root), and a project in
another workspace than the server's goes to that workspace's
**forwarded server**: a `shuyi mcp` built from that workspace's engine,
one per workspace, kept for the session. It is the project's `command`
and `mcp`, run in its root; or, with no `command` in its `shuyi.ron` (or
no `shuyi.ron`, as at the engine repository's root), the `shuyi` entry
of the workspace's `.mcp.json`, run there; or `shuyi mcp` in the
project's root. A folder outside any workspace, or with neither a
project nor an entry, is the server's own. The call goes on with its
`project` (and `new`'s `dir`) made absolute, and its answer comes back
as it is. When the session's folder is in another workspace whose
server could differ from the running one, its server starts at the
roots' answer, so its build runs while the agent works, and its tools
and docs are the session's from the start. It could differ unless the
running server was started by `cargo run` and built clean from a git
commit, and the workspace's files that build or start a server
(`Cargo.toml`, `Cargo.lock`, `crates/`, the folders `shuyi` embeds,
`.mcp.json`, every `shuyi.ron`, …) are that commit's, with none
untracked but build output ([ADR-0223](adr/0223-a-worktrees-mcp-server-starts-on-first-use.md)).
Otherwise it starts at the first call that needs it, and the running
server answers the tools, skills and resources until then; once that
call has started it, the tool list and the docs follow it as below. A
call waits for it. One that doesn't build, or stops, answers `SH3005`
with the last of its output, and the next call starts it again. A
forwarded server forwards nothing itself (it runs with
`SHUYI_MCP_FORWARDED` set), and it ends when its stdin closes, as the
server does, so nothing runs from a worktree's `target` once its session
ends.

**The tool list follows.** The server declares `tools: { listChanged:
true }`. Once the session folder's forwarded server is ready, the server
fetches its `tools/list`; if it differs from its own, it sends
`notifications/tools/list_changed` and from then lists those tools, and
hands a tool it doesn't know itself to that server. On 2026-07-28 the
client hears it on `subscriptions/listen`: the server acknowledges each
(`notifications/subscriptions/acknowledged`, agreeing to
`toolsListChanged` only) and answers none while it lasts; the
notification carries `_meta["io.modelcontextprotocol/subscriptionId"]`,
the listen request's id, and a `notifications/cancelled` naming it ends
the subscription. A forwarded server is spoken to on the old protocol
whatever the client speaks, and its answers reach a 2026-07-28 client
with `resultType` and `serverInfo` as the server's own do.

**A stale server restarts.** When the game's engine speaks another
contract than the server (the checkout moved under a running server), a
call in the server's own workspace goes to a fresh forwarded server of
that workspace, and so does every later one. Only if that one doesn't
start does the answer get a limit naming both contracts and which side
is newer, beside why that one didn't start. Where no restart runs (a
forwarded server, or a folder with no server of its own to start), the
limit says what fixes it: a reconnect (in Claude Code: /mcp) if the
engine is newer; if the server is newer, registering the project's own
`shuyi` (`<command> mcp install`), when the MCP entry runs one installed
for every project.

## What a game gives

The `shuyi` binary knows no game. A game gives its tools in a program of
its own that calls `shuyi_cli::main_with` with its `GameTools`, and
`shuyi.ron`'s `game` names that program. Each operation that runs the
game is a method of `GameTools`, with a default that says the game
doesn't offer it:

| Method | For | What a game writes |
| ------ | --- | ------------------ |
| `check` | `check` | its loader's errors (`ContentError`s), and a warning marked `ContentError::as_warning` for a problem that proves nothing either way (a level search stopped at its limit) |
| `font_atlas` | `check` | its loaded font atlas (`FontAtlasDef`), which `check` checks its text against |
| `session` | `run`, `scene`, the MCP session | `Headless::new(harness)`, with `with_scene` (its stage's `MapScene` as text, and its state by `Scene::with_data`), `with_events` (its rules' events) and `with_picture` (its `frame-png` painter, for `frame_png`) |
| `session_edited` | `compare` | as `session`, with the text of one of its files changed before the game loads: most simply a `Layer::owned` of that file laid over its files |
| `session_on` | `bench` on a one-bit target | its `Harness` on the target's console, with `set_present_hook` running `to_one_bit` on each frame presented, as the device's backend converts it; left out, `bench` measures `session` there and says so |
| `replay` | `replay` | its record parsed, and for a turn game `replay::turns(file, first_state, &commands)`, its `made` set to the record's stamp; for a tick game (ADR-0148) `replay::ticks::<Action, _>(file, first_state, &tick_record, outcome)`, the state built from the record's seed and `outcome` saying how it ended in the game's words, which carries the record's stamp itself: each step's `command` is its input in words (`pressed Up`) |
| `made` | `replay`, `playtest` | this build's stamp, `shuyi_core::Made::new(its word for its build, bundle.fingerprint())`: `replay` refuses a record stamped otherwise, and `playtest` keeps it in each line of its history. The records its playtest's tries keep carry it |
| `playtest_plan`, `playtest_stages`, `playtest_defaults` | `playtest` | a `PlaytestPlan` for a stage: a title, its entrants by name (each with a label, a mode, if it has one), named groups of them (`"all"`), the default ones, its checks over the entrants that play (a data file of `shuyi_core::bots::playtest::Check`s, or a `playtest::Targets` file by tier whose `checks` gives a stage's, keeping those whose `Check::entrants` all play), a `Sync` function playing one try of one entrant from one seed and giving a `PlayedTry` (the try, the commands applied and its record for `replay`, if it keeps one), most simply `playtest::play_try`, whose entrant gives the record from the try's seed and commands (`Entrant::record`); a tick game's plan is `PlaytestPlan::ticks`, its tries played by `playtest::play_tick_try` from `TickEntrant`s, each record a `TickRecord` in RON; and each entrant's `summary` items (`Sum`, `Spread`, `Most`, `Median`, `Max` over its measures, serde so they may live in a data file); its stages' ids, if it has several; and its own default tries, seed and turn limit, if not the engine's. A game's bot run is a plan with one entrant and no checks |
| `autobalance_plan` | `autobalance` | an `AutobalancePlan` for a stage: a title, its entrants, groups, default entrants and checks as its `PlaytestPlan` has them, and the stage it may change, a boxed `Tunable` over the game's own stage type `S`: the stage as authored, its knobs (`shuyi_core::Knob<S>`, in the order the search tries them), a `Sync` function playing one try of one entrant from one seed on a given stage (most simply `playtest::play_try`), and one writing a changed stage to the game's files, giving the files it wrote. Its stages and tries are `playtest`'s |
| `importers` | `import`, `patch` | `Importers::standard()` and its own formats and kinds (on the short path, `BasicTools::with_importers`) |
| `bake` | `bake`, `check --baked` | a `GameBake`: its `Bake` (the assets it bakes and its stamp), the bundle of its sources for the target, and its formats |

A game on the short path (a `shuyi_platform::BasicGame`) gives
`shuyi_cli::BasicTools::new(game)`: `frame` and `frame-png`, `lang`,
`check` (its files' errors), `font_atlas` (its loaded atlas), `session` (`Headless` over its Harness, with
no scene), `session_edited` (the changed file in a layer laid over its
files, in place of any layer `BasicGame::over` laid there), `controls` (its keymap and every screen it can show) and `bake`
(`BasicGame::bake`: its English, language packs, palette and font atlas baked, every other
file as its own bytes, stamped with its id and version). Its `importers`,
which `import` and `patch` use, are `Importers::standard()`'s kinds and,
read as the game loads them, its keymap, the English of `en.ron` alone and
`palette.ron` with the engine's colours required (a palette of another name
needs none). The formats of `BasicGame::formats` are read too, with no second
registration. `BasicTools::with_importers` adds the game's own kinds, and
other formats, on top: `importers.formats.register(format)`, then
`importers.kind::<K>(summary)`. A stage adds to it,
each optional and a function of the game's types (ticket 3465):
`with_scene` (the scene of a stage screen `S`: its map's text and its data,
the error "no run is open" while no `S` is on the stack), `with_events` (the
events of `S`, each as its `Debug` text, or `with_events_in_words`),
`with_seed` (`--seed N` for `frame-png`, `run` and `scene`, set in the game's
part), `with_replay` (a `TickRecord` played with `replay::ticks` from a first
state of the game's part and the record's seed), `with_playtest` (a
function making the playtest's plan of the game's part, most simply a
`PlaytestPlan::ticks`, and its default tries; one unnamed stage) and
`with_one_bit` (the pattern map beside `palette.ron`, `palette@onebit.ron`
unless `with_one_bit_from` names another, on every one-bit target). Snake
(`examples/snake/src/tools.rs`) uses them all. A game with several playtest
stages or importers writes its own `GameTools` and calls `BasicTools`'
methods for the rest.

Hello, Grid's `src/tools.rs` writes every one. A game made with `shuyi
new --template grid` writes every one but `autobalance_plan`, which needs
knobs of its own stage: its stage's `Tools`
(`crates/game/src/stages/top_down_grid/tools.rs`) adds a scene, records,
a playtest plan that is a plain bot run (one bot, no checks) and the
map's importer on top of `BasicTools`' own, and calls `BasicTools` for the
rest, `bake` among them.

A state hash is `shuyi_core::state_hash`, over any `Serialize` state: the
same on every platform and every run, if the state's maps are ordered.

## The playtest in CI

A game's CI plays its bots with the engine's reusable workflow,
`.github/workflows/playtest.yml` (ticket 2021). On every pull request
or push that changes one of the game's levers it runs `cargo shuyi
playtest --every-stage --brief`, puts each stage's report in the job's
summary, a fenced block a stage, and fails only when the command does:
an `::error::` names each stage blocked (a bot under its floor), or
says the playtest itself broke, with its code and error (`SH3001`,
`SH3002`, `SH3004`, `SH3005`) or that no report was written. A missed
band is reported, never a failure. A game calls it from a workflow of
its own (the grid template's game has one):

```yaml
concurrency:
  group: playtest-${{ github.event_name == 'push' && github.sha || github.ref }}
  cancel-in-progress: ${{ github.event_name != 'push' }}

jobs:
  playtest:
    uses: ibasho-corp/shuyi-engine/.github/workflows/playtest.yml@<engine commit> # the engine's commit
    with:
      levers: bash .github/playtest-levers.sh
```

| Input | Default | Means |
| ----- | ------- | ----- |
| `paths` | every file but `*.md`, `docs/*`, `tickets/*` | The changed files that make a play: shell patterns, one a line, from the repository's root. The first that matches a file decides: `pattern` plays, `!pattern` doesn't; a file none matches doesn't |
| `levers` | none | A command in the game's repository, run from its root, that reads the changed paths on stdin, one a line, and prints `play=true` or `play=false`. When given, `paths` is not used: for rules shell patterns can't say (tests never play, wherever they are) |
| `working-directory` | `.` | The game's folder, with its `shuyi.ron` |
| `system-packages` | the macroquad libraries the templates' CI installs | The apt packages the game builds with, space-separated |
| `build` | none | A command run before the playtest, to build what it runs (a release build of the tool program) |
| `command` | `cargo shuyi playtest --every-stage --brief` | The playtest; the workflow adds `--report <file>` and reads the file to say why it failed |
| `allow-no-plan` | `false` | Pass, with a notice, while the game gives no playtest plan (`SH3001`): for a game whose tools don't give one yet. Drop it once they do, so a plan that stops working fails. The grid template's game has a plan, its bot run, so it doesn't set it |
| `timeout-minutes` | 120 | The playtest job's timeout, and each `play` job's |
| `jobs` | 1 | How many jobs play at once, up to 256 ([below](#a-playtest-over-several-jobs)) |
| `merge-command` | `cargo shuyi playtest --brief` | With `jobs` past 1, what judges the parts: the program `command` runs, without the flags that say how to play. The workflow adds `--merge <files>` and `--report <file>` |

A game with private files (ADR-0111) passes their key by name, as the
grid template's game does, never with `secrets: inherit`:

```yaml
    secrets:
      PRIVATE_ASSETS_KEY: ${{ secrets.PRIVATE_ASSETS_KEY }}
```

| Secret | Means |
| ------ | ----- |
| `PRIVATE_ASSETS_KEY` | Optional. The private repository's read-only deploy key. When the game has its action `.github/actions/private-files` (the template's part `private-files`), the `playtest` job runs it after its checkout and before it builds, so the bots play the real game: as in the game's `ci.yml`, a run on the game's own repository without the key fails, and a fork's pull request warns and plays the public files. The action works at the repository's root, so a `working-directory` other than `.` with its own action is refused. Such a game's job caches no build (`target/`), which a fork's pull request could restore, and no job uploads an artifact but a part's report |

The changed files are a pull request's (its merge commit against the
base) or a push's (`before..HEAD`, every commit pushed). A push with no
earlier commit to compare with (a new branch, a force push) plays, and
so does any other event (`workflow_dispatch`). The workflow always runs
and reports: `detect` decides, and the `playtest` job is skipped by its
`if:`, never by a workflow's `paths` filter, so a check that branch
protection requires reports on every pull request (game ADR-0014, as
the engine's own `changes.yml`). `concurrency` is the caller's: the one
above cancels a pull request's earlier runs, and never a push's, whose
levers would otherwise go unplayed when the next push lands. The
history `playtest` keeps is per checkout: CI starts each run without
one.

### A playtest over several jobs

A run too long for one job is split with `jobs: 8`: eight `play` jobs each
build the game and play an eighth of every stage's tries (the workflow
adds `--part <i>/8` to `command`), and `playtest` joins their reports with
`merge-command` and says what the one job would: the same checks, summary
and errors. It costs a build a job, so it pays when playing takes longer
than building. `command` can't have `--time`, and the tries must be at
least `jobs`.

- A `play` job fails only when the playtest breaks, never on a floor.
- `playtest` fails before it builds when a part gave no report, naming its
  number: its job failed or ran out of time. *Re-run failed jobs* plays
  only those again.
- Each part's report is an artifact kept for a day
  (`playtest-<key>-part-<i>`), from a job with the private files too
  ([ADR-0299](adr/0299-a-playtests-part-leaves-its-job-as-a-report.md)):
  it holds what the job's log prints, and no try's record.

## Mutation testing in CI

A game's CI mutates a pull request's diff with the engine's reusable
workflow, `.github/workflows/mutants.yml` (ticket 3547). It counts the
diff's mutants, runs the tests unmutated once, then tries the mutants in
shards, and fails when a mutant is missed. The game pins the call by the
engine's commit, as it does [the playtest](#the-playtest-in-ci), and the
workflow reads its own scripts from that commit. The templates' games
don't run it; a game adds a workflow:

```yaml
name: Mutants
on: pull_request
permissions:
  contents: read
jobs:
  mutants:
    uses: ibasho-corp/shuyi-engine/.github/workflows/mutants.yml@<engine commit> # the engine's commit
    with:
      test-exclude: game-app
      outcome-cache: true
      save-outcomes: true
```

| Input | Default | Means |
| ----- | ------- | ----- |
| `code` | empty | `'false'` skips the run, for a caller that classifies its changed files first |
| `packages` | the workspace's, as `.cargo/mutants.toml` says | The packages to mutate and test, space-separated |
| `features` | none | The features to build them with |
| `test-exclude` | `shuyi-app` | The crates the unmutated run leaves out |
| `system-packages` | `scripts/setup-linux.sh`, when the game has it | The apt packages to install instead, space-separated |
| `proptest-seed` | unset | `PROPTEST_RNG_SEED` for every test run |
| `outcome-cache` | `false` | Leave out the mutants an earlier push of the pull request caught or found unviable. A mutant stays caught when lines above it move, and comes back when its function changes. The `gate` and `baseline` jobs are skipped once none is left |
| `save-outcomes` | `false` | With `outcome-cache`, save what this run caught for the next push |
| `gate` | none | A command, such as `cargo fmt --all --check && cargo clippy --workspace`, that a `gate` job runs and the shards wait for |
| `before-mutants` | none | A command each shard runs before its mutants; `MUTANTS_LEFT` names a file of the mutants left |
| `timeout-minutes` | 90 | A shard's timeout |
| `adapters` | `false` | The engine's own sound adapters' jobs; no game sets it |

A game with private files passes `PRIVATE_ASSETS_KEY` by name, and has
the action `.github/actions/private-files`, as for the playtest. Its jobs
then cache no build and upload no `mutants.out`.

## The templates

`shuyi new <dir>` makes a game from the engine's template,
`templates/shuyi-default`, made of parts that the answers pick
([`templates.md`](templates.md), ADR-0013 §3). It builds and passes its
own gates as it is. Two short names stand for sets of answers:

- `--template blank` (or no answers): the `base` part alone. One screen,
  the title, with the game's name, on the short path: its `lib.rs` names
  who it is (`app_info::APP`), its files, its data type
  (`BasicData<stages::Action, stages::Own>`), its title and its screens in a
  `BasicGame`; its `main` is one call (the
  prelude's `run_game`); its tool program gives `game::stages::tools()`,
  the engine's `BasicTools`. Its menus sound from the start: its
  `files/audio.ron` names the four cues the engine's menus and cursors
  play (`ui_move`, `ui_select`, `ui_cancel`, `ui_cursor`), each a sound
  effect in `files/sfx/` written as a few numbers (`.sfx.ron`, the `sfx`
  feature of `shuyi-assets`, which its game crate turns on;
  [`formats.md`](formats.md#sound-effects-sfxron)), and a test checks
  each plays;
- `--template grid` (`--set perspective=top-down-grid`): `base` and the
  part `stage-top-down-grid`. The title's Confirm starts a top-down grid
  stage: a rules crate over `TurnRules` (walk to the goal while a
  wanderer takes a random step after each of yours), the stage painted
  by the engine's glyph skin, its map, lights and seed as `BasicData`'s
  own part, and a `GameTools` of its own with a bot, records and every
  operation of the contract wired.

Each has its crates, `shuyi.ron`, `AGENTS.md` (and `CLAUDE.md`), the
engine's skill pack in `.claude/skills/` (all but the modules' skills,
which `add` copies), CI with the gates (`fmt`, `clippy`, the tests, `check`, `check --target all`,
`check-keys` and `lint`), and the `cargo shuyi` alias. The grid game also
has `.github/workflows/playtest.yml`, which calls the engine's playtest
workflow ([The playtest in CI](#the-playtest-in-ci)) at the engine's
commit it builds with: a release's, a 40-digit `--engine-rev`, else `main`. Its
playtest plan is its bot run, with no checks, until it writes a
`playtest.ron` (the `shuyi-balance-bots` skill).
Each also has `.github/workflows/release.yml` and `export.yml`
([ADR-0114](adr/0114-a-games-release-from-a-tag-one-plan-one-export-workflow.md)):
a pushed tag `vX.Y.Z` runs the gates (`ci.yml`, called as a reusable
workflow), `export --plan --tag`, `export.yml` once for each entry CI
builds (one target's `export <target> --release` on its runner and in its
image, uploaded as the artifact `package-<target>`, sealed with
`PRIVATE_ASSETS_KEY` when a public repository's package holds the private
files), then a GitHub Release of the tag with each package and
`SHA256SUMS`, attested on a public repository. It publishes nowhere by
default ([ADR-0133](adr/0133-a-release-publishes-nowhere-by-default-debug-files-in-a-draft-sealed-packages.md)):
the release is a draft unless the repository variable
`PUBLISH_ON_GITHUB` is `true` or the repository is private, and the debug
files go in a draft of their own, `<tag>-debug`; with the repository
variable `ITCH_GAME` and the secret `BUTLER_API_KEY`, butler pushes each
package but a prerelease's to itch.io. Run from the Actions tab, it is a dry
run: no release and nothing pushed. Its `ci.yml` fails first when
`Cargo.lock` isn't committed, runs `clippy` and the tests `--locked`, and,
as every job of these workflows, reads no Actions cache on a tag. The
engine's CI exports its example through a byte-equal copy of
`export.yml`.
Who the game is, its name and its id `com.example.<crate>`, is
`shuyi.ron`'s `app`, and `crates/game/src/app_info.rs` is the file
`cargo shuyi app-info` writes from it: its saves are kept under the id,
so `check --target all` warns of the placeholder until the game sets its
own. Its targets give the font's `capital_px`, 10, under the 12 px the
`desktop` and `web` profiles recommend, which each warns of too. Its `window_icons` is `crates/game/icon`, and its `icon` is
commented out: when the game sets one, `app-info` writes the window's
icons there and `APP` carries them. A game made before the part keeps its code; when it adds the part,
it sets `storage` to the storage name it had, so its players' saves keep
loading. The game crate
depends on the engine through the `shuyi` crate, its front door, with no
module on: the template's own parts need none. It installs
`shuyi::enabled_modules` once, in its `BasicGame::modules`, so `add`
needs no change to the game's code. The grid stage's rules crate depends
on `shuyi-core` and `shuyi-assets` alone, which keeps it pure. The game
depends on the release its `shuyi` is, on the engine's repository at `main`
or at `--engine-rev <commit>`, or on the checkout at `--engine-path <dir>`. CI makes a game
with each short name on every pull request and runs its gates.

The lines a game's author owns are counted by `cargo xtask
template-lines` (ticket 2512), in the game each short name makes (none
written) and in each folder under `examples/`: the code (Rust outside
`tests/` and outside `#[cfg(test)]` items), the tests, the data (text
under `files/`) and the setup (`Cargo.toml`, `shuyi.ron`, the toolchain,
`rustfmt`, `clippy` and Cargo settings, and the workflows). A line counts
when it isn't blank or only a comment. Markdown, pictures, licenses,
generated files, the builds and the engine's skill pack are left out.
`--json` lists every file. A new `blank` game's code is capped in
`tools/line-budget.ron`, which only goes down: CI's `tickets` job runs
`--check`, which fails over the cap or 10 or more under it. A part every
new game needs goes in the engine ([ADR-0036](adr/0036-the-short-path-ready-made-parts-beside-the-long-form.md)).
