---
id: "3866"
title: "A stopped shuyi voice make keeps every clip it made, and the voice manifest says what each clip really says"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/voice.rs", "crates/cli/src/contract/voice/made.rs", "crates/cli/src/contract/voice/tests.rs", "crates/cli/src/contract/patch.rs", "docs/adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md", "docs/contract.md"]
---

# 3866 — A stopped voice make keeps every clip, and the manifest tells the truth

## Context

Found by the audit of 2026-12-22, by reading the code. `shuyi voice make`
(4006, done;
[ADR-0228](../../docs/adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md))
keeps two files beside a game's voice clips: `made.ron`, the record of
what made each clip, and the voice manifest (`voice.ron`), which the game
plays from. Both can be wrong.

**1. A stopped run loses its record.** `make`
(`crates/cli/src/contract/voice.rs`) renames each finished clip into
place, but puts its `Record` only in memory. `made.write` runs once,
after the whole loop. A run ended by Ctrl-C, a closed terminal, a crash
or a cancelled MCP task never gets there. The next run finds no record,
so `why(None, ..)` answers `new` before it looks at the file, and every
one of those clips is made again. ADR-0228 says a clip takes minutes on a
processor, so 30 finished clips can cost an hour or more. A clip the
script drops before that next run is never removed either: the removal
walks the record. The test
`a_failed_clip_stops_the_run_keeps_what_it_made_and_says_why` covers only
a program that fails, where `make` still reaches the write.

**2. A write cut short stops every later run.** `Made::write`
(`voice/made.rs`) is a plain `fs::write`. A kill in the middle leaves a
`made.ron` that `Made::read` refuses with `SH3004`, before any clip.

**3. The manifest can claim words a clip doesn't say.** `manifest_text`
writes a line for every clip that has a record, but takes `spoken`,
`direction` and `voice` from today's plan. Example: all clips are made,
then the hero's name changes from "He" to "Theo". The line ids stay (they
come from the text as written), and the words change. Now `voice make
--only <another clip>` remakes one clip and rewrites the manifest: every
other hero clip is listed as saying "Theo came back." while its file says
"He came back.". `VoiceManifest::playable`
(`crates/assets/src/voice.rs`) drops a clip only when its `spoken`
differs from the line's words, so the game plays the wrong words. Before
the command it was silent on those lines, as it should be. A run that
stops at a failed clip does the same. Only a later full run repairs it.

**4. A manifest with half of a split line doesn't load.** `from_source`
refuses a line that has some of its split variants but not all
(`V::incomplete`). A first run that fails between a line's `.m` and `.f`
clips writes such a manifest today.

**5. A long run says nothing.** `voice` is one of the MCP tools that
answer as a task (`tasked`, `crates/cli/src/mcp.rs`), but `voice.rs`
never calls `progress::report`, as `playtest`, `autobalance` and `verify`
do. An agent can't tell clip 12 of 200 from a hang.

No earlier ticket fixed this class: 4006 built the tool with it.

## Nick input

None.

## Scope

**In:**
- The record and the manifest are saved after each clip, each written
  whole (a temporary file, then a rename).
- The record holds what the clip says: a new `Record` field
  `said: Option<Said>`, with `Said { spoken, direction, voice }`
  (`#[serde(default)]`, left out when `None`). The manifest's line is
  written from it. The plan gives only the order, the line and the
  variant.
- A `made.ron` from before this has no `said`. Where the record's `text`
  and `voice` hashes equal today's, `said` is filled in from the plan;
  otherwise the clip is left out of the manifest.
- The manifest never holds part of a split line: a line is written only
  when every clip the plan wants of it is written.
- `make` first decides which clips to make (hashing every sample it
  needs), then makes them. So a missing sample stops the run before the
  first clip, and progress has a total.
- `progress::report` before each clip: `voice: clip 12 of 200, <file>`,
  with `done` and `total`.
- A limit in the answer when clips stay stale after the run (`--only`, or
  a stop): how many, and that `voice make` makes them again.
- ADR-0228 §5 is amended: what the record holds, and when it is written.
- **Either order with 4525** (`replace.rs`, new bytes over a file): if 4525
  is done, the record and the manifest are written with its `replace`; if
  not, write the temporary file here, and 4525 moves it there.
- **Either order with 3395** (one rename that waits out a short Windows
  hold): if 3395 is done, a rename here is its `held::replace`; if not,
  nothing to do (3395 changes it).

**Out (do not do):**
- Loading the model once a run: 3867, which needs this first.
- The hash rules (`why`): a changed direction still makes a clip again.
- Finding clips an interrupted run of an older `shuyi` left unrecorded.
  They are made again once.

An older `shuyi` refuses a `made.ron` with the new field
(`deny_unknown_fields`). Say so in a `Behaviour:` line, with the earlier
stop on a missing sample. The worker searches the game for `voice make`
and `made.ron` first, and says in the notes what it found.

## Implementation steps

1. Move `patch.rs`'s private `temporary` and rename into one small helper
   in `shuyi-cli` that writes bytes whole to a path. `write_through`
   copies an existing file's permissions and fails when there is none, so
   the helper must allow a first write. `patch` keeps its behaviour.
2. `made.rs`: `Said`, the field, `Record::of` filling it, `Made::write`
   through the helper.
3. `manifest_text`: lines from `said`, and whole lines only. It takes the
   sample hashes, or the records `now`, for the old-record case.
4. `make`: split into the pass that decides and the pass that makes. Save
   both files after each `made.clips.insert`, and once more after the
   removals. A failed save stops the run with `SH3004`.
5. Progress and the limit.
6. `docs/contract.md`'s `voice` section, the usage text and
   `skills/shuyi-dialogue/references/voices.md`: a stopped run goes on
   where it stopped.

## Acceptance criteria

- [ ] While the fake voice program makes its third clip, the `made.ron`
      on disk names the first two, and `voice.ron` reads with
      `voice::from_source`.
- [ ] After a full run, with the hero renamed, `--only` on another line
      leaves the hero's old clips out of `playable`, and the answer's
      limit counts them.
- [ ] The same holds when the run stops at a failed clip.
- [ ] A first run that fails between a line's `.m` and `.f` clips leaves a
      manifest that `from_source` reads, without that line.
- [ ] A `made.ron` written before this ticket (a fixture) still keeps
      every clip that is up to date.
- [ ] A missing sample stops the run with no call of the voice program.
- [ ] Five clips to make report five steps, 1 of 5 to 5 of 5.
- [ ] **Guard:** the first criterion's test fails if the record is saved
      only at the end of the run.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `manifest_text` for a stale clip, a half-recorded split line and
  an old record; the helper on a new file and over an old one.
- Integration (`voice/tests.rs`): the fake program copies the `made.ron`
  and `voice.ron` it finds into the test's folder on each request, so the
  guard needs no kill and no timing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
