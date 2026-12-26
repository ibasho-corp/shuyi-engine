---
id: "4545"
title: "patch and import read only the files a data file names, so a big folder no longer switches off their check and a patch of play.ron no longer reads target/"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/import.rs", "crates/cli/src/contract/patch.rs", "crates/assets/src/bundle.rs"]
---

# 4545 — patch and import read only the files a data file names

## Context

Found by the audit of 2026-12-22, by reading the code. Nothing here was
timed or run.

`shuyi patch` and `shuyi import` read a file as every kind that knows it.
Some kinds name other files (a manifest its sounds, a font its pages), so
`FileCx::new` (`crates/cli/src/contract/import.rs:762`) hands them a
bundle of the file's folder. It builds it with `folder_bundle` (line 718)
for every call, whatever the file: it walks the parent folder and all
below it, skips nothing, and reads each file whole.

Past `MAX_FOLDER_FILES` (1,000) or `MAX_FOLDER_BYTES` (64 MiB), or when
one file below the folder can't be read, there is no bundle at all, and
every file named is missing. Then:

- **`patch` writes an edit its kind would refuse.** The audio manifest or
  the font no longer reads the old text, so it isn't among `kinds`
  (`patch.rs:344-349`). `read_again` (line 437) blocks only on kinds that
  read the old text. A patch that names a missing sound is written and
  answers ok. `limits` does say that the named files weren't read and that
  the text was only checked as RON; the write happens all the same.
- **`import` refuses a good file**, with a `not found` for each sound.
- **A file at the game's root costs the most.** The template's `play.ron`
  is there, beside `target/` and `.git/`. No kind reads it and it names no
  file, yet a patch of it reads up to 1,000 build files, and a file is
  read before the limit is tested (lines 735-739). In a built game its
  answer always carries the limit line about its folder.

Only the file's own folder counts, so the wrong write needs a manifest or
a `.ron` font whose folder tree is that big. `files/audio.ron` is such a
file in the template: it sits at the root of all the game's assets.

`Layer::owned` (`crates/assets/src/bundle.rs:418`) also keeps every byte
for the program's life. That is harmless in a process per call.

**Earlier work:** 3773 (done) gave `patch` this reader, taken from
`import`. No ticket has fixed this problem before.

## Nick input

None.

## Scope

**In:**
- **A layer that reads a file when it is asked for.** In
  `crates/assets/src/bundle.rs`, `Files` (already `#[non_exhaustive]`)
  gains a variant over a `&'static dyn FolderFiles`, a new public trait:
  read one path, say whether it is there, list the paths. The crate still
  does no I/O. A constructor on `Layer` makes one.
  - `Files::Source` can't be reused: `SourceFiles` holds a pack's index
    and byte offsets (`pack/source.rs`), not a folder.
  - Two passes over `bundle::recording` can't either: `Bundle::has`
    records nothing, so a format that asks `has` first would never read.
- **`shuyi-cli` implements it for a folder on disk.**
  - A read opens the one path. It keeps `check_path`'s rules, follows no
    link (as today), and matches the name's case exactly on Windows too,
    since the embedded table does.
  - A listing walks only when a format asks for one. It skips `target`,
    `.git` and any folder with a `CACHEDIR.TAG`, and keeps the limit of
    `MAX_FOLDER_FILES`.
  - `MAX_FOLDER_BYTES` becomes the most bytes of one file read, tested on
    its length before the read. Both constants stay public.
  - File bytes are handed out owned, so none are kept.
- **`FileCx` uses it.** `limits` names a file that was asked for, is there
  and couldn't be read, with why. The line about the folder's size goes.
- `folder_bundle` becomes `folder_layer(dir)`, for later callers too.
- A `Behaviour:` line: the limit that is gone, and a patch refused where
  it was written.

**Out (do not do):**
- Reading the game's own layers, or the folder of a target.
- `crates/app/src/folder.rs`, which reads a mod's folder for a running
  game and watches it.
- Showing files not yet written to the check (4546 does it for a set).
- The game's keymap and text read by their own kinds (2558 does it).

**Either order with 4546:** if 4546 is done, its set's planned bytes are
looked up before the disk in this reader; if not, nothing to do (4546
adds that lookup).

**Either order with 2271:** if 2271 is done, its check after a move takes
its layer from `folder_layer`; if not, nothing to do (2271 calls it).

**Either order with 2517:** if 2517 is done, its walk takes each folder's
bundle from `folder_layer`; if not, nothing to do (2517 calls it).

## Implementation steps

1. Write the failing tests first, on `folder_bundle` as it is: the
   manifest in a big folder, and `play.ron` beside a `target/`.
2. Add the trait, the variant and the constructor in `bundle.rs`, with
   their arms in `Files::get`, `has` and `list`. Test them there with a
   reader in memory that counts its reads.
3. Write the folder reader in a module of its own under
   `crates/cli/src/contract/import/`, and use it in `FileCx::new`.
4. Change `a_folder_too_big_to_read_is_a_limit` and
   `a_folder_bundle_holds_every_file_below_it_up_to_its_limits`
   (`contract/import/tests.rs:340` and `:54`): they pin today's limits.
5. `docs/contract.md`'s `import` and `patch`, where they speak of the
   files a file names.

## Acceptance criteria

- [ ] Guard: in a folder of 1,001 other files, an `audio.ron` imports, and
      a patch that names a missing sound is refused with nothing written.
      The same holds for a `.ron` font and its page.
- [ ] Guard: with a counting reader, patching a palette reads no file but
      settings files (`.meta`, `_folder.meta`), and patching a manifest
      reads only those and the sounds it names.
- [ ] A patch of `play.ron` beside a `target/` that holds a file over the
      limit has no limit line about files.
- [ ] A file whose sibling can't be read (and isn't named by it) imports.
- [ ] A name that differs only by case is missing on Windows as on Linux,
      and so is a link.
- [ ] The completion notes have the `Behaviour:` and `Guard:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-assets`): the new layer gives the same bytes and the same
  sorted paths as `Layer::owned` of the same files.
- Unit (`shuyi-cli`): the folder reader's refusals (`..`, an absolute
  path, a link, a wrong case, a file over the limit), and a listing that
  skips `target` and `.git`.
- Integration: `import` and `patch` as the criteria say.

## Completion notes

*(Filled in by the session that completes the ticket.)*
