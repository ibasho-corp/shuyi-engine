---
id: "3357"
title: "A web build at a link: `shuyi publish` puts a game's web build on itch.io or the game's GitHub Pages and answers its URL, and a Pages job in the template, every place off until the developer picks it"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 3357 — A web build at a link

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [21:43] and [37:46]: one link, a new version on it about every ten minutes, and a way back.

**Nick input, decision:** which home comes first? Recommended: Cloudflare's static hosting (free, and no bill by traffic for static files), with itch.io beside it. The developer makes the account and signs in; we never read a key.

- "runs `check` and `check --target web` first, and refuses … on any error" becomes "runs both and prints what they find as warnings; only a failed build stops a publish". What keeps secrets in still stops one: `crates/cli/src/export/paths.rs` (a path of the developer's PC in the web build) and `no_debug_features`. Tests: a planted home path and `debug-tools` are each refused.
- Strike `--to pages` and the template's `pages.yml`, for a later ticket.

Steps to add:

a. `--to cloudflare --name <name>`: a release build, then the developer's own `wrangler deploy` on `web.dist`. A missing `wasm-opt` is a warning here.
b. The answer is `{place, url, version, previous, bytes, warnings}`. `--back <version>` puts an older one back.
c. Nothing uploads until `shuyi.ron` names the place, and the MCP tool is marked open-world, so a client asks the person. While it waits for the yes, the answer also names 4910's free link.
d. `--off` takes the page down and keeps its name; the next publish puts it back at the same `url`. He needed that the same evening, when his game cost more than he liked.
e. `--like <other game's folder>` copies the place from its `shuyi.ron`, never a key, and asks only for the new name: the second game should cost one sentence.
f. `--status` fetches the page and answers up or not, and which version.

**Done when**, besides the criteria below: two publishes of a changed game give the same `url` (test with a fake `wrangler`), and one real run is timed in the notes. Aim: from upload to live within 45 s, with the release build's seconds reported beside it (about 4 minutes in our trial, on a busy PC). **Guard:** the same-`url` test, and one that a warning never blocks.

## Context

Wanaka, Rosebud and Phaser's Game Agent each end with a link anyone can open
and play (Wanaka: "one-click compile produces a browser link", publishing
costs zero tokens; `docs/research/2924-agentic-engines.md` (Part 2, Wanaka) row 28; Rosebud one-click web publish,
`docs/research/2924-agentic-engines.md` (Part 3, the field) §8). Shuyi has the pieces but no step that ends in a
link:

- `shuyi export web` (3004, done) writes `dist/export/web/<program>-<version>-web.zip`
  with `index.html` at its root (`crates/cli/src/export/web.rs`).
- 3050 (done) and 3406 (done, ADR-0133) release from a pushed `v*` tag in CI,
  and push to itch.io with butler when the repository sets `ITCH_GAME` and the
  secret `BUTLER_API_KEY`. Nothing runs from the developer's own machine, and
  no answer says the URL.
- The game template's workflows are `ci.yml`, `export.yml` and `release.yml`
  (`templates/shuyi-default/base/.github/workflows/`). Only the engine's own
  `pages.yml` publishes to Pages, for its examples.
- 3052 (open) writes notes on hosting a web build; 2528 (open) serves it on
  localhost or the LAN.

A jam game today needs a GitHub repository, a tag, a variable and a secret
before anyone can play it, and the agent never learns the address. An agent
that made the game in an hour should be able to say "here is the link".

Nick decided on 2026-11-18 (`docs/decisions.md`, *a release publishes nowhere
until the developer picks where*): "we should absolutely not publish to public
github pages by default". So nothing here publishes unless the developer names
the place, each time (`--to`) or once (the repository variable).

Pages builds in CI, from a pushed commit, not from the folder the agent
tested. So `--to pages` has to refuse work that isn't pushed, or an older
game goes up under the version just checked. What this ticket says of
GitHub's side is from its documentation, not tried here; step 4 tries it.

Amended 2026-12-22 (audit): `--to pages` refuses what CI wouldn't build and
a repository with Pages off, follows its own run, and answers from that
run's result.

## Nick input

None. Every place is the developer's own account (itch.io, GitHub), free, and
off by default. The engine runs no service and holds no key. The session asks
once, while it works, whether it may make a scratch repository for step 4's
real run; a no doesn't stop the ticket.

## Scope

**In:**
- **`shuyi publish --to itch --game <user/game> [--channel web] [--dry-run]`**,
  a contract operation (CLI and MCP):
  - runs `check` and `check --target web` first, and refuses (`SH2xxx`, the
    check's own codes) on any error: no broken build goes up;
  - runs the web export (`export web --release`, the same code path), unpacks
    the zip into `dist/publish/itch/web/`, and runs `butler push
    dist/publish/itch/web <user/game>:<channel> --userversion <version>
    --if-changed`, the version as `export --plan` reads it;
  - `butler` is the developer's (MIT, `github.com/itchio/butler`), found on
    `PATH`, logged in with `butler login` by the developer. Missing: `SH1003`
    naming the install page and `butler login`. The engine never reads, asks
    for or stores the key;
  - then `butler status <user/game>:<channel>` until the build is processed
    (at most 120 s, then a limit line), and the answer's `url` is
    `https://<user>.itch.io/<game>`, with `channel`, `version`, `bytes` and
    `checked: true` when butler reports the build live;
  - the answer's `limits` always says, once, that the page's "playable in the
    browser" setting is set by hand on itch.io the first time (3050's README
    text), and that the page is the developer's to make public;
  - `--dry-run` exports and checks, names the command it would run, and
    pushes nothing.
- **`shuyi publish --to pages [--dry-run]`**:
  - needs `gh` (already a `doctor` row, `crates/cli/src/contract/doctor.rs`)
    and a GitHub remote; reads `gh repo view --json
    visibility,nameWithOwner,defaultBranchRef`;
  - refuses (`SH1002`), before it starts anything, each with the command
    that fixes it:
    - a dirty tree, a branch other than the default one (GitHub's
      `github-pages` environment lets only that one deploy, by default),
      or a `HEAD` that isn't the default branch's head on GitHub;
    - the repository variable `PUBLISH_ON_PAGES` not `true` (`gh variable
      set PUBLISH_ON_PAGES --body true`), so Pages is never turned on by
      accident;
    - Pages off: `gh api repos/<o>/<r>/pages` answers 404, or its
      `build_type` isn't `workflow` (`gh api -X POST repos/<o>/<r>/pages -f
      build_type=workflow`). The variable alone doesn't turn Pages on, and
      the deploy would fail;
  - runs `gh workflow run pages.yml --ref <default branch>` and finds that
    run's id: from what `gh` or the dispatch API answers, if the current one
    answers it (check first), else by a `request` input the workflow echoes
    in its `run-name`. Then `gh run watch <id> --exit-status`;
  - the answer's `url` is the `html_url` of the Pages answer above, its
    `commit` the one published, and `checked: true` when that run ended in
    success. A page that answers 200 proves nothing: it may be the older
    game;
  - a private repository gets a limit line: Pages there needs a paid GitHub
    plan, and the run's own error is passed on as it is.
- **The template's `pages.yml`** in `templates/shuyi-default/base/.github/workflows/`:
  - `on: workflow_dispatch` and `push: tags: ["v*"]`; each job has `if: ${{
    vars.PUBLISH_ON_PAGES == 'true' }}`;
  - a tag deploys only if the `github-pages` environment allows it, and the
    one GitHub makes allows the default branch alone. The base's README
    gives the commands that add a rule for `v*` tags to it (its
    `deployment-branch-policies` in GitHub's API), and `shuyi publish`
    needs none. Not `workflow_run`, which zizmor flags as a dangerous
    trigger;
  - job `export` calls the base's `export.yml` with `target: web`;
  - job `deploy` downloads `package-web`, unzips it, uploads it with
    `actions/upload-pages-artifact` and deploys with `actions/deploy-pages`
    (both MIT; pinned by SHA as 2011's `check-pins` wants), in the
    `github-pages` environment, with `pages: write` and `id-token: write` on
    that job alone and `contents: read` at the top; the step summary names the
    URL;
  - every rule 3050 lists for the base's workflows holds (no `${{ }}` in
    `run:`, `persist-credentials: false`, no cache on tags); zizmor and
    actionlint pass in the `templates` job.
- **MCP:** the tool `publish` in `crates/cli/src/mcp.rs`, annotated
  `readOnlyHint: false`, `destructiveHint: false`, `openWorldHint: true`, its
  description saying it makes the game reachable by anyone with the link, so a
  client asks the person first.
- **The skill** `skills/shuyi-ship/SKILL.md`: a section "A link to play": ask
  the person before publishing and which place; `--dry-run` first; read `url`
  and `checked` from the answer; never type a key.
- **Docs:** `docs/contract.md` (the `publish` row and its codes), the base's
  `README.md` and `AGENTS.md` *Releasing*, the book's chapter 9
  (`site/content/learn/book/targets-and-export.md`).
- **The box pusher's last step** (`site/content/learn/book/box-pusher/10-ship.md`,
  *Put it on Pages*) becomes the exact commands, from a game with no
  repository (step 1 makes it with `--no-github`) to a link that opens,
  with what each prints. Today it says to publish `dist/web/` "by a
  workflow that builds it or by pushing the folder to a branch", and gives
  no steps for either. **Either order with 2898:** if 2898 is done, its
  short route by hand is there: replace it; if not, write the section, and
  2898 leaves it.
- **Either order with 3410:** if 3410 is done, add GitHub Pages to its places
  (its amended Scope: the variable, Pages turned on, and the `v*` tag rule),
  and name `shuyi repos` in the refusals above; if not, nothing to do (3410
  adds it when it lands).
- **From 3052 (done):** the README's *Putting a web build online*
  section links `shuyi publish` once it exists; add that link.

**Out (do not do):**
- Any service the engine runs, or a domain of ours (Q11; 2807 is parked).
- Installing butler or `gh` for the developer, or reading their keys.
- Desktop channels on itch.io from the local op (3050's CI does them).
- Steam, GOG, Epic (3321–3323).
- Store pictures (3493) and remix links (3496).
- Touch controls on phones (2407, parked).

**Estimated size:** about 1,400 lines (code 600, tests 500, workflow 100, docs 200).

**Split:** past 1,000 lines, split off `--to pages` and `pages.yml` into a new
ticket; `--to itch` stays here.

## Implementation steps

1. Read ADR-0114 and ADR-0133, `crates/cli/src/contract/export.rs`,
   `crates/cli/src/export/web.rs`, and how `doctor` and `repos` run outside
   programs through a probe/runner their tests fake. Write an ADR
   (`write-adr`): a local publish op; places named each time; no keys read.
2. Add `crates/cli/src/contract/publish.rs` with `Publish { to: Place,
   game: Option<String>, channel: String, dry_run: bool }` and
   `PublishAnswer { place, url, version, commit, bytes, checked, limits }`
   (`#[non_exhaustive]`, schema'd like the other answers). Register `publish`
   in the contract's dispatch and usage text (`crates/cli/src/lib.rs`
   `CONTRACT`).
3. The itch path: check, export, unpack (reuse `crates/cli/src/export/archive.rs`),
   run butler through the faked runner, poll status, build the answer.
4. The Pages path: the refusals, then the `gh` calls through the same
   runner, the run's id, the watch, the URL. The fakes prove only the
   command lines, so run it once for real on a scratch repository, made
   only with Nick's yes (as 3406's was), and correct what this ticket
   says of GitHub where it differs.
5. `pages.yml` in the base part; the `templates` job runs actionlint and
   zizmor over it; the test that keeps the engine's `export.yml` equal to the
   base's still passes.
6. The MCP tool and its annotations; `doctor` gains an optional `butler` row
   (like `gh`, not required).
7. The skill, the docs, the book.

## Acceptance criteria

- [ ] `shuyi publish --to itch --game a/b --dry-run` on a fresh `grid` game
      exports, checks and names the butler command, and runs nothing else.
- [ ] With a faked butler, the answer's `url` is `https://a.itch.io/b` and
      `checked` follows the faked status.
- [ ] No butler on `PATH`: `SH1003`, naming the install page and `butler login`.
- [ ] A game with a content error is refused before anything is exported.
- [ ] `--to pages` without `PUBLISH_ON_PAGES` is refused and names how to set it.
- [ ] A dirty tree, an unpushed `HEAD`, a branch other than the default one
      and Pages turned off are each refused before the workflow is started.
- [ ] The answer names the published commit, and `checked` follows the
      result of the run this call started, not another run's (a fake with
      two runs).
- [ ] One real `--to pages` on a scratch repository is linked in the
      completion notes, or they say Nick didn't want one.
- [ ] A made game's `pages.yml` passes actionlint and zizmor, and its jobs are
      skipped when the variable isn't `true`.
- [ ] Someone who made the box pusher with step 1's command reaches a
      playable link from step 10's page alone (walked through once, said
      in the completion notes).
- [ ] Nothing in this ticket publishes anywhere unless `--to` names a place.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the argument parsing, the answer's schema, the URL from `user/game`,
  the version from `app.version`.
- Integration: the faked runner records the exact butler and `gh` command
  lines for each path; a status that never turns live ends with the limit
  line after the timeout (a fake clock).
- Snapshot: the answer JSON for both places; the `templates` job's
  actionlint run over `pages.yml`.

## Completion notes
