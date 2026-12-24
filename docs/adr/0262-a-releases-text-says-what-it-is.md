# ADR-0262: A Release's text says what it is, the first one lists no ticket, and the months before it keep their posts

- **Status:** Accepted
- **Date:** 2026-12-24
- **Related tickets:** 4704, 2005 (the first release, and its
  introduction)
- **Amends:** ADR-0251 §8 (what the Release's text is)
- **Governs:** `crates/xtask/src/changelog.rs`, `docs/releasing.md`

## Context

`release.yml` writes and publishes the Release's text by itself. ADR-0251
§8 made it the version's section of the changelog. The first release's
section holds every ticket since the start, about 900 KB, so its public
text would be a list of ticket titles cut part way, with no word on how to
install anything. The introduction in `site/content/news/intro/` reached
the site's post alone. And the site grouped the history by month only
while no tag existed, so the first tag would have removed the published
`changes-YYYY-MM` posts.

## Decision

1. **The Release's text** is, in order: the tag's introduction, if there
   is one; a fixed block with the install lines (`install_lines::LINES`,
   which `check-install` holds), `cargo install --locked shuyi-cli`, the
   four `shuyi` archives by system and the News post's link; then the
   version's section. The 120,000 bytes cover the whole, cut after a
   whole line. The introduction's Zola links (`@/`) are written as whole
   addresses there, and `--archives` names the files a rehearsal uploads.
2. **The first release**, the oldest tag, has no section in that text or
   in its News post: a count of its tickets and a link to the changelog
   stand for it. `CHANGELOG.md` and the Changelog page keep the full list.
3. **The months before the first tag keep their posts**, grouped as they
   were before the tag (`months_before_first_tag`). The changelog's other
   outputs don't change.
4. **A missing introduction is a `::warning::`** from `cargo xtask
   changelog --release`, and stops no release.

## Consequences

- A release's text is readable with nobody writing anything.
- The first release's tickets are on the site twice: in the months' posts
  and in the Changelog page. The tag's post lists none.
- The archives' names are written here too: a fifth target in
  `binaries.yml` needs its line in `changelog.rs`.

## Alternatives considered

- **The warning in `release.yml`'s shell.** No test would run it.
- **A missing introduction fails the run.** A patch or a security release
  would wait for words.
- **The months' posts redirected to the tag's post.** The first post would
  have to hold what they held, which is the text this removes.
