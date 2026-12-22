---
id: "3964"
title: The sound give-up footprint quotes no line of a shared file
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["3079"]
nick_input: none
completed: 2026-12-22
---

# 3964 — The sound give-up footprint quotes no line of a shared file

> **Closed as dropped by 3079 (2026-12-22):** quad-snd is gone, and the footprint, `give-up` and CI's `sound-give-up` job with it, so there is nothing to change.

## Context

Found by the retro of PRs #838–#941 (2026-12-14); checked at
`18d91cffd`.

`tools/sound-parity/footprint.ron` (ADR-0068) lists what the in-house
sound chain added, so that `cargo xtask sound-parity give-up --apply`
(the `give-up-sound-replacement` skill) can take it all out. Beside the
paths it owns whole, it holds 177 edits of 79 shared files: 143
`Replace { file, find, with }` and 34 `Cut { file, from, to }`, each
quoting text that must be there exactly once
(`crates/xtask/src/sound_parity/give_up.rs`, `Edit::apply`). The file is
1,563 lines. By area: `site/tutorial*` 36 (the book's project's Cargo
locks), `.github/workflows` 26, `crates/xtask` 25, `crates/cli` 23,
`crates/app` 20, `tools` 9, `docs` 7, `.claude/skills` 6, and 25 more
(`grep -o 'file: "[^"]*"' tools/sound-parity/footprint.ron`).

**A quote takes in its neighbours' text, so unrelated PRs edit it.**
Since 2026-12-05 the file was changed by six PRs, five of them about
something else (`git log --since=2026-12-05 --
tools/sound-parity/footprint.ron`):

- #907 (ECS) added `-p shuyi-ecs` to CI's crate lists, which share one
  line with `-p shuyi-sound`, and raised `API_CRATES.len()` in a quoted
  assert: 23 lines in, 14 out.
- #912 (mouse buttons) grew `crates/cli/src/web.rs`'s arrays, whose
  quoted heads carry their lengths (`const SHELL: [(&str, &str); 12]`).
- #928 (xtask usage) moved the `sound-parity` arm of `main.rs` and its
  usage text into `usage.txt`.
- #890 (Shuyi Crew) added the `siblings` gate beside the quoted
  `sound footprint` gate in `gates.rs` and its tests.
- #873 (caches) added `save-if` and `shared-key` to a quoted step of
  `mutants.yml`.
- #852 was the chain's own (the in-house sound made the default).

Each such PR fails `sound_parity::tests::giving_up_covers_all_the_chain_added`
and the `sound footprint` gate of `gates --fast` until it rewrites the
quote. A session that runs only a filter of xtask's tests (the
module it changed) finds out on CI instead; 3520 had to follow
`shuyi-app`'s feature lists into the footprint and `KEPT` (its
completion notes, *Sound parity:* line).
CI's `sound-give-up` job (`ci.yml:852-903`) adds a second copy of the
chain's words and of `give_up::KEPT`'s seven lines, one of them a whole
`features = [...]` line of `crates/app/Cargo.toml`.

3079 removes quad-snd, and the footprint with it, before 0.1.0
(D-2026-12-21.2). So this ticket waits for it: **once 3079 is done, close
this one unbuilt**. It is worth building only if 3079 meets a hurdle and
quad-snd stays. Nothing fixed this before: `tickets/done`
holds the footprint's tickets (2057 made actions and versions match by
key, so Dependabot no longer breaks it; 3597 made the gate run on every
PR), and neither took a shared line out of a quote.

## Nick input

None. Giving up stays Nick's word only (ADR-0068); this changes how the
footprint is written, not what giving up does.

## Scope

**In:**
- **Fences.** In a shared file, the chain's lines sit between two
  comment lines, `sound-chain: begin` and `sound-chain: end`, in the
  file's comment syntax: `//` (Rust, RON, JavaScript), `#` (YAML, TOML,
  shell), `<!-- … -->` (Markdown, HTML), one marker a line, chosen by
  the file's extension; a fence in a file of any other extension fails,
  naming it. Fences may repeat in a file and never nest.
  `give-up --apply` deletes each fence with its lines. Where deleting
  lines can't say the change (a value that differs, not a line that
  goes), the fence holds a `sound-chain: else` line, and the lines after
  it, each commented out, are put in its place without the comment opener
  and one space (indentation kept).
  The fences are a pass of `give_up::run` before the `edits`, and the
  text it leaves is what `uncovered` checks, as for an edit today.
  In a workflow's `run: |` script a `#` line is a shell comment, but it
  breaks a `\` continuation: a crate list there becomes a bash array,
  one `-p <crate>` a line, with the fence lines inside it
  (`crates=(` … `)`, then `cargo test "${crates[@]}" …`). Reshape first, so that deleting is
  enough: one item a line in a list (CI's `-p` crate lists, a features
  array), a slice for a fixed-length array (`&[(&str, &str)]` for
  `[(&str, &str); 12]`), and a count that is computed rather than
  written. A Sonar finding about commented-out code in an `else` block
  is argued in `tools/sonar-triage/policy.jsonc` (the `sonar-triage`
  skill), never with `// NOSONAR`.
- **Files that can't hold a comment.** A Cargo lock is not edited: the
  give-up resolves again (`cargo metadata` at the root and in each
  `site/tutorial/*/` step, then `cargo xtask tutorial-steps --locks`, as
  `ci.yml:875-881` does after `--apply` today), and `--apply` runs that
  itself, so a session's result is CI's. The resolve runs in the
  command's caller after the files are written, only with `--apply`, so
  `give_up::run` and its tests touch no process. Any other such file (a golden
  file, `usage.txt`, a text list) either learns to skip fence lines where
  its reader is ours (`usage.rs` reads `usage.txt`), or its chain part
  moves to a file the chain owns whole, or it is rewritten by the
  command that makes it, named in the footprint's new `regenerate` list.
- **Converted here**, every edit of: the Cargo locks (Cargo.lock,
  `site/tutorial/*/Cargo.lock`, `site/tutorial-steps/locks/*`),
  `crates/xtask/` (25), `.github/workflows/` (26) and
  `crates/cli/src/web.rs` (7): the files the window's unrelated PRs
  edited, and the locks, which cost nothing to drop. Their `Replace` and
  `Cut` entries leave `footprint.ron`.
- **The guard, for the class.** `give_up::run` (so the test and the
  `sound footprint` gate) fails:
  - a line naming the chain's words (`give_up::WORDS`) in a file that
    is neither owned, nor history (`HISTORY`), nor a lock, outside a
    fence, unless the line is in `KEPT`;
  - a `Replace` or `Cut` on a file outside `PENDING`, a new list in
    `give_up.rs` of the files whose edits are not converted yet, each
    with the area it waits in. A file leaves it when its last edit is
    converted; a test fails a `PENDING` file with no edit left;
  - a fence that doesn't close, or a `sound-chain: else` outside one.
- **One copy of what stays.** `give-up --left` reads the working tree
  as it is (CI runs it after `--apply`), prints each line that still
  names the chain outside `HISTORY` and `KEPT` as `file:line:text`, and
  fails if there are any. It gets its own `usage.txt` entry (`usage.rs`
  is that file's only reader). CI's `sound-give-up` job runs it in place of its `git grep`
  and `grep -v -x -F` list, so `WORDS` and `KEPT` live only in
  `give_up.rs`. `KEPT`'s `features = [...]` line of
  `crates/app/Cargo.toml` (docs.rs's list) becomes one name a line, so
  the kept line is `"in-house-sound",` alone, as `api.rs`'s already is.
- ADR-0068 is amended (the `write-adr` skill): the footprint is owned
  paths, fences, `regenerate` and the pending edits. The
  `give-up-sound-replacement` skill's steps say the same, and that a new
  chain line in a shared file is fenced, never quoted.
- **From 3963 (done):** xtask's `engine` feature lists
  `dep:shuyi-sound`, `usage.txt` marks the sound commands `| engine`,
  and `main.rs`'s `mod sound_parity;` has a `cfg_attr` line naming
  `sound_parity/light.rs` (the light build's `give-up`); the footprint
  quotes each: fence those too.

**Out (do not do):**
- Converting the `PENDING` files (`crates/app`, `crates/shuyi`,
  `crates/platform`, the rest of `crates/cli`, `docs`, `examples`,
  `site/content`, `site/data`, `templates`, `tools`, `.claude/skills`,
  `.cargo`, the root's `Cargo.toml` and `README.md`). The guard stops
  new quotes everywhere; converting the rest is a ticket of its own,
  written when the split below happens or when a PR is held up by one of
  them.
- What giving up removes or keeps, ADR-0068's rule, or when the chain
  ends (3079, which waits as *Context* says).
- The chain's own crates and owned paths.

**Estimated size:** about 1,400 lines (footprint.ron's removed edits
about 650, fences and reshaped lines about 250, code 250, tests 200,
docs 50).

**Split:** past 1,000 lines, split off the conversion of
`.github/workflows/` (step 6) into a new ticket; its files join
`PENDING` here.

## Implementation steps

1. Read the `give-up-sound-replacement` skill, ADR-0068, and
   `give_up.rs`. Before any edit, apply `cargo xtask sound-parity give-up
   --apply` in a throwaway `git worktree` and keep its `git diff --stat`:
   the converted footprint must leave every file byte for byte as that
   run did, bar the locks, which the resolve writes (save the files, not
   only the stat, in the session's scratch folder).
2. In `give_up.rs`: the fence reader (begin, end, else; the comment
   syntax by extension), applied before the `edits`; the `regenerate`
   list; `PENDING`; and `--left`. A file's fences and its remaining
   edits are both applied, fences first.
3. The locks: delete their edits; `--apply` runs the resolve and
   `tutorial-steps --locks`.
4. `crates/xtask/`: fence `Cargo.toml`, `main.rs`, `gates.rs`, `api.rs`,
   `api/tests.rs` and the rest of its 25 edits; reshape `API_CRATES`'s
   count and the gates' lists so deleting is enough. `usage.txt`'s
   sound entries: fences that `usage.rs` skips, or a file the chain owns.
5. `crates/cli/src/web.rs`: the fixed-length arrays become slices; fence
   the `sound.js` entries, `SOUND_WEB` and the sound test.
6. `.github/workflows/`: CI's crate lists one `-p` a line (a folded
   `run: >-` or a `CRATES` variable); fence `mutants.yml`'s,
   `changes.yml`'s, `calibrate.yml`'s and `ci.yml`'s edits.
7. CI's `sound-give-up` job runs `give-up --left`; `KEPT`'s docs.rs line
   one name a line.
8. The guard tests (*Tests required*); then the throwaway worktree again:
   `--apply`, compare with step 1's diff, and run what CI's job runs
   (`cargo check --workspace --all-targets`, the wasm32 check of
   `shuyi-app`, `cargo test -p shuyi-app -p xtask`, `give-up --left`).
9. ADR-0068's amendment, the skill, the footprint's header comment.

## Acceptance criteria

- [ ] ~~`tools/sound-parity/footprint.ron` holds no `Replace` or `Cut` of
      a Cargo lock, a file under `crates/xtask/` or
      `.github/workflows/`, or `crates/cli/src/web.rs`.~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~Giving up in a throwaway worktree gives the same files as before
      the conversion, byte for byte but the locks (step 1), and CI's `sound-give-up` job
      passes on the PR.~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~A test fails a planted chain line outside a fence in a shared
      file, a planted `Replace` on a file outside `PENDING`, an unclosed
      fence, and a `PENDING` file with no edit left.~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~Adding a crate to CI's test lists, an entry to `web.rs`'s shell
      files, or a gate beside `sound footprint`, changes no line of
      `footprint.ron` (a test edits a copy of each file that way and
      runs `give_up` on it).~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~`WORDS` and `KEPT` are written once: `grep -n 'SoundProbeBackend'
      .github/workflows/ci.yml` finds nothing.~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).~~ (not done: dropped, 3079 removed the footprint)
- [ ] ~~`gates --fast` and the touched crates' clippy and tests pass locally, the whole `cargo test -p xtask` (not a filtered run).~~ (not done: dropped, 3079 removed the footprint)

## Tests required

- Unit: the fence reader on each comment syntax, with and without an
  `else` block; an unclosed fence and a stray `else` fail.
- Unit: the guard's cases above, on fixtures, as
  `a_file_naming_the_chain_outside_the_footprint_is_caught` does.
- Unit: the unrelated edits of the acceptance list leave the footprint
  valid.
- `giving_up_covers_all_the_chain_added` on the real repository, and
  CI's `sound-give-up` job, are the regression suite.

## Completion notes

Dropped, not built, by 3079 on 2026-12-22, as its *Context* said it would be once
quad-snd was removed.

Follow-ups: none
