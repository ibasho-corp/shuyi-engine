---
id: "4704"
title: "A GitHub Release opens with what it is and how to install it, the first one lists no ticket titles, and the monthly News posts keep their addresses"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-24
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

- [x] The first release's text is under 5 KB, starts with the introduction
      or the install lines, and holds no ticket's title (a test over the
      fixture of two tags).
- [x] The second release's text has the same start, then its *Added*,
      *Changed* and *Fixed*, and stays under the limit with a long
      introduction (a test).
- [x] In a history with a month before its first tag, `changes-<month>` is
      written with the same path as before the tag (`changelog-site.snap`,
      its fixture extended by one month).
- [x] `changelog-markdown.snap` and `changelog-keep-a-changelog.snap` don't
      change.
- [x] A tag with no introduction file warns and passes.
- [ ] The notes name the rehearsal's run and say that its draft is gone. (not done: dropped, the session was told to publish nothing, so no rehearsal ran; see the notes)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: the four text cases above, and a month split by the first tag.
- Snapshot: `changelog-site.snap`.

## Completion notes

A Release's text is now the tag's introduction, if there is one, the install
lines, the four `shuyi` archives by system and the News post's link, then the
version's section. The first release has a count of its tickets for that
section, in the text and in its News post. The months before the first tag
keep their posts. ADR-0262 amends ADR-0251 §8.

- **The rehearsal was not run** (the acceptance line about it stays
  unticked): the session that worked this was told to publish nothing, no
  draft Release and no run of `release.yml`. In its place, on the real
  history with `v0.1.0` tagged in a throwaway bare clone, the command wrote
  a text of under 1 KB for 850 tickets, a News post of 240 bytes and the
  three monthly posts. The text's first 20 lines:

  ````text
  ### Install

  On Linux and macOS:

  ```sh
  curl -fsSL https://shuyi.dev/install.sh | sh
  ```

  On Windows, in PowerShell:

  ```powershell
  irm https://shuyi.dev/install.ps1 | iex
  ```

  Then:

  ```sh
  shuyi setup --yes
  ```

  ````

  No ticket: the rehearsal before 0.1.0 (`docs/releasing.md`, *Rehearsing a
  release*) shows the same text in its draft, to be read and deleted then.
- **Deviation:** the missing introduction's warning is printed by `cargo
  xtask changelog --release` to stderr, not by a step of `release.yml`, so a
  test runs it. `release.yml` doesn't change.
- **The text's limit** now counts the closing "the rest is in" line too.
- **Owner:** 0.1.0 has no introduction until
  `site/content/news/intro/v0.1.0.md` exists (2005). A Zola `@/` link in one
  would not work on GitHub: write whole addresses there.
- The News post's link works once the site is built after the release (`gh
  workflow run pages.yml`, `docs/releasing.md`).

Book: none, no public API, format or game-facing behaviour changes.
Skills: none, no schema, template, format or problem code changes.
Coordinated: 4055 (4055 sets this ticket's `milestone` and `tier`; this ticket edits below the frontmatter and its `status` and `completed` lines).
Coordinated: told 2005 and 4222 before the first edit.
Follow-ups: none
