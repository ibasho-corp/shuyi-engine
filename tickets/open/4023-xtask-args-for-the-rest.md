---
id: "4023"
title: "xtask's remaining commands (gates to update_locks, eval, ids, llms, site_data) read usage::Args, and xtask has no hand-written flag loop"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4021"]
nick_input: none
completed:
---

# 4023 — xtask's remaining commands read `usage::Args` (part B)

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

4021 builds `usage::read` and `Args` in `crates/xtask/src/usage.rs` and
moves the commands from `adr_index` to `exercises` onto it. This ticket
moves the rest. The parsers left include `ids.rs` (51 lines),
`eval/reference.rs` (50), `llms.rs` (29), `ci_jobs.rs` (29) and
`eval/run.rs` (28), and the `impl Options` of `game_green`, `gates`,
`pr_body`, `pr_size`, `pr_title`, `site_data`, `skills`,
`template_lines`, `ticket_commands`, `tickets/peers`, `tries`,
`update_locks` and `eval/{grade,plan,record}`
(`grep -rn "impl Options" crates/xtask/src`).
`fix.rs`'s `Request::parse` is left too, and so are parsers that are no
`while let` loop: `tries.rs` (`for arg in args`), and `ids.rs`,
`ci_jobs.rs`, `site_data.rs` and `tutorial_steps.rs` (slice patterns).

The eval commands refuse with `REFUSED` (exit 2) from their own parsers,
not the usage error's code: their exit codes must stay.

## Nick input

None.

## Scope

**In:**
- Every `Options::parse` and flag loop left in `crates/xtask/src`
  becomes a `from(&Args)` constructor.
- The semantic rules stay as `validate()` steps: next-id's four-digit
  number and its `--count` range, eval-reference's `--template-only` xor
  `--with-template`, and any value set.
- The positionals keep their handling: `next-id reserve`, `pr-body
  <file>|-`, `eval-grade <task> <project>`.
- The exit codes stay: the eval commands' 2, the usage error's own.
- These commands' unit tests of an unknown or missing flag go.
- `Args::raw()` (4021's bridge) goes once nothing calls it.
- **Behaviour:** none. Refusal texts and exit codes are byte-identical.

**Out (do not do):**
- 3963's git runner and changed-files listing: different code.
- `crates/cli`'s parsers: 3451.

### Before and after

Before (a typical loop):

```rust
let mut rest = args.iter();
while let Some(arg) = rest.next() {
    match arg.as_str() {
        "--base" => options.base = Some(rest.next().ok_or(...)?.clone()),
        "--check" => options.check = true,
        other => return Err(format!("unknown flag {other}")),
    }
}
```

After:

```rust
let options = Options { base: args.value("--base").map(str::to_owned), check: args.flag("--check") };
```

## Implementation steps

1. Move one small command (`template_lines`) first, then the rest one
   module per commit.
2. For each: write `from(&Args)`, keep `validate()` for the semantic
   rules, delete the loop and its `DONT_FIT` arm in `main.rs`, and
   delete the tests of unknown or missing flags.
3. Delete `Args::raw()`.
4. Add the guard below.

## Acceptance criteria

- [ ] `grep -rn "impl Options" crates/xtask/src` finds no `fn parse`
      over `&[String]`, and `grep -c "usage_error(DONT_FIT)"
      crates/xtask/src/main.rs` is 0.
- [ ] Guard (AGENTS.md rule 14): a test scans `crates/xtask/src`
      (tests excluded) and fails on a `while let Some(arg) =` flag loop
      outside `usage.rs`, with an allowlist (the scan as `pr_base`'s
      allowlist scan does it). It also fails on `for arg in args`, `match
      args {` and `let [..] = args` over a `&[String]`. 4021's table of
      refused pairs in `tests/cli.rs` stays green.
- [ ] 4021's all-entries test covers every command, and passes.
- [ ] `crates/xtask/tests/cli.rs` and the eval tests pass unchanged,
      exit codes included.
- [ ] The completion notes count the lines removed (about 400 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each kept `validate()` rule (next-id's number and `--count`,
  eval-reference's either-or).
- The flag-loop guard.
- Integration: `crates/xtask/tests/cli.rs`, the eval exit-code tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
