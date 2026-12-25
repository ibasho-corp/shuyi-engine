---
id: "4407"
title: "After a release, every Learn and API page of the website says it describes `main` and links the released version's docs"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4407 — The website's docs say which version they describe

## Context

From the audit of 2026-12-22, read in the site's build.
`.github/workflows/pages.yml` builds the book, the how-to pages, the problem
codes and `/api/` anew from each push to `main`. From the first merge after
the first release, a person whose game is on 0.1.0 reads signatures and file
formats that 0.1.0 may not have. About 190 `Breaking:` lines are in the done
tickets numbered 3xxx and 4xxx (counted by the audit), so the gap opens
quickly.

- **An agent is told.** `llms.txt` says that it follows `main` and that a
  game on a released version reads its version's copy
  (`crates/xtask/src/llms.rs:1704`). `shuyi docs` is right by itself: its
  pages are embedded at the game's engine.
- **A person is not.** No template under `site/templates/` says a version.
  The one hint is "the code of the latest commit", about the API docs, on
  the Learn index (`site/content/learn/_index.md:40`). The README links
  straight into the book and `/api/shuyi/`.

What a person on a release can read instead: `cargo shuyi docs <words>`,
docs.rs, and the release's `/v<x.y>/llms-full.txt`, which
`site/fetch-released-docs.sh` copies (4250, done). The change feed is at
`/changes/`.

No open ticket adds the notice. 2829 shows each page's changes since a
version the reader picks, comes later, and rests on a frozen copy of the
site that doesn't exist: only `llms-full.txt` is frozen.

## Nick input

None.

## Scope

**In:**
- **The newest release, as data.** The listing of releases in
  `fetch-released-docs.sh` moves to a small script of its own, which both
  the copying and a new step before `zola build` use. The step writes
  `site/data/release.toml` (the version, and its `x.y`), generated and
  ignored by git. With no public release it writes nothing.
- **One line above each page under `/learn/`** in `base.html`, when that
  file is there, in words like: "This page follows `main`, after 0.1.0. On
  0.1.0, read docs.rs or run `cargo shuyi docs <words>`; what changed since
  is in the change feed." It links `https://docs.rs/shuyi/<version>`, the
  release's `llms-full.txt` and `/changes/`. A reader on `main` sees one
  quiet line and no box.
- **The same line on `/api/`**, through rustdoc's `--html-before-content`
  in `RUSTDOCFLAGS` of the step *Build the API docs*.
- `site/README.md`, where it lists generated files, and `docs/releasing.md`,
  where it says what the site does after a release.

**Out (do not do):**
- The Markdown twins and `llms-full.txt`. `llms.txt` says it once for
  agents, and a line on each page would cost them tokens and would put
  "follows `main`" in the frozen copy.
- A docs.rs link for each crate on the Learn index. **From 2005 (done):**
  it is there, to the crate's latest release, so it needs no version.
- A frozen copy of the site for each version, and marks of what changed on
  a page: 2829.
- The playground, the examples and the News.

## Implementation steps

1. Split the listing out of `fetch-released-docs.sh`. Its tests put a stub
   in `gh`'s place: they cover both scripts. A failed `gh` still fails the
   build.
2. `pages.yml`: the new step before *Build the site*, and the copying where
   it is, since it writes into the built site.
3. `base.html`, with Zola's `load_data(…, required=false)`. CI's `site` job
   has no such file, so it builds with no line.
4. The rustdoc header, written from the same data.
5. Look at both on a local build with a fixture release, light and dark, at
   a phone's width too.

## Acceptance criteria

- [ ] A build with a fixture `release.toml` shows the line on a chapter, a
      step, a how-to page, a problem code and `/api/shuyi/`, and on no page
      outside `/learn/` and `/api/`.
- [ ] A build with none shows no line anywhere and passes.
- [ ] The twins and `llms-full.txt` are the same bytes with and without the
      file.
- [ ] `check-build.sh` fails when the fixture's build lacks the line on a
      chapter (what keeps it).
- [ ] A pre-release or a draft is never named as the released version (the
      script's test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the listing script with a stub `gh`: none, one, several, a draft, a
  failure.
- Integration: `check-build.sh` over the two builds.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
