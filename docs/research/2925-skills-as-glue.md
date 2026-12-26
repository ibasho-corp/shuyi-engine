# Others' agent skills, as the loop's glue

Research for ticket 2925. It was written **2026-12-03** by ten research
agents in one session, at engine commit `e0d72d04`. Five agents read the
collections, one mapped the studio as it stands, two designed Nick's two
picks, one built the table below, and one checked the others against
the sources. Each collection was read at the commit named below,
through the GitHub API or a shallow clone in the session's scratch
folder. Nothing from a clone was run, and nothing was installed in this
repository.

**What was asked.** Nick, 2026-12-02 (`docs/decisions.md`, *the
studio's layers serve the engine too*), asked for a "nice looping
infra", taking ideas from Lauren Tan's and Matt Pocock's skills "without
outright stealing". In this ticket's session he added two picks:
Pocock's grill-me "on a loop", and Lauren Tan's formal verification.
He also asked to "study all avenues of theirs (and i.e. gstack, or
everything claude code)". So gstack and Everything Claude Code are read
here in full, not in one line each as the ticket's *Out* said. That is a
recorded deviation.

**The rule for this report.** Every idea is written in our own words.
No skill's text, example or heading is copied, and a skill's name
appears only to say where an idea was seen. Our own names avoid the
sources' coined words: the studio's version of the question interview
is called the *question pass*, not anything built on "grill". An idea
seen only in a collection whose license is not on ADR-0002 §8's list is
named and not used.

**How to read the verdicts.**

- *build* means a new ticket, lettered in [§7](#7-the-build-tickets-for-sign-off).
- *edit NNNN* means a change to that open ticket's scope, made in the
  PR that writes the build tickets.
- *skip* means the studio already does it, does it better, or it does
  not fit, and the row says which.

## 1. The collections, at their sources

| Collection | Repository, commit read | License | Whose |
| --- | --- | --- | --- |
| Matt Pocock's skills | `mattpocock/skills` at `fe3b143d` (2026-11-30) | MIT | His. 40 skills (the ticket said about 36): 27 ship in the plugin (20 engineering, 7 productivity), 9 are in-progress betas and 4 are frozen. One section of the `pr` skill is credited to Dex Horthy's `show-me` (`humanlayer/skills`, MIT). |
| Lauren Tan's pstack | `cursor/plugins`, folders `pstack/` and `harness/pstack/claude-code/`, at `ee0b0d82` (2026-12-03) | MIT, per folder (`pstack/LICENSE`, Copyright 2026 Lauren Tan). The repository has no root license. | Hers: 172 of the commits touching `pstack/` are by `poteto`. Three are by Cursor's agent, and three one-line fixes are by other people. None of those adds a skill. |
| Lauren Tan's own repositories | `poteto/noodle` at `82d2921c`; `poteto/brainmaxxing` at `ec4d8e43`; `poteto/how` at `b1ef4296`; `poteto/verification-skill-example` at `d5abe70d` | MIT, MIT, MIT, **no license** | Hers. noodle also carries copies of other people's skills (`frontend-design`, `skill-creator`, `react-best-practices`), which are not hers and are not used here. `verification-skill-example` is named only. |
| gstack (Garry Tan) | `garrytan/gstack` at `10de133d` (2026-12-03) | MIT. Its `NOTICE.md` credits Apache-2.0 and MIT sources, all permissive, pstack among them. | His. 62 skills plus a router; the default install is ten of them. |
| Everything Claude Code (ECC) | `affaan-m/ECC` (the old name `affaan-m/everything-claude-code` redirects) at `4adeee67` (2026-11-20) | MIT. Eight supply-chain skills are Apache-2.0. `osint-investigation` is CC-BY-SA-4.0, **not permissive**, and named only. | Affaan Mustafa's, with 59 skills of other origin. Its `context-and-decisions` skill is adapted from Pocock's `domain-modeling` (MIT, credited in the skill's own files). |

**Lauren Tan's work: hers and others' ports.** Her pstack is ported
widely, and the ports are not hers:

- multi-harness ports such as `michael-denyer/pstack-claude`,
  `ericlitman/open-pstack` and `ahmedbenaw/pstack`;
- Claude Code ports such as `adjohn/pstack`, `PickleBoxer/pstack` and
  `alexanderop/pstack-claude`;
- Codex, Pi and T3 Code ports such as `Aqua-123/pstack-for-codex`,
  `kkgogogo17/pi-pstack` and `creedants/pstack-t3`.

All of these that were checked are MIT. Some others carry no license or
a custom one (`iap/pstack-hermes`, `icedrop-lab/pi-pstack`), and those
are not used. gstack restates some of her principles and ports two of
her scripts, with credit. Only `cursor/plugins` and her own
repositories are used as sources here.

## 2. What the sources show about the thesis

The ticket's premise is that what these collections make a command the
user calls, the studio should do on its own. gstack has measured that
move, on its own evaluation suite (`garrytan/gstack-evals`, MIT):

- **A short line injected into the prompt that names the workflow to
  load beats a well-written skill description.** With the line, the
  skill loaded in 58 of 60 sessions; without it, in 0 of 60. Rewriting
  the descriptions alone changed nothing (0 of 80).
- **A child agent loads a skill only when its prompt starts with the
  typed command.** Unattended runs that only mentioned the skill used
  it in 0 of 60 sessions.
- **A stop hook that blocks ending until the declared outputs exist
  made the review's specialist readers run every time.** All 66
  sessions ran them, 42 of those only after the hook blocked them once.
  gstack measured the hook and the review together, not as a randomized
  comparison.
- **gstack also cut skills that lost to a plain prompt.** Its debugging
  skill showed no gain at about 43% more cost, and its security skill
  found fewer advisories than a plain request.

So the habits worth borrowing are the ones the loop attaches by
itself, and each needs a way to show it earns its cost (row 63).

## 3. What the studio already does better or differently

Each of these makes a skill in the collections unnecessary here:

- **Compaction is harmless, not summarised.** The loop's state lives in
  the repository and the journal, so a worker rebuilds from one
  `status` call, and a state-changing call after a compaction is
  refused until the rules are read again (ADR-0187 §4; 3573, 3705–3708).
  The collections' handoff, checkpoint and session-save skills are
  user-called stand-ins for this.
- **Which work runs together is a pure Rust function** with a typed
  reason for each held item and golden tables on wasm32 (3701). In the
  collections, a model reads the ready set or a prose scheduler composes
  it (Pocock's `implement-spec`, Tan's noodle).
- **Collisions are predicted, not only avoided.** Footprints come from
  ticket text (3567), pairs are scored (3568), weights are learned
  weekly (3571, 3599), and blockers are doubted (3570, 3720).
- **Claims and ids are compare-and-swap git refs** (3564, 3572, 3703),
  so two clones never take one ticket or one number.
- **Questions are routed per control level with provisional
  decisions.** Work goes on assuming an answer, and a different answer
  reopens only the work that assumed it (3712). The collections either
  block or pick for the user.
- **Taste is learned from outcomes** (3715). gstack needs the user to
  say "stop asking me that".
- **The rules that must hold live in git hooks and the CLI**, so no
  harness can switch them off (ADR-0187 §6). The collections' guards
  are vendor hooks only.
- **The floor holds at every level**: money, accounts, publishing,
  licenses and anything that leaves the machine (3712).
- **"Fix the class, leave a guard" is a lint** (the `Guard:` line,
  3574). The collections say it in prose.
- **The validator never sees the builder's transcript**, and a game's
  failure is a replay id and a tick (3714), not a screenshot.
- **Briefs name paths on purpose**, because footprints are predicted
  from them (3567). Pocock's rule of no paths in a ticket would break
  that.
- **Messages are addressed by claims and footprints**, and a concern
  holds the commit (3729–3731).
- **No telemetry, no daemon, no watcher** (ADR-0187 §8). ECC's
  always-on observer and gstack's telemetry are left out on purpose.
  Every automatic row below runs on the conductor's own tick, in a hook,
  or as a sampled item.

## 4. The question pass: Nick's "grill on a loop"

**What the source does.** Pocock's `grill-me` and `grill-with-docs` are
thin wrappers, called only by the user, that load a shared interviewing
skill. That skill:

- treats the subject as a tree of decisions, each hanging below the
  ones it depends on;
- has asked in rounds, not one question at a time, since a recent
  change: each round holds every open decision whose parents are
  settled, numbered, each with the agent's own suggested answer
  (CHANGELOG: about thirteen questions in about three rounds);
- sends what the code or docs can settle to a lookup subagent instead
  of asking;
- ends only when nothing is left open and the user has confirmed the
  shared picture;
- has no cap on questions: a very long session is a sign the scope
  should be split.

The source admits its weak points:

- the model guesses which questions are ready;
- weaker models skip the confirmation;
- a skill that names another doesn't reliably load it;
- answers that become neither a glossary entry nor a decision record
  live only in the chat;
- inside other flows, the agent sometimes answers its own questions;
- an interview nobody answers yields the agent's view, not the owner's.

**What the studio does instead, with nobody calling it.** The question
pass turns a subject (a brief, a goal, a ticket) into a tree of
question nodes, held as data:

- **Each node holds** an id, the nodes it needs, a kind (fact,
  technical, product, or look-and-feel), the recommendation (3715's
  stored prediction), and, once settled, who settled it (a document, the
  agent, Nick, or held) and where the answer is written.
- **Two pure functions in `shuyi-work`**, golden-tested like the rest of
  the planner, give the askable nodes and whether the tree is closed.
  That replaces the model's guess (the first admitted weak point).
- **The planner holds an item whose tree is not closed** at its current
  inputs, so the confirmation is a state, not a sentence a model may
  skip (the second).

The pass fires on its own:

1. When a ticket is written: a fresh agent given only the ticket and its
   context pack (3706) lists what it would have to ask. This makes
   `write-ticket`'s "a model can finish it without asking" a test.
2. When a course is set (3732): a cheap sweep looks only for product
   questions, so they reach Nick while other work runs.
3. When a worker picks a ticket (`work-ticket` §0), beside the stale-name
   check whose lookups it reuses.
4. When a game's brief arrives or changes (3719), before items are
   written.
5. When a worker reports a new question (3708).

The pass settles each node in a fixed order:

1. A **fact** goes to a cheap lookup agent and must cite where it was
   found. A fact with no source is invalid.
2. A node a **standing decision** covers (decisions.md, ADRs, 3516's
   standing rules, a game's `taste.ron`) is cited, never asked again.
3. A **technical** node is the agent's to decide (AGENTS.md). It goes
   into the ticket, and into an ADR when it meets `write-adr`'s bar.
4. A **product** node is routed by 3712. On the engine it always goes to
   Nick through `ask-nick`: at most three at a time, the ones that free
   the most work first, each with a default he can take in one word.
   The agent can never settle one: that is a lint and a unit test, and
   it closes the source's last two weak points.
5. A **look-and-feel** node is not asked in words. It gets a clip or
   comparison (3713) attached.

**In hands-off mode** (3732), facts and technical choices still run.
Product nodes are held, never assumed. Their dependents wait and the
rest goes on, and the end report lists each held node with what it
would free.

**A deliberate departure.** Pocock's notes reject interviewing through a
structured picker, because pickers steer toward canned choices. This
studio keeps `ask-nick`'s picker for Nick, because his questions are
choices between real options with costs, and "Other" stays open. The
technical interview never reaches a picker.

**Cost.** One pass is a fresh reader plus two to six lookups, about
50–150k tokens and a few minutes. It runs beside other work, and it is
skipped until the ticket's governing inputs change. The goal is zero
questions to Nick on most engine tickets.

## 5. Formal verification: Nick's Lauren Tan pick

**What she published** (in pstack, MIT): three skills, all hers and all
called only by the user.

- **The first writes a project-local verification skill.** It picks the
  promise whose break costs most and which tests seldom reach. It
  chooses the tool by the question:
  - an exhaustive model checker over a small model for bad orderings,
    TLA+ by default;
  - a verifier on the code itself for per-input claims;
  - generated-input testing of the real code when no verifier exists;
  - a proof only for claims that must hold at every size.

  Each property must be shown failing on a deliberately broken copy of
  the code, and the check must re-run with one command.
- **The second keeps such a check honest as the code moves.** The
  danger she names is a model that still passes but describes code that
  no longer exists. The skill sorts each change to covered code by its
  effect, and updates the model from the code.
- **The third is a TypeScript tool**, `statechart`. It runs a TLA+ spec
  through TLC, or audits a Lean 4 proof, and draws the result.

Coverage of her talk says her team checks cross-device notification
flows and proves properties of a list library, and that it found real
bugs. No blog post or paper by her on the subject turned up.

**What Shuyi takes, and why most of her upkeep is not needed here.**
Her tools check a hand-written model in a second language, and the
model drifts from the code. Shuyi's core is pure and deterministic
(ADR-0002), and so is the planner (ADR-0187 §2). So the studio checks
the **real** functions, and drift mostly can't happen:

- **One principle, to record in an ADR.** Verify the real pure code,
  never a second-language model. Where code touches the outside world
  (git refs, files, processes), keep its decision in a pure function,
  explore every order of events with a small model whose steps call that
  function, and test each assumption about the outside world once
  against real git. A counterexample is then a real input: a command
  line, a replay, an event order.
- **A state-invariant search in `shuyi-core`**, beside `solve`. It runs
  the same breadth-first search, with the same `state_hash` dedup and
  limits, but takes a predicate over states. It returns the shortest
  command line that breaks the predicate, or "holds within this bound".
  It is `no_std`, and runs on wasm32 and on Windows GNU.
- **A protocol harness.** It writes each studio protocol as a
  turn-based "game" whose moves are each worker's next step, plus crash,
  restart and network loss. Five protocols get it:
  - claim refs (3572, 3703);
  - the journal's append (3703);
  - the land lock (3704), which modelling already shows needs a
    stale-lock rule it doesn't state;
  - read-id expiry (3705);
  - ownership and concerns (3730).

  3712's routing table and the planner's properties (3701) are checked
  exhaustively over their small domains.
- **"Seen failing" for every guard.** A new guard or acceptance test
  counts only after it fails at the merge base or on a planted break.
  This is the missing half of AGENTS.md rule 14 (row 16).
- **An `Invariant` acceptance kind for games** (3710), checked by the
  search, and checked again ten times deeper by the milestone validator
  (3714). A failure is a replay and a tick.

**Tools, their licenses, and Windows GNU.** Shuyi already uses
`proptest` (MIT OR Apache-2.0), and `core::search` is its own. Those two
cover everything above with no new dependency. The rest:

| Tool | License | On Nick's machine (GNU, no MSVC) | Verdict |
| --- | --- | --- | --- |
| proptest-state-machine | MIT OR Apache-2.0 | yes, pure Rust | optional, for long random event sequences |
| Stateright | MIT | pure Rust, expected to build (not tried) | fallback only if a model outgrows the search |
| loom, shuttle | MIT; Apache-2.0 | yes | in-process threads only; later, for `shuyi-server` |
| Kani | Apache-2.0 / MIT, bundles CBMC (a 4-clause BSD variant, not on the list) | prebuilt for Linux and macOS only | no |
| TLA+ tools (TLC), Apalache, Quint | MIT; Apache-2.0 | need a JVM or Node | no: a second language, and the drift she maintains against |
| Lean 4 | Apache-2.0 | Windows builds exist | no: none of our properties needs a proof at every size |
| Verus | MIT, needs Z3 | GNU host unconfirmed | no |
| Creusot, Prusti | LGPL-2.1; MPL-2.0 | — | not permissive, named only |

**Cost.** The checks are cargo tests and one xtask, so they spend no
tokens. A ticket with a "never", "always", "at most" or "after a crash"
promise writes a property instead of an example test, roughly 10–30%
more test time on those tickets only. The "seen failing" check is one
extra CI build of the touched crates at the merge base. It runs in CI,
never on Nick's machine (ADR-0166).

## 6. The table: one row per idea

Each row is one idea in our words, with where it was seen. *Layer* is
the studio layer it fits:

- **planning**: from a brief or a goal (3719, 3732);
- **worker**: the `work-ticket` skill;
- **questions**: 3712;
- **validator**: 3714;
- **messages**: 3730 and 3731;
- **floor**: ADR-0187 §6;
- **retro**: the `retro` skill;
- **tickets**: `write-ticket`.

*On its own* says how it runs without being called. *Cost* is per
ticket unless it says otherwise. P is Pocock, T is Tan, G is gstack and
E is ECC.

### Planning and questions

| # | Idea | Seen in | Layer | On its own | Cost | Already in the studio | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Open questions form a dependency tree; each round sends every question whose parents are settled, each with a suggested answer; a very long session means the scope should split | P grill-me, grilling, grill-with-docs, loop-me, wayfinder, triage; G office-hours, spec, plan-ceo-review; E intent-driven-development, product-lens, prp-prd | questions | CLI step at the five moments in §4 | ~50–150k tokens a pass, beside other work | `ask-nick` caps at three; 3712 batches; nothing walks a tree | build A |
| 2 | Look up facts and cite standing answers before asking anyone | P grilling, domain-modeling; G captain; E inherit-legacy-style | questions | the pass's first two steps | a few thousand tokens a question | AGENTS.md keeps technical questions from Nick; 3715 predicts | build A |
| 3 | The interview ends only with nothing open and an explicit confirmation, held as a state | P grilling, loop-me | planning | planner holds an unclosed item | none | 3719's plan approval, 3732's sign-off items | build A (only "nothing open" is new) |
| 4 | Questions talk can't settle (look, feel) get a prototype or a clip | P grill-me, prototype; T Prototype playbook | questions | the pass's last step | one clip; a prototype item rarely | 3713 clips; no automatic route | build A (clips); prototype items later |
| 5 | Each answer is written where it belongs at once, linked to the boxes and tests that carry it; Nick's asks are tracked as covered, offered or ruled out | P domain-modeling, to-spec; G spec | questions | answer event lists what it changed; 3714 checks it | a link list | `ask-nick` records verbatim and updates tickets | build A |
| 6 | Questions carry a stable id; answers by number; one word takes all defaults | G decision-brief format, autoplan; P grilling | questions | question format | none | `ask-nick`'s shape lacks the id | build A |
| 7 | Readiness read: a fresh agent sees only a new ticket and its pack and lists what it would ask | P to-tickets, triage; E blueprint; T refine | tickets | last step of `write-ticket` | 10–20k tokens a new ticket | `write-ticket` aims for it; never tested | build A |
| 8 | Interviews through a structured picker push toward canned answers (P's notes reject them) | P `.out-of-scope` notes | questions | — | — | `ask-nick` uses a picker | build A: keep the picker for Nick, as a recorded departure |
| 9 | A goal with no tickets becomes a spec, then slices with edges, deduped against past work, each given the readiness read | P to-spec, to-tickets, wayfinder; E blueprint, ralphinho, plan-orchestrate | planning | plan step when a course names no tickets | once per goal | 3732's *Out* leaves it to a later ticket | build B |
| 10 | Thin end-to-end slices; a wide change as add-new, move callers in batches, remove-old | P to-tickets, tdd; T sequence-verifiable-units, migrate-callers | tickets | wording the plan step follows | none | size estimates, split points, ADR-0150/0151 | build B (wording) |
| 11 | Planning tickets typed (research, prototype, interview, task) and marked human or not; unclear areas stay loose until answers come | P wayfinder | planning | the course keeps loose areas as data | none | `type:`, `nick_input:` | build B |
| 12 | Before planning, reproduce, search for what exists, and check past rejections | P triage, `.out-of-scope`; E search-first, repo-scan | planning | plan step | a few thousand tokens | `write-ticket`'s claim checks, 3570 | build B (only the decisions.md rejection lookup is new) |
| 13 | Research questions go to background agents while planning goes on | P research, wayfinder; E deep-research; T how, why | planning | plan step | 3–5 agents per item (3733) | research tickets | build B |
| 14 | Human-only steps handed over as a staged script or a short questionnaire | P wizard, its HITL template, to-questionnaire | questions | Setup items render as a checklist | only such tickets | 3732 Setup items | edit 3732 |
| 15 | Playtest feedback asked as moments, not opinions | G human-playtest notes | questions | designer-level wording | none | none | edit 3712 |
| 16 | A run never waits on a person; who can answer decides what is asked | P triage, software-factory; G session kinds | questions | — | — | 3712's provisional decisions, 3732's hands-off | skip |
| 17 | One-way and two-way doors | G question hooks, plan-tune; P pr | questions | — | — | the floor at every level | skip |
| 18 | Each open point classed mechanical, taste, or a challenge to the owner | G autoplan | questions | — | — | 3712's classes and routes | skip |
| 19 | The user opts out of a question kind | G plan-tune, question hooks | questions | — | — | 3715 learns from outcomes | skip |
| 20 | Async review of an artifact in its own view | E plan-canvas | questions | — | — | 3731, 3705; the app is 3718 (parked) | skip |
| 21 | A prose scheduler composes each ticket's pipeline | T noodle and its skills | planning | — | — | 3701 decides by pure function | skip |
| 22 | Ready-set dispatch, claim first, one controller merges | P implement-spec, chief-of-staff; G captain; E ralphinho, ecc2; T Autopilot, swarm | planning | — | — | 3701, 3572, 3704, better | skip |
| 23 | Each parallel lane writes its own surface | G ETHOS, captain; T separate-before-serializing; E parallel-execution-optimizer | planning | — | — | ADR-0187 §1, 3564, 3565, 3567 | skip |
| 24 | Repeated failures narrow and retry a unit | T noodle (after two failures) | planning | — | — | taken in row 43 | skip |

### The worker's ticket

| # | Idea | Seen in | Layer | On its own | Cost | Already in the studio | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 25 | A fixed first move per kind of change: a bug starts red, a behaviour change edits tests first, a refactor proves green first | E orch-* skills; P tdd; T bug-fix and refactoring playbooks | worker | sections the pack attaches by `type:` | none | the listed tests; no order | build F |
| 26 | Size decides how many phases run | E orch-pipeline; T multi-phase plan | worker | from `effort:` and the size estimate | saves tokens | `effort:`, the size lint | build F |
| 27 | The loop, not the user, picks the workflow and attaches it | G route hook (58 of 60), proactive mode; P invocation notes, ask-matt; E common rules; T poteto-mode | worker | the pack (3706) attaches sections by ticket kind | none | `work-ticket` relies on its description | build F |
| 28 | A spawned agent's prompt starts with the typed skill command | G unattended notes (0 of 60 otherwise) | worker | how 3708 starts a worker | none | none | edit 3708 |
| 29 | On a bug: a fast, deterministic command that shows the symptom, run before any theory; shrink it; rank a few testable guesses; tag temporary logs; test where the bug really lives | P diagnosing-bugs; T bug-fix playbook, tdd; G investigate (cut); E introspection-debugging | worker | section on `type: bug`, and a lint asking the done notes for the command | bug tickets only | Guard: line, fix the class | build F, kept short (gstack cut its long version) |
| 30 | Several fresh designs under different constraints before a public interface or an ADR | P codebase-design; T arena, architect; E council | worker | when the footprint adds public API (ADR-0038) or an ADR is due | 60–120k tokens, those tickets only | none | build F |
| 31 | A metric ticket keeps or reverts each change and logs it | T hillclimb, autonomous run; E loop-design-check | worker | section on perf tickets | perf tickets only | acceptance boxes as the exit | build F |
| 32 | A reported bug enters with its reproduction attached | T benny automations; P triage | tickets | the bug field of row 29 | bugs only | `write-ticket`'s game requests | build F |
| 33 | A fresh agent reads the committed diff before the push, for correctness, needless code, and drift outside the ticket's *In* | E code-simplifier, change-impact; P code-review; G deslop-shared-libs | worker | §4 step | 30–60k tokens | CodeRabbit, after the PR | build G |
| 34 | The predicted footprint is compared with the actual diff | E plan-vs-actual | worker | CLI step | none | 3567 predicts; 3708 records the actual | edit 3708 |
| 35 | After two failed fixes on one check, test the belief behind them before a third | G ETHOS, qa; T attack-the-premise; E self-diagnosis | worker | the conductor counts repeated failures | stuck tickets only | none | build G |
| 36 | Liveness judged by commits and Progress lines; a stuck item saved, narrowed and retried on the stronger model of its pair | T Autopilot, show-me-your-work; E loop-operator, ralphinho; G escalation | planning | the conductor's own tick, no daemon | near zero | 3708 replaces a worker after a budget | build G |
| 37 | Spend admission and a count of failing MCP calls | G runaway-stopper, ship budget; E mcp-health-check | planning | `plan` admits against the cap; the worker report counts failures | none | 3719's spend cap, 3733's machine cap | edit 3719; build G (the count) |
| 38 | Status rows carry ages; a report opens with what failed, what is unverified and what changed outside the ask | G captain, preamble; T blast-radius, show-me-your-work | messages | fields in existing outputs | none | 3705 and 3708 outputs | edit 3705 and 3708 |
| 39 | One table maps each role to a model and effort; judges from another family | T setup-pstack; E model-route | planning | read by the conductor | none | model pairs, 3733 | edit 3733 |
| 40 | Prompt overlays per model, and byte caps on always-read text per model tier | G model overlays, loadouts | worker | — | — | 3513's reading budget | edit 3513 (evidence) |
| 41 | Nesting limits for subagents belong to the harness | P `.out-of-scope` notes | planning | — | — | 3733's cap | edit 3733 (a note) |
| 42 | One shared rule sheet each spawned worker reads | T worker notes; G preamble | worker | — | — | 3706's pack, AGENTS.md | skip |
| 43 | Bot review comments sorted, with learned dismissal patterns | T bugbot notes, babysit | worker | — | — | CodeRabbit triage (ADR-0174) | skip for now |
| 44 | Shortcuts logged with an upgrade trigger; a flaky-test ledger | G decision briefs, flaky notes | worker | — | — | 3549, 3554, `tools/flaky.ron` | skip |
| 45 | Writing for agents: sharp completion criteria, cut lines that change nothing | P writing-for-agents; T unslop; G write-skill | worker | — | — | 3513's caps | edit 3513 (guidance) |

### The validator and formal checks

| # | Idea | Seen in | Layer | On its own | Cost | Already in the studio | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 46 | A guard or acceptance test counts only after it has been seen failing at the base or on a planted break | P to-tickets, diagnosing-bugs; T formal and app verification skills, correct; E orch-fix-defect | validator | `cargo xtask tickets bites` in CI, a `work-ticket` section, a `Bites:` line | one CI build at the base | Guard: (3574); 2055 looks at mutants | build E |
| 47 | Pick the formal check by risk, and the tool by the shape of the question | T create-formal-verification, statechart | validator | the plan step adds a property line for "never / always / at most / after a crash" promises | tests only | 3701's three properties | build C and D |
| 48 | A counterexample is replayed in the real code and told as steps in the code's words | T statechart, maintain-formal-verification | validator | models call the real code, so this comes free | only on failure | replay and tick (3714) | build C and D |
| 49 | Upkeep when covered code moves | T maintain skills | floor | a lint ties each model's covered paths to its real-git cases | none | 3567's paths | build D (no per-check commit marker needed) |
| 50 | Deeper bounds in idle slots, filing what they find | the formal design here | validator | hands-off idle slots (3732) under the cap (3733) | CPU only | none | build I |
| 51 | A finding counts only when a run shows it; blocking only for real harm; a blocking verdict briefs the retry | T interrogate, blast-radius, adversarial-review; G review policy; E santa | validator | the validator's output schema | a rerun per claim | 3714 files fix tickets | edit 3714 |
| 52 | Extra reviewers chosen by what the diff touches, one from the other model family | G review, codex; E review-pr set, council | validator | footprint resources pick them | only when matched | the api job, CodeRabbit | edit 3714 |
| 53 | Tests sit at agreed public seams; flag tests of internals and expectations computed the way the code computes them | P tdd, codebase-design; T test-behavior; G test-audit | validator | a validator check | part of its run | `work-ticket` §3's rule on values | edit 3714 |
| 54 | A performance number is trusted only after set questions are answered from real runs | T benchmark-checklist, explain-the-number; G benchmark | validator | on perf boxes | perf tickets only | bench gate, budgets | edit 3714 |
| 55 | Before a release, an agent of another family follows the release notes on the exact build and finishes one real task | G first-use check | validator | once per milestone | one run | 3714's milestone validator | edit 3714 |
| 56 | A feature map per example game that the validator walks | T verification skills (`verification-skill-example` named only) | validator | per milestone | map upkeep | the MCP, replays | edit 3714 |
| 57 | Two separate reviews: against standards, and against what the ticket asked | P code-review; E santa; G review | validator | — | — | 3714 and CodeRabbit | skip |
| 58 | Approvals bind to content; a rebase that leaves the patch unchanged keeps the sign-off | T shipping, autopilot; G ship; E approval loop | validator | `land` compares patch ids | none | 3732 binds Nick's sign-off to the head commit on purpose | **ask Nick** (§7) |

### The floor's hooks and messages

| # | Idea | Seen in | Layer | On its own | Cost | Already in the studio | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 59 | Refuse destructive commands: parse each part of a Bash or PowerShell chain, fail closed, test with sample inputs | P git-guardrails; G careful, guard, destructive hook; E GateGuard, safety-guard | floor | a pre-tool hook backed by a `cargo xtask` command, and a git-side check | milliseconds | prose only (force push, `--no-verify`, a PR's branch rename, shared stash pop) | build H |
| 60 | A branch can't loosen the gate that judges it | G ship, build-check, verify gate; E config-protection; T countersign | floor | CI check on the engine's own gate files | none | rule 6 in prose; 2033 covers the template's list | build H |
| 61 | A worker can't stop until its ticket's outputs exist; it is blocked once, then let through with the miss recorded | G contract stop hook; E delivery-gate | floor | Stop hook runs the ticket lint on its own ticket | seconds | CI and pre-push catch it later | build H |
| 62 | Shipped skill text is linted for unsafe content: unlisted hosts, piping a download into a shell, secrets, home paths | E packaging checks | floor | a check on `skills/` | none | docs-rules, skill examples | build J |
| 63 | Hook profiles, disabling by id, failing closed on bad input | E hook runtime | floor | — | none | rules live in git hooks and the CLI | edit 3731 (fail-closed only) |
| 64 | Fence a session to its paths and deny the rest | G freeze, guard | floor | — | — | 3703 grows claims on first write | skip (row 34 warns instead) |
| 65 | Refuse a file's first edit until the agent states what it found | E gateguard | floor | — | high | 3706's pack gives it up front | skip |
| 66 | Context policy at phase boundaries; handoffs and checkpoints | P handoff, ask-matt; T pause, pickup; G context-save; E save-session | floor | — | — | ADR-0187 §4, better | skip |
| 67 | Memory as dated history; a dying run's open start closed as "outcome unknown" | P chief-of-staff; T show-me-your-work; G timeline hook; E decision ledger | messages | journal events carry the head commit | none | the journal, decisions.md | edit 3703 |
| 68 | A side question answered read-only mid-task | E aside | messages | — | — | 3730's one-line advice | skip |

### The retro and learning

| # | Idea | Seen in | Layer | On its own | Cost | Already in the studio | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 69 | A retro on about one run in five, failed runs first, that proposes changes and never applies them | P retro, chief-of-staff; G learn, retro; T reflect; E evaluate-session | retro | a sampled retro item from 3708's run records | ~10–20k tokens a ticket, averaged | `retro` is called by hand | build I |
| 70 | A correction seen twice becomes a guard at the strongest level that works: design, type, lint, test, then prose; a correction kept in one harness's memory goes to AGENTS.md or a skill | T correct, encode-lessons; E hookify; P retro | retro | part of row 69 | — | rule 14 | build I |
| 71 | Learned notes with confidence, pruned | T brain, meditate; E instincts; G learn | retro | — | — | per-machine memory, and the user-level `consolidate-memory` skill | skip |
| 72 | Each habit is measured against a plain-prompt arm, and new triggers start throttled | G ETHOS, eval-plan, its cuts; T eval playbook; E skill-comply; P software-factory | retro | each build ticket names its eval arm | an eval run per habit | 3716, 3717 | edit 3716 |
| 73 | An idle-slot sweep for code hot spots files ranked candidates and records why one was rejected | P improve-codebase-architecture; G health; E refactor-cleaner | retro | hands-off idle slots | one sweep per idle window | Sonar batches, ratchets | build I |
| 74 | A decision-record bar: costly to undo, puzzling to a later reader, picked among real alternatives | P domain-modeling; E ADR skills | tickets | — | — | `write-adr` | skip |
| 75 | One vocabulary; flag a second word for one thing | P domain-modeling, wait-what; E context-and-decisions (from P) | tickets | `tickets doubt` warns | near zero | the book's glossary | edit 3570 |

### Outside the loop

| # | Idea | Seen in | Verdict |
| --- | --- | --- | --- |
| 76 | One home per fact, docs checked both ways | P perfect-docs, writing skills; G document-release; E docs-governance | skip: the docs map and its checks |
| 77 | Errors written for an agent: values, a fix, a stable code | G agent-ready errors, devex-review | skip: SH codes and `explain` |
| 78 | Drive a page through a text tree; turn a repeated flow into a script | G browse, skillify | skip: the MCP's `scene` and `step`, and replays |
| 79 | Teaching and catch-up skills | T teach, in-your-own-words, ketchup; P teach, wait-what | skip: they stay commands the user calls |
| 80 | General design principles | T principle-* notes; G ETHOS; E common rules | skip: AGENTS.md and the ADRs |
| 81 | Stack- and domain-specific helpers (language reviewers, web and iOS QA, marketing, finance, healthcare and others) | all four | skip: not the loop. ECC's `godot-patterns` and `godot-testing` are the nearest peers to our shipped `shuyi-*` skills. |

## 7. The build tickets, for sign-off

Each is one PR and names the studio ticket it extends. Sizes are the
agents' estimates. Each ticket also names its eval arm (row 72) and
starts throttled.

| | Ticket | Extends | Rows | Size |
| --- | --- | --- | --- | --- |
| **A** | **The question pass** (Nick's "grill on a loop"): question trees as data, facts looked up and technical choices decided, only product questions reach Nick, by dependency, three at a time | 3712; adds steps to 3708, 3719, 3732, `write-ticket`, `work-ticket`, `ask-nick` | 1–8 | ~1,200 lines. Split: the skill-only part lands first (no blocker); the `shuyi-work` part waits for 3701. |
| **B** | **A goal with no tickets becomes tickets**: a new plan step that writes a spec and slices, each read for readiness | a new plan step beside 3732 (3732 itself unchanged) | 9–13 | ~900; blocked by A |
| **C** | **Invariants over a game's real rules**: `core::search` finds the shortest line that breaks a state invariant, and `design/accept` gains an `Invariant` check | 3710, 3714; names 2113 (same module) | 47, 48 | ~850 |
| **D** | **The studio's protocols are checked over every order of events**: claims, the journal, the land lock, read ids, ownership, routing and the planner, plus the ADR | 3701, 3572, 3703, 3704, 3705, 3712, 3730 | 47–49 | ~700 |
| **E** | **A guard is seen failing**: `cargo xtask tickets bites` in CI, a `Bites:` line, a `work-ticket` section | 3714, 3574; either order with 2055 | 46 | ~900 |
| **F** | **The worker's routine by ticket kind**: the pack attaches a first move per type, a bug's reproduction, several designs for public API | 3706 | 25–27, 29–32 | ~700 |
| **G** | **Worker and conductor self-checks**: the fresh-eyes review before push, testing the belief after two failures, stuck detection and narrowing | 3708 | 33, 35–37 | ~1,000. Split: the pre-push review first. |
| **H** | **Floor guards as checks**: refuse destructive commands, keep a branch from loosening its own gates, stop a worker without its outputs. It amends `run-gates`, which today suggests `--no-verify` for a work-in-progress push. | ADR-0187 §6, 3719's template hooks | 59–61 | ~800 |
| **I** | **The loop learns in its idle time**: sampled retros, repeated corrections promoted to checks, hot-spot sweeps, deeper formal bounds | the `retro` skill, 3708's run records, 3732's idle slots | 50, 69, 70, 73 | ~900 |
| **J** | **Shipped skill text is linted for unsafe content** | the skill pack's gates (3534) | 62 | ~300 |

**Edits to open tickets**, made in the PR that writes the chosen
tickets:

- 3714: rows 51–56;
- 3705: ages, row 38;
- 3708: the report fields (row 38), the footprint compare (row 34), and
  the typed spawn command (row 28);
- 3703: row 67;
- 3712: row 15;
- 3719: row 37;
- 3731: row 63;
- 3732: row 14;
- 3733: rows 39 and 41;
- 3513: rows 40 and 45;
- 3570: row 75;
- 3716: row 72.

**One product question** (row 58). 3732 binds Nick's sign-off to the
exact head commit, so any rebase asks him again. Lauren Tan's skills
keep an approval across a rebase when the patch itself is unchanged.
Keeping it would mean fewer repeat sign-offs, but the merged result
differs from what he saw.

## 8. Other collections met

One line each:

- `obra/superpowers`: MIT, a general skill set.
- `anthropics/skills`: license per skill.
- `anthropics/claude-plugins-official`: Apache-2.0; the source of the
  `hookify` and review agents ECC ports.
- `wshobson/agents`: MIT.
- `t3dotgg/tstack`: MIT, which gstack borrows from.
- `mattpocock/sandcastle`: MIT, his deterministic loop for unattended
  agents. Its planner counts file overlap as a blocking edge.
- `Wirasm/prp`: MIT, the source of ECC's PRP commands.
- `enitrat/ralphinho`: MIT.
- `AnandChowdhary/continuous-claude`: MIT.
- `LEC-AI/claude-devfleet`: Apache-2.0.

These have no license or a custom one, so they are named only:

- `disler/infinite-agentic-loop`;
- `mattpocock/course-video-manager`;
- `mattpocock/ralph-workshop-repo-001`;
- `hesreallyhim/awesome-claude-code`;
- Memorable, a closed CLI that gstack bridges to.
