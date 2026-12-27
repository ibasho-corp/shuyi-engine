# The public API (CI's `api` job)

Not a local gate: it needs a nightly and two tools. CI runs it on every
PR that changes a crate (ADR-0038): it shows what merging adds to the
public API of every engine crate, and fails a break that the PR's
ticket (its title's, else its branch's) has no `Breaking:` line for (the `work-ticket` skill, §5). It also
fails a change to the public API that changes no file of the book
(`site/content/learn/`, `site/snippets/`) when the ticket's notes have no
`Book:` line saying why (ticket 2815), and a change to the contract's
`VERSION` other than one over the base's (ticket 2052). And it fails a
line of the head's listing that names an outside crate (a normal
dependency of that crate, or any crate those reach not through an engine
crate, as `miniquad` through `macroquad`: a listing names a type by the
crate that defines it, ticket 2090) ADR-0119 doesn't allow there, as
`OUTSIDE_CRATES` in `crates/xtask/src/api.rs` holds it (ticket 2089).
To reproduce a failure of the job (ticket 3946: not before the push),
run it from the repository root:

```bash
cargo xtask api --pr-branch "$(git branch --show-current)" --pr-title "[NNNN] <title>"   # against `git merge-base HEAD main`; without --pr-branch, no rule
```

`API_CRATES` in `crates/xtask/src/api.rs` is the catalog: a new engine
crate left out of it fails the check, naming the crate. Each crate is
checked once, on the host, in a debug build, with every feature it has,
the same in both tools, but where an entry says why it leaves one out.
`shuyi-playdate` is checked without the SDK, so its `device` module
and the arms of `main!` are not. A feature added to an engine crate goes
in its entry, or in the test's `LEFT_OUT` with the reason in the entry:
a test fails on one in neither. A side whose manifest lacks the feature
yet builds without it. That file's docs say the same. A feature added to
an entry goes in its crate's `[package.metadata.docs.rs]` list too: docs.rs
shows what this check judges, and a test fails on a list that differs
(ticket 2872, [*The docs as docs.rs builds them*](docs-rs.md)).

A proc-macro crate (`shuyi-embed-macros`) is in `UNCHECKED` there, with
its reason: `cargo-semver-checks` reads library targets only, and fails
on one. It is listed on both sides like every crate and never
semver-checked; each line its listing loses is a break instead (a
`listing_line_removed` finding), which needs its `Breaking:` line. A
test fails on a proc-macro crate missing from `UNCHECKED` (ticket 3506).

Without a tool it prints the line that installs it (`cargo install
--locked …`, `rustup toolchain install nightly-… --profile minimal`).

It runs from a worktree under `.claude/worktrees/` on Windows, too
(ticket 2061). The base is checked out in `target/api-base` and built in
`target/api-base-target`; `cargo-semver-checks` builds in
`target/api-semver`, its `CARGO_TARGET_DIR`. Left to its own folder, a
build script's path there reached 260 characters from a long worktree's
name, and Windows starts no program at such a path ("could not execute
process … (never executed)"), even with long paths on.

Several worktrees can run it at once: each removes only its own
`target/api-base`, by its absolute path (ticket 3939). Named
`target/api-base`, git matched another worktree's tree by the end of its
path and removed it mid-run, which failed that run with "The directory
name is invalid (os error 267)". A command whose folder is gone now says
so, naming the folder.

## The release's check

`release.yml` runs `cargo xtask release-api` before it publishes: each
crate against its last version on crates.io, refusing a version too small
for its breaks (ADR-0265). It is not a local gate. Run it, with the
network, before raising the version and tagging, with `--version <X.Y.Z>`
for the version you mean.
