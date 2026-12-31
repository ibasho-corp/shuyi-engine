---
id: "4598"
title: "A page to translate a game's text line by line, for a person who is not a programmer"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4163", "3885"]
nick_input: none
completed:
---

# 4598 — A page to translate a game's text line by line, for a person who is not a programmer

> **For 0.2.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.6): translation is in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle). Its first language is
   Simplified Chinese, first by machine, then line by line by a native
   speaker.
2. **The job:** someone who knows a language and no RON opens a page, reads
   a line, writes theirs, and presses *Save and next*.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a local editor over a language pack.
5. **An example from another genre:** a visual novel whose fans translate
   it, or a puzzle game checked by a friend who speaks French.

**What there is:**
- A pack's entry is `key`, `source` (the source text it was made from) and
  `text`. `Lang::text_in` (`crates/assets/src/lang.rs`) takes the first
  entry along `Lang::chain` whose `source` is today's, else the source's
  text, and says which language gave it. So a machine's pack `zh` under a
  person's `zh-Hans` already works, line by line. `LangInfo::made_by` is
  one a pack, which is why the two are two packs.
- `lang-status` lists missing, stale and orphaned entries as text
  (`crates/cli/src/lang_status.rs`). `Lang::note` and `Lang::max_cells`
  give a key's note and its place's width (2302, done).
- Nothing writes a pack. `shuyi_assets::ron_text` edits a RON text and
  keeps its comments (3417, done).

**What gets in the way:** `Ctx::languages_offered` and `Ctx::pick_lang`
(`crates/ui/src/ctx.rs`) offer every pack. With `zh` and `zh-Hans`, the
menu shows Chinese twice, and a system set to `zh-CN` gets `zh`, the
machine's text: `best_match` (`crates/assets/src/lang/matching.rs`) tries
the tag's parents before it adds the script.

**It waits for 4163**, without which a game on the short path has no packs,
**and for 3885**, which lets the source's text be many files over several
layers. With it, the names and descriptions of a game's content are
ordinary keys, and need nothing of their own here. For the game that asks
they are two thirds of the lines. Today it reads them itself, from files of
its own shape in a public and a private layer, so no engine tool sees them.
2227 (parked) is the other way to work: PO files for a translation tool.

## Nick input

None.

## Scope

**In:**
- **`cargo shuyi lang-edit <tag>`** serves one page and prints its address.
  - On `127.0.0.1` by default. `--bind <address>` serves other machines,
    and then every path starts with a secret (`random_token` of
    `contract/attach/serve.rs`); any other path is a plain `404`.
  - A request that writes is refused unless its `Host` and `Origin` are the
    page's own, on loopback too, so that no other web page can write.
  - The page loads nothing from the network. No new dependency:
    `crates/cli/src/preview/http.rs` already reads requests.
  - A tag with no pack is made, after the page asks for the language's own
    name and whom to credit (`lang.ron`, `MadeBy::Human`).
- **For each line:** the source text; the note; the group (its key up to
  the last dot) and the source's file; the lines that belong with it, whose
  key continues its key or is continued by it (`tool.axe` and
  `tool.axe.about`), with their translations; the text shown now, with the language and `made_by` it
  comes from; a field for theirs; the glossary's words found in it; "used
  in N places", the count of the key as a string in the game's Rust and RON
  (`rust_lines::lex`), "not found" when a key is built from parts; the
  length against `max_cells`, a warning; and progress over the whole.
- **Buttons:** *Previous*, *Save and next*, *This is fine* (saves the text
  shown now as theirs), *Skip*. Filters: missing, stale, all, one source file,
  and a search in keys, source and text.
- **A stale line** shows the old source and today's, with *Still right*,
  which keeps the text and takes today's source.
- **The same source and the same note** in several lines: one answer may be
  saved for all of them, which the page lists first.
- **Every save is checked** by `entry_problems`
  (`crates/assets/src/lang/messages.rs`, made public for this), and its
  answer is put in plain words: "`{count}` is missing from your text". A
  refused text is not written, and stays in the field.
- **Where a line is saved.** An entry quotes its source text, so it goes
  in the layer (`Bundle::layer_of`) its source text was read from: private
  text never lands in the public folder.
  - It goes in the pack's file of the same name as its source's: for a key
    of `en/shop/tools.ron` in the private layer, that layer's
    `lang/<tag>/ui/shop/tools.ron`; for one of `en.ron`, the layer's
    `ui.ron`. A file or folder that isn't there is made.
  - A layer's file replaces the same file of the layer below, whole
    (3885). So a save is refused, naming both files, where the pack's file
    would hide another layer's. It can happen only when a source file
    changed layers, or when `ui.ron` is wanted in two layers.
  - `GameTools` gains a provided method that says, for each source key,
    its file and its layer's folder on disk. `BasicTools` answers it from
    4163's function. For a game that doesn't, `--pack <dir>` names one
    folder for all.
  - The file is written whole beside the old one and renamed over it, with
    `ron_text`'s edits, so comments stay. A file changed on disk since it
    was read is read again, and the save is refused if that entry changed.
  - Under `run --watch` the saved line shows in the running game.
- **`lang-edit <tag> --tidy`** lists the entries whose key is gone and
  drops them with `--yes`. It reads the pack's files and not a `Lang`,
  which such an entry stops from loading today.
- **A glossary**, `translate/<tag>.ron` beside the project's file and in
  the private checkout: a list of `(term, text, note)`. It lies outside the
  game's files, so it never ships. Its format follows ADR-0007.
- **A pack that only serves as a fallback:** `LangInfo` gains
  `fallback_only`, `#[serde(default)]`. `languages_offered` and
  `pick_lang` leave such a pack out. A lookup still reads it, and a player
  who saved its tag keeps it.

**Either order with 3872:** if 3872 is done, `--tidy` takes its list of
leftover keys from `LangStatus`'s `unused`; if not, it compares the files'
keys itself, and 3872 changes nothing here.

**Out (do not do):**
- Pictures of where a line is used, and git: 4599.
- PO, XLIFF or a translation service: 2227.
- Machine translation, accounts, several people editing one pack at once.
- Dialogue, and the data text a game hands over as a `SourceText`
  (`data.ron`): shown in the counts, not edited in this ticket. Names and
  descriptions kept as keys in `en/` are edited like any other line.
- Files of a game's own shape, and keys with a placeholder in the key. A
  pattern used by many rows ("{material} plank") is one ordinary key, whose
  placeholder the game fills with another key's text, so it is translated
  once.
- A preview in the game's font: 4641 draws it.

**Additive:** no break. A one-line `Behaviour:` note says that a pack may
now hide itself.

**Estimated size:** about 1,450 lines (code 780, tests 520, docs 150).

**Split:** past 1,100 lines, split off the glossary, the shared answer and
`--tidy` into a new ticket.

## Implementation steps

1. `fallback_only` in `LangInfo`, `languages_offered` and `pick_lang`.
2. A pure module in `crates/cli/src/lang_edit/`: the list of lines with
   their states, and a save as an edit of one file's text. No server.
3. Where each source key is from, in `GameTools` and `BasicTools`.
4. The server, on `preview`'s request reader, and the page: one HTML file
   with its script and style, embedded.
5. `--tidy` and the glossary.
6. The book's section on languages, `docs/formats.md`, `shuyi-screen`.

## Acceptance criteria

- [ ] In a new game with `lang/zh/` (machine) and an empty `lang/zh-Hans/`,
      a line saved over HTTP is in `lang/zh-Hans/`, and the game's next
      frame in `zh-Hans` shows it, the other lines still from `zh`.
- [ ] After the source text changes, the line is offered under *stale* with
      the old source and today's; *Still right* clears it.
- [ ] A text that lost `{count}` is refused with words that name it, and
      the file's bytes are unchanged.
- [ ] A line whose source is in a private layer is saved in that layer, and
      no byte of it is in the public folder.
- [ ] In a game whose text is `en.ron` and twelve files of `en/` over a
      public and a private layer, 3,000 keys in all, half of them names and
      descriptions: every key is listed once with its file, a save of one
      from each file lands in the file of the same name in the same layer,
      and the running game and a baked one show them all.
- [ ] A save that would hide another layer's file is refused and names both.
- [ ] A comment in the pack's file is there after a save.
- [ ] With `--bind`, a path without the secret is a `404`. A write with
      another `Origin` is refused on loopback too.
- [ ] With `zh` marked `fallback_only`, the language list shows Chinese
      once, and a system set to `zh-CN` starts in `zh-Hans`.
- [ ] `--tidy` without `--yes` changes no file.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the states of a line, saves and refusals, the shared answer, the
  count of places, the glossary's hits in text with and without spaces.
- Property: random saves leave a file that loads, with every other entry
  as it was.
- Integration: the criteria above over a real socket, on a temporary copy
  of a template game with a private layer.

## Completion notes

*(Filled in by the session that completes the ticket.)*
