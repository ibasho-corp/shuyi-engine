---
id: "4704"
title: "A GitHub Release opens with what it is and how to install it, the first one lists no ticket titles, and the monthly News posts keep their addresses"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4704 — A release's text says what it is

## Context

From the audit of 2026-12-22, read in `crates/xtask/src/changelog.rs`. It is
worth the most before the tag of 0.1.0, as the release workflow writes and
publishes these texts by itself. It doesn't have to hold the tag: a
Release's text can be edited later, and the site is built from `main`.

- **The Release's text.** `release_text` (line 854) is the version's section
  of the changelog, cut at 120,000 bytes: Security, then Added, then
  Changed. ADR-0251 measured the first release's section at about 900 KB, as
  it holds every ticket since the start. 402 done tickets are of type
  `feature` (counted). At roughly 300 bytes a line, an estimate, the public
  text of 0.1.0 is a list of internal ticket titles that ends somewhere in
  *Added*. No line says what the engine is, how to install it, or which
  archive is for whom.
- **The introduction is left out.** `site/content/news/intro/<tag>.md`, in
  Nick's words, goes into the site's post (line 916) and not into the
  Release.
- **The first News post** holds the whole history, with every break of an
  API that no released version had, and its migration guide.
- **The monthly posts vanish.** `build` groups the history by month only
  while no tag exists (line 479). At the first tag, `changes-2026-10` and
  the others are no longer written. Their published addresses answer 404,
  and a feed reader gets one huge post.

2005 (*After the release, for a reader*) has the first News post's
introduction written. Nothing covers the rest.

## Nick input

None. The introduction's words are his (the `write-post` skill, 2005). The
fixed block under it is the install lines the README has.

## Scope

**In:**
- **Every Release's text** opens with the tag's introduction, if there is
  one, then a fixed block: the install lines (`install_lines::LINES`),
  `cargo install --locked shuyi-cli`, which archive is for which system, and
  a link to the site's News post. The version's section follows, cut as
  today. The limit covers the whole.
- **The first release** (the oldest tag) has no section in its Release's
  text and none in its News post. In its place stand the count of tickets
  and a link to the changelog. `CHANGELOG.md`, attached to the Release, and
  the site's Changelog page keep the full list.
- **Months before the first tag keep their posts** beside the tag's, with
  the addresses and dates they have today. A month's post holds what was
  merged before the tag alone.
- **A missing introduction** is a warning in the rehearsal and in the tag's
  run. It stops no release: a patch or a security release must not wait for
  words.
- ADR-0251 §8, which says what the Release's text is, amended (`write-adr`),
  and `docs/releasing.md`'s sentence on it.

**Out (do not do):**
- Writing the introduction of 0.1.0: 2005.
- The changelog's own shape, and which tickets are in which version.
- A release cut from a side branch: 4803 reads its tag.
- `Breaking:` and `migration` checks: 2523.

**Estimated size:** about 250 lines (code 110, tests 110, docs 30).

## Implementation steps

1. `release_text` takes the introduction as `site_pages` does, a function
   from a tag to its text. `run` has that closure already. The install lines
   are read from `install_lines`, so `check-install` holds them.
2. `fn is_first(releases, release)`: the oldest `Kind::Tag`.
3. The months: group the commits before the first tag by month too, for
   `site_pages` alone. `markdown` and `keep_a_changelog` don't change.
4. `release.yml`'s `docs` job passes nothing new; it prints a `::warning::`
   when the file is missing.
5. Read one rehearsal's draft with `gh release view`, then delete it
   (`docs/releasing.md`, *Rehearsing a release*). Put its first 20 lines in
   the notes.

## Acceptance criteria

- [ ] The first release's text is under 5 KB, starts with the introduction
      or the install lines, and holds no ticket's title (a test over the
      fixture of two tags).
- [ ] The second release's text has the same start, then its *Added*,
      *Changed* and *Fixed*, and stays under the limit with a long
      introduction (a test).
- [ ] In a history with a month before its first tag, `changes-<month>` is
      written with the same path as before the tag (`changelog-site.snap`,
      its fixture extended by one month).
- [ ] `changelog-markdown.snap` and `changelog-keep-a-changelog.snap` don't
      change.
- [ ] A tag with no introduction file warns and passes.
- [ ] The notes name the rehearsal's run and say that its draft is gone.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: the four text cases above, and a month split by the first tag.
- Snapshot: `changelog-site.snap`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
