---
id: "4502"
title: "shuyi check-leaks looks for the game's private English text (private/files/en.ron) and for table text that spans lines"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/check_leaks.rs", "crates/cli/src/check_leaks/tests.rs", "skills/shuyi-private-files/**"]
---

# 4502 — `shuyi check-leaks` looks for the private English text

## Context

`shuyi check-leaks` fails a game's CI when a public file quotes the
private files. A game made with `--set private-files=yes` keeps its
English in `crates/game/files/en.ron`, and its private English in
`private/files/en.ron`, laid over it: that is the `shuyi-private-files`
skill's own worked example. The check never reads that file. Read from
the code on 2026-12-22, not run:

1. **The private `en.ron` is skipped.** `Sources::read`
   (`crates/cli/src/check_leaks.rs`:124) reads `.dlg` and `.map` files, the
   packs `is_pack` accepts (:286: a `.ron` whose grandparent folder is
   `lang`), and what `leaks.text` names. `Leaks::text` is empty by default
   (`project.rs`:928), and the template's `leaks` part sets only `uploads`.
   In a game whose private text is that one file, `Sources` is empty,
   `run` (:755) prints "no private script or map … to look for", and it
   passes. A `README.md` that quotes a whole private line passes CI. Only a
   byte-equal copy of the file fails.
2. **A table cell that spans lines is missed.** `add_table` (:210) splits a
   CSV with `text.lines()`, and `csv_fields` (:340) starts each line
   outside quotes. The cell `"The brass key turns⏎slowly, then the door
   gives way."` becomes parts of 4, 1 and 5 words, each under `phrase` (7).
   A quote of it in other letter case, or wrapped elsewhere, isn't found.
   For `"Burn it⏎all down⏎before dawn comes"` the parts have 2, 2 and 3
   words, under `short` (4), so nothing is looked for. The closing quote
   then opens a quoted run that glues the row's next cells together.
3. **A short text with a line break is stored as it can never match.**
   `shorts` are compared with one line of the public file at a time
   (:270-275), so a string of 4 to 6 words with a `\n` in it, from any
   table, matches nothing.

**Last fixed:** 4052 (done) added packs and tables, for `lang/<tag>/` and
the listed globs only. Its tests use a pack under `lang/en/` and a CSV
with one-line cells, so the template's own layout never ran.

**False alarms are the main risk.** The private file replaces the public
one whole, so it repeats public strings: the template's `en.ron` has the
four-word "Back to the title" and "made with Shuyi Engine", and the public
`en.ron` is itself searched. A pack's `source` field repeats public
English in the same way when only the translation is private.

## Nick input

None.

## Scope

**In:**
- `<checkout>/files/en.ron` (`private_assets::PRIVATE_FILES`) is read as a
  pack is, with no setting.
- A private string that is also, whole, a value of a tracked `en.ron` of
  the game (a tracked path that is `files/en.ron` or ends in
  `/files/en.ron`) is not looked for, from the private `en.ron` and from
  the packs. It is public already, wherever else it stands.
- A string with line breaks, from any table or pack, is looked for whole,
  with its breaks as spaces, and each of its lines is looked for too, so
  no quote found today is lost.
- The CSV reader takes the whole text, and quoted cells keep their breaks.
- The output says how many scripts, maps, packs and tables were read, and
  how many strings were left out as public.
- **Either order with 3885** (a game's text in several files): if 3885 is
  done, the private `.ron` files of `files/en/` are read as the private
  `en.ron` is, and the tracked ones count as public text; if not, nothing
  to do (3885 adds the folder here).
- Two cheap losses in the code this touches: `run` calls `tracked` (`git
  ls-files`) once, not twice, and `find` looks up each run of words as a
  borrowed slice instead of 7 cloned strings.

**What stays open, said in the skill:** a private line copied into the
public `en.ron` itself is taken for public. The check can't tell a leak
there from a string both files share. The printed count is what shows it.

**Either order with 4596** (one pass over a file): if 4596 is done, the
strings this ticket adds go into its pass, and its lookup of words is
already borrowed; if not, nothing to do (4596 takes them into its pass).

**Out (do not do):**
- A new default of `Leaks::text`: a game that sets its own list would
  replace it and lose `en.ron`.
- The `csv` crate: `shuyi-cli` doesn't depend on it, and the reader stays
  about 30 lines.
- An index over the private lines: 4596 does it, since a game's check with
  the same loops takes 29 to 52 s. Threads neither.
- The workflow half and its template test (4012 does it), and CI's log text
  (3784 does it).

## Implementation steps

1. `run` calls `tracked(root)?` once, and hands it to the search and to
   `copies`.
2. `Sources::read` keeps its signature (the module is public). A
   `pub(crate)` `read_beside(root, private, public: &BTreeSet<String>)`
   does the work, and `read` calls it with an empty set. `run` makes the
   set: the string values (`ron_strings`) of each tracked `en.ron` named
   above; one that doesn't read adds none.
3. A function `add_text(from, text)` adds the string with its breaks as
   spaces, and each of its lines when it has more than one. `add_table`
   uses it for every string.
4. `csv_fields` reads the whole text into fields. A quote opens a quoted
   run only at a field's start, and is a letter like any other elsewhere
   (`5" tall`). `\n` outside quotes ends a field, and a `\r` before it is
   dropped. A quote that is never closed is an error naming the file only,
   as a broken RON or JSON table is: read on, it would swallow the rest of
   the file into one cell.
5. `numbered_words` gives the words and their lines as two lists, so
   `find` can use `self.phrases.get(run)` on a `&[String]`.
6. Replace "no private script or map" with the counts, or with "no private
   text" when there is none.
7. Update the module's docs, the skill's §6 (*Packs and tables*) and the
   book's paragraph on `check-leaks` in `targets-and-export.md`.

## Acceptance criteria

- [ ] On the template's private-files layout, a `README.md` quoting a
      7-word run of a private `en.ron` string fails, named by place only.
- [ ] The same layout with a private `en.ron` that repeats the template's
      strings, and nothing quoted, passes.
- [ ] A private pack whose `source` fields repeat the public `en.ron`
      passes, and one whose `text` is quoted in a doc fails.
- [ ] Both cells of the Context, quoted in lower case on one line of a
      public file, are found, and so is a short line of the cell after a
      cell that spans lines. CRLF gives the same.
- [ ] A 4-word line of a longer cell that spans lines is still found alone.
- [ ] A CSV with a quote never closed fails, naming the file and no text.
- [ ] Guard (AGENTS.md rule 14): a test makes a `private-files=yes` game's
      files from the template, puts one made-up line in each kind of
      private text file the template or its skill names, quotes each in a
      public file, and fails when one isn't found.
- [ ] The completion notes have a `Behaviour:` line (`shuyi-cli`: a game
      that passes today may fail) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `csv_fields` on whole texts (breaks, doubled quotes, a stray quote,
  CRLF, an unclosed one); `add_text`; the strings left out.
- Integration: the fixture games above. The existing tests pass unchanged
  but for the message.

## Completion notes

*(Filled in by the session that completes the ticket.)*
