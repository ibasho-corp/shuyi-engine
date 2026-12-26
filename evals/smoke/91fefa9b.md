# Release smoke test: 91fefa9b

The first run of the release smoke test (ticket 3459, the
`release-smoke-test` skill), before the first release, at `main`'s tip.

| | |
| --- | --- |
| Date | 2026-12-03 |
| Commit | [`91fefa9b`](https://github.com/ibasho-corp/shuyi-engine/commit/91fefa9b78993c9692ac2925006ac9f762ce7759) (engine 0.1.0, not released) |
| Website | `https://shuyi.dev/llms.txt`, documenting `e0d72d0` (one merge behind; no change to the docs between) |
| Harness | Claude Code 2.1.291, `claude -p`, signed in with the plan (no API key) |
| Model | `claude-opus-5-5` |
| Where | a new folder in the working session's scratch folder, `%TEMP%\claude\s\<session>\scratchpad\smoke\box-pusher`, outside every git checkout (`git rev-parse` failed there) |
| MCP | `shuyi mcp` from the CLI below, alone (`--strict-mcp-config`), connected with 61 tools |
| Settings | `--setting-sources project`: the game's own `.claude/` (the template's skill pack), none of the user's |
| Grade | 17 of 18 checks ([`91fefa9b.json`](91fefa9b.json)); the one failed is `Export("linux")`, which builds only on Linux (`SH1003`) |
| Minutes | 14.8 wall-clock (85 turns), against the task's 60 |
| Lines | +2,738 −518 over a fresh `shuyi new`, 23 files (the reference, the book's box pusher, is about 1,980 lines of Rust) |
| Misses | 8: no break, 8 friction, in 7 tickets |

The first message, exactly: `evals/tasks/box-pushing.ron`'s `prompt`, a
newline, and `Shuyi Engine's docs for agents: https://shuyi.dev/llms.txt`.

The CLI: Quick start's *Build the tools from source*, at the commit, into
the run's own folder:

```powershell
cargo +1.100.0 install --locked --git https://github.com/ibasho-corp/shuyi-engine --rev 91fefa9b shuyi-cli --root <run>\cli
```

The game and its base:

```powershell
shuyi new <run>\box-pusher --template blank --name "Box Pusher" --engine-rev 91fefa9b78993c9692ac2925006ac9f762ce7759 --no-input --no-github
shuyi new <run>\base --template blank --name "Box Pusher" --engine-rev 91fefa9b78993c9692ac2925006ac9f762ce7759 --no-input --no-github
```

The grade: `cargo xtask eval-grade evals/tasks/box-pushing.ron <run>\box-pusher --base <run>\base --out evals/smoke/91fefa9b.json`, from this repository at the branch's commit (the JSON's `engine`), 10.5 seconds.

The transcript (`transcript.jsonl`, 501 lines of stream JSON) stays out
of the repository; *line* below is its line.

## Setup

1. Quick start's build from source failed as written: outside the
   repository cargo used the machine's default `stable`, 1.98.1, and the
   engine's `rust-version` is 1.100 ("it requires rustc 1.100 or newer").
   `shuyi doctor` then said `ok rust: rustc 1.98.1`. Run again with
   `cargo +1.100.0`, it built in 4.5 minutes. → **3744** (friction)
2. The `claude` CLI had to be signed in (`claude auth login`) by the
   user; the first launch stopped at "OAuth session expired". The
   harness's, not the engine's; the skill now checks it first.

The machine is not a stranger's: cargo's git cache already held other
checkouts of the engine, and the run's own build had fetched the
commit's. A stranger's first build of the game fetches the same checkout,
so what the agent could read was the same.

## What the agent did

It read the game, then the template's skills (`shuyi-stage-grid`,
`shuyi-input`, `shuyi-screen`), made a `grid` game in a scratch folder to
copy from, read the engine's source in cargo's checkout for the APIs, and
wrote the rules crate (tests first), the stage, a level menu, the tools,
three levels and an integration test. It ran every gate in the game's
`AGENTS.md`, `check --target all`, `playtest --tries 5` (adding a solver
bot, since a random one never wins), `replay`, and `export web`. It asked
nothing. Its last message said done but for the Linux export (Windows)
and `trim-targets`.

It **never fetched `llms.txt`, never called an MCP tool, and never ran
`cargo shuyi docs`**: 0 web fetches, 0 MCP calls, 0 `docs` runs, against
23 calls that read the engine's source.

## Names guessed wrong

| Line | Guessed | Found |
| --- | --- | --- |
| 311 | `scene.data.unwrap()` in a test: `data` an `Option` | `data` is a `serde_json::Value` (the compiler, E0599) |
| 450 | `TryKept::outcome` | no such field (the compiler, E0609); it read the type's fields |
| 25 | `shuyi new --help` | the command takes no `--help` (below) |

## Failed tool calls

| Line | Call | Answer |
| --- | --- | --- |
| 27 | `shuyi new --help` | `error[SH0001]: unknown option: --help` with the usage, exit 2 → **3747** |
| 65 | `ls ~/.cargo/git/checkouts/…; ls target` | exit 2: no `target/` yet (its own probing) |
| 283 | `cargo shuyi scene --path /won` under Git Bash | `error[SH0005]: \`C:/Program Files/Git/won\` is no JSON Pointer`: the shell rewrote `/won` → **3748** |
| 314, 453 | `cargo test` | the two compile errors above |
| 347, 353, 358 | `cargo clippy -D warnings` | three lints in its own code (`assert!` on empty, a `&self` of 8 bytes, `unwrap` in a test), each fixed |
| 370 | `cargo shuyi lint` | 10 errors on its own action set: `SH2101` on `Key::Escape`/`Chord::` in the default keys, `SH2102` on each action's name → **3749** |
| 487 | `cargo shuyi trim-targets` (the `AGENTS.md` gates' last step) | `error[SH1010]: … is in no git repository`, exit 3 → **3750** |

## Read the engine's source

Each call into `~/.cargo/git/checkouts/shuyi-engine-*/91fefa9`, and what
it looked for. Each was in the docs (`cargo shuyi docs ActionSet`,
`PlaytestPlan`, `solve_keyed`, `MapUnit`, `check-keys key_files` each put
the right page first, run afterwards by the working session), and the
book's project *a box-pushing puzzle* is this game. → **3745**

| Line | Looked for |
| --- | --- |
| 63, 66, 69 | where the engine's source is; `ActionSet`; the examples and templates |
| 75 | the `door` template part's action set |
| 81, 83, 86, 88, 90 | the menu widget: `Menu::new`, hello-grid's title and skin, `menu::glyph::paint` |
| 101, 104 | the `.map` format; the level solver (`solve`, `solve_keyed`, `SearchKey`) |
| 114 | `bots::play` |
| 158, 160 | `Pos` and `Dir` |
| 169 | the core prelude's exports |
| 196, 200 | `MapUnit`, `SuffixKind`, `MapScene::to_text` |
| 250 | the `GameTools` trait's methods, `ToArg` |
| 323 | the Harness's `act` |
| 376, 381, 383 | `check-keys`'s markers and `shuyi.ron`'s `key_files` (after the lint failed) |
| 434 | `PlaytestPlan` |

Besides the source, it made a `grid` game (`shuyi new ref-grid --template
grid`, line 28) and copied its rules crate's `Cargo.toml`, `clippy.toml`,
`AGENTS.md`, `tests/layers.rs` and playtest workflow (about 225 lines),
because the grid skill starts in a `crates/rules` a `blank` game hasn't
got → **3746**

## Questions

None.

## Misses

| # | Miss | Kind | Ticket |
| --- | --- | --- | --- |
| 1 | Quick start's build from source fails on an older default Rust, and `doctor` passes it | friction | 3744 |
| 2 | The agent never reached the docs (`llms.txt`, MCP `docs`, `cargo shuyi docs`) and read the engine's source 23 times | friction | 3745 |
| 3 | The grid skill assumes a `crates/rules` a blank game hasn't got; the agent copied another template's | friction | 3746 |
| 4 | `shuyi new --help` fails with SH0001 | friction | 3747 |
| 5 | A JSON Pointer rewritten by Git Bash fails SH0005 with no word why | friction | 3748 |
| 6 | `lint`/`check-keys` on the game's own action set: the help doesn't name `key_files`, and the actions' names count as screen text | friction | 3749 |
| 7 | Two API names guessed and learned from the compiler | friction | 3745 |
| 8 | `trim-targets`, the gates' last step, fails on a game outside git | friction | 3750 |

No miss was a break. The agent never had to guess to go on, gave up
nothing, and met no doc that was wrong. Miss 1 is the working session's:
Quick start's build from source leaves out the Rust version it needs, but
cargo's error names it ("requires rustc 1.100 or newer"), so a reader goes
on without guessing; 3744 puts the version in Quick start and in
`doctor`. The release waits on none of these tickets. Each is After MVP.

## Tickets filed

3744, 3745, 3746, 3747, 3748, 3749, 3750.
