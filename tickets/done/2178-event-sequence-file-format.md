---
id: "2178"
title: A game writes its event sequences in files, checked at load
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["2141"]
nick_input: none
completed: 2026-12-13
---

# 2178 — A game writes its event sequences in files, checked at load

## Context

Split off 2141 at its size valve (2141's completion notes). **From 2141
(done):** `shuyi_core::sequence` holds `EventSequence<A>` (an `id` and
its `steps`, built with `EventSequence::new`), `EventStep<A>` (`Do(A)`,
`Await(A)`, `Dialogue(String)`, `Wait(u32)`, `Set { var: VarName, value:
Expr }`, `If { when: Test, then, otherwise }`, `Run(String)`; built with
`EventStep::set` and `EventStep::when` too), `SequenceRunner` and
`MAX_DEPTH` (16). `SequenceRunner::run` takes the sequences as a
`&BTreeMap<String, EventSequence<A>>`. ADR-0212 records them: §4 says
the files refuse a cycle of `Run`s and nesting past `MAX_DEPTH` at load,
which is this ticket. Until it lands a game builds its sequences in code
(the book's *Scenes that wait*, `site/snippets/src/rules.rs`'s
`sequence` anchor).

2140's story language is `shuyi_core::story`: `Test::parse`,
`Test::check(&decls)` (a `Vec<StoryError>`), `Expr::parse`,
`Expr::kind_in(&decls)`, `StoryDecls` (ADR-0184).

The format follows the cinematic's (`crates/assets/src/cinematic.rs`:
`CinematicRon<S, P>` the format, `CinematicFile` the file as written,
`parse`, then `check` with the file's stem and what the game gives).
Its lines come from `shuyi_assets::ron_text` (`parse` gives a `Node`
tree with byte spans; `Node::field`, `Node::items`, `Item::value`), as
`ContentError::at` takes them.

## Nick input

None.

## Scope

**In:**
- `crates/assets/src/sequence.rs` (tests in `sequence/tests.rs`), with
  `pub mod sequence;` in `crates/assets/src/lib.rs`:
  - `SequenceRon<A>`: a `TextFormat` (ADR-0007), id `sequence`,
    extension `ron`; its asset is `SequenceFile<A>`, with `AssetKind`
    `NAME = "sequence"`.
  - `SequenceFile<A>`: a file as written, `#[non_exhaustive]` with a
    constructor, `deny_unknown_fields`, one sequence per file, its id the
    file stem (the file holds no id). The file is

    ```ron
    (
        steps: [
            Await(Walk(who: "mayor", to: (8, 4))),
            Dialogue("festival_speech"),
            Wait(30),
            Set(var: "$stalls_open", value: "true"),
            If(when: "$gold >= 3", then: [Do(Coin)], otherwise: []),
            Run("stalls_open"),
        ],
    )
    ```

    A test and a `Set`'s value are text in 2140's language
    (`Test::parse`, `Expr::parse`); `otherwise` may be left out. The
    step as written is a `#[non_exhaustive]` enum of its own
    (`StepFile<A>` or the like), refusing unknown fields in its struct
    variants. `SequenceFile` keeps each step's line, read at `read` time
    with `ron_text::parse` in a field serde skips; one built in code has
    none, and its errors name no line.
  - `parse(file, source)` and `check(files, scenes, decls)`: `files` is
    every sequence of the game, each with its shown file path and stem
    (`SequenceSource`, below); `scenes` the game's dialogue scene ids (`&[&str]`, as a
    cinematic gets the audio manifest); `decls` its `StoryDecls`. It
    returns the `BTreeMap<String, EventSequence<A>>` `SequenceRunner::run`
    takes, or every problem as a `ContentError` with the file and the
    step's line:
    - a `Run` of an id no file has;
    - a cycle of `Run`s (`a` runs `b` runs `a`, and `a` running itself),
      naming the cycle;
    - a chain of `Run`s more than `MAX_DEPTH` sequences deep (a sequence
      alone is 1), and `If`s nested more than `MAX_DEPTH` deep;
    - `Wait(0)`;
    - a `Dialogue` of a scene `scenes` lacks;
    - a test or a value that doesn't parse, or that `Test::check` or
      `Expr::kind_in` refuses (an unknown variable, a type mismatch,
      a `Set` whose value's type isn't the variable's), and a `Set` of an
      undeclared variable;
    - a bare character id in a test (ADR-0212 §3: a sequence's tests read
      variables only);
    - a step with an unknown field, which `parse` refuses with RON's line.
  - `from_source`, as `cinematic::from_source` is, only if a test or the
    docs want it.
  - How it works (settled when written, 2141's cold read):
    - Lines: `read` walks `ron_text::parse`'s tree beside the serde
      value, `steps`' items and each `If`'s `then` and `otherwise`
      items, and keeps each step's 1-based line (`ContentError::at(line,
      None)`). A step's kind is its container's name
      (`Container::name`); the game's `A` inside it is never read.
    - `check` takes `&[SequenceSource<'_, A>]`, a small
      `#[non_exhaustive]` type of the shown file, the stem and the file
      (`SequenceSource::new`), and returns `Result<BTreeMap<String,
      EventSequence<A>>, Vec<ContentError>>`.
    - A cycle is reported once, at the first `Run` on it in the
      sequence of the smallest id, naming its path (`a -> b -> a`;
      `a -> a` for one running itself). Depth is the longest chain of
      `Run`s, counted after the cycles are out (a sequence alone is 1),
      reported at each sequence that heads a chain past `MAX_DEPTH`. An
      `If` inside an `If` is level 2; level 17 is refused.
    - A bare character id: `Test::check` passes one, so `check` finds
      it with `Test::characters()` (`crates/core/src/story/expr.rs`).
    - A `Set` of an undeclared variable is one problem, and its value's
      type isn't compared then.
- Its rows and tests beside `CinematicRon`'s: its id, extension and
  limit and its `Debug` in `crates/assets/src/format/builtin_tests.rs`,
  and its fuzzed decode there (`no_bytes_panic_a_story_format`); the
  golden row `sequence: sequence` in
  `crates/assets/src/format/golden_tests.rs` (`check_rows` and
  `missing_rows`) and `crates/assets/tests/golden/formats.ron`; a line in
  `crates/assets/src/fuzz.rs`'s `register_games`, with a sample step type
  of that module's own (`docs/formats.md`, *Fuzzing*).
- New public types follow ADR-0039: `SequenceFile` and the step as
  written are `#[non_exhaustive]`; constructors take no two neighbouring
  numbers (ADR-0151).
- Docs: a row for the kind in `docs/formats.md`'s table of the formats a
  game registers with its own types (beside `cinematic`), with what the
  game gives (its step type, scenes and story declarations), and a line
  in the list of what each module's `check` checks; the module docs with
  a sample file; the book's *Scenes that wait*
  (`site/content/learn/book/rules-as-commands.md`) says a game writes
  sequences in files; the `shuyi-dialogue` skill's *A scene inside a
  sequence* shows the file.

**Out (do not do):**
- the runner and its types: 2141 (done);
- quests: 2177;
- a pack's baked form of the kind (`fuzz.rs`'s `baked!`), and hot
  reload of a running sequence: a reloaded file applies to runners
  started after it;
- a checker of the game's own step type `A` beyond what serde refuses.

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. Read ADR-0212 and `crates/core/src/sequence.rs`; read
   `crates/assets/src/cinematic.rs` and `crates/assets/src/ron_text.rs`.
2. `crates/assets/src/sequence.rs`: the file types, `SequenceRon`,
   `parse` (with the steps' lines), and `check`, which builds the
   `EventSequence`s, then walks the `Run` graph for unknown ids, cycles
   and depth.
3. The format's rows in `builtin_tests.rs`, `golden_tests.rs`,
   `formats.ron` (the hash `cargo test` prints for the new row) and
   `fuzz.rs`.
4. The docs (Scope).

## Acceptance criteria

- [x] `check` refuses each of: an unknown `Run` id, `a` running `b`
      running `a`, `Wait(0)`, an unknown scene, an unknown variable, a
      character id in a test, and an unknown field, each with the file
      and line.
- [x] A chain of exactly `MAX_DEPTH` sequences loads and runs; one
      deeper is refused at load.
- [x] A checked file runs through `SequenceRunner` to the same cues as
      the same sequence built in code.
- [x] The golden row `sequence: sequence` passes on x64 and wasm32
      (CI's `determinism` job).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each `check` refusal with its line; a file with every step kind
  read and checked; `otherwise` left out.
- Fuzz-style: `SequenceRon` joins the fuzzed decodes in
  `crates/assets/src/format/builtin_tests.rs` and never panics.
- Snapshot / integration: the golden row.

## Completion notes

`shuyi_assets::sequence`: `SequenceRon<A>` (format `sequence`, `.ron`)
reads a file as written, `SequenceFile<A>` of `StepFile<A>`s, keeping
each step's line (and those of an `If`'s two lists) from
`ron_text::parse` in a field serde skips. `check(&[SequenceSource],
scenes, decls)` checks every sequence of the game at once and builds
the `BTreeMap<String, EventSequence<A>>` `SequenceRunner::run` takes, or
returns every problem at its file and step's line. Cycles are found by
reachability between the sequences (each cycle once, at the first `Run`
on it in its smallest id's sequence, with its shortest path); depth is
the longest chain with the `Run`s inside cycles left out (Kahn's order).
The format has its rows beside the cinematic's in `builtin_tests.rs`
(id, extension, limit, `Debug`, the refusal of bytes that aren't UTF-8,
the fuzzed decode), its golden row (`sequence: sequence`), and a line in
`fuzz.rs`'s `register_games` with a step type of its own (and in
`fuzz/tests.rs`'s list of the games' formats).

Deviations:

- `check` also refuses two files of one stem (two sequences of one id),
  which the map it returns can't hold.
- A character's id is refused in a `Set`'s value too, not only in a
  test: the runner reads it as nobody there either (ADR-0212 §3).
- An `If` nested past `MAX_DEPTH` is reported once, at the `If` of level
  17, not again at each deeper one.
- After CodeRabbit's review: `SequenceFile`'s steps are read-only
  (`steps()`), so the lines kept beside them can't go stale; a step's
  line comes from an index of the file's line breaks, made once; the
  sets of sequences that run each other are found by Tarjan's algorithm,
  with no matrix of every pair. A set with several circles is one problem,
  naming one circle and the set's other sequences.
- `from_source` was left out: no test or doc wanted it.
- `check` needs `A: Clone`, as it builds the sequences from the files it
  borrows.
- `check_rows` in `golden_tests.rs` passed clippy's 100 lines with the new
  row: the cinematic's and the sequence's rows moved to
  `check_story_rows`.
- The size grew past the 900 planned with the review's fixes and the
  tests CI's mutants asked for; the clean split would have been the graph
  checks (cycles and depth) apart from the per-step checks.

Searched the game for `shuyi_assets::sequence` and `SequenceFile`
(`gh search code --repo ibasho-corp/visions-of-shuyi`): no hit. An
addition, no break.

Book: `rules-as-commands.md`'s *Scenes that wait* shows a file and what
`check` refuses.
Skills: `shuyi-dialogue`'s *A scene inside a sequence* shows a file and
its loading.
Size: 1,507 counted lines, the last 60 the tests CI's mutation run asked for on code already finished and tested in this PR (work-ticket §3: finished and tested work lands with a `Size:` line)
Follow-ups: 3819 (`ron_text` reads `r#steps` as a raw string, so a file written so keeps no step lines)
Coordinated: told 3785, 3772, 3774, 2419, 2643, 2171, 3370, 3773, 2177, 2107, 3296 (`[shuyi-intent]`).
Coordinated: 2177 (#923 adds a book section and a skill section right after this PR's sequence sections; whichever lands second resolves the seam. Its quest format moved to 2180, which adds its rows after these)
Coordinated: 3773 (#919 changes another sentence of docs/formats.md; whichever lands second merges main)
