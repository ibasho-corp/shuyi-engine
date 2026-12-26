---
id: "4262"
title: "A worktree inside the main checkout builds with the same linker flags as the main checkout, so the seed's units match"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4262 — A worktree inside the main checkout builds with the same linker flags as the main checkout, so the seed's units match

## Context

From the audit of 2026-12-22. Claude Code's worktrees are in
`.claude/worktrees/` and others in `.worktrees/`, both inside the main
checkout. Cargo reads the `.cargo/config.toml` of the working folder and
of every folder above it, and joins arrays: "Arrays will be joined
together" (Cargo's reference, *Configuration*, in the pinned 1.100.0).

3980 (done, 2026-12-15) wrote lld's flags as an array:

```toml
[target.x86_64-pc-windows-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-BC:/msys64/mingw64/bin/"]
```

So a build in the main checkout gets the flags once, and a build in a
nested worktree gets them twice. The flags are part of each unit's hash.
`seed-target` (2078, 3982) links the main checkout's third-party units
into a new worktree by that hash, so cargo there finds none of the units
the main checkout built itself.

Measured on 2026-12-22, by reading the unit folders and the fingerprints
of the 45 newest worktrees:

- The fingerprint JSON of one crate (`itoa`, `memchr`) in the main
  checkout and in a worktree differs in one field, `rustflags`.
- For the light xtask (`target/process`), the main checkout holds 0 of
  the 3,957 third-party units these worktrees built. With the flags left
  out of the comparison, it holds all 90 to 93 units in each of the eight
  worktrees looked at.
- For `target/debug` it holds 47 %. The ones that match have the flags
  twice too, so a build of a nested worktree probably wrote them.

3982 measured what a good seed saves: the first `shuyi` build went from
203 s to 93 s. Since 3980 that saving is partly lost, and the light
xtask's never existed.

The same class: a game's own worktrees nested in its checkout
(`cargo shuyi worktrees`, 3403) read the template's array, and the
tutorial's ten steps (`site/tutorial/*/.cargo/config.toml`) are nested in
this repository.

**A trap.** Writing the same key as one string looks like the fix, and
`crates/cli/src/export/paths.rs:121-126` says that a string replaces a
farther file's flags. Its test (`:799-805`) covers a string over a string
only. Cargo's reference says nothing of a string over an array, and cargo
probably refuses the mix ("expected array, but found string"). Then every
worktree on an old branch would stop building the moment the main
checkout has the new file, and the other way round. Step 1 finds out.

**Either order with 4214:** if 4214 is done, `target/process` is seeded,
and the unit count here covers it; if not, nothing to do.

## Nick input

None.

## Scope

**In:**
- The flags as one string, under a key that old checkouts don't have, if
  step 1 shows that the mix fails: `[target.'cfg(all(target_arch =
  "x86_64", target_os = "windows", target_env = "gnu"))']` with
  `rustflags = "-C link-arg=-fuse-ld=lld -C link-arg=-BC:/msys64/mingw64/bin/"`.
  `linker` and `ar` stay in the triple's table: they are strings, so the
  nearest wins already. If cargo accepts the mix, keep the triple's key.
- The engine's `.cargo/config.toml`, the template's
  (`templates/shuyi-default/base/.cargo/config.toml`) and the ten
  tutorial steps', in one PR, since they nest in each other.
- The three readers learn the new place and keep reading the old one, for
  games made before: `target_of` and `lld_flags_in`
  (`crates/cli/src/export/paths.rs`), `selects_lld`
  (`crates/cli/src/contract/doctor.rs:576`) and `check_config`
  (`crates/xtask/src/lld.rs:80`).
- **The guard:** `cargo xtask check-lld` fails a tracked
  `.cargo/config.toml` of this repository whose `rustflags` that select
  lld are an array, and says why.

**Out (do not do):**
- Another linker or other flags.
- The seed's own code.
- Changing games that exist: their array works, and only their nested
  worktrees build again.

**Estimated size:** about 250 lines (code 90, tests 120, docs 40).

## Implementation steps

1. In a scratch folder on the GNU host, make an outer and an inner folder,
   each with a `.cargo/config.toml` and the inner with a one-file crate.
   Run `cargo build -v` in the inner one for: array over array, string
   over string, string inside an array's folder, array inside a string's
   folder, and the `cfg` string inside a triple's array. Write what each
   gives in the notes.
2. Pick the form that builds in every mix and gives the flags once when
   both files are new.
3. Change the twelve files and the comment over the table, which says why
   it is a string. The template's comment names the line to remove to go
   back to GNU ld: keep it true.
4. The three readers and the check, with their tests.
5. Check a real nested worktree: build `cargo build --bin shuyi` in the
   main checkout on the new file, make a worktree with
   `git worktree add .claude/worktrees/<name>`, and read its
   `target/.shuyi-seed` and first build. The main checkout must hold the
   change for this, so do it right after the merge, or in a scratch clone
   with a worktree nested in it.

## Acceptance criteria

- [ ] In a scratch clone with a nested worktree, `cargo build -v` in the
      worktree shows `-fuse-ld=lld` once.
- [ ] There, after a build of the light xtask in the clone and a seed, the
      nested worktree's unit hashes for third-party crates equal the
      clone's (counted, in the notes), and its first `shuyi` build
      compiles only path packages.
- [ ] An old checkout nested in a new one, and a new one in an old one,
      both build (step 1's table).
- [ ] **Guard:** `check-lld` fails the array form in the engine's, the
      template's or a tutorial step's file (a test for each), and passes
      the repository.
- [ ] A release `shuyi export windows` of a game with the new form and of
      one with the old form keep lld (`paths.rs` tests), and `doctor`
      asks for lld in both.
- [ ] The notes say that every target folder on Windows GNU builds once
      from cold after the change.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `lld_flags_in` over a `cfg` string, over an old array, and over
  both; `check_config` on each form; `doctor` on the new form.
- CI's `templates` job for the template's file.

## Completion notes

*(Filled in by the session that completes the ticket.)*
