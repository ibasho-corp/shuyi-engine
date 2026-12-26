# Traction

Whether anyone uses the engine, as numbers kept over time (ticket 2860).
`cargo xtask traction` writes one dated row, and
[`traction.yml`](../.github/workflows/traction.yml) runs it every Monday,
appending the row to `traction.csv` on the `traction-data` branch.

It only reads totals that GitHub and crates.io already keep. Nothing in the
engine, its tools, the games or the website reports, pings or tracks anything,
not even opt-in (`D-2026-11-28.32`). A test
(`nothing_reports_to_anyone`, in `crates/xtask/src/traction/tests.rs`) fails a
tracker on the website or in a web export, and a telemetry library in
`Cargo.lock`.

## What a row holds

| Column | What it is | Who can see it without this file |
| ------ | ---------- | -------------------------------- |
| `date` | the run's day, UTC | |
| `stars`, `forks`, `watchers` | the repository's | anyone |
| `issues_by_others_7d` | issues opened in the last 7 days by neither us nor a bot | anyone |
| `views_14d`, `unique_visitors_14d` | the repository's pages on GitHub, last 14 days | **admins only** |
| `clones_14d`, `unique_cloners_14d` | git clones, last 14 days | **admins only** |
| `referrers_14d` | the top sites visitors came from, as `site:views:visitors` | **admins only** |
| `views_by_day`, `clones_by_day` | the same per day, as `day:count:uniques` | **admins only** |
| `release_downloads` | downloads of every file of every release | anyone |
| `archive_downloads` | of those, the `shuyi-<version>-<platform>` archives | anyone |
| `release_files` | each file, as `tag/name:downloads` | anyone |
| `crates_downloads`, `crates_recent_downloads` | crates.io downloads of the engine's crates, all time and last 90 days | anyone |
| `crates` | each crate, as `name:all:recent` | anyone |
| `public_dependents` | public repositories outside `ibasho-corp` (and Nick's own account) whose `Cargo.toml` depends on the engine: a count, never a list | anyone who searches |

The repository is public, so **the whole file is public**, the columns GitHub
shows only to admins included, as are each run's summary and artifact.

A number that couldn't be read is empty, never zero. Weeks overlap: the
per-day columns of two rows repeat days, and the later row's figure for a day
is the fuller one. GitHub's traffic runs a day or more behind.

## What the numbers are not

- **Not users.** crates.io downloads and clones are mostly automation: on
  2026-12-25 our own projects' CI made about half of `shuyi`'s downloads, and
  the repository had 97,635 clones against 18 unique visitors in 14 days.
  Neither counts users.
- **`public_dependents` is a floor.** GitHub's code search sees only a public
  repository's default branch, not private projects, and can miss a new one.

## What is not measured

- Page views of the website.
- Feed subscribers.
- Plays of the web examples.

Each would take a tracker or telemetry, and there is neither. Social posts and
threads are read by hand, not counted here.

## Setup

GitHub keeps traffic for 14 days, and its traffic endpoints need a token with
the repository's **Administration: read** permission
([the fine-grained token permissions](https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens)),
which a workflow's own `GITHUB_TOKEN` can't be given. Without it, a row has
every other column, and the run warns.

1. On github.com: your picture → Settings → Developer settings → Personal
   access tokens → Fine-grained tokens → Generate new token.
2. Resource owner: `ibasho-corp`. Expiration: 1 year.
3. Repository access: Only select repositories → `shuyi-engine`.
4. Permissions → Repository permissions → Administration: Read-only. Add
   nothing else (GitHub adds Metadata: read itself).
5. Generate the token and copy it.
6. In the repository: Settings → Secrets and variables → Actions → New
   repository secret. Name: `TRACTION_TOKEN`. Paste, and add it.
7. Actions → Traction → Run workflow, on `main`.

When the token expires, the run fails and says so: make a new one the same way.

## By hand

`cargo xtask traction --csv <file>` appends a row to a file. Outside CI it
reads traffic with `gh`'s own sign-in, which needs to be an admin's. To start
`traction-data` from a file written this way, before the first run:

```bash
git switch --orphan traction-data
cp <file> traction.csv
git add traction.csv
git commit -m "Traction: the baseline"
git push origin traction-data
git switch main
```

The workflow keeps every row already there and appends below it.
