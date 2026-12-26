---
id: "4402"
title: "The book's Codespace builds its site from a clean clone: `book-pad` writes the guides and the how-to pages, as the site's build does"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4402 — The book's Codespace builds its site from a clean clone

## Context

From the audit of 2026-12-22; read in the code, not run.

Each step page of the book links **Open this book in a Codespace**. The
Codespace runs `cargo xtask book-pad`, which builds the site and serves it
(2840, ADR-0126).

`cargo xtask site-data` makes three things (`crates/xtask/src/main.rs:1678-1688`):
the feature cards' statuses (`site_data::run`), the guides
(`guides::write_site`) and the how-to pages (`how_to::write_site`).
`book_pad::build_site` (`crates/xtask/src/book_pad.rs:858-881`) calls only
the first, then four scripts, then `zola build`. The folders the other two
write, `site/content/learn/book/guides/` and `site/content/learn/how-to/`,
are git-ignored (`.gitignore:42`, `:45`), and nothing under
`.devcontainer/` makes them.

The committed `site/content/learn/_index.md` links both sections (lines 27
and 33, Zola's `@/learn/…` form), and `site/config.toml:38` sets
`internal_level = "error"`. So in a fresh Codespace Zola should meet two
links with no target and fail. `build_site`'s error returns from `run_pad`
before anything is served, and the reader gets no book. Even if Zola only
warned, the book there would lack its guides and how-to pages.

**Why it came back.** `book-pad` (2840) is older than the guides (2004) and
the how-to pages (2843). Each of those added its writer to `main.rs`'
`site_data` and to nothing else. 2004's notes say `book-pad` "already runs"
`site-data`, and so does `site/README.md:631`: both took a third of the
command for the whole. On a machine where `site-data` ran once the ignored
folders are still there, which hides it.

## Nick input

None.

## Scope

**In:**
- One function, `site_data::write_all`, that makes all three, called by
  `cargo xtask site-data` and by `book-pad`.
- The class: `book-pad` runs every generator the site's build runs before
  Zola. A test holds its list to the `site` gate's.
- `site/README.md:631-633`, which also leaves out `copy-shots.sh`.

**Out (do not do):**
- The changelog and the release posts, which `pages.yml` alone writes: the
  pages link them by address, not with a checked link, and they need the
  whole history.
- `book-pad`'s HTTP helpers (2528 moves them).
- Building the light xtask in the Codespace. `cargo xtask-process` passes a
  relative `--target-dir`, which would leave the container's
  `CARGO_TARGET_DIR`, and nobody measured the gain on two cores.

**Either order with 2888:** if 2888 is done, `guides::write_site` can fail
on a guide's facts and `write_all` returns that error with the others; if
not, 2888 changes `write_all` where it changes "every caller".

## Implementation steps

1. **Reproduce it.** In a clean clone, or with the two ignored folders moved
   aside: `cargo xtask book-pad --out <scratch folder>`, with the pinned
   Zola on `PATH`. Put Zola's error in the notes. If the build passes, the
   ticket goes on, since the sections are missing: say what the reader sees
   there.
2. `site_data::write_all(root: &Path, options: &Options) -> Vec<String>` in
   `crates/xtask/src/site_data.rs`: the cards, the guides, the how-to pages,
   every error of each, in the order `main.rs` has today. `site_data::run`
   becomes private, so no caller can take a third of the work.
3. `main.rs::site_data` and `book_pad::build_site` call it. `build_site`
   joins the errors by line, as today.
4. In `book_pad.rs`, the scripts' names become a `const`, which the guard
   reads.
5. The two tests below, then `site/README.md`.
6. Run step 1 again from the clean clone and open the served book's Learn
   page, one guide and one how-to page.

## Acceptance criteria

- [ ] From a clean clone, `cargo xtask book-pad --out <folder>` builds the
      site, and `<folder>/learn/book/guides/index.html` and
      `<folder>/learn/how-to/index.html` are there.
- [ ] **Guard:** a test runs `write_all` on a scratch copy of what it
      writes into, from the repository's own guides and skills, and asserts
      that every `@/learn/…` link of the committed pages under
      `site/content/learn/` names a committed file, a file `write_all` made,
      or a page of `learn/errors/` (which `errors.sh` makes). It needs no
      Zola. With the how-to writer taken out of `write_all`, it fails,
      naming `_index.md`.
- [ ] **Guard:** a test asserts that `build_site`'s scripts, with
      `site-data`, are the commands the `site` gate runs before `zola`
      (`crates/xtask/src/gates.rs:512-531`). A generator added there and not
      to `book-pad` fails it.
- [ ] `cargo xtask site-data --site site` writes the same files as before
      (compared by hash, in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`crates/xtask`): the two guards.
- By hand: the clean clone, before and after, with the output in the notes.
  A real Codespace is worth one try if the session can start one with `gh
  codespace create`; it isn't required.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
