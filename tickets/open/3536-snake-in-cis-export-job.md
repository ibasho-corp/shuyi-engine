---
id: "3536"
title: "CI exports Snake and Trails on main and on a PR that touches their exports: their packed builds, and the export check's file lists by program"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2739"]
nick_input: none
completed:
---

# 3536 — CI exports Snake and Trails

## Context

2739 wrote `examples/snake`. Its ticket asked it into CI's `export` job
(3004): `shuyi export` of each target, then `tools/export-check/ci.sh`.
Since 3926 that is three jobs in `.github/workflows/ci.yml`: `export`
(`windows`, and `macos` on pushes to main), `export-web` and
`export-linux`. The last two are apart because `bench` needs their
packages, and a `needs:` on a matrix waits for every leg. All three
export `examples/hello-grid` alone (`dir:`), and the checks are Hello,
Grid's:

- `tools/export-check/<target>.txt` list each package's files by the
  program's name (`{base}/hello-grid`, `hello-grid.wasm`) and Hello,
  Grid's own extras (`ABOUT.md` and `capture/frames.ron`, its `export`
  part's `beside`);
- `check.sh`'s `packed` step fails a program that holds the text of
  `files/keymap.ron` or whose report names no pack (ticket 3300): the
  game must read its files from a pack beside the program in a release
  export, which a game does through a `packed` feature;
- `check.sh` fails an exposure report without `"declared": true`: the
  game needs a `disclosure` part in `shuyi.ron`.

Snake embeds its files, has no `packed` feature, no `export` part and no
`disclosure` part, so 2739 left it out of the job.

Two facts decide where a second game's export goes:

- **It costs about 32 runner minutes a game**: 15.5 (Windows) + 9.2
  (Linux) + 7.7 (web), the longest of four measured runs of Hello,
  Grid's legs, so an upper estimate. Hello, Grid already covers the
  exporters on every PR. What another game adds is its own `packed`
  feature and `disclosure` part.
- **`export.yml` names its artifact `package-<target>`**, with no game in
  it, and `actions/upload-artifact` refuses a second artifact of one name
  in a run.

Amended 2026-12-22 (audit): the games' exports are a job of their own, on
`main` and on a PR that touches them, not a `game` dimension that adds
legs to every PR and makes `bench` wait for them.

## Nick input

None.

## Scope

**In:**
- **Snake's packed build**: a `packed` feature, and its files read from
  `snake.pack` beside the program in a packed build
  (`shuyi::app::pack_beside_program`), as the template's base does
  (`templates/shuyi-default/base/crates/game/src/lib.rs`, `files()`);
  its `disclosure` part in `shuyi.ron` (`allowed_pack_entries` of its
  files).
- **The export check by program**: `check.sh`'s lists take the program's
  name (`{program}`, from the report's `package`), and a game's extras
  live in a list of its own: `tools/export-check/<target>.txt` keeps
  what every package holds, and `tools/export-check/<game>/<target>.txt`
  adds the game's (Hello, Grid's `ABOUT.md` and `capture/frames.ron`).
  `ci.sh` passes the game's folder name.
- **The job**: a new job, `export-games`, calls `export.yml` with a
  matrix of `game` (`snake`, `trails`) and `target` (`windows`, `linux`,
  `web`, and `macos` on pushes to main alone, excluded as in `export`).
  - It runs on pushes to `main`, and on a pull request only when a new
    output of `scripts/ci-changes.sh`, `export_games`, is true: the diff
    touches one of these games, `tools/export-check/`, the exporters
    (`crates/cli/src/export.rs`, `crates/cli/src/export/`), `export.yml`
    or `ci.yml`. `trails_server` is the model for the output.
  - So any other PR that breaks a game's export shows on `main`, not on
    the PR. That is the trade for not running six legs on every code PR.
  - `export`, `export-web` and `export-linux` stay Hello, Grid's alone,
    and `bench` waits for nothing new.
  - `export.yml` gains an optional `name` input, empty by default, that
    goes in the artifact's name (`package-<name>-<target>`), so a game's
    release is unchanged. The template's copy stays byte-equal
    (`crates/cli/src/contract/new/tests.rs` checks it).
  - The job's row in `tools/ci-jobs.ron`, its place in `ci-result`'s
    `needs:` and in `reuse`'s `JOBS`, and its gate in
    `crates/xtask/src/gates.rs`.
- **Trails** (2788, done: `examples/trails`): its own `packed` feature
  and `disclosure` part, as snake's.
- **Either order with 3605:** if 3605 is done (`examples/delve`), add
  `delve` to `export-games` beside snake the same way; if not, nothing to
  do here (3605 then adds delve beside snake).

**Out (do not do):**
- Booting a game's packed web export in the `web-render` job: Hello,
  Grid's boot covers the page and the loader.
- The Playdate export, which never runs in CI (3010; 3353 builds snake's).
- Any change to what a package holds.

## Implementation steps

1. Read 3004's, 3300's and 3081's completion notes, `export.yml`,
   `tools/export-check/`, and the base template's `files()`.
2. Snake's and Trails' `packed` features and `disclosure` parts. Boot
   each one's `cargo shuyi export web --release` page once with
   `tools/web-check/check.py boot`, and say so in the notes.
3. The lists by program and `ci.sh`'s game argument; Hello, Grid's
   extras in their own lists. The text `check.sh`'s `packed` step greps
   for, `layout.arrows`, is in snake's and trails' `files/keymap.ron`
   too, so the step holds for them as it is.
4. `export.yml`'s `name` input in both copies, the `export_games`
   output, then the `export-games` job. This PR changes `ci.yml`, so it
   runs the job itself.
5. The gates.

## Acceptance criteria

- [ ] `export-games` exports and checks snake and trails for Windows,
      Linux and the web on this ticket's PR, and for macOS too on `main`.
- [ ] A pull request that touches none of `export_games`' paths has the
      same export legs as before, and `bench`'s `needs:` is unchanged
      (the classifier's test).
- [ ] Hello, Grid's legs check the same files as before.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, on every PR: snake and trails each load from the pack `bake`
  makes of them what they load from their files, as
  `examples/hello-grid/tests/it/pack.rs` does; the classifier's
  `export_games` cases.
- Integration: the `export-games` legs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
