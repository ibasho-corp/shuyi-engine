//! `cargo xtask`: this repository's own tools, never shipped (ticket 2002).
//!
//! - `cargo xtask ticket-lint [--pr-branch <branch>] [--pr-head-repo <owner>/<repo>] [--pr-title <title>] [--base <rev>] [--game-repo <path>] [--crew-repo <path>] [--wip]`
//! - `cargo xtask roadmap [--check | --untouched <base-ref>]`
//! - `cargo xtask tickets ready [--all] [--json] [--game-repo <path>] [--crew-repo <path>]`
//! - `cargo xtask tickets footprint <NNNN> [--json]`
//! - `cargo xtask tickets conflicts <NNNN> <MMMM>... [--open] [--json]`
//! - `cargo xtask tickets doubt [<NNNN>...] [--json]`
//! - `cargo xtask tickets peers [--me <session>] [--json] [--all-repositories]`
//! - `cargo xtask check-links`
//! - `cargo xtask check-docs`
//! - `cargo xtask adrs [--write | --check | --untouched <base-ref>]` (alias `adr-index`)
//! - `cargo xtask adrs-for <path>...`
//! - `cargo xtask check-paths`
//! - `cargo xtask check-install`
//! - `cargo xtask cli-notices --target <triple> --out <dir>`
//! - `cargo xtask check-doc-examples`
//! - `cargo xtask check-merges [--base <rev>] [--head <rev>]`
//! - `cargo xtask mend-merges`
//! - `cargo xtask check-book`
//! - `cargo xtask next-id (ticket <block> | adr) [--count <n>] [--dry-run]` | `cargo xtask next-id reserve (ticket | adr) <n> [--for <owner>/<repo>:<branch>]`
//! - `cargo xtask check-no-std`
//! - `cargo xtask check-layers`
//! - `cargo xtask check-imports`
//! - `cargo xtask lint-copy`
//! - `cargo xtask check-siblings`
//! - `cargo xtask crew [--check]`
//! - `cargo xtask crew-pin --check`
//! - `cargo xtask check-targets`
//! - `cargo xtask check-publish [--order | --index]`
//! - `cargo xtask check-modules`
//! - `cargo xtask check-pins`
//! - `cargo xtask check-workflows`
//! - `cargo xtask check-toolchain`
//! - `cargo xtask check-devcontainers`
//! - `cargo xtask book-pad [--out <dir>] [--no-build]`
//! - `cargo xtask contract [--base <rev>]`
//! - `cargo xtask api [--base <rev>] [--pr-branch <branch>] [--pr-title <title>] [--summary <file>] [--verdict <file>]`
//! - `cargo xtask docs-rs [<crate>...] | --features-flag`
//! - `cargo xtask api-text (--out <dir> [--plain <dir>] | --plain <dir> | --check)`
//! - `cargo xtask skill-examples [<skill>...] [--shard <i>/<n>]`
//! - `cargo xtask eval-grade <task.ron> <project> [--base <dir>] [--out <file>]`
//! - `cargo xtask eval-reference (<id> | --all [--shard <i>/<n>]) [--out <dir>] [--template-only | --with-template [--template-out <dir>]]`
//! - `cargo xtask compile-messages`
//! - `cargo xtask compile-times [--json] [--budget <file>] [--summary <file>] [--out <file>] [--dir <dir>] [--count-only]`
//! - `cargo xtask template-lines [<folder>...] [--json] [--check] [--summary <file>]`
//! - `cargo xtask gates [--base <rev>] [--fast] [--list] [--wip]`
//! - `cargo xtask trim-targets [--idle-days N] [--dry-run] [--merged] [--stale-hashes]`
//! - `cargo xtask pr-size [--base <rev>] [--hook] [--ticket <file>] [--pr-branch <branch>] [--pr-title <title>]`
//! - `cargo xtask pr-title (<title> [--branch <branch>] | --note [--branch <branch>] | --hook)`
//! - `cargo xtask docs-rules [--base <rev>] [--head <rev>] [--pr-branch <branch>] [--pr-title <title>]`
//! - `cargo xtask ticket-commands (--write | --check [--base <rev>] [--pr-branch <branch>] [--pr-title <title>])`
//! - `cargo xtask flaky rerun|report|calibration …`
//! - `cargo xtask game-green <commit> [--repo <owner>/<name>]`
//! - `cargo xtask ci-jobs (--check | --measure [--runs N] [--branch B])`
//! - `cargo xtask changelog [--site <content dir>] [--format keep-a-changelog] [--base <rev>]`
//! - `cargo xtask changes --previous <dir> --listings <dir> --out <dir> --base-url <url> --commit <sha>`
//! - `cargo xtask llms --public <dir> --base-url <url> --commit <sha>`
//! - `cargo xtask llms --full-only --out <dir> --base-url <url> --commit <sha>`
//! - `cargo xtask site-data --site <dir>`
//! - `cargo xtask tutorial-tries [--check] [<name>...]`
//! - `cargo xtask exercises [--copy] [<step>...]`
//! - `cargo xtask tutorial-steps (--write | --check | --record <NN> | --locks)`
//! - `cargo xtask update-locks -p <spec> [--precise <version>] [--allow-others]`
//! - `cargo xtask golden --bless`
//! - `cargo xtask seed-target --into <worktree>`
//! - `cargo xtask tools-reuse <game>`
//! - `cargo xtask sound-parity corpus --out <dir> [--oracle]`
//! - `cargo xtask sound-parity gate --dir <dir> --revision <sha>`
//! - `cargo xtask sound-parity port-ready <platform> --matrix <file>`
//! - `cargo xtask sound-parity give-up [--apply]`

mod adr_index;
mod adrs;
mod api;
mod api_text;
mod book;
mod book_pad;
mod changelog;
mod changes;
mod ci_jobs;
mod compile_messages;
mod compile_times;
mod compress;
mod conflict_report;
mod contract;
mod crew;
mod devcontainers;
mod doc_examples;
mod docs;
mod docs_rs;
mod docs_rules;
mod eval;
mod exercises;
mod flaky;
mod game_green;
mod gates;
mod generated;
mod golden;
mod guides;
// Ticket 3929's guard: a test, so only built for tests.
#[cfg(test)]
mod heap_counts;
mod ids;
mod imports;
mod install_lines;
mod layers;
mod links;
mod lint_copy;
mod llms;
mod locks;
mod merges;
mod modules;
mod no_std;
mod paths;
mod pins;
mod platform_facts;
mod pr_size;
mod pr_title;
mod publish;
mod rustdoc_index;
mod script;
mod siblings;
mod site_data;
mod skills;
mod sound_parity;
mod targets;
mod template_lines;
mod ticket_commands;
mod tickets;
mod toolchain;
mod tools_reuse;
mod tries;
mod trim;
mod tutorial_steps;
mod update_locks;
// A program a test writes and runs: `shuyi-cli`'s helper (ticket 3931).
#[cfg(test)]
#[path = "../../cli/src/test_exe.rs"]
mod test_exe;
mod workflows;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
usage:
  cargo xtask ticket-lint [--pr-branch <branch>] [--pr-head-repo <owner>/<repo>] [--pr-title <title>] [--base <rev>] [--game-repo <path>] [--crew-repo <path>] [--wip]
      Check tickets/open and tickets/done (tickets/README.md). `game#NNNN` ids
      are checked against the game's checkout at <path>, or on GitHub with `gh`.
      With --pr-branch, check the PR's ticket, read from <title> first
      (`[NNNN] …` is in done/; `Ticket NNNN: …` changes only tickets, against
      <rev>, by default where HEAD left origin/main); tickets/README.md,
      *Pull requests*.
      Warns, without failing, on a clause in an open ticket that waits on a
      done one (\"if NNNN is done\"): settle it (the work-ticket skill, §5).
      Each ticket or ADR whose number is not on the base (<rev>, by default
      where HEAD left origin/main) needs its ref refs/shuyi/ids/<kind>/<n>,
      naming the PR's head (<owner>/<repo>, by default origin's, and
      <branch>, by default the current one): with --base an error, else a
      warning (`next-id reserve`, ticket 3564).
      While the first release (2005) is open, fails an open MVP ticket it
      doesn't wait for, an open ticket it waits for whose milestone is
      neither MVP nor \"Engine: public\", and a row of docs/ROADMAP.md naming
      a ticket in neither folder. It warns on a list *Left before the
      release* or a `(done)` mark that `roadmap` would write otherwise: the
      adr-index bot writes them on main after the merge (ticket 3906).
      With --wip (a work-in-progress push, ticket 3741), a `t<NNNN>-`
      branch whose ticket is still open passes that one check, with a
      warning; every other check runs.
  cargo xtask roadmap [--check | --untouched <base-ref>]
      Write the list *Left before the release* at the top of phase 2 in
      docs/ROADMAP.md from tickets/ (ticket 2099), and each table row's
      first-cell mark: `NNNN (done)` for a done ticket, `NNNN` for an open
      one (ticket 3514); only the adr-index bot runs it, on main (ticket
      3906). --check fails when either differs from tickets/ (the bot's last
      step). --untouched fails when the list's block, or the mark of a row
      <base-ref> has, differs from <base-ref>'s: a PR wrote them
      (`check-docs` runs it).
  cargo xtask tickets ready [--all] [--json] [--game-repo <path>] [--crew-repo <path>]
      Print the tickets that can start, one a line (id, milestone, title):
      open, `status: todo`, not parked, every blocked_by done (a game#NNNN
      in the game's tickets/done/, read from <path> or with gh). In order:
      by `rank:`, then the first docs/ROADMAP.md row naming the ticket, then
      by id. When the game can't be read, the tickets waiting only on game
      tickets come after, under a heading saying why. --all adds the other
      open tickets with what each waits for (ticket 3514). --json answers
      the same as JSON, versioned (docs/ticket-commands.md, ticket 3770).
  cargo xtask tickets footprint <NNNN> [--json]
      Print the files, folders and shared resources (tools/resources.ron)
      ticket <NNNN> will likely touch, each with why: the paths, crates and
      skills it names, the resources they match or its words say and what
      those imply, the areas that changed with them in the last 500 commits
      of origin/main, and its `touches:` list; then the lift words it says
      (ticket 3567). Computed on demand; it writes nothing.
  cargo xtask tickets conflicts <NNNN> <MMMM>... [--open] [--json]
      Say which of the named tickets may run together, pair by pair, and
      why: apart when both write an exclusive resource of
      tools/resources.ron or both say a word lifting at least its
      hold_lift_permille, else when 1000 - the product of (1000 - p) over
      what both write and the lower lift words both say reaches its
      hold_at_permille. With --open, each named ticket against every open
      PR too, a PR's footprint its diff (`gh pr list`; a warning when gh
      fails). Text prints the tickets' matrix (* apart), then each pair's
      reasons (ticket 3568). An apart whose kind of reason measured a
      precision of at least 500 permille in tools/conflict-precision.ron
      (an exclusive resource's own support at least 4) is marked trusted
      (ticket 3571).
  cargo xtask conflict-report [--since YYYY-MM-DD] [--json] [--clone <dir>]
                              [--write-fixture] [--write-precision]
                              [--write-weights]
      Replay the merged ticket PRs' concurrent pairs from their own heads
      in a bare clone (kept in <dir> with --clone), and report the pairs
      that conflicted, P(conflict | both touch it) per file, each word's
      lift when both tickets said it before the work (ticket 3599), the
      renumber commits, and the registry rule's and 3568's backtest on the
      earlier and later half, with each kind of reason's precision (ticket
      3571). The weights learned on the earlier half score the later half.
      --since counts the pairs whose later PR merged from that day, and
      can't be given with the --write flags.
      --write-fixture writes crates/xtask/tests/fixtures/conflict-pairs.ron,
      --write-precision tools/conflict-precision.ron, --write-weights
      tools/conflict-weights.ron (read by tickets conflicts). The last two
      go together: the precisions are measured with those weights.
  cargo xtask tickets doubt [<NNNN>...] [--json]
      Doubt the open tickets' blocked_by, warnings only (ticket 3570): a
      ticket naming a `name` another one's steps create (after new, add,
      adds, write or writes, and in no tracked .rs file) with no path to it
      through blocked_by and no *Either order with* clause; two tickets
      creating one name; a blocker none of whose created names, predicted
      paths or resources the blocked ticket names or touches; a word
      tools/vocabulary.ron lists as a second word for one of the book's
      glossary. With ids, only the doubts naming one of them.
  cargo xtask tickets peers [--me <session>] [--json] [--all-repositories]
      Read the harness's sessions as a JSON array on stdin (sessionId or
      id, name, cwd, branch, title, state, prNumber) and print those a session's
      [shuyi-intent] reaches, each with why, then those left out, each
      with why: another repository (cwd in no worktree of this one, nor of
      one listed in this clone's git config shuyi.peers.repository, off
      by default),
      no ticket (branch t<NNNN>-, its PR's title and its own title name
      none of its repository), done (in tickets/done/ on origin/main, or
      its PRs, its branch's and prNumber's, merged or closed; one paged
      `gh api` call), itself
      (--me). One with no cwd, or whose PRs `gh` failed to read, is
      unknown and not told. --all-repositories tells another repository's
      sessions for this run (ticket 3754).
  cargo xtask check-links
      Check that every relative link in the Markdown files resolves, and
      every docs/ path a Rust comment under crates/ or examples/ names; not
      the links of the ADR index's table, which the bot writes from the files.
  cargo xtask check-docs
      Check that the docs map (docs/README.md) links every Markdown file, and
      that no two ADR files share a number, and the ADRs' forward and
      Governs lines (`adrs`), and that a branch other than main leaves the
      ADR index's table and the changed-by blocks as its base has them
      (`adrs --untouched`; tickets 3565, 3516), and the roadmap's list and
      marks too (`roadmap --untouched`; ticket 3906).
  cargo xtask adrs [--write | --check | --untouched <base-ref>]
      Check the ADRs' forward lines (Extends, Amends, Narrows, Supersedes)
      and Governs lines, and with no flag, that a branch other than main
      leaves the generated text as its base has it. --write writes each
      ADR's changed-by block and the table of docs/adr/README.md from the
      files (the adr-index bot on main), --check fails when they differ from
      it, --untouched fails when they differ from <base-ref>'s (a PR edited
      them). `adr-index` is the same command. ADR-0182, ADR-0205.
  cargo xtask adrs-for <path>...
      List each ADR whose Governs line covers each path, or names a path
      under it (a folder), oldest first, with the ADRs that change it, or
      say no ADR governs the path (ticket 3516).
  cargo xtask check-install
      Check that the book's quick start, llms.txt's header, the README and
      the shuyi-new-game skill give the same install lines, which the
      install scripts' headers name, and binaries.yml's triggers and
      permissions (ticket 3562).
  cargo xtask cli-notices --target <triple> --out <dir>
      Write NOTICES.txt for the release build of `shuyi` for <triple> into
      <dir>: the crates compiled in, as `export` writes a game's
      (binaries.yml, ticket 3562).
  cargo xtask check-paths
      Check that no tracked path is over 150 characters: Cargo's git checkout
      on Windows adds about 80, and libgit2 stops at 260 (ticket 2071).
  cargo xtask check-doc-examples
      Check that each item of tools/doc-entry-points.ron, a type, function
      or module a game starts from, has a Rust code fence in its own doc
      comment (ticket 2842).
  cargo xtask check-merges [--base <rev>] [--head <rev>]
      Check that no merge commit in <base>..<head> (origin/main..HEAD) changes
      more than resolving its two parents needs (`git show --remerge-diff`):
      a file git merged without a conflict, or a line outside a conflict,
      fails, named (ticket 2065).
  cargo xtask mend-merges
      Split each merge check-merges refuses, among the branch's commits no
      remote has, into the merge alone and a commit of its own changes, with
      the same files at the end, so a plain push follows (ticket 3532). The
      post-commit hook runs it after every merge.
  cargo xtask check-book
      Check the marks saying who a passage of Learn is for (ADR-0090 §5): an
      audience of the four, a topic, closed, not nested, on lines of their
      own, and no callout left in the old form (`> **Rust:**`); and that each
      term the book bolds has a row in its glossary (ticket 2852).
  cargo xtask next-id ticket <block> [--count <n>] [--dry-run]
  cargo xtask next-id adr [--count <n>] [--dry-run]
      Print the next ticket id in <block> (its two digits, tickets/README.md)
      or the next ADR number that neither origin/main, this checkout, an
      open PR (`gh pr list`) nor a reservation has taken, and reserve it for
      this branch's PR: the ref refs/shuyi/ids/<kind>/<n> on origin, created
      only if no other run has it (ticket 3564). --count <n> (1 to 9) takes
      that many numbers, one per line; --dry-run reserves nothing. A push refused
      for another reason than a lost race prints the number with `not
      reserved: <reason>`. Without `gh`, warns that it read the rest only.
  cargo xtask next-id reserve (ticket | adr) <n> [--for <owner>/<repo>:<branch>]
      Reserve <n> for this branch's PR, or for the PR whose head --for
      names (a fork's), or fail naming who holds it: origin/main, another
      open PR, or another PR's ref. The ticket lint fails a PR that adds a
      ticket or an ADR whose number is neither on its base nor reserved
      for it.
  cargo xtask check-no-std
      Check that shuyi-core, shuyi-ui and shuyi-platform use no `std::` path
      outside `cfg(feature = \"std\")` (ADR-0008 §5).
  cargo xtask check-layers
      Check the crates' layers against tools/layers.ron (ADR-0032): which
      engine crate depends on which, the outside crates of the pure ones,
      no device crate below them and the float ban in the simulations.
  cargo xtask check-imports
      Check that the template, the examples, the book's snippets and the
      skills' worked examples name an engine item only through a prelude, or
      through a deeper path tools/imports.ron allows with why (ADR-0161).
  cargo xtask lint-copy
      Check that a crate copying the workspace's lints instead of inheriting
      them holds every [workspace.lints] entry at its level, apart from the
      entries the check's allowlist names (ticket 3261).
  cargo xtask check-siblings
      Check that nothing the engine ships names or needs Shuyi Crew or
      Shuyi Studio (ADR-0214): no crate but xtask and no template names
      them, a pack skill names them only in a step that opens \"If Shuyi
      Crew is installed,\", and no Cargo.toml names their packages while the
      pin is a revision. The engine's own hooks, workflows, gates and
      .claude/skills/ may run them, and are not read.
  cargo xtask crew [--check]
      Install the Shuyi Crew that shuyi-crew.rev pins into
      target/shuyi-crew/<rev>/ (cargo install --locked --git … --rev), once
      per revision, and print the program's path, alone, on stdout (ticket
      3772). --check installs nothing, and fails unless the install at the
      pin is there and cargo's record says it is the pin's.
  cargo xtask crew-pin --check
      Check docs/crew-pins.md, the ledger of the pin's moves: the last
      section moves the pin to shuyi-crew.rev's commit, each move starts
      where the one before ended, and each of a section's N Shuyi Crew PRs
      has a row with a decision (`fixed: …`, `adopt → NNNN` naming a
      ticket, `nothing for the engine: …`).
  cargo xtask check-targets
      Check that no two workspace packages build a binary, or an example, of
      the same name: their outputs are one file (ticket 2056).
  cargo xtask check-publish [--order | --index]
      Check that the engine crates are the publish list (ticket 3510,
      ADR-0152): each takes the workspace's version and `publish`, every
      other member says `publish = false` itself, an engine crate's normal
      and build dependencies on engine crates come from
      [workspace.dependencies] pinned to `=` the workspace's version, its
      dev-dependencies on them are path-only, none depends on an unpublished
      member, and they make no cycle. --order prints the engine crates in
      the order they publish, one per line. --index also asks crates.io's
      sparse index for each name (needs the network and `curl`), and fails
      a name that isn't held.
  cargo xtask check-modules
      Check the modules against docs/modules.md and docs/modules.ron (ADR-0009):
      no default crate depends on one, each has a README, its metadata and a
      row, answers the concerns list, alternatives name each other, and each
      feature of the shuyi crate names a row. And the guides, docs/guides/
      (ticket 2004): each answer of perspective, kind and world-drawing (but
      flat) has one, each answer they name is in docs/modules.ron, their
      links and tickets exist, a planned one names an open ticket, and the
      README lists each.
  cargo xtask check-pins
      Check that every workflow's actions are pinned by commit SHA, one SHA per
      action, every template's workflows in .github/dependabot.yml, and the
      templates' requirements equal to the root's (ADR-0037).
  cargo xtask check-workflows
      Check that every cache of CI's workflows is saved from the default
      branch only: each Swatinem/rust-cache step's save-if, no actions/cache
      step, each actions/cache/save step's if, and a key that names each
      matrix value its workspaces name (ADR-0207); and that a job needing a
      job whose if calls always(), cancelled() or failure() calls one too,
      so it isn't skipped silently.
  cargo xtask check-toolchain
      Check that the pinned Rust is the same everywhere (the bump-rust skill):
      the root's exact channel, the templates' channels, every workspace's
      rust-version, the members' inherited one and Dependabot's folders.
  cargo xtask check-devcontainers
      Check that the book's dev container (.devcontainer/book/) builds every
      step of site/tutorial/, no more, in order, and keeps the root's image,
      setup and remoteEnv (ticket 2837).
  cargo xtask book-pad [--out <dir>] [--no-build]
      Serve the book from its Codespace (ticket 2840): build the site as CI
      does into <dir> (~/book-site), at the Codespace's forwarded port 4000
      (http://127.0.0.1:4000/ outside one), and serve it on 127.0.0.1:4000,
      each step's play/ from its own dist/web/. A step whose crates/ or
      Cargo.toml changes is built again (`cargo shuyi web`), and its page
      follows it (GET /pad/build/<step>). With --no-build, serve the site
      already in <dir>. A port already taken: says the book is served.
  cargo xtask api[--base <rev>] [--pr-branch <branch>] [--pr-title <title>] [--summary <file>] [--verdict <file>]
      Show the public API change of the engine's crates, against <rev> (by
      default `git merge-base HEAD main`): the listing diff (cargo-public-api)
      and the breaks (cargo-semver-checks), appending the Markdown to <file>.
      With --pr-branch, a break needs a `Breaking:` line in the PR's
      ticket (ADR-0038), read from --pr-title first, and a change that
      changes no file under site/content/learn/ or site/snippets/ a `Book:`
      line saying why the book needs none (ticket 2815). A change to the
      contract's schemas that breaks a client raises its VERSION
      (crates/cli/src/contract.rs) by exactly one over <rev>'s, any other
      leaves it, and each break is a finding of shuyi-cli (ticket 2052,
      ADR-0150). With --verdict, write `none`, `added` or `breaking`
      to <file>, for the PR's `api:` label.
  cargo xtask contract [--base <rev>]
      List what in the contract's schemas breaks a client against <rev>'s
      (origin/main), and check that contract::VERSION rose by one for a
      break and stayed for anything else (ADR-0150): the api job's rule,
      without its tools.
  cargo xtask docs-rs [<crate>...]
      Document each crate of API_CRATES (or those named) as docs.rs will
      (ticket 2872): in a copy of the workspace without the root's
      [patch.crates-io], each crate the root of its own build, offline, on
      the api check's nightly, with its [package.metadata.docs.rs] features,
      `--cfg docsrs` and `-D warnings`; and check that shuyi-platform's
      `Harness` carries the `harness` feature's label. CI's `checks` job.
  cargo xtask docs-rs --features-flag
      Print one `--features` value for the workspace, every crate's docs.rs
      list (`shuyi-core/std,...`), which pages.yml builds /api/ with.
  cargo xtask api-text (--out <dir> [--plain <dir>] | --plain <dir> | --check)
      Write <dir>/<crate>.txt for each crate of site/data/api.toml: its
      public items, a line each (cargo-public-api's), with the first doc
      sentence, the doc aliases and the deprecation from rustdoc's JSON, on
      the api check's nightly (ticket 3413). --plain writes the listing's
      lines alone to <dir>/<package>.txt, for `changes` (ticket 3455). --check writes nothing, and
      fails on a path of site/data/engine-terms.toml that names no public
      item, an alias of it an item lacks, a doc(alias) it lacks, or a
      \"none yet\" row whose ticket is done.
  cargo xtask skill-examples [<skill>...] [--shard <i>/<n>]
      Run the worked example of each skill of the skill pack (skills/, ADR-0043)
      on a fresh `shuyi new` game in target/skill-examples/, or of the skills
      named, or of every <n>th from the <i>th: a verdict per step. The games
      build in target/skill-examples-build with no incremental cache, `shuyi
      new` in this repository's target folder, unless CARGO_TARGET_DIR is set.
  cargo xtask eval-grade <task.ron> <project> [--base <dir>] [--out <file>]
      Grade the game in <project> against an eval task (evals/tasks/, ticket
      2524): each check through the tool contract or cargo, run in its folder,
      and with --base (a fresh `shuyi new` of the task's template and name)
      its lines over it, by `git diff --no-index`. Writes <file> (by default
      eval-result.json). Exits 0 when every check passed, 1 when one failed,
      2 when it couldn't grade.
  cargo xtask eval-reference (<id> | --all [--shard <i>/<n>]) [--out <dir>]
      [--template-only | --with-template [--template-out <dir>]]
      Grade a task's reference solution, or with --all every task's that has
      one (and list the ones that wait), with eval-grade, over a base: two
      games `shuyi new` makes in target/eval/, one the reference is laid over
      (a whole project is graded where it is), the other the base. Writes
      <dir>/<id>.json (by default eval-results/). --shard grades the <i>th of
      <n> shares of --all's tasks, dealt round-robin by id (ticket 3924). With
      --template-only, grade the plain template instead, on every check, to
      show the checks can fail. With --with-template, grade each reference,
      then its plain template on Check and the Scene checks alone into
      <template-out>/<id>.json (by default eval-template/), and fail the task
      unless Check passed and there is a Scene and every one failed. The games
      build in target/eval-build with no incremental cache unless
      CARGO_TARGET_DIR is set. Exits as eval-grade, its worst over the tasks.
  cargo xtask compile-messages
      Check that the compiler tells a game what it misses (ticket 2510): each
      fixture in crates/xtask/compile-messages/ misses one impl of an engine
      trait, and its `//~ <text>` lines at the top are text the compiler's
      output for it must hold. Checked as one package in
      target/compile-messages/, with none of the caller's RUSTFLAGS.
  cargo xtask compile-times [--json] [--budget <file>] [--summary <file>] [--out <file>] [--dir <dir>] [--count-only]
      Time a new `grid` game's clean build, its rebuild after a one-line change
      in main.rs and the same for `cargo check`, a fixed reference build, and
      count a new `blank` game's crates, on games made in <dir>
      (target/compile-times); the table names the CPU and its cores. With
      --budget, fail over its numbers (tools/compile-budget.ron); with
      --summary, append the table's Markdown to <file>; with --out, write the
      JSON to <file>. With --count-only, only count the crates
      (and hold the count to the budget): seconds, not minutes.
  cargo xtask template-lines [<folder>...] [--json] [--check] [--summary <file>]
      Count the lines a game's author owns (ticket 2512): code, tests, data and
      setup, in the game the template makes for each short name (`blank`,
      `grid`, composed, none written) and each folder under examples/, or the
      short names or game folders given. With --json, every file's path, kind
      and lines too; with --summary, append the table's Markdown to <file>.
      With --check, fail when the capped template's code is over
      tools/line-budget.ron's cap, or 10 or more under it.
  cargo xtask gates [--base <rev>] [--fast] [--list] [--wip]
      Run the local gates the diff from <rev> (by default origin/main's merge
      base) needs, fast to slow, stopping at the first failure (ticket 2054).
      Which apply comes from .github/workflows/changes.yml's rules; the
      commands are the run-gates skill's. Prints a summary block for the PR's
      body on stdout: HEAD, each gate's result, each gate left to CI and why.
      With --fast, only the quick gates (the pre-push hook's); with --wip, a
      work-in-progress push's: the ticket lint skips only its check that
      the branch's open ticket is done (ticket 3741); with --list,
      say what would run and run nothing. Locally (not with CI set), a full run
      that passes ends with `trim-targets` with its defaults, in one line; a
      --fast run that passes starts it in the background, at most once a day
      (its log in .git/shuyi-trim/). SHUYI_NO_TRIM=1 turns both off.
  cargo xtask trim-targets [--idle-days N] [--dry-run] [--merged] [--stale-hashes] [--log <file>]
      Free the disk of this repository's other worktrees' target/, keeping
      every worktree (ticket 2076): in each one idle (no build in N days, by
      default 3) and not locked (no cargo running), delete the `incremental`
      folder of each profile folder of target/, target/gates/games,
      target/tutorial and target/skill-examples*. With --merged, all of
      target/ of a worktree whose branch has commits of its own merged into
      origin/main or whose PR is merged (`gh`), never a fresh branch's
      (ticket 3458). With --stale-hashes (ticket 2092), also the older
      hashes of a crate in those profile folders (in deps/, or its units'
      folders build/<package>/<hash>/) that no build read in the N days
      before the worktree's last build, keeping the newest-read one;
      skipped, said in the summary, where last-access updates are off. A
      profile folder is read in either of cargo's layouts (ticket 3457).
      With --dry-run, list each with its target's size and delete nothing.
      With --log, write the lines to <file> instead of stdout (the background
      trim after `gates --fast`, ADR-0167).
  cargo xtask pr-size [--base <rev>] [--hook] [--ticket <file>] [--pr-branch <branch>] [--pr-title <title>]
      Count the PR's changed lines (added + removed) from <rev>'s merge base
      (by default origin/main's) to the working tree, untracked files
      included (ticket 2053): code, tests, docs and hand-written data, with
      snapshots, golden tables, schemas, lock files and generated files left
      out and totalled apart, as the tickets are. Past 1,000 lines it warns;
      past 1,500 the PR's done ticket needs a `Size:` line with the measured
      number and why it wasn't split. With --ticket <file>, or --pr-branch
      (and --pr-title, CI), a missing or wrong `Size:` line fails; otherwise
      it warns. --hook answers a Claude Code PreToolUse hook (its JSON on
      stdin) with a warning before git commit, git push or gh pr create, or
      nothing.
  cargo xtask pr-title (<title> [--branch <branch>] | --note [--branch <branch>] | --hook)
      Check a PR's title against its head branch (by default the current
      one) as CI's tickets job will (ticket 3918): exit 1 with the reason
      when they don't make a PR CI accepts. --note prints, when the branch
      names no ticket, the titles its PR may take, and never fails (the
      pre-push hook's note). --hook answers a Claude Code PreToolUse hook
      (its JSON on stdin): it refuses a gh pr create or gh pr edit whose
      --title it can read and CI would fail, and is silent otherwise.
  cargo xtask docs-rules [--base <rev>] [--head <rev>] [--pr-branch <branch>] [--pr-title <title>]
      Check the docs map's rows as rules (tools/docs-rules.ron, ticket 3534):
      each rule whose trigger paths changed from <rev>'s merge base (by
      default origin/main's) to <head> (by default the working tree,
      untracked files included), and none of whose homes did, needs a line
      starting with its mark (`Skills: none, <why>`) in the `## Completion
      notes` of the PR's done ticket. With --pr-branch (and --pr-title, CI)
      a missing line fails; otherwise it warns, and the ticket may still be
      in tickets/open/. A ticket-only, bot, Sonar or game PR is reported,
      not failed. A glob of the rules that matches no tracked file fails.
  cargo xtask ticket-commands --write
      Write tools/ticket-commands/<command>.v<N>.schema.json, the JSON
      Schema of each ticket command's --json answer (ready, footprint,
      conflicts, doubt) at its current version, from its report type
      (ticket 3770). An older version's file stays.
  cargo xtask ticket-commands --check [--base <rev>] [--pr-branch <branch>] [--pr-title <title>]
      Fail a schema file that isn't what its type generates, then compare
      each command's highest schema with the highest at <rev>'s merge base
      (by default origin/main's), as a reader that validates against it: a
      break must raise the version by one in a new file, the old file
      staying, and the PR's done ticket's notes need a line `Ticket
      commands: <command> v<N>: <what a reader changes>`; a version raised
      with no break fails. With --pr-branch (CI) a missing line fails;
      otherwise it warns (docs/ticket-commands.md).
  cargo xtask game-green <commit> [--repo <owner>/<name>]
      Whether <commit> (a commit, a tag or a branch, resolved first) may be
      released (ticket 3551): pass only when both are green on it. The game's
      report: the newest `visions-of-shuyi` commit status, which Visions of
      Shuyi sets when its CI passes at a pin on this commit (game#1426), is
      `success`. Our CI: the newest push run of ci.yml on it concluded
      `success`; a cancelled, skipped or failed run fails with its
      `gh run rerun` command. Reads <owner>/<name> (by default
      ibasho-corp/shuyi-engine) with `gh api`, GET only: `gh` must be signed
      in (`gh auth login`, or GH_TOKEN), and needs no extra scope.
  cargo xtask ci-jobs --check
  cargo xtask ci-jobs --measure [--runs N] [--branch B]
      The CI jobs' ledger, tools/ci-jobs.ron (ticket 3593, ADR-0188): each job
      of ci.yml and the seconds it holds a runner. --check fails a job with no
      row, a row with no job, and a job under 90 seconds whose row gives no
      reason to stand alone (it is a step of `lint` or `checks` instead).
      --measure reads the last N (20) completed CI runs on pull requests (of
      branch B) through `gh`, and writes each job's median back.
  cargo xtask flaky rerun --failures <file> --attempt <n> --decision <file>
  cargo xtask flaky report --failures <file> --attempt <n>
  cargo xtask flaky calibration --job <name> --jobs <file> --dir <dir> --revision <sha> --summary <file>
      The flaky gates' ledger, tools/flaky.ron (ticket 2064). `rerun` judges a
      failed CI attempt's jobs (scripts/flaky-failures.sh's JSON) and writes
      `none`, `failed` or a job's id to <file>: a first attempt whose every
      failure is a listed cell is re-run once. `report` warns what attempt <n>
      failed on, for its re-run. `calibration` writes a calibration run's table
      (.github/workflows/calibrate.yml) to <file>.
  cargo xtask changelog [--site <content dir>] [--format keep-a-changelog] [--base <rev>]
      Write the changelog from tickets/done/ and the first-parent history
      (ticket 2804): Markdown on stdout; with --site, Zola pages (changelog.md
      and a post for each release, in news/generated/) in <content dir>; with
      --format keep-a-changelog, the shape of CHANGELOG.md. Needs the tags and
      the whole history (a full clone). Fails a migration block, in a ticket
      added to tickets/done/ since <rev> (default: where HEAD left
      origin/main, else main), whose `since` is not the workspace version
      (ticket 2058).
  cargo xtask changes --previous <dir> --listings <dir> --out <dir> --base-url <url> --commit <sha>
      Write the change feed into <dir> of --out (ticket 3455): changes.json,
      listing.json and index.md. The new entry covers the
      first-parent commits after the last build's (--previous's listing.json)
      up to <sha>: the API's lines changed since its listings (--listings,
      from `api-text --plain`), and the Breaking: and Behaviour: lines and
      migration blocks of the commits' tickets; then the previous
      changes.json's entries, as they were. With no listing.json, the entry
      starts the feed. Needs the whole history (a full clone).
  cargo xtask llms --public <dir> --base-url <url> --commit <sha>
      After `zola build` into <dir> at <url>, write the docs for agents there
      (ticket 2808): a Markdown twin of each Learn page (its URL + index.md),
      llms.txt, llms-full.txt and the contract's schemas, and check them: each
      twin's page built, no shortcode left, every llms.txt link resolving, and
      llms-full.txt under its budget.
  cargo xtask llms --full-only --out <dir> --base-url <url> --commit <sha>
      Write llms-full.txt alone into <dir>, for a release to attach.
  cargo xtask site-data --site <dir>
      Write <dir>/data/tickets.toml (ticket 2815): the status of each feature
      card of <dir>/data/features.toml that names `tickets`, Ready when all
      are in tickets/done/, In progress when some are, Planned when none is,
      and its link text when it has none. Fails on a card with both `tickets`
      and `status`, or naming a ticket in neither tickets/open/ nor done/.
      Then copy docs/guides/ into <dir>/content/learn/book/guides/ (ticket
      2004), the README as its _index.md, with front matter and the links
      made the site's.
  cargo xtask tutorial-tries [--check] [<name>...]
      Render the tutorial's and the book's pictures from
      site/tutorial/tries.toml (tickets 2818, 2819), or those named: each game
      as it is and, for a try with edits, a copy of it with them made, built
      and run. Writes them to
      site/static/tutorial-tries/; with --check, compares with those kept and
      fails on a stale one. Fails on an edit that isn't exactly once in its
      file and, for the whole list, on an orphan or a try no page shows.
  cargo xtask exercises [--copy] [<step>...]
      Copy each step of site/tutorial/, or those named, to target/exercises/,
      with site/exercises/'s checks of its page's exercises compiled into its
      binary (ticket 2828, ADR-0117), and check them: each page's exercises
      against its step's checks, and in each copy fmt, Clippy and the checks'
      tests. With --copy, only make the copies, for the steps' web builds.
  cargo xtask tutorial-steps (--write | --check | --record <NN> | --locks)
      The book's project's steps from their source (ticket 2858, ADR-0168):
      site/tutorial/01-new/, then site/tutorial-steps/patches/<step>.patch
      applied in turn, each step's Cargo.lock from site/tutorial-steps/locks/.
      --write makes the folders 02 to 10; --check fails on a folder that
      differs, naming its first file; --record NN writes the patches of step
      NN and the step after it from the folders as edited; --locks keeps the
      steps' locks after a refresh.
  cargo xtask update-locks -p <spec> [--precise <version>] [--allow-others]
      Move one crate in every kept lock (ticket 3921): `cargo update -p
      <spec>` in each tracked Cargo.lock with a Cargo.toml beside it that
      holds <spec> (a name, or name@version where a lock holds two; a lock
      holding the name at other versions only is skipped and listed), then
      tutorial-steps --locks and --check. Fails, naming the lock, when any
      other package is added, removed or moved, unless --allow-others. On
      a failure every tracked lock is written back as it was.
  cargo xtask golden --bless
      Write the golden tables (shuyi_assets::golden, ticket 2116): run every
      test with `golden` in its name with SHUYI_BLESS=1, write each table a
      failed test printed (never outside the repository), show `git diff
      --stat` over them, and run the tests again: they must pass. A changed
      or removed row needs a `Breaking:` line in the ticket.
  cargo xtask seed-target --into <worktree>
      Run in a warm worktree (usually the main one): start <worktree>'s
      target/ from this one's target/debug (ticket 2078). Third-party output
      is hard-linked, what cargo rewrites is copied, what <worktree> already
      built is kept, and the workspace's crates are left to build fresh with
      their own paths. Only the cargo layout this one was last built in is
      seeded (ticket 3461). Refuses while a build runs in either, and across
      volumes.
  cargo xtask tools-reuse <game>
      In a game whose `cargo test --workspace --locked` has run: its tool
      program, built as the `cargo shuyi` alias and as shuyi.ron's `game`
      build it, compiles no unit the test build lacks or would compile
      again (ticket 3943). CI's templates job runs it on each new game.
  cargo xtask sound-parity corpus --out <dir> [--oracle]
      Write the sound gates' test signals into <dir>/corpus, each checked
      against tools/sound-parity/corpus.ron; with --oracle, what `oggdec` makes
      of each Ogg file into <dir>/oracle, checked too (ticket 2573).
  cargo xtask sound-parity gate --dir <dir> --revision <sha>
      Hold what tools/sound-parity/capture.py recorded under <dir> to the
      scenarios and budget, write <dir>/matrix.json, and fail unless every
      mandatory cell passed.
  cargo xtask sound-parity port-ready <platform> --matrix <file>
      Fail unless <platform> has passed capture evidence: what a port's new
      output work needs first.
  cargo xtask sound-parity give-up [--apply]
      Check that tools/sound-parity/footprint.ron covers all the sound
      replacement added; with --apply, take it all out. Only on Nick's word:
      the give-up-sound-replacement skill says what else that session does.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = repo_root();
    match args.first().map(String::as_str) {
        Some("ticket-lint") => ticket_lint(&root, &args[1..]),
        Some("roadmap") => roadmap(&root, &args[1..]),
        Some("tickets") => tickets_command(&root, &args[1..]),
        Some("check-links") if args.len() == 1 => report("check-links", &links::run(&root), &[]),
        Some("check-docs") if args.len() == 1 => check_docs(&root),
        Some("adrs" | "adr-index") => adrs_command(&root, &args[1..]),
        Some("adrs-for") => adrs_for(&root, &args[1..]),
        Some("check-paths") if args.len() == 1 => report("check-paths", &paths::run(&root), &[]),
        Some("check-install") if args.len() == 1 => {
            report("check-install", &install_lines::run(&root), &[])
        }
        Some("cli-notices") => cli_notices(&root, &args[1..]),
        Some("check-doc-examples") if args.len() == 1 => {
            report("check-doc-examples", &doc_examples::run(&root), &[])
        }
        Some("check-merges") => check_merges(&root, &args[1..]),
        Some("mend-merges") => mend_merges(&root),
        Some("check-book") if args.len() == 1 => report("check-book", &book::run(&root), &[]),
        Some("next-id") => next_id(&root, &args[1..]),
        Some("check-no-std") if args.len() == 1 => report("check-no-std", &no_std::run(&root), &[]),
        Some("check-layers") if args.len() == 1 => report("check-layers", &layers::run(&root), &[]),
        Some("check-imports") if args.len() == 1 => {
            report("check-imports", &imports::run(&root), &[])
        }
        Some("lint-copy") if args.len() == 1 => report("lint-copy", &lint_copy::run(&root), &[]),
        Some(c @ "check-siblings") if args.len() == 1 => report(c, &siblings::run(&root), &[]),
        Some(c @ ("crew" | "crew-pin")) => crew(&root, c, &args[1..]),
        Some(c @ "check-targets") if args.len() == 1 => report(c, &targets::run(&root), &[]),
        Some("check-publish") => check_publish(&root, &args[1..]),
        Some("check-modules") if args.len() == 1 => {
            // The modules, then the guides against the same concerns
            // (ticket 2004).
            let mut errors = modules::run(&root);
            errors.extend(guides::run_repo(&root));
            report("check-modules", &errors, &[])
        }
        Some("check-pins") if args.len() == 1 => report("check-pins", &pins::run(&root), &[]),
        Some("check-workflows") if args.len() == 1 => {
            report("check-workflows", &workflows::run(&root), &[])
        }
        Some("check-toolchain") if args.len() == 1 => {
            report("check-toolchain", &toolchain::run(&root), &[])
        }
        Some("check-devcontainers") if args.len() == 1 => {
            let mut errors = devcontainers::run(&root);
            errors.extend(devcontainers::run_features(&root));
            report("check-devcontainers", &errors, &[])
        }
        Some("book-pad") => book_pad(&root, &args[1..]),
        Some("api") => api(&root, &args[1..]),
        Some("api-text") => api_text(&root, &args[1..]),
        Some("docs-rs") => docs_rs(&root, &args[1..]),
        Some("contract") => contract_check(&root, &args[1..]),
        Some("skill-examples") => skill_examples(&root, &args[1..]),
        Some("eval-grade") => ExitCode::from(eval::grade::command(
            &root,
            &args[1..],
            &script::System::default(),
        )),
        Some("eval-reference") => {
            let env_target = std::env::var_os("CARGO_TARGET_DIR").is_some();
            let (maker, runner) = skills::runners(&root, eval::reference::BUILD, env_target);
            ExitCode::from(eval::reference::command(&root, &args[1..], &maker, &runner))
        }
        Some("compile-messages") if args.len() == 1 => {
            report("compile-messages", &compile_messages::run(&root), &[])
        }
        Some("compile-times") => compile_times(&root, &args[1..]),
        Some("template-lines") => template_lines(&root, &args[1..]),
        Some("gates") => gates(&root, &args[1..]),
        Some("pr-size") => pr_size(&root, &args[1..]),
        Some("conflict-report") => conflict_report(&root, &args[1..]),
        Some("pr-title") => pr_title(&args[1..]),
        Some("docs-rules") => docs_rules(&root, &args[1..]),
        Some("ticket-commands") => ticket_commands_command(&root, &args[1..]),
        Some("trim-targets") => trim_targets(&root, &args[1..]),
        Some("game-green") => game_green(&args[1..]),
        Some("ci-jobs") => ci_jobs_command(&root, &args[1..]),
        Some("flaky") => {
            let (errors, warnings) = flaky::run(&root, &args[1..]);
            report("flaky", &errors, &warnings)
        }
        Some("changelog") => changelog(&root, &args[1..]),
        Some("changes") => changes(&root, &args[1..]),
        Some("llms") => llms(&root, &args[1..]),
        Some("site-data") => site_data(&root, &args[1..]),
        Some("tutorial-tries") => tutorial_tries(&root, &args[1..]),
        Some("exercises") => exercises(&root, &args[1..]),
        Some("tutorial-steps") => tutorial_steps(&root, &args[1..]),
        Some("update-locks") => update_locks(&root, &args[1..]),
        Some("golden") if args[1..] == ["--bless"] => bless(&root),
        Some("sound-parity") => report("sound-parity", &sound_parity::run(&root, &args[1..]), &[]),
        Some("seed-target") => seed_target(&root, &args[1..]),
        Some("tools-reuse") => tools_reuse_command(&args[1..]),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// `ci-jobs (--check | --measure …)`: the CI jobs' list and their times.
fn ci_jobs_command(root: &Path, args: &[String]) -> ExitCode {
    report(
        "ci-jobs",
        &ci_jobs::run(root, args).err().unwrap_or_default(),
        &[],
    )
}

/// `check-docs`: the docs map, the crates' docs, the ADRs' numbers, and the
/// bot's blocks held to the PR's base (tickets 3565, 3906).
fn check_docs(root: &Path) -> ExitCode {
    let mut errors = docs::run(root);
    errors.extend(docs::crate_docs(root));
    errors.extend(ids::duplicate_adrs(root));
    errors.extend(adrs::lint_repo(root));
    let (guard_errors, warnings) = adr_index::guard_with(root, |base| {
        let mut errors = adr_index::run(root, &adr_index::Mode::Untouched(base.into()));
        errors.extend(tickets::roadmap_guard::untouched(root, base));
        errors
    });
    errors.extend(guard_errors);
    report("check-docs", &errors, &warnings)
}

/// `roadmap [--check | --untouched <base-ref>]`: the list *Left before the
/// release* and the `(done)` marks in `docs/ROADMAP.md` (tickets 2099, 3514),
/// written by the adr-index bot on `main` (ticket 3906).
fn roadmap(root: &Path, args: &[String]) -> ExitCode {
    let errors: Vec<String> = match args {
        [] => tickets::release::run(root).err().into_iter().collect(),
        [flag] if flag == "--check" => tickets::release::check(root).unwrap_or_else(|e| vec![e]),
        [flag, base] if flag == "--untouched" => tickets::roadmap_guard::untouched(root, base),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    report("roadmap", &errors, &[])
}

/// `adrs [--write | --check | --untouched <base-ref>]`, alias `adr-index`
/// (tickets 3565, 3516): the lint, then the mode; with no flag, the guard
/// `check-docs` runs.
fn adrs_command(root: &Path, args: &[String]) -> ExitCode {
    if args.is_empty() {
        let mut errors = adrs::lint_repo(root);
        let (guard_errors, warnings) = adr_index::guard_with(root, |base| {
            adr_index::run(root, &adr_index::Mode::Untouched(base.into()))
        });
        errors.extend(guard_errors);
        return report("adrs", &errors, &warnings);
    }
    let Some(mode) = adr_index::Mode::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let mut errors = adr_index::run(root, &mode);
    if mode != adr_index::Mode::Write {
        errors.extend(adrs::lint_repo(root));
    }
    report("adrs", &errors, &[])
}

/// `adrs-for <path>...` (ticket 3516).
fn adrs_for(root: &Path, args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    match adrs::adrs_for_repo(root, args) {
        Ok(text) => {
            let _ = write!(std::io::stdout().lock(), "{text}");
            ExitCode::SUCCESS
        }
        Err(errors) => report("adrs-for", &errors, &[]),
    }
}

/// `check-publish [--order | --index]` (ticket 3510).
fn check_publish(root: &Path, args: &[String]) -> ExitCode {
    let flag = match args {
        [] => None,
        [flag] if flag == "--order" || flag == "--index" => Some(flag.as_str()),
        _ => {
            return report(
                "check-publish",
                &["usage: cargo xtask check-publish [--order | --index]".to_owned()],
                &[],
            );
        }
    };
    let workspace = match publish::read(root) {
        Ok(workspace) => workspace,
        Err(error) => return report("check-publish", &[error], &[]),
    };
    let mut errors = publish::check(&workspace);
    if !errors.is_empty() {
        return report("check-publish", &errors, &[]);
    }
    let order = publish::order(&workspace).unwrap_or_default();
    match flag {
        Some("--order") => {
            let mut stdout = std::io::stdout().lock();
            for name in &order {
                let _ = writeln!(stdout, "{name}");
            }
            ExitCode::SUCCESS
        }
        Some(_) => {
            errors.extend(publish::missing_from_index(&order, publish::on_index));
            report("check-publish", &errors, &[])
        }
        None => report("check-publish", &errors, &[]),
    }
}

/// The repository's root: `crates/xtask/../..`.
fn repo_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(Path::parent)
        .unwrap_or(manifest)
        .to_path_buf()
}

/// `seed-target --into <worktree>`: seeds `<worktree>`'s `target/` from
/// this one's (`shuyi_cli::worktrees::seed`).
fn seed_target(root: &Path, args: &[String]) -> ExitCode {
    use shuyi_cli::worktrees::seed;
    let [flag, into] = args else {
        return report(
            "seed-target",
            &["usage: cargo xtask seed-target --into <worktree>".to_owned()],
            &[],
        );
    };
    if flag != "--into" {
        return report(
            "seed-target",
            &[format!("unknown flag {flag}: use --into <worktree>")],
            &[],
        );
    }
    let packages = match seed::path_packages_of(root) {
        Ok(packages) => packages,
        Err(e) => return report("seed-target", &[e], &[]),
    };
    match seed::seed(root, Path::new(into), &packages) {
        Ok(done) => {
            eprintln!("{done}");
            report("seed-target", &[], &[])
        }
        Err(e) => report("seed-target", &[e.to_string()], &[]),
    }
}

/// `tools-reuse <game>` (`tools_reuse::run`).
fn tools_reuse_command(args: &[String]) -> ExitCode {
    let [game] = args else {
        return report(
            "tools-reuse",
            &["usage: cargo xtask tools-reuse <game>".to_owned()],
            &[],
        );
    };
    report("tools-reuse", &tools_reuse::run(Path::new(game)), &[])
}

fn check_merges(root: &Path, args: &[String]) -> ExitCode {
    let mut base = "origin/main";
    let mut head = "HEAD";
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        match (flag.as_str(), rest.next()) {
            ("--base", Some(value)) => base = value,
            ("--head", Some(value)) => head = value,
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    }
    report("check-merges", &merges::run(root, base, head), &[])
}

fn mend_merges(root: &Path) -> ExitCode {
    match merges::mend(root) {
        Ok(lines) => {
            for line in lines {
                eprintln!("{line}");
            }
            eprintln!("mend-merges: ok");
            ExitCode::SUCCESS
        }
        Err(e) => report("mend-merges", &[e], &[]),
    }
}

fn ticket_lint(root: &Path, args: &[String]) -> ExitCode {
    let mut pr_branch = None;
    let mut pr_head_repo = None;
    let mut pr_title = None;
    let mut base = None;
    let mut game_repo = None;
    let mut crew_repo = None;
    let mut wip = false;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--wip" {
            wip = true;
            continue;
        }
        match (arg.as_str(), rest.next()) {
            ("--pr-branch", Some(value)) => pr_branch = Some(value.as_str()),
            // Empty outside a PR's event: then `origin`'s repository.
            ("--pr-head-repo", Some(value)) => {
                pr_head_repo = Some(value.as_str()).filter(|v| !v.is_empty());
            }
            ("--pr-title", Some(value)) => pr_title = Some(value.as_str()),
            ("--base", Some(value)) => base = Some(value.as_str()),
            ("--game-repo", Some(value)) => game_repo = Some(PathBuf::from(value)),
            ("--crew-repo", Some(value)) => crew_repo = Some(PathBuf::from(value)),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    }
    let sources = tickets::Sources::new(game_repo.as_deref(), crew_repo.as_deref());
    let pr = pr_branch.map(|branch| tickets::Pr {
        branch,
        title: pr_title,
    });
    let mut found = tickets::run(root, pr, base, &sources);
    // A work-in-progress push (the pre-push hook's `SHUYI_WIP_PUSH=1`,
    // ticket 3741) skips only the check that the branch's still open
    // ticket is done; CI never passes `--wip`.
    if wip && let Some(branch) = pr_branch {
        tickets::work_in_progress(root, branch, &mut found);
    }
    // Each new number reserved for the PR (ticket 3564).
    let (errors, warnings) = tickets::reserved::check(root, base, pr_head_repo, pr_branch);
    found.errors.extend(errors);
    found.warnings.extend(warnings);
    report("ticket-lint", &found.errors, &found.warnings)
}

/// `tickets footprint <NNNN> [--json]` (ticket 3567), `tickets conflicts
/// <NNNN> <MMMM>… [--open] [--json]` (ticket 3568), `tickets doubt
/// [<NNNN>…] [--json]` (ticket 3570) and `tickets peers` (ticket 3754).
fn tickets_command(root: &Path, args: &[String]) -> ExitCode {
    let usage = || {
        eprintln!("{USAGE}");
        ExitCode::FAILURE
    };
    let Some((command, rest)) = args.split_first() else {
        return usage();
    };
    if command == "peers" {
        return tickets_peers(root, rest);
    }
    if command == "ready" {
        return tickets_ready(root, rest).unwrap_or_else(usage);
    }
    let json = rest.iter().any(|a| a == "--json");
    let open = rest.iter().any(|a| a == "--open");
    let ids: Vec<String> = rest
        .iter()
        .filter(|a| a.as_str() != "--json" && a.as_str() != "--open")
        .cloned()
        .collect();
    let four_digits = |id: &String| id.len() == 4 && id.bytes().all(|b| b.is_ascii_digit());
    let (name, found) = match command.as_str() {
        "footprint" if !open && ids.len() == 1 => (
            "tickets footprint",
            tickets::footprint::run(root, &ids[0], json),
        ),
        "conflicts" if ids.iter().all(four_digits) && ids.len() >= if open { 1 } else { 2 } => {
            let open_prs = || ids::gh_open_prs(root);
            (
                "tickets conflicts",
                tickets::conflicts::run(root, &ids, open, json, &open_prs),
            )
        }
        "doubt" if !open && ids.iter().all(four_digits) => {
            ("tickets doubt", tickets::doubt::run(root, &ids, json))
        }
        _ => return usage(),
    };
    match found {
        Ok((out, warnings)) => {
            for warning in warnings {
                eprintln!("warning: {warning}");
            }
            match std::io::stdout().write_all(out.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => report(name, &[format!("stdout: {e}")], &[]),
            }
        }
        Err(e) => report(name, &[e], &[]),
    }
}

/// `tickets peers [--me <session>] [--json] [--all-repositories]`, the
/// sessions on stdin (ticket 3754).
fn tickets_peers(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = tickets::peers::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let mut input = String::new();
    if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input) {
        return report("tickets peers", &[format!("stdin: {e}")], &[]);
    }
    match tickets::peers::run(root, &input, &options, &api::System) {
        Ok((out, warnings)) => {
            for warning in warnings {
                eprintln!("warning: {warning}");
            }
            match std::io::stdout().write_all(out.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => report("tickets peers", &[format!("stdout: {e}")], &[]),
            }
        }
        Err(e) => report("tickets peers", &[e], &[]),
    }
}

/// `tickets ready [--all] [--json] [--game-repo <path>] [--crew-repo
/// <path>]` (tickets 3514, 3770, 3771); `None` on arguments it doesn't
/// take.
fn tickets_ready(root: &Path, args: &[String]) -> Option<ExitCode> {
    let mut all = false;
    let mut json = false;
    let mut game_repo = None;
    let mut crew_repo = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--all" => all = true,
            "--json" => json = true,
            "--game-repo" => game_repo = Some(PathBuf::from(rest.next()?)),
            "--crew-repo" => crew_repo = Some(PathBuf::from(rest.next()?)),
            _ => return None,
        }
    }
    let sources = tickets::Sources::new(game_repo.as_deref(), crew_repo.as_deref());
    Some(match tickets::ready::run(root, all, json, &sources) {
        Ok((out, unread)) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) if !unread.is_empty() => {
                eprint!("\n{unread}");
                ExitCode::SUCCESS
            }
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report("tickets ready", &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report("tickets ready", &[e], &[]),
    })
}

fn next_id(root: &Path, args: &[String]) -> ExitCode {
    let Some(request) = ids::Request::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let open_prs = || ids::gh_open_prs(root);
    let repo = ids::Repo {
        root,
        open_prs: &open_prs,
    };
    match request {
        ids::Request::Next {
            kind,
            count,
            dry_run,
        } => {
            let out = ids::run(&repo, &kind, count, dry_run, ids::checkout_owner(root));
            if !ids::print(
                &out,
                &mut std::io::stdout().lock(),
                &mut std::io::stderr().lock(),
            ) {
                return ExitCode::FAILURE;
            }
            if out.errors.is_empty() {
                ExitCode::SUCCESS
            } else {
                report("next-id", &out.errors, &[])
            }
        }
        ids::Request::Reserve {
            kind,
            number,
            owner,
        } => {
            let owner = match owner.map_or_else(|| ids::checkout_owner(root), Ok) {
                Ok(owner) => owner,
                Err(e) => return report("next-id reserve", &[e], &[]),
            };
            match ids::reserve(&repo, kind, number, &owner) {
                Ok((said, warnings)) => {
                    for warning in &warnings {
                        eprintln!("warning: {warning}");
                    }
                    eprintln!("next-id reserve: {said}");
                    ExitCode::SUCCESS
                }
                Err(e) => report("next-id reserve", &[e], &[]),
            }
        }
    }
}

fn contract_check(root: &Path, args: &[String]) -> ExitCode {
    let base = match args {
        [] => "origin/main",
        [flag, value] if flag == "--base" => value,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let checked = contract::check(root, base, &api::System);
    for line in &checked.breaks {
        eprintln!("break: {line}");
    }
    if checked.breaks.is_empty() {
        eprintln!("no break of a client from {base}'s schemas (ADR-0150)");
    }
    report("contract", &Vec::from_iter(checked.error), &[])
}

fn api(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = api::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let outcome = api::run(root, &options, &api::System);
    let mut errors = outcome.errors;
    errors.extend(api::write_summary(
        &outcome.summary,
        options.summary.as_deref(),
        &mut std::io::stdout().lock(),
    ));
    errors.extend(api::write_verdict(
        outcome.label,
        options.verdict.as_deref(),
    ));
    report("api", &errors, &outcome.warnings)
}

/// `docs-rs [<crate>...] | --features-flag` (ticket 2872).
fn docs_rs(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = docs_rs::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    if options.features_flag {
        return match docs_rs::workspace_features(root) {
            Ok(flag) if writeln!(std::io::stdout().lock(), "{flag}").is_ok() => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(error) => report("docs-rs", &[error], &[]),
        };
    }
    report(
        "docs-rs",
        &docs_rs::run(root, &options.crates, &api::System),
        &[],
    )
}

fn api_text(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = api_text::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let errors = api_text::run(root, &options, &api::System)
        .err()
        .unwrap_or_default();
    report("api-text", &errors, &[])
}

fn bless(root: &Path) -> ExitCode {
    let outcome = golden::bless(root, &api::System);
    for line in &outcome.lines {
        eprintln!("{line}");
    }
    report("golden", &outcome.errors, &[])
}

fn skill_examples(root: &Path, args: &[String]) -> ExitCode {
    let options = match skills::Options::parse(args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!(
                "skill-examples: {e}

{USAGE}"
            );
            return ExitCode::FAILURE;
        }
    };
    let env_target = std::env::var_os("CARGO_TARGET_DIR").is_some();
    let (maker, game) = skills::runners(root, skills::BUILD, env_target);
    let outcome = skills::run(root, &skills::games_dir(root), &options, &maker, &game);
    eprint!("{}", outcome.report);
    report("skill-examples", &outcome.errors, &[])
}

fn compile_times(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = compile_times::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    // The budget is read first: a wrong one fails before minutes of builds.
    let budget = match &options.budget {
        Some(file) => match std::fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|text| compile_times::parse_budget(&text))
        {
            Ok(budget) => Some((file.display().to_string(), budget)),
            Err(e) => return report("compile-times", &[format!("{}: {e}", file.display())], &[]),
        },
        None => None,
    };
    let games = compile_times::games_dir(root, options.dir.as_deref());
    let maker = script::System::default();
    let game = compile_times::Game {
        target_dir: games.join("timed").join("target"),
    };
    if options.count_only {
        let count = match compile_times::count(root, &games, &maker, &game) {
            Ok(count) => count,
            Err(e) => return report("compile-times", &[e], &[]),
        };
        // A count that can't be printed is still held to the budget.
        let _ = writeln!(
            std::io::stdout().lock(),
            "a new game depends on {count} crates"
        );
        let verdict = budget
            .as_ref()
            .map_or_else(compile_times::Verdict::default, |(file, budget)| {
                compile_times::check_count(count, budget, file)
            });
        return report("compile-times", &verdict.errors, &verdict.warnings);
    }
    let times = match compile_times::run(root, &games, &maker, &game) {
        Ok(times) => times,
        Err(e) => return report("compile-times", &[e], &[]),
    };
    let table = times.table();
    let shown = if options.json {
        times.json().to_string()
    } else {
        table.clone()
    };
    // An answer that can't be printed is still in the summary.
    let _ = writeln!(std::io::stdout().lock(), "{shown}");
    let mut verdict = compile_times::Verdict::default();
    if let Some(file) = &options.summary {
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut f| f.write_all(format!("{table}\n").as_bytes()));
        if let Err(e) = written {
            verdict.errors.push(format!("{}: {e}", file.display()));
        }
    }
    if let Some(file) = &options.out
        && let Err(e) = std::fs::write(file, times.json().to_string())
    {
        verdict.errors.push(format!("{}: {e}", file.display()));
    }
    if let Some((file, budget)) = &budget {
        let found = compile_times::check(&times, budget, file);
        verdict.errors.extend(found.errors);
        verdict.warnings.extend(found.warnings);
    }
    report("compile-times", &verdict.errors, &verdict.warnings)
}

fn template_lines(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = template_lines::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let mut all = match template_lines::run(root, &options) {
        Ok(all) => all,
        Err(e) => return report("template-lines", &[e], &[]),
    };
    let mut errors = Vec::new();
    if options.check {
        let file = root.join(template_lines::BUDGET);
        let budget = match std::fs::read_to_string(&file)
            .map_err(|e| e.to_string())
            .and_then(|text| template_lines::parse_budget(&text))
        {
            Ok(budget) => budget,
            Err(e) => return report("template-lines", &[format!("{}: {e}", file.display())], &[]),
        };
        let capped = template_lines::Options {
            folders: vec![budget.template.clone()],
            ..template_lines::Options::default()
        };
        match template_lines::run(root, &capped) {
            Ok(counts) => {
                for counts in &counts {
                    errors.extend(template_lines::check(counts, &budget));
                }
                // The capped template is in the table, whatever was given.
                if !all.iter().any(|c| c.folder == budget.template) {
                    all.splice(0..0, counts);
                }
            }
            Err(e) => errors.push(e),
        }
    }
    let shown = if options.json {
        template_lines::json(&all)
    } else {
        template_lines::table(&all)
    };
    // The verdict stands even if the table can't be printed.
    let _ = writeln!(std::io::stdout().lock(), "{}", shown.trim_end());
    if let Some(file) = &options.summary {
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut f| {
                f.write_all(
                    format!(
                        "{}
",
                        template_lines::markdown(&all)
                    )
                    .as_bytes(),
                )
            });
        if let Err(e) = written {
            errors.push(format!("{}: {e}", file.display()));
        }
    }
    report("template-lines", &errors, &[])
}

fn gates(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = gates::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    match gates::run(root, &options) {
        Ok((summary, passed)) => {
            // The summary is the answer: one that can't be printed fails.
            if writeln!(std::io::stdout().lock(), "{summary}").is_err() || !passed {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => report("gates", &[e], &[]),
    }
}

fn trim_targets(root: &Path, args: &[String]) -> ExitCode {
    let Some((log, options)) =
        trim::split_log(args).and_then(|(log, rest)| Some((log, trim::parse(&rest)?)))
    else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let mut out: Box<dyn std::io::Write> = match &log {
        Some(log) => match std::fs::File::create(log) {
            Ok(file) => Box::new(file),
            Err(e) => return report("trim-targets", &[format!("{}: {e}", log.display())], &[]),
        },
        None => Box::new(std::io::stdout().lock()),
    };
    match shuyi_cli::worktrees::trim::run(root, &options, &mut out) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => report("trim-targets", &[e], &[]),
    }
}

/// `crew [--check]` and `crew-pin --check` (ticket 3772).
fn crew(root: &Path, command: &str, args: &[String]) -> ExitCode {
    if command == "crew-pin" {
        if args != ["--check"] {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
        return report(command, &crew::check_ledger(root), &[]);
    }
    let Some(options) = crew::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    match crew::run(root, &options) {
        // The path alone on stdout, for a script to take.
        Ok(program) => match writeln!(std::io::stdout().lock(), "{}", program.display()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report(command, &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report(command, &[e], &[]),
    }
}

fn game_green(args: &[String]) -> ExitCode {
    let Some(options) = game_green::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let outcome = game_green::run(&options, &game_green::gh_api);
    let mut stdout = std::io::stdout().lock();
    for note in &outcome.notes {
        // A line that can't be printed leaves the verdict as it is.
        let _ = writeln!(stdout, "{note}");
    }
    report("game-green", &outcome.errors, &[])
}

fn pr_size(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = pr_size::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    if options.hook {
        let mut stdin = String::new();
        // No input (a person running it by hand) measures this checkout.
        let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut stdin);
        let answer = pr_size::hook_answer(&stdin, root, options.base.as_deref());
        // The hook never gets in the way: it always succeeds.
        let _ = write!(std::io::stdout().lock(), "{answer}");
        return ExitCode::SUCCESS;
    }
    // The checkout it is run in, which may be another worktree or an older
    // revision than the one xtask was built from.
    let here = pr_size::repo_of(Path::new(".")).unwrap_or_else(|_| root.to_path_buf());
    let outcome = pr_size::run(&here, &options);
    // A report that can't be printed leaves the verdict as it is.
    let _ = write!(std::io::stdout().lock(), "{}", outcome.report);
    report("pr-size", &outcome.errors, &outcome.warnings)
}

/// `conflict-report` (ticket 3571).
fn conflict_report(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = conflict_report::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    match conflict_report::run(root, &options) {
        Ok(out) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report("conflict-report", &[format!("stdout: {e}")], &[]),
        },
        Err(e) => report("conflict-report", &[e], &[]),
    }
}

fn pr_title(args: &[String]) -> ExitCode {
    let Some(options) = pr_title::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    if options.hook {
        let mut stdin = String::new();
        let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut stdin);
        let answer = pr_title::hook_answer(&stdin);
        // Silence is the answer a hook can't print: the command runs.
        let _ = write!(std::io::stdout().lock(), "{answer}");
        return ExitCode::SUCCESS;
    }
    let branch = options
        .branch
        .or_else(|| pr_title::current_branch(Path::new(".")))
        .unwrap_or_default();
    let Some(title) = options.title else {
        // `--note`: a note, never a refusal.
        if let Some(note) = pr_title::note(&branch) {
            eprintln!("{note}");
        }
        return ExitCode::SUCCESS;
    };
    let errors: Vec<String> = pr_title::check(&title, &branch).err().into_iter().collect();
    report("pr-title", &errors, &[])
}

fn docs_rules(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = docs_rules::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    // The checkout it is run in, as `pr-size` reads it.
    let here = pr_size::repo_of(Path::new(".")).unwrap_or_else(|_| root.to_path_buf());
    let outcome = docs_rules::run(&here, &options);
    // A report that can't be printed leaves the verdict as it is.
    let _ = write!(std::io::stdout().lock(), "{}", outcome.report);
    report("docs-rules", &outcome.errors, &outcome.warnings)
}

/// `ticket-commands (--write | --check …)` (ticket 3770).
fn ticket_commands_command(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = ticket_commands::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    // The checkout it is run in, as `docs-rules` reads it.
    let here = pr_size::repo_of(Path::new(".")).unwrap_or_else(|_| root.to_path_buf());
    match options {
        ticket_commands::Options::Write => match ticket_commands::write(&here) {
            Ok(written) => {
                for path in &written {
                    eprintln!("ticket-commands: wrote {path}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => report("ticket-commands", &[e], &[]),
        },
        ticket_commands::Options::Check(options) => {
            let outcome = ticket_commands::run_check(&here, &options);
            let _ = write!(std::io::stdout().lock(), "{}", outcome.report);
            report("ticket-commands", &outcome.errors, &outcome.warnings)
        }
    }
}

fn changelog(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = changelog::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let git = changelog::system_git(root);
    match changelog::run(root, &options, &git) {
        Ok(changelog::Output::Stdout(text)) => {
            let _ = write!(std::io::stdout().lock(), "{text}");
            ExitCode::SUCCESS
        }
        Ok(changelog::Output::Pages(pages)) => {
            let written = options
                .site
                .as_deref()
                .map_or(Ok(()), |dir| changelog::write_pages(dir, &pages));
            report(
                "changelog",
                &written.err().into_iter().collect::<Vec<_>>(),
                &[],
            )
        }
        Err(errors) => report("changelog", &errors, &[]),
    }
}

fn changes(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = changes::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let git = changelog::system_git(root);
    let errors: Vec<String> = changes::run(root, &options, &git)
        .and_then(|written| {
            // A note that can't be printed leaves the verdict as it is.
            let _ = writeln!(std::io::stdout().lock(), "{}", written.note);
            changes::write(&options.out, &written)
        })
        .err()
        .into_iter()
        .collect();
    report("changes", &errors, &[])
}

fn llms(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = llms::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let date = llms::git_date(root);
    let env = llms::Env {
        date: &date,
        budget: llms::FULL_BUDGET_BYTES,
        margin: llms::FULL_MARGIN_BYTES,
    };
    let outcome = llms::run(root, &options, &env);
    {
        let mut stdout = std::io::stdout().lock();
        for note in &outcome.notes {
            // A note that can't be printed leaves the check's verdict as it is.
            let _ = writeln!(stdout, "{note}");
        }
    }
    report("llms", &outcome.errors, &outcome.warnings)
}

fn site_data(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = site_data::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    // The feature cards' statuses, then the book's guides (ticket 2004).
    let mut errors = site_data::run(root, &options).err().unwrap_or_default();
    errors.extend(guides::write_site(root, &options.site).err());
    report("site-data", &errors, &[])
}

fn book_pad(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = book_pad::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let errors: Vec<String> = book_pad::run_pad(root, &options)
        .err()
        .into_iter()
        .collect();
    report("book-pad", &errors, &[])
}

fn exercises(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = exercises::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    report("exercises", &exercises::run(root, &options), &[])
}

fn tutorial_steps(root: &Path, args: &[String]) -> ExitCode {
    let Some(mode) = tutorial_steps::Mode::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    report("tutorial-steps", &tutorial_steps::run(root, &mode), &[])
}

/// `update-locks -p <spec> [--precise <version>] [--allow-others]`: one
/// crate moved in every kept lock.
fn update_locks(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = update_locks::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    match update_locks::run(root, &options) {
        Ok(done) => {
            for line in done {
                eprintln!("{line}");
            }
            report("update-locks", &[], &[])
        }
        Err(errors) => report("update-locks", &errors, &[]),
    }
}

/// `cli-notices --target <triple> --out <dir>`: `NOTICES.txt` for the
/// release build of `shuyi` for `triple`, written into `dir`.
fn cli_notices(root: &Path, args: &[String]) -> ExitCode {
    use shuyi_cli::notices;
    let [target_flag, triple, out_flag, out] = args else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    if target_flag != "--target" || out_flag != "--out" {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let build = ["build", "-p", "shuyi-cli", "--target", triple, "--release"].map(str::to_owned);
    let written =
        notices::built_crates(root, "shuyi-cli", triple, &build, None).and_then(|mut works| {
            works.extend(notices::engine_files(notices::Build::Native, &works));
            notices::write(&root.join(out), "shuyi", &works)
        });
    report(
        "cli-notices",
        &written.err().into_iter().collect::<Vec<_>>(),
        &[],
    )
}

fn tutorial_tries(root: &Path, args: &[String]) -> ExitCode {
    let Some(options) = tries::Options::parse(args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    report("tutorial-tries", &tries::run(root, &options), &[])
}

/// Prints what a check found on stderr, and on GitHub Actions each warning on
/// stdout as a workflow command too, so it shows on the PR.
fn report(check: &str, errors: &[String], warnings: &[String]) -> ExitCode {
    let on_github = std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true");
    let mut stdout = std::io::stdout().lock();
    for warning in warnings {
        eprintln!("warning: {warning}");
        if on_github {
            // A warning that can't be annotated is still on stderr.
            let _ = writeln!(stdout, "{}", annotation(warning));
        }
    }
    for error in errors {
        eprintln!("error: {error}");
    }
    if errors.is_empty() {
        eprintln!("{check}: ok");
        ExitCode::SUCCESS
    } else {
        eprintln!("{check}: {} error(s)", errors.len());
        ExitCode::FAILURE
    }
}

/// `warning` as a GitHub workflow command: `::warning::` and the text, with
/// `%`, CR and LF escaped as workflow commands require.
fn annotation(warning: &str) -> String {
    let text = warning
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A");
    format!("::warning::{text}")
}

// The retitle's re-run (ticket 3927): tests of a script and workflows only.
#[cfg(test)]
mod pr_title_rerun;

#[cfg(test)]
mod tests {
    use super::annotation;

    #[test]
    fn an_annotation_is_a_warning_command() {
        assert_eq!(annotation("plain text"), "::warning::plain text");
    }

    #[test]
    fn an_annotation_escapes_percent_cr_and_lf() {
        assert_eq!(
            annotation("100% done\r\nnext%0A"),
            "::warning::100%25 done%0D%0Anext%250A"
        );
    }
}
