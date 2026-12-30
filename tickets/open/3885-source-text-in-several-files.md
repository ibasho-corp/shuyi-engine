---
id: "3885"
title: "A game's text may be split over several files, in its own language and in each translation, and each file can be replaced alone"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4163"]
nick_input: none
completed:
---

# 3885 — A game's text may be split over several files, in its own language and in each translation, and each file can be replaced alone

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `docs/architecture.md`
   §15 and `docs/ROADMAP.md`). It keeps the text of its items in eight
   files under `content/text/en/`, reads them itself and hands them to the
   engine as ready words, so the engine's tools don't see them.
2. **The job:** a game with hundreds of names and descriptions keeps them
   beside the content they belong to, not in one file of thousands of
   lines.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a game on the short path has its text in one
   file, `en.ron` at the bundle's root (`ENGLISH_RON`,
   `crates/ui/src/basic.rs`), and a language pack in one `ui.ron`
   (`from_files_in`, `crates/assets/src/lang.rs`, refuses any other file).
   So `check` and `lang-status` can't count text kept elsewhere, a
   translator never gets it, and a private layer replaces the whole file or
   nothing.
5. **An example from another genre:** a farming game with one text file a
   season, a role-playing game with one for weapons and one for monsters.

**Why it waits for 4163.** That ticket makes the one function that reads a
game's English and every pack, for the game, the bake and the tools. This
one teaches that function more files; before it there are several readers.

## Nick input

None.

## Scope

**In:**
- **The source's text** is `en.ron` and every `.ron` file in a folder `en/`
  beside it, folders inside it too. A game may have either or both.
- **A pack's text** is `lang/<tag>/ui.ron` and every `.ron` file in
  `lang/<tag>/ui/`. A pack's files need not match the source's: a key is
  looked up in the whole.
- **One set of keys.** A key in two files is an error with the existing
  duplicate code, naming both files and both lines. A key is whole in its
  file: the file's name adds nothing to it.
- Each problem names its own file and line, as today.
- **Layers replace file by file,** which is how a bundle's layers and a
  private checkout already work: a private `en/shop.ron` replaces the
  public one alone. No new rule; a test holds it.
- The bake holds one table as today, so a release parses no text file.
- `check`, `lang-status` and `--watch` read the same files: a file added,
  changed or removed under `--watch` changes the text.
- `docs/formats.md`, the book's section on text, and the skills
  `shuyi-screen` and `shuyi-private-files`.

**Either order with 4502** (`check-leaks` looks for the private `en.ron`):
if 4502 is done, it reads the private files of `en/` the same way, and a
public file of `en/` counts as public text; if not, nothing to do (4502
reads the folder too).

**Either order with 4598** (a page to translate a game's text): if 4598 is
done, it saves an entry in the pack's file of the same name as its
source's, `lang/<tag>/ui/<file>.ron`, in the source's layer: change that
here. If not, nothing to do (4598 does it).

**Out (do not do):**
- Splitting a pack's `data.ron` or its dialogue.
- Text in the game's own content files, or keys made from a row's id.
- Loading only some of the files.
- A setting for the folder's name.
- Changing `check-text`: it reads Rust, not text files.

**A break?** `BasicData` and `English` keep their shape, and a game with
only `en.ron` is unchanged. A game that already has a folder `en/` of
other RON files would fail to load: a `Behaviour:` line says so.

## Implementation steps

1. Read what 4163 shipped; where a name here differs, the shipped one
   wins.
2. In its function, gather the files (sorted by path, so every problem list
   and every bake is the same on every system), parse each with
   `english_and_places_from_source`, and join them, with the duplicate
   check over all.
3. The same for a pack's `ui/`, and `from_files_in`'s list of known files.
4. The bake and the reload's list of files read. A new file in the folder
   has to be seen, not only a change of a known one.
5. The docs and skills.

## Acceptance criteria

- [ ] A template game with `en.ron` and `en/items/tools.ron` shows a text
      of each by key, from its files and from its baked pack.
- [ ] A key in both is one error naming both files with their lines.
- [ ] A layer with only `en/items/tools.ron` replaces that file's texts and
      no other.
- [ ] A pack with its text split another way than the source's is complete
      by `lang-status`, and one with a key missing says which.
- [ ] `--watch`: changing a file of `en/`, and adding one, changes the text
      on screen.
- [ ] A game with only `en.ron` has the same frames and the same baked
      bytes as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the join over no folder, a folder alone, both, a key twice, a
  broken file among good ones.
- Property: any split of one set of keys over files gives the same table.
- Integration: the template game, from files and baked; a layer over one
  file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
