//! What `cargo xtask` says about its commands (ticket 3787): one entry per
//! command, the list `cargo xtask help` prints, and the one message an
//! argument it can't read gets: the command, what was wrong and the
//! argument, then that command's entry alone.

/// Who runs a command: the list prints them apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Runs {
    /// A person or an agent, by hand.
    You,
    /// CI or a bot; the entry's first line says which.
    Ci,
}

/// One command's usage: its synopsis lines (`cargo xtask …`), then what it
/// does.
pub(crate) struct Entry {
    /// The words that name it: `gates`, `tickets ready`.
    pub(crate) command: &'static str,
    pub(crate) runs: Runs,
    pub(crate) text: &'static str,
}

/// Every command, in the order `help` lists them within each part.
pub(crate) const ENTRIES: &[Entry] = &[
    Entry {
        command: "ticket-lint",
        runs: Runs::Ci,
        text: "\
cargo xtask ticket-lint [--pr-branch <branch>] [--pr-head-repo <owner>/<repo>] [--pr-title <title>] [--base <rev>] [--game-repo <path>] [--crew-repo <path>] [--wip]
    CI's tickets job runs this, and `gates --fast`.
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
    warning (`next-id reserve`).
    While the first release is open, fails an open MVP ticket it
    doesn't wait for, an open ticket it waits for whose milestone is
    neither MVP nor \"Engine: public\", and a row of docs/ROADMAP.md naming
    a ticket in neither folder. It warns on a list *Left before the
    release* or a `(done)` mark that `roadmap` would write otherwise: the
    adr-index bot writes them on main after the merge.
    With --wip (a work-in-progress push), a `t<NNNN>-`
    branch whose ticket is still open passes that one check, with a
    warning; every other check runs.",
    },
    Entry {
        command: "roadmap",
        runs: Runs::Ci,
        text: "\
cargo xtask roadmap [--check | --untouched <base-ref>]
    The adr-index bot runs this, on main.
    Write the list *Left before the release* at the top of phase 2 in
    docs/ROADMAP.md from tickets/, and each table row's
    first-cell mark: `NNNN (done)` for a done ticket, `NNNN` for an open
    one. --check fails when either differs from tickets/ (the bot's last
    step). --untouched fails when the list's block, or the mark of a row
    <base-ref> has, differs from <base-ref>'s: a PR wrote them
    (`check-docs` runs it).",
    },
    Entry {
        command: "tickets ready",
        runs: Runs::You,
        text: "\
cargo xtask tickets ready [--all] [--json] [--game-repo <path>] [--crew-repo <path>]
    Print the tickets that can start, one a line (id, milestone, title):
    open, `status: todo`, not parked, every blocked_by done (a game#NNNN
    in the game's tickets/done/, read from <path> or with gh). In order:
    by `rank:`, then the first docs/ROADMAP.md row naming the ticket, then
    by id. When the game can't be read, the tickets waiting only on game
    tickets come after, under a heading saying why. --all adds the other
    open tickets with what each waits for. --json answers
    the same as JSON, versioned (docs/ticket-commands.md).",
    },
    Entry {
        command: "tickets footprint",
        runs: Runs::You,
        text: "\
cargo xtask tickets footprint <NNNN> [--json]
    Print the files, folders and shared resources (tools/resources.ron)
    ticket <NNNN> will likely touch, each with why: the paths, crates and
    skills it names, the resources they match or its words say and what
    those imply, the areas that changed with them in the last 500 commits
    of origin/main, and its `touches:` list; then the lift words it says.
    Computed on demand; it writes nothing.",
    },
    Entry {
        command: "tickets conflicts",
        runs: Runs::You,
        text: "\
cargo xtask tickets conflicts <NNNN> <MMMM>... [--open] [--json]
    Say which of the named tickets may run together, pair by pair, and
    why: apart when both write an exclusive resource of
    tools/resources.ron or both say a word lifting at least its
    hold_lift_permille, else when 1000 - the product of (1000 - p) over
    what both write and the lower lift words both say reaches its
    hold_at_permille. With --open, each named ticket against every open
    PR too, a PR's footprint its diff (`gh pr list`; a warning when gh
    fails). Text prints the tickets' matrix (* apart), then each pair's
    reasons. An apart whose kind of reason measured a
    precision of at least 500 permille in tools/conflict-precision.ron
    (an exclusive resource's own support at least 4) is marked trusted.",
    },
    Entry {
        command: "conflict-report",
        runs: Runs::Ci,
        text: "\
cargo xtask conflict-report [--since YYYY-MM-DD] [--json] [--clone <dir>]
    [--write-fixture] [--write-precision]
    [--write-weights]
    A weekly workflow runs this (conflict-report.yml).
    Replay the merged ticket PRs' concurrent pairs from their own heads
    in a bare clone (kept in <dir> with --clone), and report the pairs
    that conflicted, P(conflict | both touch it) per file, each word's
    lift when both tickets said it before the work, the
    renumber commits, and the registry rule's and `tickets conflicts`'
    backtest on the earlier and later half, with each kind of reason's
    precision. The weights learned on the earlier half score the later half.
    --since counts the pairs whose later PR merged from that day, and
    can't be given with the --write flags.
    --write-fixture writes crates/xtask/tests/fixtures/conflict-pairs.ron,
    --write-precision tools/conflict-precision.ron, --write-weights
    tools/conflict-weights.ron (read by tickets conflicts). The last two
    go together: the precisions are measured with those weights.",
    },
    Entry {
        command: "tickets doubt",
        runs: Runs::You,
        text: "\
cargo xtask tickets doubt [<NNNN>...] [--json]
    Doubt the open tickets' blocked_by, warnings only: a
    ticket naming a `name` another one's steps create (after new, add,
    adds, write or writes, and in no tracked .rs file) with no path to it
    through blocked_by and no *Either order with* clause; two tickets
    creating one name; a blocker none of whose created names, predicted
    paths or resources the blocked ticket names or touches; a word
    tools/vocabulary.ron lists as a second word for one of the book's
    glossary. With ids, only the doubts naming one of them.",
    },
    Entry {
        command: "tickets peers",
        runs: Runs::You,
        text: "\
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
    sessions for this run.",
    },
    Entry {
        command: "check-links",
        runs: Runs::You,
        text: "\
cargo xtask check-links
    Check that every relative link in the Markdown files resolves, and
    every docs/ path a Rust comment under crates/ or examples/ names; not
    the links of the ADR index's table, which the bot writes from the files.",
    },
    Entry {
        command: "check-docs",
        runs: Runs::You,
        text: "\
cargo xtask check-docs
    Check that the docs map (docs/README.md) links every Markdown file, and
    that no two ADR files share a number, and the ADRs' forward and
    Governs lines (`adrs`), and that a branch other than main leaves the
    ADR index's table and the changed-by blocks as its base has them
    (`adrs --untouched`), and the roadmap's list and marks too
    (`roadmap --untouched`).",
    },
    Entry {
        command: "adrs",
        runs: Runs::Ci,
        text: "\
cargo xtask adrs [--write | --check | --untouched <base-ref>]
    The adr-index bot runs this with --write, on main; check-docs runs its --untouched.
    Check the ADRs' forward lines (Extends, Amends, Narrows, Supersedes)
    and Governs lines, and with no flag, that a branch other than main
    leaves the generated text as its base has it. --write writes each
    ADR's changed-by block and the table of docs/adr/README.md from the
    files (the adr-index bot on main), --check fails when they differ from
    it, --untouched fails when they differ from <base-ref>'s (a PR edited
    them). `adr-index` is the same command. ADR-0182, ADR-0205.",
    },
    Entry {
        command: "adrs-for",
        runs: Runs::You,
        text: "\
cargo xtask adrs-for <path>...
    List each ADR whose Governs line covers each path, or names a path
    under it (a folder), oldest first, with the ADRs that change it, or
    say no ADR governs the path.",
    },
    Entry {
        command: "check-install",
        runs: Runs::You,
        text: "\
cargo xtask check-install
    Check that the book's quick start, llms.txt's header, the README and
    the shuyi-new-game skill give the same install lines, which the
    install scripts' headers name, and binaries.yml's triggers and
    permissions.",
    },
    Entry {
        command: "cli-notices",
        runs: Runs::Ci,
        text: "\
cargo xtask cli-notices --target <triple> --out <dir>
    binaries.yml runs this.
    Write NOTICES.txt for the release build of `shuyi` for <triple> into
    <dir>: the crates compiled in, as `export` writes a game's.",
    },
    Entry {
        command: "check-paths",
        runs: Runs::You,
        text: "\
cargo xtask check-paths
    Check that no tracked path is over 150 characters: Cargo's git checkout
    on Windows adds about 80, and libgit2 stops at 260.",
    },
    Entry {
        command: "check-doc-examples",
        runs: Runs::You,
        text: "\
cargo xtask check-doc-examples
    Check that each item of tools/doc-entry-points.ron, a type, function
    or module a game starts from, has a Rust code fence in its own doc
    comment.",
    },
    Entry {
        command: "check-merges",
        runs: Runs::You,
        text: "\
cargo xtask check-merges [--base <rev>] [--head <rev>]
    Check that no merge commit in <base>..<head> (origin/main..HEAD) changes
    more than resolving its two parents needs (`git show --remerge-diff`):
    a file git merged without a conflict, or a line outside a conflict,
    fails, named.",
    },
    Entry {
        command: "mend-merges",
        runs: Runs::You,
        text: "\
cargo xtask mend-merges
    Split each merge check-merges refuses, among the branch's commits no
    remote has, into the merge alone and a commit of its own changes, with
    the same files at the end, so a plain push follows. The
    post-commit hook runs it after every merge.",
    },
    Entry {
        command: "check-book",
        runs: Runs::You,
        text: "\
cargo xtask check-book
    Check the marks saying who a passage of Learn is for (ADR-0090 §5): an
    audience of the four, a topic, closed, not nested, on lines of their
    own, and no callout left in the old form (`> **Rust:**`); and that each
    term the book bolds has a row in its glossary.",
    },
    Entry {
        command: "next-id",
        runs: Runs::You,
        text: "\
cargo xtask next-id ticket <block> [--count <n>] [--dry-run]
cargo xtask next-id adr [--count <n>] [--dry-run]
    Print the next ticket id in <block> (its two digits, tickets/README.md)
    or the next ADR number that neither origin/main, this checkout, an
    open PR (`gh pr list`) nor a reservation has taken, and reserve it for
    this branch's PR: the ref refs/shuyi/ids/<kind>/<n> on origin, created
    only if no other run has it. --count <n> (1 to 9) takes
    that many numbers, one per line; --dry-run reserves nothing. A push refused
    for another reason than a lost race prints the number with `not
    reserved: <reason>`. Without `gh`, warns that it read the rest only.",
    },
    Entry {
        command: "next-id reserve",
        runs: Runs::You,
        text: "\
cargo xtask next-id reserve (ticket | adr) <n> [--for <owner>/<repo>:<branch>]
    Reserve <n> for this branch's PR, or for the PR whose head --for
    names (a fork's), or fail naming who holds it: origin/main, another
    open PR, or another PR's ref. The ticket lint fails a PR that adds a
    ticket or an ADR whose number is neither on its base nor reserved
    for it.",
    },
    Entry {
        command: "check-no-std",
        runs: Runs::You,
        text: "\
cargo xtask check-no-std
    Check that shuyi-core, shuyi-ui and shuyi-platform use no `std::` path
    outside `cfg(feature = \"std\")` (ADR-0008 §5).",
    },
    Entry {
        command: "check-layers",
        runs: Runs::You,
        text: "\
cargo xtask check-layers
    Check the crates' layers against tools/layers.ron (ADR-0032): which
    engine crate depends on which, the outside crates of the pure ones,
    no device crate below them and the float ban in the simulations.",
    },
    Entry {
        command: "check-imports",
        runs: Runs::You,
        text: "\
cargo xtask check-imports
    Check that the template, the examples, the book's snippets and the
    skills' worked examples name an engine item only through a prelude, or
    through a deeper path tools/imports.ron allows with why (ADR-0161).",
    },
    Entry {
        command: "lint-copy",
        runs: Runs::You,
        text: "\
cargo xtask lint-copy
    Check that a crate copying the workspace's lints instead of inheriting
    them holds every [workspace.lints] entry at its level, apart from the
    entries the check's allowlist names.",
    },
    Entry {
        command: "check-siblings",
        runs: Runs::You,
        text: "\
cargo xtask check-siblings
    Check that nothing the engine ships names or needs Shuyi Crew or
    Shuyi Studio (ADR-0214): no crate but xtask and no template names
    them, a pack skill names them only in a step that opens \"If Shuyi
    Crew is installed,\", and no Cargo.toml names their packages while the
    pin is a revision. The engine's own hooks, workflows, gates and
    .claude/skills/ may run them, and are not read.",
    },
    Entry {
        command: "crew",
        runs: Runs::You,
        text: "\
cargo xtask crew [--check]
    Install the Shuyi Crew that shuyi-crew.rev pins into
    target/shuyi-crew/<rev>/ (cargo install --locked --git … --rev), once
    per revision, and print the program's path, alone, on stdout. --check installs nothing, and fails unless the install at the
    pin is there and cargo's record says it is the pin's.",
    },
    Entry {
        command: "crew-pin",
        runs: Runs::Ci,
        text: "\
cargo xtask crew-pin --check
    CI runs this.
    Check docs/crew-pins.md, the ledger of the pin's moves: the last
    section moves the pin to shuyi-crew.rev's commit, each move starts
    where the one before ended, and each of a section's N Shuyi Crew PRs
    has a row with a decision (`fixed: …`, `adopt → NNNN` naming a
    ticket, `nothing for the engine: …`).",
    },
    Entry {
        command: "check-targets",
        runs: Runs::You,
        text: "\
cargo xtask check-targets
    Check that no two workspace packages build a binary, or an example, of
    the same name: their outputs are one file.",
    },
    Entry {
        command: "check-publish",
        runs: Runs::You,
        text: "\
cargo xtask check-publish [--order | --index]
    Check that the engine crates are the publish list (ADR-0152): each takes the workspace's version and `publish`, every
    other member says `publish = false` itself, an engine crate's normal
    and build dependencies on engine crates come from
    [workspace.dependencies] pinned to `=` the workspace's version, its
    dev-dependencies on them are path-only, none depends on an unpublished
    member, and they make no cycle. --order prints the engine crates in
    the order they publish, one per line. --index also asks crates.io's
    sparse index for each name (needs the network and `curl`), and fails
    a name that isn't held.",
    },
    Entry {
        command: "check-modules",
        runs: Runs::You,
        text: "\
cargo xtask check-modules
    Check the modules against docs/modules.md and docs/modules.ron (ADR-0009):
    no default crate depends on one, each has a README, its metadata and a
    row, answers the concerns list, alternatives name each other, and each
    feature of the shuyi crate names a row. And the guides, docs/guides/:
    each answer of perspective, kind and world-drawing (but
    flat) has one, each answer they name is in docs/modules.ron, their
    links and tickets exist, a planned one names an open ticket, and the
    README lists each.",
    },
    Entry {
        command: "check-pins",
        runs: Runs::You,
        text: "\
cargo xtask check-pins
    Check that every workflow's actions are pinned by commit SHA, one SHA per
    action, every template's workflows in .github/dependabot.yml, and the
    templates' requirements equal to the root's (ADR-0037).",
    },
    Entry {
        command: "check-workflows",
        runs: Runs::You,
        text: "\
cargo xtask check-workflows
    Check that every cache of CI's workflows is saved from the default
    branch only: each Swatinem/rust-cache step's save-if, no actions/cache
    step, each actions/cache/save step's if, and a key that names each
    matrix value its workspaces name (ADR-0207).",
    },
    Entry {
        command: "check-toolchain",
        runs: Runs::You,
        text: "\
cargo xtask check-toolchain
    Check that the pinned Rust is the same everywhere (the bump-rust skill):
    the root's exact channel, the templates' channels, every workspace's
    rust-version, the members' inherited one and Dependabot's folders.",
    },
    Entry {
        command: "check-devcontainers",
        runs: Runs::You,
        text: "\
cargo xtask check-devcontainers
    Check that the book's dev container (.devcontainer/book/) builds every
    step of site/tutorial/, no more, in order, and keeps the root's image,
    setup and remoteEnv.",
    },
    Entry {
        command: "book-pad",
        runs: Runs::You,
        text: "\
cargo xtask book-pad [--out <dir>] [--no-build]
    Serve the book from its Codespace: build the site as CI
    does into <dir> (~/book-site), at the Codespace's forwarded port 4000
    (http://127.0.0.1:4000/ outside one), and serve it on 127.0.0.1:4000,
    each step's play/ from its own dist/web/. A step whose crates/ or
    Cargo.toml changes is built again (`cargo shuyi web`), and its page
    follows it (GET /pad/build/<step>). With --no-build, serve the site
    already in <dir>. A port already taken: says the book is served.",
    },
    Entry {
        command: "api",
        runs: Runs::Ci,
        text: "\
cargo xtask api [--base <rev>] [--pr-branch <branch>] [--pr-title <title>] [--summary <file>] [--verdict <file>]
    CI's api job runs this.
    Show the public API change of the engine's crates, against <rev> (by
    default `git merge-base HEAD main`): the listing diff (cargo-public-api)
    and the breaks (cargo-semver-checks), appending the Markdown to <file>.
    With --pr-branch, a break needs a `Breaking:` line in the PR's
    ticket (ADR-0038), read from --pr-title first, and a change that
    changes no file under site/content/learn/ or site/snippets/ a `Book:`
    line saying why the book needs none. A change to the
    contract's schemas that breaks a client raises its VERSION
    (crates/cli/src/contract.rs) by exactly one over <rev>'s, any other
    leaves it, and each break is a finding of shuyi-cli (ADR-0150). With --verdict, write `none`, `added` or `breaking`
    to <file>, for the PR's `api:` label.",
    },
    Entry {
        command: "contract",
        runs: Runs::You,
        text: "\
cargo xtask contract [--base <rev>]
    List what in the contract's schemas breaks a client against <rev>'s
    (origin/main), and check that contract::VERSION rose by one for a
    break and stayed for anything else (ADR-0150): the api job's rule,
    without its tools.",
    },
    Entry {
        command: "docs-rs",
        runs: Runs::Ci,
        text: "\
cargo xtask docs-rs [<crate>...]
    CI's checks job runs this; pages.yml runs --features-flag.
    Document each crate of API_CRATES (or those named) as docs.rs will:
    in a copy of the workspace without the root's
    [patch.crates-io], each crate the root of its own build, offline, on
    the api check's nightly, with its [package.metadata.docs.rs] features,
    `--cfg docsrs` and `-D warnings`; and check that shuyi-platform's
    `Harness` carries the `harness` feature's label.
cargo xtask docs-rs --features-flag
    Print one `--features` value for the workspace, every crate's docs.rs
    list (`shuyi-core/std,...`), which pages.yml builds /api/ with.",
    },
    Entry {
        command: "api-text",
        runs: Runs::Ci,
        text: "\
cargo xtask api-text (--out <dir> [--plain <dir>] | --plain <dir> | --check)
    CI runs --check; pages.yml runs --out.
    Write <dir>/<crate>.txt for each crate of site/data/api.toml: its
    public items, a line each (cargo-public-api's), with the first doc
    sentence, the doc aliases and the deprecation from rustdoc's JSON, on
    the api check's nightly. --plain writes the listing's
    lines alone to <dir>/<package>.txt, for `changes`. --check writes nothing, and
    fails on a path of site/data/engine-terms.toml that names no public
    item, an alias of it an item lacks, a doc(alias) it lacks, or a
    \"none yet\" row whose ticket is done.",
    },
    Entry {
        command: "skill-examples",
        runs: Runs::Ci,
        text: "\
cargo xtask skill-examples [<skill>...] [--shard <i>/<n>]
    CI runs this, in shards.
    Run the worked example of each skill of the skill pack (skills/, ADR-0043)
    on a fresh `shuyi new` game in target/skill-examples/, or of the skills
    named, or of every <n>th from the <i>th: a verdict per step. The games
    build in target/skill-examples-build with no incremental cache, `shuyi
    new` in this repository's target folder, unless CARGO_TARGET_DIR is set.",
    },
    Entry {
        command: "eval-grade",
        runs: Runs::You,
        text: "\
cargo xtask eval-grade <task.ron> <project> [--base <dir>] [--out <file>]
    Grade the game in <project> against an eval task (evals/tasks/):
    each check through the tool contract or cargo, run in its folder,
    and with --base (a fresh `shuyi new` of the task's template and name)
    its lines over it, by `git diff --no-index`. Writes <file> (by default
    eval-result.json). Exits 0 when every check passed, 1 when one failed,
    2 when it couldn't grade.",
    },
    Entry {
        command: "eval-reference",
        runs: Runs::Ci,
        text: "\
cargo xtask eval-reference (<id> | --all [--shard <i>/<n>]) [--out <dir>]
    [--template-only | --with-template [--template-out <dir>]]
    CI runs this with --all.
    Grade a task's reference solution, or with --all every task's that has
    one (and list the ones that wait), with eval-grade, over a base: two
    games `shuyi new` makes in target/eval/, one the reference is laid over
    (a whole project is graded where it is), the other the base. Writes
    <dir>/<id>.json (by default eval-results/). --shard grades the <i>th of
    <n> shares of --all's tasks, dealt round-robin by id. With
    --template-only, grade the plain template instead, on every check, to
    show the checks can fail. With --with-template, grade each reference,
    then its plain template on Check and the Scene checks alone into
    <template-out>/<id>.json (by default eval-template/), and fail the task
    unless Check passed and there is a Scene and every one failed. The games
    build in target/eval-build with no incremental cache unless
    CARGO_TARGET_DIR is set. Exits as eval-grade, its worst over the tasks.",
    },
    Entry {
        command: "compile-messages",
        runs: Runs::Ci,
        text: "\
cargo xtask compile-messages
    CI runs this.
    Check that the compiler tells a game what it misses: each
    fixture in crates/xtask/compile-messages/ misses one impl of an engine
    trait, and its `//~ <text>` lines at the top are text the compiler's
    output for it must hold. Checked as one package in
    target/compile-messages/, with none of the caller's RUSTFLAGS.",
    },
    Entry {
        command: "compile-times",
        runs: Runs::Ci,
        text: "\
cargo xtask compile-times [--json] [--budget <file>] [--summary <file>] [--out <file>] [--dir <dir>] [--count-only]
    compile-times.yml runs this.
    Time a new `grid` game's clean build, its rebuild after a one-line change
    in main.rs and the same for `cargo check`, a fixed reference build, and
    count a new `blank` game's crates, on games made in <dir>
    (target/compile-times); the table names the CPU and its cores. With
    --budget, fail over its numbers (tools/compile-budget.ron); with
    --summary, append the table's Markdown to <file>; with --out, write the
    JSON to <file>. With --count-only, only count the crates
    (and hold the count to the budget): seconds, not minutes.",
    },
    Entry {
        command: "template-lines",
        runs: Runs::Ci,
        text: "\
cargo xtask template-lines [<folder>...] [--json] [--check] [--summary <file>]
    CI runs this with --check.
    Count the lines a game's author owns: code, tests, data and
    setup, in the game the template makes for each short name (`blank`,
    `grid`, composed, none written) and each folder under examples/, or the
    short names or game folders given. With --json, every file's path, kind
    and lines too; with --summary, append the table's Markdown to <file>.
    With --check, fail when the capped template's code is over
    tools/line-budget.ron's cap, or 10 or more under it.",
    },
    Entry {
        command: "gates",
        runs: Runs::You,
        text: "\
cargo xtask gates [--base <rev>] [--fast] [--list] [--wip]
    Run the local gates the diff from <rev> (by default origin/main's merge
    base) needs, fast to slow, stopping at the first failure.
    Which apply comes from .github/workflows/changes.yml's rules; the
    commands are the run-gates skill's. Prints a summary block for the PR's
    body on stdout: HEAD, each gate's result, each gate left to CI and why.
    With --fast, only the quick gates (the pre-push hook's); with --wip, a
    work-in-progress push's: the ticket lint skips only its check that
    the branch's open ticket is done; with --list,
    say what would run and run nothing. Locally (not with CI set), a full run
    that passes ends with `trim-targets` with its defaults, in one line; a
    --fast run that passes starts it in the background, at most once a day
    (its log in .git/shuyi-trim/). SHUYI_NO_TRIM=1 turns both off.",
    },
    Entry {
        command: "trim-targets",
        runs: Runs::You,
        text: "\
cargo xtask trim-targets [--idle-days N] [--dry-run] [--merged] [--stale-hashes] [--log <file>]
    Free the disk of this repository's other worktrees' target/, keeping
    every worktree: in each one idle (no build in N days, by
    default 3) and not locked (no cargo running), delete the `incremental`
    folder of each profile folder of target/, target/gates/games,
    target/tutorial and target/skill-examples*. With --merged, all of
    target/ of a worktree whose branch has commits of its own merged into
    origin/main or whose PR is merged (`gh`), never a fresh branch's.
    With --stale-hashes, also the older
    hashes of a crate in those profile folders (in deps/, or its units'
    folders build/<package>/<hash>/) that no build read in the N days
    before the worktree's last build, keeping the newest-read one;
    skipped, said in the summary, where last-access updates are off. A
    profile folder is read in either of cargo's layouts.
    With --dry-run, list each with its target's size and delete nothing.
    With --log, write the lines to <file> instead of stdout (the background
    trim after `gates --fast`, ADR-0167).",
    },
    Entry {
        command: "pr-size",
        runs: Runs::You,
        text: "\
cargo xtask pr-size [--base <rev>] [--hook] [--ticket <file>] [--pr-branch <branch>] [--pr-title <title>]
    Count the PR's changed lines (added + removed) from <rev>'s merge base
    (by default origin/main's) to the working tree, untracked files
    included: code, tests, docs and hand-written data, with
    snapshots, golden tables, schemas, lock files and generated files left
    out and totalled apart, as the tickets are. Past 1,000 lines it warns;
    past 1,500 the PR's done ticket needs a `Size:` line with the measured
    number and why it wasn't split. With --ticket <file>, or --pr-branch
    (and --pr-title, CI), a missing or wrong `Size:` line fails; otherwise
    it warns. --hook answers a Claude Code PreToolUse hook (its JSON on
    stdin) with a warning before git commit, git push or gh pr create, or
    nothing.",
    },
    Entry {
        command: "pr-title",
        runs: Runs::You,
        text: "\
cargo xtask pr-title (<title> [--branch <branch>] | --note [--branch <branch>] | --hook)
    Check a PR's title against its head branch (by default the current
    one) as CI's tickets job will: exit 1 with the reason
    when they don't make a PR CI accepts. --note prints, when the branch
    names no ticket, the titles its PR may take, and never fails (the
    pre-push hook's note). --hook answers a Claude Code PreToolUse hook
    (its JSON on stdin): it refuses a gh pr create or gh pr edit whose
    --title it can read and CI would fail, and is silent otherwise.",
    },
    Entry {
        command: "docs-rules",
        runs: Runs::You,
        text: "\
cargo xtask docs-rules [--base <rev>] [--head <rev>] [--pr-branch <branch>] [--pr-title <title>]
    Check the docs map's rows as rules (tools/docs-rules.ron):
    each rule whose trigger paths changed from <rev>'s merge base (by
    default origin/main's) to <head> (by default the working tree,
    untracked files included), and none of whose homes did, needs a line
    starting with its mark (`Skills: none, <why>`) in the `## Completion
    notes` of the PR's done ticket. With --pr-branch (and --pr-title, CI)
    a missing line fails; otherwise it warns, and the ticket may still be
    in tickets/open/. A ticket-only, bot, Sonar or game PR is reported,
    not failed. A glob of the rules that matches no tracked file fails.",
    },
    Entry {
        command: "ticket-commands",
        runs: Runs::You,
        text: "\
cargo xtask ticket-commands --write
    Write tools/ticket-commands/<command>.v<N>.schema.json, the JSON
    Schema of each ticket command's --json answer (ready, footprint,
    conflicts, doubt) at its current version, from its report type.
    An older version's file stays.
cargo xtask ticket-commands --check [--base <rev>] [--pr-branch <branch>] [--pr-title <title>]
    Fail a schema file that isn't what its type generates, then compare
    each command's highest schema with the highest at <rev>'s merge base
    (by default origin/main's), as a reader that validates against it: a
    break must raise the version by one in a new file, the old file
    staying, and the PR's done ticket's notes need a line `Ticket
    commands: <command> v<N>: <what a reader changes>`; a version raised
    with no break fails. With --pr-branch (CI) a missing line fails;
    otherwise it warns (docs/ticket-commands.md).",
    },
    Entry {
        command: "game-green",
        runs: Runs::You,
        text: "\
cargo xtask game-green <commit> [--repo <owner>/<name>]
    Whether <commit> (a commit, a tag or a branch, resolved first) may be
    released: pass only when both are green on it. The game's
    report: the newest `visions-of-shuyi` commit status, which Visions of
    Shuyi sets when its CI passes at a pin on this commit, is
    `success`. Our CI: the newest push run of ci.yml on it concluded
    `success`; a cancelled, skipped or failed run fails with its
    `gh run rerun` command. Reads <owner>/<name> (by default
    ibasho-corp/shuyi-engine) with `gh api`, GET only: `gh` must be signed
    in (`gh auth login`, or GH_TOKEN), and needs no extra scope.",
    },
    Entry {
        command: "ci-jobs",
        runs: Runs::Ci,
        text: "\
cargo xtask ci-jobs --check
cargo xtask ci-jobs --measure [--runs N] [--branch B]
    CI runs --check; --measure is run by hand to refresh the ledger.
    The CI jobs' ledger, tools/ci-jobs.ron (ADR-0188): each job
    of ci.yml and the seconds it holds a runner. --check fails a job with no
    row, a row with no job, and a job under 90 seconds whose row gives no
    reason to stand alone (it is a step of `lint` or `checks` instead).
    --measure reads the last N (20) completed CI runs on pull requests (of
    branch B) through `gh`, and writes each job's median back.",
    },
    Entry {
        command: "flaky matrices",
        runs: Runs::Ci,
        text: "\
cargo xtask flaky matrices
    scripts/flaky-failures.sh runs this.
    List the matrices of the flaky gates' ledger, tools/flaky.ron: a job and
    its artifact a line.",
    },
    Entry {
        command: "flaky rerun",
        runs: Runs::Ci,
        text: "\
cargo xtask flaky rerun --failures <file> --attempt <n> --decision <file>
    flaky-rerun.yml runs this.
    Judge a failed CI attempt's jobs (scripts/flaky-failures.sh's JSON)
    against tools/flaky.ron, and write `none`, `failed` or a job's id to
    <file>: a first attempt whose every failure is a listed cell is re-run
    once.",
    },
    Entry {
        command: "flaky report",
        runs: Runs::Ci,
        text: "\
cargo xtask flaky report --failures <file> --attempt <n>
    flaky-rerun.yml runs this.
    Warn what attempt <n> failed on, for its re-run.",
    },
    Entry {
        command: "flaky calibration",
        runs: Runs::Ci,
        text: "\
cargo xtask flaky calibration --job <name> --jobs <file> --dir <dir> --revision <sha> --summary <file>
    calibrate.yml runs this.
    Write a calibration run's table for tools/flaky.ron to <file>.",
    },
    Entry {
        command: "changelog",
        runs: Runs::Ci,
        text: "\
cargo xtask changelog [--site <content dir>] [--format keep-a-changelog] [--base <rev>]
    CI and pages.yml run this.
    Write the changelog from tickets/done/ and the first-parent history:
    Markdown on stdout; with --site, Zola pages (changelog.md
    and a post for each release, in news/generated/) in <content dir>; with
    --format keep-a-changelog, the shape of CHANGELOG.md. Needs the tags and
    the whole history (a full clone). Fails a migration block, in a ticket
    added to tickets/done/ since <rev> (default: where HEAD left
    origin/main, else main), whose `since` is not the workspace version.",
    },
    Entry {
        command: "changes",
        runs: Runs::Ci,
        text: "\
cargo xtask changes --previous <dir> --listings <dir> --out <dir> --base-url <url> --commit <sha>
    pages.yml runs this.
    Write the change feed into <dir> of --out: changes.json,
    listing.json and index.md. The new entry covers the
    first-parent commits after the last build's (--previous's listing.json)
    up to <sha>: the API's lines changed since its listings (--listings,
    from `api-text --plain`), and the Breaking: and Behaviour: lines and
    migration blocks of the commits' tickets; then the previous
    changes.json's entries, as they were. With no listing.json, the entry
    starts the feed. Needs the whole history (a full clone).",
    },
    Entry {
        command: "llms",
        runs: Runs::Ci,
        text: "\
cargo xtask llms --public <dir> --base-url <url> --commit <sha>
    pages.yml runs this.
    After `zola build` into <dir> at <url>, write the docs for agents there:
    a Markdown twin of each Learn page (its URL + index.md),
    llms.txt, llms-full.txt and the contract's schemas, and check them: each
    twin's page built, no shortcode left, every llms.txt link resolving, and
    llms-full.txt under its budget.
cargo xtask llms --full-only --out <dir> --base-url <url> --commit <sha>
    Write llms-full.txt alone into <dir>, for a release to attach.",
    },
    Entry {
        command: "site-data",
        runs: Runs::Ci,
        text: "\
cargo xtask site-data --site <dir>
    pages.yml runs this.
    Write <dir>/data/tickets.toml: the status of each feature
    card of <dir>/data/features.toml that names `tickets`, Ready when all
    are in tickets/done/, In progress when some are, Planned when none is,
    and its link text when it has none. Fails on a card with both `tickets`
    and `status`, or naming a ticket in neither tickets/open/ nor done/.
    Then copy docs/guides/ into <dir>/content/learn/book/guides/,
    the README as its _index.md, with front matter and the links
    made the site's.",
    },
    Entry {
        command: "tutorial-tries",
        runs: Runs::You,
        text: "\
cargo xtask tutorial-tries [--check] [<name>...]
    Render the tutorial's and the book's pictures from
    site/tutorial/tries.toml, or those named: each game
    as it is and, for a try with edits, a copy of it with them made, built
    and run. Writes them to
    site/static/tutorial-tries/; with --check, compares with those kept and
    fails on a stale one. Fails on an edit that isn't exactly once in its
    file and, for the whole list, on an orphan or a try no page shows.",
    },
    Entry {
        command: "exercises",
        runs: Runs::Ci,
        text: "\
cargo xtask exercises [--copy] [<step>...]
    CI runs this; --copy for the steps' web builds.
    Copy each step of site/tutorial/, or those named, to target/exercises/,
    with site/exercises/'s checks of its page's exercises compiled into its
    binary (ADR-0117), and check them: each page's exercises
    against its step's checks, and in each copy fmt, Clippy and the checks'
    tests. With --copy, only make the copies, for the steps' web builds.",
    },
    Entry {
        command: "tutorial-steps",
        runs: Runs::You,
        text: "\
cargo xtask tutorial-steps (--write | --check | --record <NN> | --locks)
    The book's project's steps from their source (ADR-0168):
    site/tutorial/01-new/, then site/tutorial-steps/patches/<step>.patch
    applied in turn, each step's Cargo.lock from site/tutorial-steps/locks/.
    --write makes the folders 02 to 10; --check fails on a folder that
    differs, naming its first file; --record NN writes the patches of step
    NN and the step after it from the folders as edited; --locks keeps the
    steps' locks after a refresh.",
    },
    Entry {
        command: "update-locks",
        runs: Runs::You,
        text: "\
cargo xtask update-locks -p <spec> [--precise <version>] [--allow-others]
cargo xtask update-locks --package <spec> [--precise <version>] [--allow-others]
    Move one crate in every kept lock: `cargo update -p
    <spec>` in each tracked Cargo.lock with a Cargo.toml beside it that
    holds <spec> (a name, or name@version where a lock holds two; a lock
    holding the name at other versions only is skipped and listed), then
    tutorial-steps --locks and --check. Fails, naming the lock, when any
    other package is added, removed or moved, unless --allow-others. On
    a failure every tracked lock is written back as it was.",
    },
    Entry {
        command: "golden",
        runs: Runs::You,
        text: "\
cargo xtask golden --bless
    Write the golden tables (shuyi_assets::golden): run every
    test with `golden` in its name with SHUYI_BLESS=1, write each table a
    failed test printed (never outside the repository), show `git diff
    --stat` over them, and run the tests again: they must pass. A changed
    or removed row needs a `Breaking:` line in the ticket.",
    },
    Entry {
        command: "seed-target",
        runs: Runs::You,
        text: "\
cargo xtask seed-target --into <worktree>
    Run in a warm worktree (usually the main one): start <worktree>'s
    target/ from this one's target/debug. Third-party output
    is hard-linked, what cargo rewrites is copied, what <worktree> already
    built is kept, and the workspace's crates are left to build fresh with
    their own paths. Only the cargo layout this one was last built in is
    seeded. Refuses while a build runs in either, and across
    volumes.",
    },
    Entry {
        command: "tools-reuse",
        runs: Runs::Ci,
        text: "\
cargo xtask tools-reuse <game>
    CI's templates job runs this.
    In a game whose `cargo test --workspace --locked` has run: its tool
    program, built as the `cargo shuyi` alias and as shuyi.ron's `game`
    build it, compiles no unit the test build lacks or would compile
    again. CI runs it on each new game.",
    },
    Entry {
        command: "sound-parity corpus",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity corpus --out <dir> [--oracle]
    CI runs this (sound-parity.yml).
    Write the sound gates' test signals into <dir>/corpus, each checked
    against tools/sound-parity/corpus.ron; with --oracle, what `oggdec` makes
    of each Ogg file into <dir>/oracle, checked too.",
    },
    Entry {
        command: "sound-parity gate",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity gate --dir <dir> --revision <sha>
    CI runs this (sound-parity.yml).
    Hold what tools/sound-parity/capture.py recorded under <dir> to the
    scenarios and budget, write <dir>/matrix.json, and fail unless every
    mandatory cell passed.",
    },
    Entry {
        command: "sound-parity port-ready",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity port-ready <platform> --matrix <file>
    CI runs this (sound-parity.yml).
    Fail unless <platform> has passed capture evidence: what a port's new
    output work needs first.",
    },
    Entry {
        command: "sound-parity perf",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity perf <platform> --dir <dir>
    CI runs this (sound-parity.yml).
    The timings alone of <platform>'s recording under <dir>, held to
    their budget (tools/sound-parity/README.md).",
    },
    Entry {
        command: "sound-parity decoders",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity decoders --dir <dir>
    CI runs this (sound-parity.yml).
    Fail the decoders' correctness cells against the corpus and oracle
    under <dir> (tools/sound-parity/README.md).",
    },
    Entry {
        command: "sound-parity mixer",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity mixer
    CI runs this (sound-parity.yml).
    Fail the mixer's cells (tools/sound-parity/README.md).",
    },
    Entry {
        command: "sound-parity give-up",
        runs: Runs::Ci,
        text: "\
cargo xtask sound-parity give-up [--apply]
    CI runs this, and --apply in a checkout of its own.
    Check that tools/sound-parity/footprint.ron covers all the sound
    replacement added; with --apply, take it all out. Only on Nick's word:
    the give-up-sound-replacement skill says what else that session does.",
    },
];

/// Where a refusal and an unknown command send the reader.
const SEE_HELP: &str = "`cargo xtask help` lists every command";

/// What `cargo xtask` does with its arguments before any command runs.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// Print this on stdout and succeed: `help`, `--help`.
    Help(String),
    /// Print this on stderr and fail: no command, or one it can't read.
    Refused(String),
}

/// What the first words of the arguments name.
enum Found {
    /// One entry, after this many words.
    One(&'static Entry, usize),
    /// A family's entries (`tickets`), with none of its words after it.
    Family(Vec<&'static Entry>),
    Unknown,
}

fn find(args: &[String]) -> Found {
    let Some(first) = args.first() else {
        return Found::Unknown;
    };
    let named = |words: &str| ENTRIES.iter().find(|e| e.command == words);
    if let Some(second) = args.get(1)
        && let Some(entry) = named(&format!("{first} {second}"))
    {
        return Found::One(entry, 2);
    }
    // `adr-index` is `adrs`.
    let first = if first == "adr-index" { "adrs" } else { first };
    if let Some(entry) = named(first) {
        return Found::One(entry, 1);
    }
    let family: Vec<&Entry> = ENTRIES
        .iter()
        .filter(|e| e.command.split(' ').next() == Some(first))
        .collect();
    if family.is_empty() {
        Found::Unknown
    } else {
        Found::Family(family)
    }
}

/// An entry's synopsis lines: those starting `cargo xtask`, and the
/// bracketed lines that carry one on.
fn synopsis(entry: &Entry) -> Vec<&'static str> {
    let mut lines = Vec::new();
    let mut in_synopsis = false;
    for line in entry.text.lines() {
        let trimmed = line.trim_start();
        in_synopsis = line.starts_with("cargo xtask ")
            || (in_synopsis && (trimmed.starts_with('[') || trimmed.starts_with('(')));
        if in_synopsis {
            lines.push(line);
        }
    }
    lines
}

/// The flags an entry's synopsis names, each with whether a value follows
/// it (`--base <rev>`, `--runs N`).
fn flags(entry: &Entry) -> Vec<(&'static str, bool)> {
    let mut found: Vec<(&str, bool)> = Vec::new();
    for line in synopsis(entry) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        for (i, token) in tokens.iter().enumerate() {
            let bare = token.trim_start_matches(['[', '(', '|']);
            if !bare.starts_with('-') || bare.len() < 2 {
                continue;
            }
            let name = bare.trim_end_matches([']', ')', '|']);
            let closed = name.len() != bare.len();
            let next = tokens.get(i + 1).map_or("", |t| {
                t.trim_start_matches(['[', '('])
                    .trim_end_matches([']', ')', '|'])
            });
            // A value: `<rev>`, `N`, or a literal word (`--format
            // keep-a-changelog`); not `|`, another flag or the end.
            let value = !closed && !next.is_empty() && next != "|" && !next.starts_with('-');
            match found.iter_mut().find(|(n, _)| *n == name) {
                Some((_, takes)) => *takes |= value,
                None => found.push((name, value)),
            }
        }
    }
    found
}

/// Whether an entry's synopsis takes anything after its command's words.
fn takes_arguments(entry: &Entry) -> bool {
    let words = entry.command.split(' ').count();
    synopsis(entry)
        .iter()
        .any(|line| line.split_whitespace().count() > 2 + words)
}

/// Whether `arg` is read as a flag: `--name`, or a single dash's word for
/// a command whose synopsis names a single-dash flag (`update-locks -p`).
/// Anywhere else a word starting with one dash (`-g`, `-task.ron`) is a
/// value, as the commands' own parsers read it.
fn looks_like_a_flag(arg: &str, flags: &[(&str, bool)]) -> bool {
    match arg.strip_prefix("--") {
        Some(name) => !name.is_empty(),
        None => {
            arg.len() > 1
                && arg.starts_with('-')
                && flags.iter().any(|(name, _)| !name.starts_with("--"))
        }
    }
}

/// The first argument of `rest` the entry's synopsis can't read, and what
/// is wrong with it: a flag it doesn't name, a flag with no value, or any
/// argument to a command that takes none.
fn unreadable(entry: &Entry, rest: &[String]) -> Option<(&'static str, String)> {
    if !takes_arguments(entry) {
        return rest.first().map(|a| ("takes no arguments", a.clone()));
    }
    let flags = flags(entry);
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        if !looks_like_a_flag(arg, &flags) {
            continue;
        }
        match flags.iter().find(|(name, _)| name == arg) {
            None => return Some(("unknown flag", arg.clone())),
            Some((_, true)) if args.next().is_none() => {
                return Some(("this flag needs a value", arg.clone()));
            }
            Some(_) => {}
        }
    }
    None
}

/// Whether `rest` asks for help: `--help` where a flag stands, never as the
/// value of a flag that takes one (`--pr-title --help` is a title).
fn asks_help(entry: &Entry, rest: &[String]) -> bool {
    let flags = flags(entry);
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        if arg == "--help" {
            return true;
        }
        if flags.iter().any(|(name, value)| *value && name == arg) {
            args.next();
        }
    }
    false
}

/// The family's synopses, for a word it doesn't know.
fn family_text(family: &[&Entry]) -> String {
    let first = family[0].command.split(' ').next().unwrap_or_default();
    let mut text: Vec<&str> = family.iter().flat_map(|e| synopsis(e)).collect();
    let more = format!("`cargo xtask {first} <subcommand> --help` says what one does");
    text.push("");
    text.push(&more);
    text.join("\n")
}

/// Every command's synopsis, in two parts: those you run, and those CI and
/// the bots run.
pub(crate) fn list() -> String {
    let mut out = String::from(
        "usage: cargo xtask <command> [<argument>...]\n\
         `cargo xtask <command> --help` says what a command does.\n",
    );
    for (runs, heading) in [
        (Runs::You, "You run these:"),
        (Runs::Ci, "CI and the bots run these:"),
    ] {
        out.push('\n');
        out.push_str(heading);
        out.push('\n');
        for entry in ENTRIES.iter().filter(|e| e.runs == runs) {
            for line in synopsis(entry) {
                out.push_str("  ");
                out.push_str(line.trim_start());
                out.push('\n');
            }
        }
    }
    out
}

/// What one command, or a family, says with `--help`.
fn help_of(args: &[String]) -> Stop {
    match find(args) {
        Found::One(entry, _) => Stop::Help(entry.text.to_owned()),
        Found::Family(family) => Stop::Help(family_text(&family)),
        Found::Unknown => unknown(args),
    }
}

fn unknown(args: &[String]) -> Stop {
    let command = args.first().map_or("", String::as_str);
    Stop::Refused(format!("xtask: unknown command ({command})\n\n{SEE_HELP}"))
}

/// Reads `args` (after `cargo xtask`) before any command runs: `None` when
/// the command may run, else what to print instead.
pub(crate) fn check(args: &[String]) -> Option<Stop> {
    match args.first().map(String::as_str) {
        None => return Some(Stop::Refused(list())),
        Some("help" | "--help") if args.len() == 1 => return Some(Stop::Help(list())),
        Some("help") => return Some(help_of(&args[1..])),
        _ => {}
    }
    match find(args) {
        Found::Unknown => Some(unknown(args)),
        Found::Family(family) if args.get(1).is_some_and(|a| a == "--help") => {
            Some(Stop::Help(family_text(&family)))
        }
        Found::Family(family) => {
            let (what, argument) = match args.get(1) {
                Some(word) => ("unknown subcommand", word.as_str()),
                None => ("needs a subcommand", "none given"),
            };
            Some(Stop::Refused(format!(
                "{}: {what} ({argument})\n\n{}\n\n{SEE_HELP}",
                args[0],
                family_text(&family)
            )))
        }
        Found::One(entry, words) if asks_help(entry, &args[words..]) => {
            Some(Stop::Help(entry.text.to_owned()))
        }
        Found::One(entry, words) => unreadable(entry, &args[words..])
            .map(|(what, argument)| Stop::Refused(refusal_of(entry, what, &argument))),
    }
}

fn refusal_of(entry: &Entry, what: &str, argument: &str) -> String {
    format!(
        "{}: {what} ({argument})\n\n{}\n\n{SEE_HELP}",
        entry.command, entry.text
    )
}

/// The one message for arguments a command couldn't read (`args` after
/// `cargo xtask`): the command, `what` was wrong, the arguments it read,
/// then that command's entry alone.
pub(crate) fn refusal(args: &[String], what: &str) -> String {
    match find(args) {
        Found::One(entry, words) => {
            let rest = &args[words..];
            let shown = if rest.is_empty() {
                "none given".to_owned()
            } else {
                rest.join(" ")
            };
            refusal_of(entry, what, &shown)
        }
        Found::Family(_) | Found::Unknown => match check(args) {
            Some(Stop::Refused(text)) => text,
            _ => format!("xtask: {what} ({})\n\n{SEE_HELP}", args.join(" ")),
        },
    }
}

#[cfg(test)]
mod tests;
