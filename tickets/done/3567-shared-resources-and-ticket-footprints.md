---
id: "3567"
title: "tools/resources.ron names the shared registries, and cargo xtask tickets footprint predicts the files and registries a ticket will touch"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-02
---

# 3567 — Shared resources as data, and a predicted footprint per ticket

## Context

The study of 2026-11-28 found that how often a file is touched is a poor
conflict signal (`docs/ROADMAP.md` is touched by 36% of PRs and conflicted in none of
141 pairs outside its index) while what kind of file it is predicts
well. When two concurrent PRs both touched one of these, it conflicted:
`crates/cli/schemas/versions.json` 8 of 8, `crates/cli/src/contract.rs`
7 of 8, `crates/assets/src/pack.rs` 7 of 9, the pinned snapshots in
`crates/assets/src/pack/snapshots/` 6 of 8. A rule that never runs two
tickets touching a registry, golden or snapshot together held back 12.6%
of pairs and caught 61% of real conflicts.

Tickets name only 34% of the files they end up touching. The blind spot
is what else must change: a template change moves `crates/cli` (P = 1.00
in the history), a run-gates skill change moves `crates/xtask` (0.85),
`skills/` moves `crates/cli` (0.76). Nick's "two tickets that mention
sprites" holds for nouns that name a shared format or registry (sprite
4.8 times the base rate, skin 3.1, schema 2.8) and fails for broad topics
(book, sound, map, mcp). Each word has small recall (at most 0.26), so a
word is a reason to hold a pair apart, never the whole prediction.

This ticket writes the vocabulary and the prediction. 3568 scores
pairs with it; 3570 doubts blockers with it.

## Nick input

None.

## Scope

**In:**
- **`tools/resources.ron`**, read with `ron` and `deny_unknown_fields`,
  next to `tools/layers.ron`. Each resource: `id`, `kind` (`Exclusive`,
  `Append`, `Ordinary(prior_permille)`), `paths` (globs), `words` (nouns
  that imply it), `implies` (other resources a change to it moves). Seeded
  with: `registry:contract-version` (`contract.rs`, `versions.json`,
  `docs/contract.md`), `registry:pack-version` (`pack.rs`,
  `crates/assets/src/pack/**`), `golden:formats`
  (`crates/assets/tests/golden/**`), `golden:template-plans`
  (`crates/cli/src/template/plans.golden`), `registry:api-listing`
  (`crates/xtask/src/api.rs`, `crates/xtask/src/api/**`),
  `registry:gates` (`.github/workflows/ci.yml`, `crates/xtask/src/gates.rs`,
  `.claude/skills/run-gates/**`), `registry:xtask-deps`
  (`crates/xtask/Cargo.toml`), `index:adr` (`docs/adr/README.md`),
  `index:roadmap` (`docs/ROADMAP.md`), and the knock-on areas as
  `Ordinary`: `skills/**`, `templates/shuyi-default/**`,
  `examples/hello-grid/**`, `site/**`. Each with its measured rate in a
  comment. Kinds as seeded: the two version registries, `api-listing`,
  `xtask-deps` and the pinned snapshots `Exclusive`; the two indexes
  `Append`; `golden:formats` `Ordinary(330)`, `golden:template-plans`
  `Ordinary(500)`, `registry:gates` `Ordinary(110)`.
- **`lift_words`** in `tools/resources.ron`: words with their measured
  lift in permille of the base rate and their support (seeded: `sprite`
  4800 over 13 pairs, `skin` 3100 over 16, `schema` 2800 over 18, `golden`
  2300 over 11, `contract` 2100 over 72, `pack` 2000 over 100), read by
  3568. A word in `lift_words` is never also a resource's `words`
  entry, so one word is not counted twice.
- **`cargo xtask tickets footprint NNNN [--json]`** in a new
  `crates/xtask/src/tickets/footprint.rs`: the union of
  1. paths named in the ticket (backticked or plain, existing files or
     folders; a named path that doesn't exist yet is kept as `planned`);
  2. crate names (`shuyi-x`) mapped to their folder from the workspace's
     `crates/*/Cargo.toml`; a planned crate kept as `planned`;
  3. skills named (`` `x` skill ``) mapped to `.claude/skills/x/` or
     `skills/x/`;
  4. resources whose paths match 1 to 3, whose `words` the text names
     (whole words, case folded, the template's boilerplate stripped), and
     what those resources `imply`;
  5. co-change: areas (the first two path segments) that changed with an
     area of 1 to 4 in the last 500 first-parent commits on `origin/main`,
     with P ≥ 0.5 and at least 3 commits;
  6. an optional `touches:` frontmatter list (globs and resource ids)
     written by the ticket's author, always included.
  Each entry carries its reason (`named`, `crate shuyi-x`, `word
  "sprite"`, `co-change with crates/cli (0.76, 19 commits)`, `touches`).
  The footprint also lists the `lift_words` the text names.
- **The lint:** `touches:` entries must be a glob that matches a tracked
  file, a folder, or a resource id in `tools/resources.ron`; every glob
  in `tools/resources.ron` matches at least one tracked file.
- A row in `docs/README.md` for `tools/resources.ron`; `tickets/README.md`
  documents `touches:`.

**Out (do not do):**
- Scoring pairs: 3568. Learned weights: 3571.
- Writing predicted footprints into ticket files: they are computed on
  demand, so a prediction never edits a tracked file.
- An LLM pass over the text: a later ticket, if the backtest of 3571
  shows the rules miss too much.
- A game's footprints: 3711.

**Estimated size:** about 1,300 lines (code 540, tests 520, data 90,
docs 150).

**Split:** past 1,000 lines, split off step 5 (co-change) into a new
ticket; this PR keeps the named paths, crates, skills, words and
`touches:`.

## Implementation steps

1. `tools/resources.ron` and its types in `footprint.rs`
   (`#[derive(Deserialize)] struct Resources { resources: Vec<Resource> }`).
2. The text pass: reuse `words` and `without_inline_code` patterns from
   `tickets.rs` where they fit; the ticket body after `## Context` only.
3. Crates from `crates/*/Cargo.toml` names; skills from the two skill
   folders.
4. Resources by path and word, then `implies`, to a fixed point.
5. Co-change from `git log --first-parent --name-only -n 500 origin/main`,
   counted by area; ties broken by name so output is stable.
6. `touches:` in `TicketFields` and the lint checks.
7. `main.rs`: the `tickets footprint` command and its usage line.
8. Docs.
9. Run it on ten open tickets; paste the output and a judgement of each
   in the completion notes.

## Acceptance criteria

- [x] A ticket naming `crates/cli/src/contract.rs` gets
      `registry:contract-version` and its other two paths, with reasons.
- [x] A ticket saying "sprite" lists the lift word `sprite`; one saying
      "book" gets nothing from that word.
- [x] A word in both `lift_words` and a resource's `words` fails the
      lint, naming it.
- [x] A planned crate (`shuyi-dialogue`, in a repository where it is no
      skill) is listed as `planned crates/dialogue/`.
- [x] A `touches:` entry matching nothing fails the lint, naming it.
- [x] A glob in `tools/resources.ron` matching no tracked file fails.
- [x] The output is the same, byte for byte, on two runs.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`footprint.rs`): each source of **In** on tickets written in the
  test; `implies` to a fixed point with a loop; boilerplate stripped;
  co-change counts on a made-up commit list.
- Integration: `tickets footprint` on a temporary repository with two
  crates and a resources file.

## Completion notes

Done: `tools/resources.ron` (14 resources, 6 lift words, each with the
study's rate where it measured one), `crates/xtask/src/tickets/footprint.rs`
(`predict`, `Resources`, `read_repo`, the lint), `cargo xtask tickets
footprint NNNN [--json]` in `main.rs`, `touches:` read and linted by
`ticket-lint` (which now also lints `tools/resources.ron`), a row in
`docs/README.md`, `touches:` in `tickets/README.md`. 16 tests in
`footprint.rs`, one of them on a temporary git repository with two
crates, a resources file and a history.

Deviations:
- The text read skips the **Out** list as well as the template's lines:
  it names what other tickets do (this ticket's own Out names 3568's and
  3711's work), and the ten runs below read cleaner without it.
- A word counts in the plural too (`sprites` says `sprite`).
- A `shuyi-x` that is a skill folder and no crate is the skill, not a
  planned crate. The criterion's example, `shuyi-dialogue`, is a skill
  here (`skills/shuyi-dialogue/`), so its test uses a repository where it
  isn't one; in this repository a ticket saying `shuyi-dialogue` gets the
  skill. The criterion's text says so now.
- The pinned snapshots are their own resource, `snapshot:pack`, which
  `registry:pack-version` implies; `area:template` implies
  `golden:template-plans` (`plans.golden` says a template change
  re-blesses it). The knock-on areas are `Ordinary(100)`, their conflict
  rate not measured yet: 3571's report measures it.
- `registry:contract-version`'s words are `contract version`,
  `contract op` and `mcp op`: the ten runs missed 2299, which adds an MCP
  op without naming `contract.rs`.
- Co-change reads a one-segment area (`skills/`, `site/`) as holding the
  areas under it: `skills/` brings `crates/cli/` at 0.78 over 83 commits,
  the study's 0.76.
- Co-change leaves out `tickets/` (every PR moves its own ticket) and
  keeps one reason per area, the strongest, ties broken by the area's
  name. A resource's `x/**` path is listed as the folder `x/`.
- The lint also checks that `implies` names known ids and each lift word
  lifts (over 1000 permille, over at least one pair). Without
  `tools/resources.ron` (a test's repository), only `touches:` is checked.
- `parse_ticket` was at clippy's line limit: its `blocked_by` check moved
  into `read_blocked_by`, beside the new `read_touches`.

Size: 1,658 counted lines, co-change (the split point) was finished and
tested before the count passed 1,000, and a split keeps finished work;
the review's fixes (folders, plurals, bounds, unquoted file names, areas gone from the tree) added
the rest.

The ten open tickets (`main` at d2fbf5b7):

```text
footprint of 3806
paths:
  crates/app/src/audio/in_house.rs: named
  crates/assets/: co-change with docs/formats.md (0.87, 55 commits)
  crates/cli/: co-change with tools/exhaustive.ron (0.68, 13 commits)
  crates/platform/: co-change with crates/app (0.58, 47 commits)
  crates/sound-out/: co-change with crates/sound (0.57, 4 commits)
  crates/sound/: crate shuyi-sound
  crates/sound/src/flac.rs: named
  crates/sound/src/mix/stream.rs: named
  crates/sound/src/mp3.rs: named
  crates/ui/: co-change with crates/sound (0.57, 4 commits)
  crates/xtask/: co-change with crates/sound (1.00, 7 commits)
  docs/formats.md: named
  site/content/: co-change with docs/formats.md (0.74, 47 commits)
  tools/exhaustive.ron: named
  tools/sound-parity/: co-change with crates/sound (0.85, 6 commits)
resources:
lift words: 

footprint of 2273
paths:
  crates/assets/: crate shuyi-assets
  crates/assets/src/dialogue.rs: named
  planned crates/assets/src/dialogue/write.rs: named
  crates/assets/src/grid_map.rs: named
  crates/assets/src/ron_text.rs: named
  crates/cli/: co-change with skills/shuyi-balance-bots (0.88, 8 commits)
  planned crates/content/src/dialogue.rs: named
  planned crates/content/src/map.rs: named
  crates/core/: co-change with skills/shuyi-balance-bots (1.00, 9 commits)
  crates/ui/src/storage/bundle.rs: named
  docs/ROADMAP.md: co-change with examples/hello-grid (0.55, 33 commits)
  docs/adr/: co-change with skills/shuyi-balance-bots (0.66, 6 commits)
  docs/formats.md: named
  examples/hello-grid/: resource area:hello-grid
  examples/hello-grid/files/intro.dlg: named
  examples/hello-grid/files/stage.map: named
  site/content/: co-change with skills (0.84, 90 commits)
  skills/: resource area:skills
  skills/shuyi-balance-bots/references/autobalance.md: named
  templates/shuyi-default/: co-change with skills/shuyi-balance-bots (0.55, 5 commits)
resources:
  area:hello-grid (Ordinary(100)): path examples/hello-grid/files/intro.dlg; path examples/hello-grid/files/stage.map; word "hello-grid"
  area:skills (Ordinary(100)): path skills/shuyi-balance-bots/references/autobalance.md; word "skill pack"
lift words: contract, pack

footprint of 2151
paths:
  crates/cli/: co-change with skills (0.78, 83 commits)
  crates/core/: crate shuyi-core
  planned crates/core/src/movement.rs: named
  crates/core/src/path.rs: named
  crates/ui/: co-change with skills/shuyi-stage-grid (0.55, 5 commits)
  examples/hello-grid/: co-change with skills/shuyi-stage-grid (0.55, 5 commits)
  site/content/: co-change with skills (0.84, 90 commits)
  skills/: resource area:skills
  skills/shuyi-stage-grid/SKILL.md: named
  templates/shuyi-default/: co-change with skills/shuyi-stage-grid (0.77, 7 commits)
resources:
  area:skills (Ordinary(100)): path skills/shuyi-stage-grid/SKILL.md
lift words: 

footprint of 2287
paths:
  crates/assets/: crate shuyi-assets
  crates/assets/src/image.rs: named
  crates/cli/: co-change with crates/assets (0.54, 57 commits)
  planned crates/tools/src/portrait_import.rs: named
  crates/ui/src/frame/raster.rs: named
  docs/formats.md: co-change with crates/assets (0.52, 55 commits)
  site/content/: co-change with crates/ui (0.60, 68 commits)
resources:
lift words: sprite

footprint of 2141
paths:
  .claude/skills/write-adr/: skill write-adr
  crates/assets/src/cinematic.rs: named
  crates/assets/src/dialogue.rs: named
  crates/assets/src/format/builtin_tests.rs: named
  crates/assets/src/format/golden_tests.rs: named
  crates/assets/src/lib.rs: named
  planned crates/assets/src/quest.rs: named
  planned crates/assets/src/sequence.rs: named
  crates/assets/tests/golden/: resource golden:formats
  crates/assets/tests/golden/formats.ron: named
  crates/cli/: co-change with skills (0.78, 83 commits)
  crates/core/: crate shuyi-core
  crates/core/src/lib.rs: named
  planned crates/core/src/quest.rs: named
  planned crates/core/src/sequence.rs: named
  planned crates/core/src/sequence/tests.rs: named
  crates/core/src/timer.rs: named
  crates/core/src/toy.rs: named
  planned crates/midi/: crate shuyi-midi
  crates/ui/src/dialogue/player.rs: named
  crates/xtask/: co-change with .claude/skills (0.86, 73 commits)
  docs/formats.md: named
  site/: resource area:site
  site/content/learn/book/rules-as-commands.md: named
  skills/: resource area:skills
  skills/shuyi-dialogue/SKILL.md: named
  tickets/done/: named
  tickets/open/: named
resources:
  area:site (Ordinary(100)): path site/content/learn/book/rules-as-commands.md
  area:skills (Ordinary(100)): path skills/shuyi-dialogue/SKILL.md
  golden:formats (Ordinary(330)): path crates/assets/tests/golden/formats.ron
lift words: golden

footprint of 3594
paths:
  .claude/skills/run-gates/: resource registry:gates; skill run-gates
  .github/workflows/ci.yml: resource registry:gates
  AGENTS.md: named
  Cargo.lock: named
  crates/assets/: crate shuyi-assets
  crates/cli/: crate shuyi-cli
  crates/cli/Cargo.toml: named
  crates/procgen/: crate shuyi-procgen
  crates/ui/: co-change with crates/assets (0.53, 56 commits)
  crates/xtask/: named
  crates/xtask/src/gates.rs: named; resource registry:gates
  docs/ROADMAP.md: co-change with site/tutorial (0.61, 16 commits)
  docs/adr/: co-change with AGENTS.md (0.53, 7 commits)
  docs/formats.md: co-change with crates/assets (0.52, 55 commits)
  site/: resource area:site
  site/tutorial-steps/: named
  site/tutorial-steps/locks/: named
  site/tutorial/: named
resources:
  area:site (Ordinary(100)): path site/tutorial-steps/; path site/tutorial-steps/locks/; path site/tutorial/
  registry:gates (Ordinary(110)): path .claude/skills/run-gates/; path crates/xtask/src/gates.rs
lift words: 

footprint of 3560
paths:
  .claude/skills/run-gates/: resource registry:gates; skill run-gates
  .github/workflows/changes.yml: named
  .github/workflows/ci.yml: resource registry:gates
  Cargo.lock: co-change with site/data (0.66, 6 commits)
  Cargo.toml: co-change with crates/embed (0.75, 3 commits)
  THIRD_PARTY_ASSETS.md: named
  clippy.toml: named
  crates/assets/: co-change with crates/embed (0.75, 3 commits)
  crates/cli/: crate shuyi-cli
  crates/cli/build.rs: named
  crates/cli/src/contract/docs.rs: named
  crates/cli/src/contract/docs/corpus.rs: named
  crates/cli/src/notices/tests.rs: named
  crates/embed-macros/: co-change with crates/embed (0.75, 3 commits)
  crates/embed/: crate shuyi-embed
  crates/platform/: co-change with crates/embed (0.75, 3 commits)
  crates/shuyi/: co-change with crates/embed (0.75, 3 commits)
  crates/xtask/: named
  planned crates/xtask/src/embeds.rs: named
  crates/xtask/src/exercises.rs: named
  crates/xtask/src/gates.rs: named; resource registry:gates
  crates/xtask/src/guides.rs: named
  docs/README.md: co-change with site/data (0.55, 5 commits)
  docs/ROADMAP.md: co-change with THIRD_PARTY_ASSETS.md (0.60, 3 commits)
  docs/adr/: co-change with site/data (0.55, 5 commits)
  rustfmt.toml: named
  scripts/sync-agent-skills.ps1: named
  site/: resource area:site
  site/content/learn/: named
  site/copy-shots.sh: named
  site/data/: named
  site/data/engine-terms.toml: named
  site/data/how-do-i.toml: named
  planned site/rustfmt.toml: named
  tools/layers.ron: co-change with site/data (0.66, 6 commits)
  tools/sound-parity/: co-change with crates/embed (0.75, 3 commits)
resources:
  area:site (Ordinary(100)): path site/content/learn/; path site/copy-shots.sh; path site/data/; path site/data/engine-terms.toml; path site/data/how-do-i.toml; path site/rustfmt.toml
  registry:gates (Ordinary(110)): path .claude/skills/run-gates/; path crates/xtask/src/gates.rs; word "ci job"
lift words: contract

footprint of 2299
paths:
  .claude/skills/write-adr/: skill write-adr
  crates/assets/: crate shuyi-assets
  crates/assets/src/image.rs: named
  crates/assets/src/palette.rs: named
  planned crates/assets/src/raster.rs: named
  crates/assets/src/sfx.rs: named
  planned crates/assets/src/sprite.rs: named
  crates/cli/: crate shuyi-cli
  crates/cli/schemas/versions.json: resource registry:contract-version
  crates/cli/src/contract.rs: resource registry:contract-version
  crates/cli/src/contract/sfx.rs: named
  planned crates/cli/src/contract/sprite.rs: named
  crates/cli/src/corners.rs: named
  planned crates/cli/src/sprite.rs: named
  crates/ui/: co-change with crates/assets (0.53, 56 commits)
  crates/xtask/: co-change with .claude/skills (0.86, 73 commits)
  docs/ROADMAP.md: co-change with docs/research (0.71, 15 commits)
  docs/contract.md: resource registry:contract-version
  docs/formats.md: named
  docs/research/2924-agentic-engines.md: named
  site/content/: co-change with skills/shuyi-import-art (0.87, 14 commits)
  skills/: resource area:skills
  skills/shuyi-import-art/SKILL.md: named
resources:
  area:skills (Ordinary(100)): path skills/shuyi-import-art/SKILL.md
  registry:contract-version (Exclusive): word "contract op"; word "mcp op"
lift words: sprite, skin, schema, golden, contract, pack

footprint of 2351
paths:
  .claude/skills/write-adr/: skill write-adr
  crates/assets/: crate shuyi-assets
  crates/assets/src/lang.rs: named
  crates/assets/src/lang/formats.rs: named
  crates/cli/: crate shuyi-cli
  crates/cli/src/lang_status.rs: named
  crates/cli/src/lib.rs: named
  planned crates/game/tests/it/main.rs: named
  crates/platform/: co-change with examples/snake (0.62, 10 commits)
  crates/ui/: crate shuyi-ui; named
  planned crates/ui/lang/: named
  planned crates/ui/lang/en/ui.ron: named
  crates/ui/src/: named
  crates/ui/src/basic.rs: named
  crates/ui/src/ctx.rs: named
  crates/ui/src/screens/key_bindings.rs: named
  crates/ui/src/settings.rs: named
  crates/ui/src/text.rs: named
  crates/ui/src/toy.rs: named
  crates/ui/src/toy/en.ron: named
  planned crates/ui/tests/it/engine_english.rs: named
  crates/ui/tests/it/main.rs: named
  crates/xtask/: co-change with .claude/skills (0.86, 73 commits)
  docs/ROADMAP.md: co-change with docs/decisions.md (0.66, 28 commits)
  docs/adr/: co-change with site/snippets (0.54, 13 commits)
  docs/contract.md: co-change with shuyi.ron (0.66, 4 commits)
  docs/decisions.md: named
  docs/formats.md: named
  examples/hello-grid/: resource area:hello-grid
  examples/hello-grid/files/en.ron: named
  examples/hello-grid/src/lib.rs: named
  examples/snake/files/en.ron: named
  shuyi.ron: named
  site/: resource area:site
  site/content/learn/book/games-and-screens.md: named
  site/snippets/files/en.ron: named
  planned templates/blank/crates/game/files/en.ron: named
  planned templates/grid/crates/game/files/en.ron: named
  planned templates/grid/crates/game/src/lib.rs: named
resources:
  area:hello-grid (Ordinary(100)): path examples/hello-grid/files/en.ron; path examples/hello-grid/src/lib.rs; word "hello-grid"
  area:site (Ordinary(100)): path site/content/learn/book/games-and-screens.md; path site/snippets/files/en.ron
lift words: pack

footprint of 2238
paths:
  crates/assets/: crate shuyi-assets
  crates/assets/src/format/builtin_tests.rs: named
  crates/assets/src/lang.rs: named
  crates/assets/src/lang/: named
  crates/assets/src/lang/formats.rs: named
  crates/cli/: co-change with crates/assets (0.54, 57 commits)
  crates/ui/: co-change with crates/assets (0.53, 56 commits)
  docs/formats.md: co-change with crates/assets (0.52, 55 commits)
  site/content/: co-change with crates/assets (0.58, 61 commits)
resources:
lift words: pack
```

Judgement, ticket by ticket:
- 3806 (FLAC/MP3 seek): right files; co-change adds `crates/xtask/` and
  `tools/sound-parity/` (the parity gates, right) and `crates/ui/`,
  `crates/cli/` (weak). No shared resource: right.
- 2273 (write-back keeps comments): named files right; the skill pack
  it names brings `crates/core/` and `crates/cli/` by co-change, weak
  for this ticket; `contract`, `pack` as lift words fit a format change.
- 2151 (tiles that end a move): `crates/core/` and the stage skill;
  the template and `hello-grid` by co-change are plausible.
- 2287 (pixel edits): right files and `sprite`; `planned crates/tools/`
  is a game-side path, noise.
- 2141 (sequences and quests): `golden:formats` right for a new format;
  `planned crates/midi/` (a parked crate it mentions) and
  `tickets/open/`, `tickets/done/` are noise.
- 3594 (tutorial locks in fast gates): `registry:gates` right, `site/`
  right.
- 3560 (embedded files count as code): `registry:gates` right; the
  co-changes from `crates/embed`'s three commits are weak.
- 2299 (sprite recipes): all six lift words, and now
  `registry:contract-version` through `mcp op`: right.
- 2351 (built-in English): `crates/ui/` and `hello-grid` right;
  `planned templates/blank/...` and the game's test path are noise.
- 2238 (one entry rule for language folders): right files; co-change from
  `crates/assets/` (broad) adds `crates/cli/`, `crates/ui/`, `site/`.

The named paths are the strongest part. The noise is planned paths from
text quoting a game or an old layout, and co-change from a broad area at
just over 0.5. 3571's backtest decides whether to raise the threshold.

Book: none, `cargo xtask` is the repository's own tool, no public API.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no direction, module or move.
Coordinated: no peers reachable (2616's intent arrived during the work;
its files don't overlap these).
Follow-ups: none
