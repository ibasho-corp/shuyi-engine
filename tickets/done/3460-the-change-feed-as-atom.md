---
id: "3460"
title: "The change feed as Atom: `changes/atom.xml` for people, the newest 50 entries with a break, a behaviour line, a removed or a changed item, linked from News"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3455"]
nick_input: none
completed: 2026-11-28
---

# 3460 — The change feed as Atom

## Context

3455 publishes the change feed on the site, `changes/changes.json` and
`changes/index.md`, written by `cargo xtask changes`
(`crates/xtask/src/changes.rs`, [ADR-0169](../../docs/adr/0169-the-change-feed-a-pull-on-the-site.md),
the fields in [`docs/change-feed.md`](../../docs/change-feed.md)). Its
ticket planned an `atom.xml` beside them, for people (a feed reader, a
chat's RSS app), and a link from News; 3455 split them off here at its
**Split:** point, as its PR passed 1,000 lines.

Nick, 2026-11-28, asked for a changelog for people beside the one for
agents. News has its own feed (`news/atom.xml`, Zola's, one entry per
post); this one is one entry per build of `main` that a game would see.

## Nick input

None.

## Scope

**In:**
- In `changes.rs`:
  - `pub fn atom(entries: &[Entry], base_url: &str) -> String`: an
    Atom 1.0 feed (`<feed xmlns="http://www.w3.org/2005/Atom">`) with
    its `title`, `subtitle` ("Every change a game sees, as it lands on
    main"), a `self` link to `<base>changes/atom.xml`, a link to
    `<base>changes/index.md`, `id` (the self link), `updated` (the
    newest entry's last commit's `date`) and `author`;
  - one `<entry>` for each entry with a `breaking` or `behaviour` line,
    or a crate's `removed` or `changed` not empty, newest first, at
    most `ATOM_CAP` (50): its `title` (the range, the version and the
    counts of each), a `link` to its section of `index.md`
    (`index.md#<first 12 characters of to>`, the `<a id>` 3455's
    `section` writes), `id` (`https://github.com/Zafnok/shuyi-engine/commit/<to>`),
    `updated` (its last commit's `date`) and a `content type="text"`
    of its lines: each `Breaking:` and `Behaviour:` line, each changed
    path and each removed line;
  - written with plain escaping, `escape_xml` (the five entities: `&`,
    `<`, `>`, `"`, `'`), no new dependency;
  - `run` adds `("atom.xml", atom(&entries, &options.base_url))` to its
    files.
- **pages.yml**, in *Write the change feed*: `atom.xml` joins the
  files checked there, and `python3 -c 'import sys, xml.dom.minidom;
  xml.dom.minidom.parse(sys.argv[1])' site/public/changes/atom.xml`
  checks it parses.
- **News:** `site/templates/news.html` links
  `get_url(path='changes/atom.xml', trailing_slash=false)` under its
  own feed's line, with one sentence: "every change a game sees, as it
  lands on `main`".
- **Docs:** `docs/change-feed.md` lists `atom.xml` with the other
  files. ADR-0169 §1 already says an Atom feed for people is this
  ticket's, and stays true: no ADR changes.

**Out (do not do):**
- A feed per crate or per tag: one feed.
- Changing News's own feed (`site/templates/atom.xml`).

**Estimated size:** about 220 lines (code 90, tests 110, docs and the
workflow 20).

## Implementation steps

1. Read `crates/xtask/src/changes.rs` (`Entry`, `range`, `section`,
   `run`) and its tests' `quiet` and `entry` helpers.
2. Write `escape_xml`, `atom` and its filter and cap; add it to `run`'s
   files; take the snapshot.
3. The workflow's check, the News link, the docs.

## Acceptance criteria

- [x] `atom.xml` parses as XML: a test with an entry whose text holds
      `<`, `&` and `"`, checked by a small well-formedness check in the
      test (balanced tags, quoted attributes, no bare `&`) and by
      pages.yml's `xml.dom.minidom`.
- [x] It holds at most 50 entries, the newest, over 80 fake entries.
- [x] A quiet entry, and an entry with only `added` lines, have no
      `<entry>`.
- [x] 3455's integration test snapshots `atom.xml` with the other files.
- [x] News links `changes/atom.xml` with its sentence.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `escape_xml` of the five characters; the filter; the cap; the
  well-formedness of the output.
- Snapshot: `atom.xml` of 3455's fake history (`the_fake_history_through_the_command`).

## Completion notes

- `changes.rs`: `ATOM_CAP` (50), `escape_xml` (the five entities),
  `atom` (the feed's header, then an `<entry>` for each of the newest 50
  entries with a `Breaking:` or `Behaviour:` line or a crate's `removed` or
  `changed` not empty); `run` writes `atom.xml` beside the other three.
  An entry's title is its range and version with the count of each:
  `0000…..dddd…, 0.2.0: 1 breaking, 1 behaviour, 1 changed, 2 removed`.
  Its text is a line each: `Breaking: <crates>: <text> (ticket N)`, the
  same for `Behaviour:`, `Changed: <path>` and `Removed: <line>`.
- Tests: the five entities; well-formedness with `<`, `&` and `"` in a
  line, through a small checker that is itself shown to refuse a bare `&`,
  crossed or unclosed tags, an unquoted attribute and a bare `>`; 50 of 80,
  newest first; a quiet and an added-only entry left out; the links and
  the ids; and `atom.xml` joins the snapshots of
  `the_fake_history_through_the_command`.
- pages.yml checks `atom.xml` is there and parses with `xml.dom.minidom`;
  News links it in its own paragraph under its feed's line; and
  `docs/change-feed.md` lists it.
- Deviation: with no entry at all (never in `run`, which always has one)
  the feed's `updated` is `1970-01-01T00:00:00Z`, since Atom needs one.
- No break, and no `Behaviour:` line: `xtask` is not a published crate,
  and the feed's files a game reads (`changes.json`, `index.md`) are
  unchanged.

Book: none, no public API changed: `atom.xml` is a file of the website for
people, and `docs/change-feed.md` describes it.

Skills: none, no schema, template, format or problem code changed:
`changes.json`'s schema is as it was, and the skill pack doesn't name the
change feed's files.
