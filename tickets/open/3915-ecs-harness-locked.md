---
id: "3915"
title: "The ECS research harness leaves the repository, and the pages that cite it link the last commit that has it"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3915 — The ECS research harness leaves the repository, and the pages that cite it link the last commit that has it

## Context

`research/ecs/` is 2904's harness (#776, `71764ddf`): one workload run
over an arena, `hecs`, `bevy_ecs` and a prototype of our own ECS, so that
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
could choose. The choice is made and built: 2107 shipped the prototype as
`crates/ecs`, and 2170 shipped `shuyi_core::Arena`.

The harness is still 46 files and 9,003 lines (counted 2026-12-22): about
6,500 of Rust, a 1,146-line lock file of its own and 1,225 lines of golden
hashes. `src/own/ecs` is the prototype of `crates/ecs`. Its only engine
crates are `shuyi-core` and `shuyi-assets`
(`research/ecs/Cargo.toml:46,51`), so a break in `shuyi-ecs` can't fail
it. The `determinism` job builds it for wasm32 on every
code change (`.github/workflows/ci.yml:1755-1761`), with two libraries we
didn't choose and a prototype nobody uses. The step took 32, 40, 51 and
43 seconds in the four CI runs of 2026-12-22 the audit read. It runs
without `--locked`, on a lock that neither `cargo deny` nor Dependabot
reads. It checks nothing the engine ships: `shuyi-ecs`'s own tests run on
wasm32 in the same job (`ci.yml:1748`). CI never compiles its `sketches`
feature.

It stayed for 2705 (units at scale), whose last commit was to delete it.
2705 has been parked since 2026-12-16 (D-2026-12-16.3), so that end had
no date. 2705 now only copies from the harness, and Git keeps the files.

**Either order with 2705:** if 2705 is done, it left `research/ecs/` as it
was, and this ticket is unchanged; if not, 2705 reads the harness at the
commit `docs/research/ecs.md` links.

This ticket first planned `--locked` and a path filter for the step.
Amended 2026-12-22 (audit): it deletes the harness instead of adding a CI
filter that the deletion would then remove.

## Nick input

None.

## Scope

**In:**
- `research/ecs/` is deleted, with its `exclude` line and comment in the
  root `Cargo.toml` (lines 3-5) and its step and comment in `ci.yml`.
- What else names it as living code is changed:
  - `.claude/skills/run-gates/reference/determinism.md:46`, its command
    (a test in `crates/xtask/src/gates.rs` reads that reference);
  - `.github/workflows/codeql.yml`: `research` in the comment and in
    `paths-ignore`;
  - `docs/README.md:52`, the research row: a harness is kept by a link to
    the commit that has it, with this one as the example;
  - `crates/ecs/README.md:39-41`, only if its wording needs it.
- `docs/research/ecs.md` (lines 39-83, 428 and 450-478 among them) links
  the commit. Its relative links to
  `research/ecs/` become links to
  `github.com/ibasho-corp/shuyi-engine/tree/<sha>/research/ecs/…`; *It
  stays until 2705 is done* becomes how to get it back
  (`git checkout <sha> -- research/ecs`, and the `exclude` line); its
  *Commands* say they run at that commit; the sentence that CI runs it
  goes. `<sha>` is the commit of `main` this PR starts from.
- ADR-0189 gains one line naming that commit, for the paths it cites.
- Each open ticket that cites a file of the harness
  (`grep -rln 'research/ecs/' tickets/open`) says to read it at the commit
  `docs/research/ecs.md` links, and one that lists the kept locks loses
  this one and its count. On 2026-12-22 the sketches are cited by 2154,
  2157, 2166 to 2169 and 2221, and the locks by 3920 and 3922 (14 kept
  locks become 13; with the book's locks gone, 4 become 3).

**Out (do not do):**
- Any change to the harness's code.
- Porting its workload (the 200-step churn scenario) to
  `crates/ecs/tests/`: it is work on `shuyi-ecs`, and none starts before
  0.1.0 is out (D-2026-12-21.8).
- `docs/adr/0225-…`, `crates/xtask/tests/fixtures/conflict-pairs.ron` and
  done tickets: they record history.
- `crates/xtask/src/siblings.rs:969`: a path string in a test, which
  passes with the folder gone.

## Implementation steps

1. Note the commit: `git rev-parse origin/main`, after merging `main`.
2. `git rm -r research/ecs`, then the `Cargo.toml`, `ci.yml` and
   `codeql.yml` edits. `cargo metadata --locked` still passes.
3. The skill reference, then `pwsh -File scripts/sync-agent-skills.ps1`.
4. The pages, ADR-0189's line and the open tickets.
5. `grep -rn 'research/ecs' . --exclude-dir=target` and settle each match:
   a commit link, a path said to be at that commit, the report
   `docs/research/ecs.md` itself, `siblings.rs`'s test string, or
   history.

## Acceptance criteria

- [ ] `research/ecs/` is gone, and no workflow, `Cargo.toml` or skill
      names it.
- [ ] `docs/research/ecs.md` links the commit, and the links open;
      `cargo xtask check-links` passes.
- [ ] `git checkout <sha> -- research/ecs` with the `exclude` line back
      builds the harness (`cargo test --locked`, run once, the result in
      the notes).
- [ ] The `determinism` job passes without the step.
- [ ] Every open ticket that cites a file of the harness says at which
      commit to read it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None new: code is deleted. `cargo test -p xtask` passes (`gates.rs`,
  `siblings.rs`, `locks.rs`).
- Integration: the PR's own CI run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
