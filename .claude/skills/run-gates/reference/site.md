# The website (CI's `site` job)

CI runs it on every PR; `cargo xtask gates` runs it when the diff
touches `site/`, the problem codes (`crates/cli/errors/`), Hello, Grid
(the playground's files) or `tickets/` (the feature cards).

Most of `site/` is website-only: neither code nor docs to CI's
classifier (ticket 3501; the comment at the top of
`.github/workflows/changes.yml`). A diff of the site's templates,
styles, scripts or data runs this job and none of the Rust ones. The
parts a code job or a crate's test reads stay code: `site/tutorial/`,
`site/exercises/`, `site/snippets/`, `site/static/tutorial-tries/` and
`site/config.toml`. It needs
[Zola](https://www.getzola.org/) on `PATH` and, on Windows, Git's
`bash`:

```bash
bash site/errors.sh          # the problem codes' pages, which the book links
cargo xtask site-data --site site
bash site/copy-playground.sh
bash site/copy-previews.sh   # each example's preview.png, for the Examples cards
bash site/copy-shots.sh      # each example's shots/, the book's pictures
(cd site && zola check --skip-external-links)
cargo xtask check-book
bash site/check-build.sh    # builds twice, with two base URLs, and checks both
```
