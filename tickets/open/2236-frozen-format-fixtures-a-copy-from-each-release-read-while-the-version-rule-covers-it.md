---
id: "2236"
title: "Frozen format fixtures: CI reads every text format's fixtures as each covered release's tag holds them, and a text format with no fixture fails"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2236 — Frozen format fixtures, read from each release's tag

## Context

4248 (done) wrote the version policy as
[ADR-0254](../../docs/adr/0254-version-policy.md). Its §5 covers each
text format `Formats::standard()` registers, plus keymaps, language
packs, cinematics, `.map`, `.dlg`, target profiles and `shuyi.ron`:

1. a field added with `#[serde(default)]` is not breaking;
2. a renamed or removed field or value is still read for one more
   minor release (`#[serde(alias)]`, or a field read and ignored);
3. a change of meaning always comes with a new name;
4. anything else is breaking, and its `Breaking:` line names the
   format and the field.

Nothing checks point 2. The fixtures change with the formats:
`crates/assets/src/format/builtin_tests.rs` holds them as string
constants (`PALETTE`, `MAP`, `SCRIPT`, `FILM`, `MANIFEST` and more), and
a PR that renames a field edits the constant in the same diff. So the
tests read today's form only. A rename without `#[serde(alias)]` passes
every gate, and every game's files stop parsing when it updates. Most
of the engine's file types have `#[serde(deny_unknown_fields)]`, so an
old name is an error, not a value quietly dropped.

[2517](2517-format-upgrades-shuyi-upgrade-rewrites-a-games-files-and-shuyi-check-warns-on-old-names.md)
builds the tools the rule leans on: a format lists its old names,
`shuyi check` warns on them and `shuyi upgrade` rewrites a game's files.
A change nobody lists isn't caught there. This ticket catches it.

**A release's tag is already a copy that never changes.** Once the
fixtures are files in the repository, each tag holds the ones of its
release, and CI can read them from there. No copy is committed, no
command writes one, and the release workflow needs no step.

What there is to read (from the code, 2026-12-22):

- `crates/assets/src/pack/tests.rs`'s `sources()`, "a game of one file
  of every kind the built-in formats read": the constants above, the
  keymap `crates/assets/src/keymap/sample.ron`, the engine's
  `targets/playdate.ron`, the atlas tests' `sprites/atlas.ron`, and
  binary files made by helpers;
- its `formats()`: the standard formats, with those of a game's types
  registered over test kinds (`Dlg::<Cue>`, `map_text()`,
  `KeymapRon::<sample::Action>`, `CinematicRon::<Shot, ()>`,
  `lang_pack()`, `Ron::<Table>`);
- the sound effect: `register_standard` registers `SfxRon` and
  `SfxDefRon`, and `sources()` has no `.sfx.ron` file. The golden table
  reads the preset `coin` for them;
- `shuyi.ron`, read by `Config::parse` (`crates/cli/src/project.rs`),
  whose tests use small inline texts only.

`Formats::kind_ids()` gives every kind registered with its formats' ids,
so a test can find a text format that has no fixture.
`crates/assets/src/format/golden_tests.rs` does the same for its rows
(`missing_rows`).

Amended 2026-12-22 (audit): the covered releases are read from their
tags instead of committed copies, a registered text format with no
fixture fails, the stale lists are gone, and 2005 no longer blocks it.

## Nick input

None.

## Scope

**In:**

- **The fixtures as files,** in `crates/assets/tests/formats/`, at the
  paths `sources()` gives them:
  - every file of `sources()` that a text format reads and that is a
    string constant today, `fonts/tiny.ron`, `sprites/atlas.ron` and
    `anim/water.ron` among them, and a new `sfx/coin.sfx.ron`;
  - each constant becomes an `include_str!` of its file, so every test
    reads it as before. `TABLE` (a test kind) and `BAD_CREDITS` (a broken
    file) stay constants;
  - each file ends with a newline (`.editorconfig`). The crate's tests
    pass as before, and neither the pack's snapshot nor the golden table
    changes;
  - `sources()`'s list of files and `formats()` move from
    `pack/tests.rs` to `builtin_tests.rs`, as `pub(crate) fn
    source_files()` and `pub(crate) fn game_formats()`, used by the
    pack's tests and the test below.
- **The project file's fixture,** `crates/cli/tests/formats/shuyi.ron`:
  one `shuyi.ron` that sets every field of `Config`, each part with all
  its fields. A test in `project.rs` parses it and takes the `Config`
  apart with no `..`, checking that each part is set. A new part then
  fails to compile until the fixture has it.
- **The table of readers,** in `crates/assets/src/format/frozen_tests.rs`
  (`#[cfg(test)]`, beside `builtin_tests`): a row for each fixture, from
  its path to the kind it is loaded as (`audio/audio.ron` loads
  `AudioManifest`, any `targets/*.ron` loads `TargetProfile`), and to the
  `<kind>: <format id>` names it stands for. A file another one names is
  listed as read through it (`lang/en/ui.ron` through
  `lang/xx/lang.ron`).
- **No text format without a fixture.** A test walks
  `game_formats().kind_ids()`. Each `<kind>: <format id>` is named by a
  row, or by a list of the formats outside the rule: the outside
  standards (PNG, JPEG, WebP, QOI, JPEG XL, WAV, Ogg Vorbis, FLAC, MP3,
  BMFont), our binary one-bit pictures and the test kind `Table`. One in
  neither fails, naming it. So does a file in `tests/formats/` with no
  row.
- **`cargo xtask frozen-formats`** (`crates/xtask/src/frozen.rs`):
  1. fetches the release tags (`git fetch --depth 1 origin
     'refs/tags/v*:refs/tags/v*'`; `--no-fetch` uses the tags there).
     A failed fetch fails the command: a shallow checkout without tags
     must never pass by reading nothing;
  2. picks the covered releases from the tags (`is_release_tag` in
     `changelog.rs`) and the workspace's version (`workspace_version`,
     there too): the releases of the version now's `major.minor`, and
     those of the newest earlier `major.minor` that has any. At 0.3.2,
     with 0.1.0, 0.1.2, 0.2.0 and 0.3.1 tagged, they are 0.2.0 and 0.3.1.
     At 0.3.0, not yet released, with 0.1.0, 0.2.0 and 0.2.1, they are
     0.2.0 and 0.2.1;
  3. writes each one's fixtures to `target/frozen/v<X.Y.Z>/`, with `git
     show <tag>:<path>`: `assets/` holds `crates/assets/tests/formats/`,
     `keymap/sample.ron` as `data/keymap.ron`, and `targets/*.ron`;
     `project/` holds the project file's fixture. A covered release whose
     tag has no `crates/assets/tests/formats/` fails, naming it, unless
     it is older than `FIRST` (below);
  4. leaves out each file `tools/format-breaks.ron` lists for a release
     before the entry's `before`;
  5. runs the two tests below with the folder in `SHUYI_FROZEN`. With no
     covered release it says so and passes.
- **The breaks,** `tools/format-breaks.ron`: the files that stop reading
  on purpose, a list of `(before: "X.Y.Z", file: "<path>", ticket:
  "<id>")`, empty at first. It is for the breaks point 4 allows, and the
  ticket's `Breaking:` line names the format and the field.
- **The two reading tests,** `#[ignore]`d, since only the command can
  give them files; each panics without `SHUYI_FROZEN`:
  - in `frozen_tests.rs`: for each release, a bundle of its `assets/`
    files, plus each file of `source_files()` it doesn't hold (the
    binary files the text ones name). Each file loads with
    `game_formats()` through the table. A file the table doesn't know
    fails;
  - in `project.rs`'s tests: each release's `project/shuyi.ron` parses
    with `Config::parse`;
  - both collect every error and fail once, listing each with the
    release, the file and the error. The message says what to do: read
    the old name too (`#[serde(alias = "old")]`, or a field read and
    ignored); or, for a break the policy allows, list it in
    `tools/format-breaks.ron` with its ticket;
  - the reading is a function over a folder, so a plain unit test runs it
    on a scratch folder.
- **CI** runs the command as a step of a Linux job that already builds
  these two crates' tests, not as a job of its own.
- **`FIRST`,** a constant in `frozen.rs`: the first release whose tag
  holds the fixtures as files. If no `v*` tag exists when this lands, it
  isn't needed: leave it out. If one does, it is the next version, and
  the completion notes say which releases are never checked.
- **An ADR** (the `write-adr` skill): what is read, from where and for
  which releases (ADR-0254 §5's point 2); `format-breaks.ron` for point
  4; and that a local `cargo test` doesn't read the old releases, only
  the command and CI do. The test kinds the fixtures are read with
  (`Shot`, `Cue`, `sample::Action`, the map's terrains) only grow.
- **Docs,** in `docs/formats.md`: a section *Frozen copies* (which
  releases are read, what a failure means and its fixes), and a line in
  *5. Testing it*: an engine format's fixture is a file in
  `crates/assets/tests/formats/`.
- **Either order with 2517:** if 2517 is done, both tests' failure
  messages also say to list a rename as a `Change` (in the format's
  `changes()`, or in `project::CHANGES` for `shuyi.ron`), so `shuyi
  check` warns on it and `shuyi upgrade` rewrites a game's files, and
  *Frozen copies* links 2517's *Changing a format* in
  `docs/formats.md`; if not, nothing to do (2517 adds both when it
  lands).
- **For the game:** nothing changes, and no public API moves.

**Out (do not do):**

- Reading releases older than the covered ones: the rule no longer
  promises them. 2517's `shuyi upgrade` carries a game across several
  releases.
- The binary formats: packs (refused, never migrated, ADR-0023 §5),
  one-bit pictures, and the outside standards.
- Filling in the unused fields of today's fixtures (3836 does that for
  the kinds the pack pins). A field no fixture uses isn't checked.
- A game's own kinds and files, `template.ron` (2501 and 2505 version
  it), saves (2110) and stored records (4344), and golden tables (2116).
- Finding or rewriting old names in a game's files (2517).

**Estimated size:** about 900 lines (code 300, fixtures and tests 450,
docs 150).

## Implementation steps

1. Read ADR-0254 §5, `crates/assets/src/format/builtin_tests.rs` and
   `golden_tests.rs`, `crates/assets/src/pack/tests.rs`,
   `crates/cli/src/project.rs` and `crates/xtask/src/changelog.rs`.
2. Move the fixtures into `crates/assets/tests/formats/`, and
   `source_files()` and `game_formats()` into `builtin_tests.rs`. Run
   `cargo test -p shuyi-assets`.
3. Write the project file's fixture and its every-part test.
4. Write the table of readers and the test that every text format has a
   fixture.
5. Write the two reading tests over a folder, with their scratch-folder
   unit tests.
6. Write `frozen-formats` and `tools/format-breaks.ron`. Add the CI step.
7. Write the ADR and the docs. Settle the *Either order* clause.

## Acceptance criteria

- [ ] The crate's tests pass with the fixtures read from files, and the
      pack's snapshot and the golden table are unchanged.
- [ ] A text format registered with no row fails the walk's test, naming
      its kind and id (a toy format in a test), and `SfxRon` and
      `SfxDefRon` have a row.
- [ ] On a scratch folder, an `audio/audio.ron` that writes
      `music_fade_ms` as `fade_ms` fails the reading, and the message
      names the release, the file and `fade_ms`.
- [ ] The covered releases match the Scope's examples (unit tests).
- [ ] `cargo xtask frozen-formats` on a scratch repository with two
      tagged releases writes both fixtures as each tag holds them, leaves
      out a file listed in the breaks for the older one only, and fails
      when the fetch fails or a covered tag has no fixtures.
- [ ] The project file's fixture sets every field of `Config`, and a
      scratch `project/shuyi.ron` with an unknown field fails, naming the
      release.
- [ ] CI runs the command, and its log names the releases read, or says
      there is none.
- [ ] The ADR exists, and `docs/formats.md` has *Frozen copies*.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `frozen.rs`: the covered releases for the Scope's examples, for
  one release and for none; a scratch git repository with tags; the
  breaks; a failed fetch.
- Unit, `frozen_tests.rs`: today's fixtures read as a release's with no
  error; the `fade_ms` copy; a file the table doesn't know; a registered
  text format with no row.
- Unit, `project.rs`: the fixture sets every field; an unknown field
  fails, naming the release.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
