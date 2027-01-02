# The change feed

What a game sees change in the engine, as it lands on `main`, for a
game's agent to read before it moves the game to a newer engine. It is
on the website, with no account and no token:

- `changes/index.md`, for agents: newest first, each change as a `diff`
  of signatures, the `Breaking:` and `Behaviour:` lines, and each
  migration's code before and after; cut to 200 000 bytes, newest kept;
- `changes/changes.json`, every entry with every field (below);
- `changes/atom.xml`, for people in a feed reader: an Atom entry for
  each of the newest 50 entries with a `Breaking:` or `Behaviour:` line
  or an item removed or changed, its lines as text, linked to its
  section of `index.md` (ticket 3460).

`llms.txt` links the first two, under *Changes*. The changelog
([News](../site/content/news/), `CHANGELOG.md`) is the same history for
people, grouped by release; the feed is per push, so a game pinned to a
commit of `main` can tell which changes are past its pin. Why it works
this way is [ADR-0169](adr/0169-the-change-feed-a-pull-on-the-site.md).

## Finding a game's pin

`cargo shuyi changes` does all of this for a game: it reads the pin from
the game's `Cargo.lock`, lists each entry past it, and finds each
migration's call sites in the game's code ([contract.md](contract.md),
ADR-0171). A game made by `shuyi new` runs it each Monday, and when the
engine's notice starts it (below)
(`.github/workflows/engine-changes.yml`) and keeps one open issue
labelled `engine-changes` with its answer, closed once the pin is
current. By hand:

A game made by `shuyi new` follows `main` by commit: its `Cargo.lock`
names the engine's commit in each engine crate's `source`
(`git+https://github.com/ibasho-corp/shuyi-engine…#<sha>`).

- In `index.md`, search for the first 12 characters of that sha. Every
  entry above the one holding it is new to the game.
- In `changes.json`, find the entry whose `commits` hold the sha. Every
  entry before it in `entries` is new.

An entry covers several commits when builds were skipped or failed. The
entry holding the pin may hold changes the game has already: its
commits after the pin are new, the ones up to it are not, and the
entry's lists don't say which commit made which change. Read its
`Breaking:` lines' tickets against the commits' `ticket` to tell.

A sha in no entry may be older than the feed, newer than its end (the
site hasn't published since), or off `main`'s first-parent line, and
the feed alone can't say which (ADR-0219). Ask GitHub: `git merge-base
--is-ancestor <newest> <sha>` in a clone of the engine, or its compare
API, `https://api.github.com/repos/ibasho-corp/shuyi-engine/compare/<newest>...<sha>`
(its `status`), where `<newest>` is the newest entry's last commit.
`ahead`, and an ancestor of `main`: nothing past the feed is known yet;
wait for the site to publish. `behind` the feed's first commit too: it
is older than the feed (the first entry has `from: null` and the note
"The feed starts here: earlier changes are in the changelog"), so read
the changelog up to the feed's first entry, then every entry. `shuyi
changes` asks this itself.

## `changes.json`

```json
{
  "schema": 1,
  "repo": "https://github.com/ibasho-corp/shuyi-engine",
  "entries": [ { "...": "newest first" } ]
}
```

A change to the shape raises `schema`; a reader refuses a schema it
doesn't know. Each entry, in this order:

| Field | What it holds |
| ----- | ------------- |
| `from` | The last build's commit (the range is after it), or `null` for the feed's first entry |
| `to` | This build's commit, the range's last |
| `version` | The workspace `version` of the root `Cargo.toml` at `to` |
| `commits` | Each first-parent commit of `main` in the range, oldest first: `sha`, `date` (ISO 8601), `subject`, `pr` (the `(#NNN)` on the subject's end), `ticket` (the `[NNNN]` on its start) and `tag` (a `vX.Y.Z` on the commit), each `null` when absent. A release is tagged after its commit's build, so a later build fills an earlier entry's `tag` in (ADR-0256) |
| `api` | Each engine crate whose public API changed: `crate` (its package name), `removed` and `added` (lines of `cargo public-api --simplified`), and `changed`, each `{ path, old, new }`: an item whose one line was removed and one added. An item whose path has several lines (a trait's overloads) is in `removed` and `added`. A crate new in the range is all `added`. The first entry has none: there was nothing to diff against |
| `breaking` | Each `Breaking:` line of the range's tickets: `ticket`, `crates` (the names before its second `:`) and `text` (the rest, the item and what a game changes), read whole from the notes: its wrapped lines are joined by a space |
| `behaviour` | Each `Behaviour:` line, the same way: a change a game sees with no break of the API (a default, a validation, an error's text, an order); a default feature gained or lost is ``default features gain `x` `` or ``lose `x` ``, which `shuyi changes` reads |
| `migrations` | Each migration block of the range's tickets, with its `ticket`: `since`, `what`, `old`, `new`, `before` and `after` (a game's code), and `find` (strings in `before` that mark a call site to search for) |
| `quiet` | `true` when `api`, `breaking`, `behaviour` and `migrations` are all empty |
| `note` | On the feed's first entry, and on one with no API diff |

An item's `path` is its listing line's path with a generic's parameters
left out: `pub fn shuyi_core::grid::Grid<T>::get(&self, …)` is
`shuyi_core::grid::Grid::get`.

## How it is made

Each build of the site from `main` (`.github/workflows/pages.yml`)
fetches the live `changes/changes.json` and `changes/listing.json`
(`site/fetch-changes.sh`), writes each crate's listing
(`cargo xtask api-text --plain`), and runs `cargo xtask changes`, which
adds one entry and writes the files again (`atom.xml` from
`changes.json`'s entries): `listing.json` holds
this build's commit and listings for the next. A build that fails
leaves the last site up, and the next entry covers its commits too. A
build at a commit that already has its entry adds none, but fills in a
release's tag. Each build also makes whole a line that was published cut
at the end of its first line in the ticket, as lines were before ticket
4084 (ADR-0338), and keeps every other published line as it was. A build
at a commit that doesn't descend from the feed's
newest (an old run started again) fails and writes nothing. With
`listing.json` missing, or of another build than `changes.json`, the entry
lists no API diff and says so in its `note`, and the build warns
(ADR-0256).

After the deploy, that workflow's `notify` job starts the workflows listed
in `DEPENDENT_WORKFLOWS`, with the commit as `engine_sha`, so a run it
starts finds the commit in the feed (ADR-0298). A game's
`engine-changes.yml` only says in a notice when the feed doesn't hold it
yet: it never passes it as `--to`, which answers `SH3022` for a commit the
feed ends before, as for the game's own pin.
