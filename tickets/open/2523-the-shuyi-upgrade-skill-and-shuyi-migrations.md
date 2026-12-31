---
id: "2523"
title: "The shuyi-upgrade skill: a game moved to a newer engine from the plan shuyi changes answers, and a check that every Breaking line has its migration block"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2005", "2804", "1134", "2010", "2012", "3456"]
nick_input: none
completed:
---

# 2523 — The shuyi-upgrade skill and the migration check

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8. When a release breaks a project's code, the others help
the project across:

- Bevy publishes a migration guide for each release, with before and
  after code; each entry is drafted in the PR that breaks
  (`bevy.org/learn/migration-guides/`).
- Unity's API Updater rewrites calls to APIs marked obsolete with an
  upgrade rule when a project opens in a newer editor
  (`docs.unity3d.com/Manual/APIUpdater.html`).
- Godot converts a 3.x project after a dry run
  (`--validate-conversion-3to4`), and its release policy says which
  versions get fixes
  (`docs.godotengine.org/en/stable/about/release_policy.html`).
- Unreal marks an API deprecated with a macro that names the version it
  went out of date in, and removes it some releases later.
- Cargo's SemVer guide says to mark a renamed item deprecated and keep
  the old name with a `pub use` before removing it
  (`doc.rust-lang.org/cargo/reference/semver.html`).

What Shuyi has (read on 2026-10-21):

- No `#[deprecated]` anywhere in `crates/`. 2226 plans the first ones
  (`Lang::english` kept one release as a deprecated alias of
  `Lang::source_text`).
- 4248's version-policy ADR (semver, 0.x, "a note in the changelog, a
  pin bump in the game") and 2804's `Breaking:` lines, listed first in
  the changelog. On 2026-10-20 this comparison added to both:
  deprecate where a forwarder is cheap, fix the latest release only,
  and put a `migration` block under each `Breaking:` line (YAML in a
  fenced block: `since`, `what`, `old`, `new`, `before`, `after`, and
  an optional `find`, the strings that find a call site). A block's
  `since` is the workspace version after the PR that breaks. 2804
  parses the blocks and gathers them into a migration guide per
  release.
- 2010 shows each PR's API change in CI and requires a `Breaking:` line
  when it breaks; its `breaking_lines` (`crates/xtask/src/tickets.rs`)
  reads them. Its Out leaves checking that a `migration` block is under
  each line to this ticket.
- The `work-ticket` skill (§3, *Public API*) asks for a version bump
  and a changelog line for a breaking change after the first release,
  and (§5) for the game PR that moves the pin. The game follows each
  break by hand, through its own `engine-change` skill and `cargo xtask
  engine-pin`.
- ADR-0005 §3 lists the 15 skills of 1134's pack. None moves a game to a
  newer engine (`shuyi-ship` is the nearest, and it builds and ships).
  1134's `shuyi new` copies the pack into each new game.
- 2517 plans `shuyi upgrade`, which rewrites a game's content files when
  a format renames a field. It leaves the game's Rust code to this
  ticket.
- 2012 keeps the engine's `rust-toolchain.toml` and its templates'
  equal, and 3511 keeps the engine's root `rust-version` at or below
  them. 2012's `bump-rust` skill moves the engine's Rust. 2012 leaves moving a `shuyi new` game to a newer engine and Rust
  to this ticket.
- `cargo shuyi` is an alias that runs the game's own tool program
  (`templates/shuyi-default/base/.cargo/config.toml`). It can't run while the game
  doesn't build on the new engine, which is when an upgrade needs it.
  The `shuyi` binary of `shuyi-cli` runs `new`, `doctor` and `schema`
  with no game (`contract::cli::without_project`,
  `crates/cli/src/contract/cli.rs:71`), and `shuyi-cli` doesn't depend
  on `shuyi-app`, so `cargo install shuyi-cli` builds no window library.
- **From 4249 (done):** a `shuyi` from a release makes games that name its
  version (`shuyi = "0.1.0"`), so a new game's `Cargo.lock` names a
  release. One built from `main` makes games on `main` (`Engine::default`,
  ADR-0261). A workflow's `uses: …@<commit>` names the release's commit,
  and `shuyi.ron`'s `created_with` the engine. A game on a
  git revision or an engine checkout is still handled (below).

Why it matters:

- Visions of Shuyi moves to released versions with game#1766. From then on
  its pin bump crosses breaks that other tickets made, not only the one
  its own session just wrote. A list of the changes since its version,
  with the lines of its code that still use the old names, makes that
  bump a checklist.
- A game made with `shuyi new` is made by people, or agents, who never
  read a changelog. The end goal (2026-10-19, `docs/decisions.md`) is a
  game an agent makes in under an hour; that game should also cross
  the engine's next release with one skill run.

**Amended 2026-11-28 (tickets 3455 and 3456).** This ticket first
planned its own op, `shuyi migrations`, reading a `migrations.json`
embedded in `shuyi-cli`, keyed by released version. 3455 publishes a
change feed on the site from every push to `main` (signatures before
and after, the `Breaking:` and `Behaviour:` lines, the `migration`
blocks, found by commit), and 3456's `shuyi changes` reads it from a
game's pin, a revision or a release, with the call sites of each
block's `find` strings. That op is this skill's plan, so this ticket no
longer writes an op, a JSON list or an embedded copy: it keeps the
check that every `Breaking:` line has its block, and the skill.

**From 3456 (done):** `shuyi changes [--from] [--to] [--feed] [--json]`
(`crates/cli/src/contract/changes.rs`, ADR-0171; its fields in
`docs/contract.md`) answers `from` (the old pin's full sha), `to`,
`quiet` (entries counted, not listed) and `entries`, oldest first, each
with `partial` when the range starts or ends inside it, `prs` of its
commits in the range, `api`, `breaking`, `behaviour` and `migrations`,
each migration with `found` (`file`, `line`, `column`, `text`). It exits
0 when nothing is new (`ok`), 1 when there is, 2 when the lock can't
give the pin (a path checkout, two pins, no lock: give `--from`) and 1
with `SH3004` when the feed can't be fetched or read. API lines carry no
call sites (a limit says so); a pin in no entry is taken as older than
the feed, with a limit. A new game's weekly workflow,
`.github/workflows/engine-changes.yml` (3722), keeps an
`engine-changes` issue with the text answer.

Until a release carries a `migration` block, the plan has none and the
check's tests use fake tickets. That is fine: both are ready when the
first break ships.

Most of the check is built. In `crates/xtask/src/changelog.rs`,
`Migration::check` refuses a `since` that isn't `X.Y.Z` and a `find`
string missing from `before` or present in `after`, and `since_errors`
refuses a `since` that isn't the workspace version, for the tickets the
PR adds to `tickets/done/`. `cargo xtask changelog` runs both in the
gates and in CI. What is missing is a `Breaking:` line with no block, and
a block with an empty field.

Amended 2026-12-22 (audit): the check is a function beside `since_errors`,
over the tickets a PR adds, with no command and no list of old tickets;
the skill's steps also handle a `[patch]` of the engine's and say what
to do beside the shorter `changes` answer and the template update.

## Nick input

None. Nick picks when the engine releases, with no fixed rhythm, and
fixes go to the latest release only (`D-2026-12-25.1`, `D-2026-12-25.2`).

## Scope

**In:**
- **The migration check,** in `crates/xtask/src/changelog.rs`: a
  function beside `since_errors`, called where `run` calls it, over the
  same `tickets` and `added`. It needs none of this ticket's blockers, so
  it may land before the release as a ticket of its own: if it is in
  `changelog.rs` already, this part is done. For each ticket the PR adds
  to `tickets/done/`, an error with the file and line for:
  - a `Breaking:` line under `## Completion notes` with no `migration`
    block after it, before the next `Breaking:` line or the end of the
    notes. Several blocks under one line pass. A line that says `none`
    (`Breaking: none.`, `Breaking: none (additions only).`) needs no
    block: `breaking_lines` (`crates/xtask/src/tickets.rs`) leaves those
    out (4737);
  - a block with an empty `what`, `old`, `new`, `before` or `after`
    (`find` may be absent or empty: a pack whose version rose is baked
    again, and has no call site). Not in `Migration::check`, which
    `migrations` calls for every done ticket and for 3455's feed.

  A ticket already on `main` is never checked, so no list of old tickets
  is kept.
- **The skill, `skills/shuyi-upgrade/SKILL.md`,** in 1134's pack and its
  format (frontmatter, when to use it and when not, the steps, the ops
  it names):
  - **Use it** to move a game to a newer engine release or revision,
    and when the game's `engine-changes` issue (from `.github/workflows/engine-changes.yml`) asks
    for it. **Not** for an engine change the game is making itself (the
    game's own process for that), and not for packs (bake again,
    ADR-0023 §5).
  - **The game's Rust moves with the engine.** Moving a game to a newer
    engine also moves the game's `rust-toolchain.toml` channel and its
    `rust-version` to at least the new engine's `rust-version`, because
    cargo refuses an engine whose `rust-version` is above the game's
    Rust. The engine's side of the same move is the `bump-rust` skill
    (2012). **Either order with 4217:** if 4217 is done, a new game's
    `rust-version` is the engine's minimum, not its pin, so moving a game
    to a newer engine raises its `rust-version` only when the new
    engine's root `rust-version` is above it, and the
    `rust-toolchain.toml` channel still moves to the template's pin; if
    not, move both as written here.
  - The steps:
    1. Start on a branch from a clean working tree. Run the game's gates
       (its `AGENTS.md`) and note what already fails.
    2. Pick the target: the newest release (the version on the
       `shuyi-cli = "X.Y.Z"` line of `cargo search shuyi-cli`), the
       newest commit of `main` for a game that follows `main`, or the
       version or revision asked for.
    3. Before the pin moves, while the game still builds, run `cargo
       shuyi changes --to <target> --json` (3456): it reads the old pin
       from `Cargo.lock` and the change feed from the site. Keep the
       answer: it is the plan, and its `from` is the old pin. A game
       whose tools have no `changes` op (an engine from before 3456)
       installs the newest tools beside it, without touching it
       (`cargo install --locked shuyi-cli --root target/shuyi-upgrade`,
       the binary `target/shuyi-upgrade/bin/shuyi`, `shuyi.exe` on
       Windows), and runs that binary's `changes` in the game.
       **Either order with 4571:** if 4571 is done, the answer lists only
       the API lines the game's code names and counts the rest: when a
       build error names an item the plan lacks, run it again with
       `--all`; if not, nothing to do (every API line is listed).
    4. Move the pin and the Rust. Every `shuyi-*` dependency line (in a
       game from the templates, the root `Cargo.toml`'s
       `[workspace.dependencies]`) goes to the target. For the target's
       Rust, read the engine's `rust-toolchain.toml` `channel` and its
       root `Cargo.toml`'s `rust-version` at the target
       (`https://raw.githubusercontent.com/ibasho-corp/shuyi-engine/<target>/rust-toolchain.toml`
       and `/Cargo.toml`; the templates' stay equal to the engine's pin,
       which is never below its `rust-version`: 2012, 3511). Where the
       game's are lower, raise them to those. A `[patch]` entry whose
       source is the engine's repository goes to the target too, and is
       deleted when the target has no such package: a game made before
       ADR-0252 patches `quad-alsa-sys`, which is gone, and Cargo stops on
       it.
    5. Build with `cargo clippy --workspace --all-targets`. Fix each
       error from the plan: a `changed` API line by its `new`, a
       `removed` one by the entry's `Breaking:` line and its migration
       block's `before` and `after`. Fix each `deprecated` warning by its
       note now: the old name goes in a later release (4248's policy).
       Read each `Behaviour:` line and search the game's tests and
       content for what it names.
    6. Run `cargo shuyi upgrade` for the game's content files, then
       `cargo shuyi check` (only once 2517 is done; below).
    7. Run `cargo shuyi changes --from <old pin> --to <target>` again
       (its `--from` stands in for the lock, which now names the
       target): no migration of the plan may have a call site left.
       Then the game's gates.
    8. Report: the two pins, the Rust before and after, each entry
       done, each entry left with its call sites and why, each
       `Behaviour:` line and what the game did about it, and the gates'
       results. A `partial` entry with no call site and no build error
       is done.
  - Its worked example, `skills/shuyi-upgrade/example.ron`, in the form
    1134 set (the steps of `crates/xtask/src/script.rs`, which CI's
    `skills` job runs with `cargo xtask skill-examples`): a fresh game
    from `shuyi new`, in which `changes --feed <a fixture feed whose
    newest commit is the game's pin> --json` answers `ok`. It is no
    module's skill, so `shuyi new` copies it into every new game.
  - **Either order with 2517:** if 2517 is done, step 6 is in; if not,
    leave step 6 out, and 2517 adds it when it lands. `check-skills` (1134) fails a skill that names an op the
    contract doesn't have.
  - **Either order with 3728:** if 3728 is done, the skill says a
    migration whose call sites read "not searched (this migration has
    no find strings)" is searched for by hand, from its `before`; if
    not, the skill says that of a migration whose `find` is empty in
    the `--json` answer, and 3728 updates the words when it lands.
- **Either order with 4575:** if 4575 is done, the skill's steps run
  `cargo shuyi new --plan target/template-base` before the pin moves and
  `cargo shuyi new --update --base target/template-base` after the game
  builds; if not, nothing to do (4575 adds them to the skill).
- **The templates' `AGENTS.md`** (`templates/shuyi-default/base/AGENTS.md`):
  one line under the table of tools naming the `shuyi-upgrade` skill
  for moving to a newer engine (3456 adds the `cargo shuyi changes`
  row).
- **`tickets/README.md`,** *Breaking changes*: `cargo xtask changelog`
  fails a `Breaking:` line with no block.
- **A short ADR** (the next free number in `docs/adr/`):
  - a breaking change's migration entry is written once, in the
    ticket's completion notes, in the PR that breaks (2804's block),
    and `cargo xtask changelog` refuses a `Breaking:` line without one;
  - a game's plan is `shuyi changes`, read before the pin moves, from
    the change feed (3455, 3456): one source for every game, whatever
    its pin;
  - the game's Rust moves with the engine, to at least its
    `rust-version`;
  - an entry applies where its `find` strings occur in the game's code,
    or where the compiler names its API line; pins only narrow the
    list.
  It extends 4248's version-policy ADR and 3456's ADR.
- **For the game:** nothing changes in its files or the library API.
- **Either order with 4902:** if 4902 is done, the skill's step that edits the
  manifest and the lock calls `shuyi engine pin`; if not, write the step by
  hand as below, and 4902 replaces it.

**Out (do not do):**
- The op that reads the feed, its MCP tool and the template's weekly
  workflow: 3456. The feed: 3455.
- A list of migrations embedded in `shuyi-cli` (`migrations.json`) and
  a `shuyi migrations` op: the feed replaces both (amended
  2026-11-28).
- A `templates` job step that runs the plan over a fresh game: the job
  already builds each template against the PR's engine with clippy's
  warnings denied, so an old name left in a template fails it, a
  deprecated one too.
- The deprecation rule, the fixes-to-the-latest-release rule and what a
  breaking change needs: 4248's version-policy ADR.
- The `migration` block's shape and the per-release migration guide on
  the site and in `CHANGELOG.md`: 2804.
- The `Breaking:` line itself and CI's check that a breaking PR has one:
  2010.
- The engine's own Rust bump and `check-toolchain`: 2012's `bump-rust`
  skill.
- An automatic rewriter of Rust code, like Unity's API Updater: a
  research ticket at most, once real entries show which changes are
  mechanical.
- Fixes for older releases, backports or an LTS (4248's policy: the
  latest release only).
- A game's content files: 2517's `shuyi upgrade`.
- Saves and records: 2110 and 2111.
- Compiling the `before` and `after` snippets: they are fragments.
- Changing the game's `engine-change` skill or `cargo xtask engine-pin`:
  the game's own ticket, if it wants the op.

**Estimated size:** about 420 lines (code 80, tests 120, the skill and
docs 220).

## Implementation steps

1. Read 4248's version-policy ADR, 2804's `crates/xtask/src/changelog.rs`
   and the block's shape in `tickets/README.md`, 2010's
   `breaking_lines`, ADR-0022, 1134's skill format and worked examples,
   2012's `bump-rust` skill, and 3455's and 3456's ADRs and
   `crates/cli/src/contract/changes.rs`.
2. Unless `changelog.rs` has it already, write the migration check with
   its tests, and its line in `tickets/README.md`.
3. Write the skill and its worked example. Add the templates'
   `AGENTS.md` line.
4. Write the ADR and its row in `docs/adr/README.md`. Run the gates.

## Acceptance criteria

- [ ] `cargo xtask changelog` fails, with the file and line, on a ticket
      the PR adds whose `Breaking:` line has no block, or whose block has
      an empty field. It passes on `Breaking: none`, and on a ticket on
      `main` with a break and no block.
- [ ] `check-skills` passes on `skills/shuyi-upgrade`, its steps run
      `cargo shuyi changes` before the pin moves and include reading and
      raising the game's Rust, and its worked example runs green in CI.
- [ ] The ADR is written and listed in `docs/adr/README.md`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, the migration check: a break with no block fails; two breaks
  with one block fail; two with two pass; one with two blocks passes;
  `Breaking: none` passes; an empty `after` fails; a ticket not in
  `added` is skipped; a block with no `find` passes.
- CI: the skill's worked example.

## Completion notes

*(Filled in by the session that completes the ticket.)*
