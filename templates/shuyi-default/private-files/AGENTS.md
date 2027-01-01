## The private files

{{name}}'s writing, art and sounds are kept in a second, private
repository, {{private_url}}, so they can't be copied from this public
one (`shuyi.ron`'s `private_assets`). **Never put one of them in this
repository**, not even a copy for a test: a public repository's history,
and its workflows' artifacts, are anyone's.

- `cargo shuyi private-assets` checks it out into `private/`
  (git-ignored) at the commit `private.rev` names, merged with each pin
  file of `private.d/`. Its `files/` holds
  files at the path they have in `crates/game/files/`
  (`private/files/sprites/hero.png` ↔ `crates/game/files/sprites/hero.png`);
  its `docs/` the story and design documents, which no build reads;
  `--library` brings `library/` too, the bought packs as they came.
- The build lays `private/files/` over `crates/game/files/` whenever the
  checkout is there: a private file replaces the public one at its path,
  and a file only there is added. Without the checkout, the game builds
  and runs on its public files. After the first checkout, a build made
  before it is caught by `the_private_files_are_the_checkouts` test,
  which says to run `cargo clean -p {{crate_name}}`.
- A change to them is two pull requests: one in the private repository,
  and one here with the change's own pin file, `private.d/<branch>.rev`,
  which `cargo shuyi private-assets --add` writes. Never edit
  `private.rev` for it: `private-fold.yml` moves it after the merges. The
  `shuyi-private-files` skill (`.claude/skills/shuyi-private-files/`)
  has the steps: a branch there made with `--no-track`, never a push to
  its `main`, and a merge commit there, never a squash.
- CI checks them out before the gates (`.github/actions/private-files`),
  with the secret `PRIVATE_ASSETS_KEY` (`cargo shuyi repos` makes it, with
  the repositories: it acts on the developer's GitHub account, so ask
  them before running it): the gates read the real game. A
  playtest workflow passes the secret to the engine's, by name, so the
  bots play them too. A fork's or Dependabot's pull request builds on
  the public files. Anyone with write access to this repository can read
  the private one through CI: ask the developer before suggesting a
  collaborator. No job that checks them out caches `target/`, and no
  workflow may upload an artifact that embeds them readable: on a tag,
  `export.yml` seals each package with `PRIVATE_ASSETS_KEY` before its
  upload (a private repository's go as they are), and only the release's
  jobs open them. The release itself is a draft unless the owner asks
  for a public one. A release's dry run builds without uploading, and
  warns and builds on the public files without the key.
- CI's log is public, so with the private files checked out a failing
  gate names only what failed (a test, a scenario, a file and line, a
  problem code): run it on your machine to see why. A `cargo` step added
  to `ci.yml` runs through `bash scripts/gate.sh`.
- `cargo shuyi run --watch` watches `private/files/` too.
- `cargo shuyi check-leaks`, which CI runs, fails on a tracked file that
  quotes a line of the private scripts or a row of the private maps, and
  on a job with the private files that caches `target/` or uploads an
  artifact `shuyi.ron`'s `private_assets.leaks.uploads` doesn't allow. It
  names places only, never the text. Run it before every commit, not
  only before a push: a push sends every commit, and CI's run and one
  before the push read only the last, so a quote a later commit removes
  is public all the same.
