---
id: "4299"
title: "shuyi-cli's public API is what a game's tools name: its internal modules leave it, and a new public module needs a reason"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/lib.rs", "crates/cli/src/mcp.rs", "crates/cli/src/export.rs", "tools/exhaustive.ron"]
---

# 4299 — shuyi-cli's public API is what a game's tools name

## Context

From the audit of 2026-12-22; two auditors found it apart.

`shuyi-cli` is published because a game's own tool program and its tests
call it. Its docs tell them to name things through `shuyi_cli::prelude`
([ADR-0161](../../docs/adr/0161-domain-preludes-and-an-import-check.md)).
But `crates/cli/src/lib.rs:51-89` makes nearly every module public: the MCP
server's hosts and forwarder (`mcp`), the export's steps, `worktrees`,
`template`, `notices`, `rust_lines`, `web`, `watch` and more.

Two scans by name on 2026-12-22 agreed: about 1,145 public top-level items
in non-test source, of which 585 to 605 are named in no file outside
`crates/cli/src`. A name two items share counts as used. Some of the rest
are types that public functions return, and must stay. So "about half" is
an upper bound, not a target.

What it costs:

- **Breaks nobody has.** The done tickets hold 105 `Breaking:` lines that
  name `shuyi-cli`, in 70 tickets (counted twice), many with "the game
  builds none". After 0.1.0 one such line makes the whole release a minor
  one, for every crate and every outside module
  ([ADR-0254](../../docs/adr/0254-version-policy.md) §2).
- **Dead code nobody sees.** rustc's `dead_code` lint passes over an item
  reachable from the crate's root. `mcp::host::one_off` ("the old name of
  dispatch", `mcp/host.rs:89-91`) is called by tests alone.

**The last time:** 2098 (done) hid or moved about 30 items like these before
the release. It worked from a retro's list and left no guard, so the class
came back.

The narrowing is a break, and cheaper before 0.1.0: no migration then, a
minor release later. It isn't the only chance, and Nick took blockers of
this kind off the release (`D-2026-12-16.4`), so this ticket joins no
`blocked_by`.

## Nick input

None.

## Scope

**In:**
- **What stays public.** Decide per item, from the listing, not per module.
  - The crate root's re-exports and `prelude`; `main_with`; `basic`, `game`,
    `project`, `codec`, `frame_png` (with `preview::check` and
    `kept::check_shots`), `font_atlas`, `glyph_tiles`, `corners`,
    `app_info`, `skills`, `check_keys`, `lang_status`.
  - The contract's operations with their inputs and outputs, and
    `contract::codes`. The book's steps, the examples, the evals and the
    skills name `contract::{autobalance, check, doctor, import, new, patch,
    playtest, replay, run, session, target}` by path.
  - The extension point of
    [ADR-0192](../../docs/adr/0192-extension-traits-share-the-engines-one-version.md):
    `export::{Exporter, ExportCx, Host, InCi}` and the types they name, and
    `export::playdate`, which the game calls (2098's search).
  - `catalog`: an outside module's tests read it
    (`tools/outside-module/probe-module/src/tests.rs:7`).
- **What only this repository names goes hidden:** `#[doc(hidden)] pub`,
  its doc saying that semver doesn't cover it (ADR-0119 §2, as 2098 did).
  `xtask` and `crates/cli/tests/it` name `worktrees`, `rust_lines`,
  `notices`, `template`, `expect` (the module; `prelude::Expect` stays
  documented), `cargo_command`, `mcp::{host, install, forward::origin}`,
  `contract::docs::corpus` and `contract::new::ENGINE_SITE`.
- **The rest is `pub(crate)`,** and what `dead_code` then names is deleted,
  with no `#[allow]`. `one_off` goes: its tests call
  `contract::dispatch::dispatch`.
- **The guard:** `cargo xtask api` reads the head's `pub mod` lines of
  `shuyi-cli`'s listing and compares them with a list in
  `tools/public-modules.ron`: each module's path, and who names it. An
  unlisted module fails, and so does a listed one that is gone. A hidden
  module isn't in the listing, so it needs no line.
- A short ADR: what `shuyi-cli` promises, the three groups, and the list.
- One `Breaking:` line for each group of items, with its block. The rows of
  `tools/exhaustive.ron` that are gone go too.
- **Either order with 3517:** if 3517 is done and its contract crate exists,
  narrow the re-exports in `shuyi-cli` and the modules of `shuyi-contract`
  alike; if not, 3517 (or the ticket its split makes) re-exports only the
  paths this ticket kept.
- **Either order with 4203:** if 4203 is done, its re-export of
  `check_keys` stays public and those of `check_text` and `rust_lines` are
  hidden; if not, 4203 keeps each re-export as this ticket left it.
- **Either order with 4208:** if 4208 is done, its re-exports of
  `worktrees` and `expect` are hidden; if not, 4208 writes them hidden.
- **Either order with 3546:** if 3546 is done, its `shuyi_cli::scratch` and
  `shuyi_cli::tools` are hidden here; if not, 3546 adds them hidden.

**Out (do not do):**
- The other crates. The scan found 230 of 909 unnamed items in `shuyi-ui`
  and 72 of 615 in `shuyi-assets`: leads for a later ticket.
- Moving code between crates (3517, 4203 and 4208 do it).
- The contract's JSON, or what any command does.

**Estimated size:** about 900 lines (code 500, tests 200, docs 200).

**Split:** past 900 lines, split off the submodules of `contract` and
`export` into a new ticket, and land the crate's top level, `mcp` and the
guard here.

## Implementation steps

1. Take the listing of `main` (`cargo xtask api-text --plain <dir>`) and
   its line count. Search the game first: `gh search code --repo
   ibasho-corp/visions-of-shuyi shuyi_cli`, at its pin. 3517 lists what it
   named on 2026-12-22. Do the same for Wurmvor Idle and Shuyi Crew. A path
   any of them names stays.
2. Turn on `unnameable_types` for the crate while you work: a public
   function whose type went private is worse than a public type.
3. The top level and `mcp`, then `export`, then `contract`'s submodules.
   Build `xtask`, the examples, the templates and the tutorial after each.
4. rustdoc refuses a public page that links a private item, and `lib.rs`'s
   own header links most of these modules: rewrite the header around
   `prelude`.
5. The guard, the ADR and the `Breaking:` lines. Change the texts that name
   `mcp::host::one_off`: open tickets 2271, 2515, 3415, 3418, 3427 and 3479
   (the ADRs are history).

## Acceptance criteria

- [ ] The notes give the listing's line count before and after, and the
      number of lines deleted as dead code.
- [ ] Every path the skills, the book, the examples, the templates, the
      evals and the outside module name compiles unchanged.
- [ ] The game builds at its pin with the branch patched in, or each edit it
      needs has its `Breaking:` line.
- [ ] No `#[allow(dead_code)]` is added.
- [ ] **Guard:** `cargo xtask api` fails a listing with a `pub mod` the list
      lacks, and a list naming a module that is gone.
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc -p shuyi-cli --no-deps` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`xtask`): the guard over a made listing: a new module, a gone one, a
  nested one, and a reason left empty.
- The existing tests of `shuyi-cli`, with only their paths changed.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
