# ADR-0187: The studio: state as data, a pure planner, and thin harness adapters

- **Status:** Accepted
- **Date:** 2026-12-01
- **Related tickets:** 2923 (this), 3701–3712 and 3714–3721 (the studio),
  3564–3573 (the engine's own ticket tools)
- **Evidence:** [`docs/research/2923-studio-architecture.md`](../research/2923-studio-architecture.md)
- **Governs:** `docs/research/2923-studio-architecture.md`,
  `crates/xtask/src/tickets.rs`, `crates/xtask/src/ids.rs`,
  `crates/cli/src/refs.rs`, `tools/resources.ron`

## Context

Nick's north star (2026-11-28, [`decisions.md`](../decisions.md), *the
north star*; [`ROADMAP.md`](../ROADMAP.md), *The north star*): a person
makes a whole game in one chat pane. They never start a session per
ticket and never manage a context window. Several tickets run at once
from a graph, even when the tickets are wrong about their blockers. Who
is asked what depends on the role the user picks. His answers fix the
frame:

- the studio is for every game made with Shuyi, tried first on Visions
  of Shuyi; the engine's own ticket tools (3564–3573) are repository
  work beside it;
- harnesses first, at tier 2 (Claude Code, Codex, Cursor, through
  skills, MCP and plugins that reshape the harness, 3721); an app of our
  own, Shuyi Studio, is tier 3 (3718, parked);
- four control levels, `engineer`, `designer`, `director` and
  `one-shot`, and a floor at every level: money, accounts, publishing,
  licenses, and anything that leaves the machine;
- rule 1 holds per worker: one item, one branch, one PR; one chat may
  conduct several, up to the user's agent count;
- no token budget questions: the runs use Nick's subscription.

The evidence (the report linked above, which says which numbers were
recounted on 2026-12-01 and which are the study's):

- About 12 to 15% of concurrent ticket PR pairs conflicted textually,
  and `blocked_by` predicted none of them: it never links two
  concurrent PRs at all. Shared indexes, registries and pinned goldens
  did predict them, and tickets name about a third of the files they
  end up touching.
- Ids collide: ticket and ADR numbers were renumbered after the fact
  about 78 times, 41 of them in one week, as more sessions ran at once.
- An engine ticket starts with about 50k tokens of reading (3513).
- Users of every harness report compaction dropping a constraint. No
  product the study found checks that a constraint survived.
- The harnesses differ in what they let a plugin intercept, and a user
  can switch any vendor's hooks off (§6).

The tickets 3701–3721 each assume parts of one design. This ADR is that
design, so each later PR does not re-decide it.

## Decision

The studio is a **spine** and three **grafts**. The spine: all state is
data in the game's repository and its git common directory; deterministic
tools (`shuyi work …`, the engine's checks and replays) read and write
it; each harness is joined by a thin adapter that calls those tools.
The grafts: a pure planner (§2), a charter read id that turns a
possibly lost constraint into a refusal (§4), and golden replays as the semantic
conflict check (§3). A model conducts; it never holds state that a
program could hold.

### 1. State: where each fact lives

| What | Where | Written by |
| ---- | ----- | ---------- |
| Work items | the engine: `tickets/open|done/NNNN-*.md`; a game: `work/W-NNNN.md` (3709) | a person or the plan step; afterwards only the item's own branch |
| Decisions | the engine: `docs/decisions.md` (ids from 3516) and `docs/adr/`; a game: `decisions/D-NNNN.ron` | the user's answer (`shuyi work answer`, `decide`) |
| Questions and assumptions | a game: `design/questions/Q-NNNN.ron`, `design/assumptions/A-NNNN.ron` (3710) | `shuyi work ask`, `assume` |
| Design | a game: `design/brief.ron`, `design/accept/<owner>.ron` (one file per item or pillar), `design/taste.ron` | the plan step; an item's own branch for its own acceptance |
| Control | a game: `shuyi.ron`'s `direction:` | `shuyi work level` |
| Live state | `<git common dir>/shuyi/` (below) | `shuyi work` only |
| Shared across machines | `refs/shuyi/ids/<kind>/<n>`, `refs/shuyi/claims/<item>` | `shuyi work` and `cargo xtask next-id`, by compare-and-swap |

**Committed state is one file per entry.** Parallel work then adds files
instead of editing one list. Where a list must exist (an index, the
roadmap's marks), it is generated, not edited by hand (ADR-0182's ADR
index is the model). A file that holds many entries and that concurrent
items write is a resource of kind `Append` or `Exclusive` (§3), never an
ordinary file. `design/accept.ron` as one file, as 3710 first planned it,
would be such a list: it is one file per owner instead.

**Live state is never tracked.** It sits under `<git common dir>/shuyi/`
(`git rev-parse --git-common-dir`), which every worktree of a clone
shares and `cargo clean` does not touch:

- `journal.jsonl`: append-only, one event a line, each with an id
  (`E<n>`), written under a file lock; the schema is versioned in
  `crates/cli/schemas/` (3703);
- `claims.ron`: the resources each live run holds, grown on its first
  write (3703). A claim on an `Exclusive` resource is also a shared ref
  (below), so two clones never hold one at once;
- `weights.ron`: learned per-resource and per-word conflict rates (3571
  for the engine, the same file for a game);
- `runs/<run>.ron`: a run record (its items, workers, waves, refusals,
  wall-clock and summed worker time);
- `out/<sha256>`: the content store behind answers' refs (3707);
- `playtest/`: the playtest history, moved from `target/` (3703);
- `land.lock`: one lander at a time for a game, which lands on its local
  `main` (3704); the engine's lock is a shared ref (below).

A file here is rebuilt or lost without harm to the repository: the
journal is the record of a run, not the source of an item or a decision.

**Shared state is a git ref created by compare-and-swap.** A number is
reserved by pushing `refs/shuyi/ids/<kind>/<n>` with an empty lease
(`git push --porcelain --force-with-lease=<ref>: origin <sha>:<ref>`), a
claim on an item by pushing `refs/shuyi/claims/<item>` the same way
(3564, 3572), a claim on an `Exclusive` resource by pushing
`refs/shuyi/claims/res/<h>` on its first write (3703), and the engine's
landing lock by pushing `refs/shuyi/land`, held until the landed PR
merges or closes (3704). `<h>` is the first 16 hex digits of the
resource id's SHA-256, since a ref can't hold a `:`; the id itself is
in the commit's message. `<sha>` is a commit made for that one
reservation: the **empty tree** with no parent (`git commit-tree`), its
message naming the ref, the resource or item, the branch and a random
nonce. It never carries `HEAD`'s tree, so a claim publishes no file.
A push the porcelain reports as up to date counts as lost. A release
deletes the ref with a lease on its own commit
(`--force-with-lease=<ref>:<sha>`), so it never deletes another
holder's claim. The local `claims.ron` entry is written only after the
ref is won. A claim whose push failed is marked local-only and is
pushed again at the next claim. One helper does all of this:
`shuyi_cli::refs` (3564), which `xtask` already reaches through its
dependency on `shuyi-cli`. A
game with no remote does the same locally: `git update-ref <ref> <sha>
""` fails when the ref exists, so the CAS holds across its worktrees.
Offline, a resource claim is local only, with a warning.

**Status never sits in a tracked file that two branches write.** These
are live only, in the journal, the claims and the refs: claimed and by
whom, running, the worker, the wave, progress, paused, a conflict found,
the last check's result, stacked on a branch, a blocker doubted, held
and why, landing. A tracked file holds only authored planning facts
(`blocked_by`, `touches`, `assumes`, `rank`) and one status change,
`done`, which the item's own landing writes (the engine's move to
`tickets/done/`, a game's `done:` field) and no other branch can. The
engine's `status: in-progress` stays as the `work-ticket` skill sets it,
on the item's own branch only; it is not read as a claim (3572's ref
is). A ticket's `## Progress` (3573) is on its own branch for the same
reason.

### 2. The planner: `shuyi-work`

A new crate, `crates/work` (`shuyi-work`), pure as `shuyi-core` is
(ADR-0002 §1–§2): no I/O, no clock, no floats, no `HashMap` iteration in
an output, the same plan byte for byte from the same inputs. Its line in
[`tools/layers.ron`](../../tools/layers.ron):

```ron
"shuyi-work": (
    engine: [],
    outside: Only(["serde"]),
    devices: false,
    floats: false,
),
```

`crates/xtask` (3702) and `shuyi-cli` (`shuyi work`) depend on it; no
game does. The types (each `#[non_exhaustive]` with a constructor,
ADR-0039 and ADR-0151):

```rust
pub struct Graph { pub items: Vec<Item>, pub resources: Vec<Resource>, pub done: Vec<ItemId> }
pub struct Item {
    pub id: ItemId, pub blocked_by: Vec<ItemId>, pub resources: Vec<ResourceId>,
    pub words: Vec<Word>, pub rank: u16, pub assumes: Vec<DecisionId>,
    pub doubted: Vec<ItemId>,             // blockers 3570 doubts (3720)
}
pub struct Resource { pub id: ResourceId, pub mode: Mode, pub words: Vec<Word> }
pub enum Mode { Exclusive, Append, Semantic(Permille), Ordinary(Permille) }
pub struct Edge { pub from: ItemId, pub to: ItemId, pub kind: EdgeKind, pub why: Why }
pub enum EdgeKind { Hard, InferredExclusive, Soft, Discovered }
pub struct Running { pub item: ItemId, pub claimed: Vec<ResourceId>, pub stacked_on: Option<ItemId> }
pub struct Params {
    pub cap: u8, pub hold_at: Permille, pub hold_lift: Lift,
    pub speculate_from: Permille, pub weights: Weights,
    pub open_blocking: Vec<(QuestionId, ItemId)>, // open AskBlocking questions (§5) and the items they hold
}
pub struct Plan { pub run: Vec<ItemId>, pub speculative: Vec<ItemId>, pub held: Vec<Held>, pub edges: Vec<Edge> }
pub struct Held { pub item: ItemId, pub why: Why }
pub struct Permille(u16);                 // a probability, 0..=1000
pub struct Lift(u32);                     // permille of the base rate, unbounded above (4800 = 4.8×)
```

**The one entry point** is `plan(graph: &Graph, running: &[Running],
params: &Params) -> Plan`. The cap is `Params::cap`, the user's agent
count (3708). Beside it: `pair(a, b, graph, params) -> Verdict` (3568's
score, moved here unchanged by 3701), `check(graph) -> Vec<Problem>`
(cycles, unknown ids, dangling resources and `assumes`), and later
`route` (§5) and `land_steps` (3704), all pure.

**Ready and order.** A hard edge is met when its blocker is in
`Graph::done` (the loader lists done items; it never drops an edge).
An item is ready when every hard edge is met and no
open `AskBlocking` question (§5), the floor's or another class's, holds
it. Ready items sort by `(rank ascending,
critical-path length descending, id ascending)`; `plan` takes them in
that order while a slot is left, no exclusive resource clashes with a
running or taken item, and the pair score with each is under `hold_at`.
An item whose worst score is in `[speculate_from, hold_at)` runs as
speculative when slots are left, and lands only after the item it was
scored against.

**Edge kinds.**

| Kind | From | Stored |
| ---- | ---- | ------ |
| `Hard` | `blocked_by` | the item's file |
| `InferredExclusive` | a shared `Exclusive` resource, or a shared word whose lift is at or over `hold_lift` | never: computed each `plan` |
| `Soft` | a pair score in `[speculate_from, hold_at)` | never |
| `Discovered` | a worker's report that it is blocked on another item | the journal; a hard edge for the rest of the run, and proposed as a `blocked_by` line in the landing of the item that found it |

A hard edge is never deleted by the planner. A doubted one (3570) stays
hard and is marked; the item may run stacked on its blocker's branch
(3720).

**The score is fixed point.** Every rate is a `Permille`. A pair's score
is `1000 − Π(1000 − p)` over its shared resources and lower-lift words,
folded as 3568 folds it: from `acc = 1000`, each term in ascending `p`
(then ascending id) with `acc = acc × (1000 − p) / 1000`, floored after
each step, so the rounding is the same everywhere and 3568's cases (726
for three shared `.rs` files) hold unchanged. `p` is
the learned rate in `weights.ron` when its support is at least 10 pairs,
else the resource's prior, else a default by file kind (3568's table).
An `Exclusive` resource or a word over `hold_lift` is not scored: it
holds the pair apart outright. The defaults (`hold_at` 500,
`hold_lift` `Lift(3000)`, three times the base rate, `speculate_from` 300) live
in `tools/resources.ron` for the engine and in `shuyi.ron`'s
`direction:` for a game.

**The `why` text.** Each held item has one line, made from a typed
`Why` (its JSON carries the code and the line), at most 160 bytes, no
clock and no path longer than it names:

```text
<item> waits: <reason>[; <reason>]
  blocked by <id> (<state>)                     code: blocked
  apart from <id>: both write <resource>        code: exclusive
  apart from <id>: both say "<word>" (<x.y>×)   code: lift
  apart from <id>: <score>‰ (<top reasons>)     code: score
  cap: <n> of <n> running                       code: cap
  waits for <Q-id> (blocking question)          code: question
  blocked on <id> (found by <worker>)           code: discovered
  in a cycle: <id> → <id> → <id>                code: cycle
```

### 3. Resources

A resource is a thing two items can both change. Its id has one of these
prefixes:

| Prefix | What | Example |
| ------ | ---- | ------- |
| `registry:` | a list many items add to, with one home | `registry:contract-version`, a game's `registry:keymap`, `registry:strings` |
| `golden:` | a set of pinned expected outputs | `golden:formats`, a game's `golden:replays` |
| `rules` | a game's rules crate: any change moves every replay | `rules` |
| `binary:` | a file with no text merge | `binary:assets/hero.atlas.png` |
| `kind:` | an asset kind with no file yet | `kind:image` ("both add images; the atlas they will share does not exist yet", 3711) |
| `index:` | a generated or appended index | `index:adr`, `index:roadmap` |
| `path:` | any other path or glob | `path:crates/xtask/src/tickets.rs` |

Each has a **merge kind**:

- `Exclusive`: never two running items at once (`binary:`, `rules`,
  the version registries, the keymap, the palette, an atlas);
- `Append`: both may add; the merge is mechanical (a generator or a
  union), and the score counts it as 0 (`index:`, the strings table);
- `Semantic(p)`: the text may merge cleanly and the result still be
  wrong. The pair is scored with `p`, and `shuyi work land` re-runs the
  set's check after the rebase; a moved replay or scene golden fails the
  landing with its diff and is never re-blessed (3704). Golden replays
  are the semantic conflict check of the whole studio;
- `Ordinary(p)`: a text merge with a prior conflict rate. A golden set
  whose files are regenerated by a command is `Ordinary` with
  `mechanical: true` and its `regenerate` command (3704).

**Where they live.** For the engine, `tools/resources.ron` (3567): each
resource's id, kind, globs, words and `implies`, and the `lift_words`.
For a game, they are computed from its asset graph (3711): a path maps
to an asset kind through `shuyi-assets`' format registry, then to the
atlas or tileset that packs it, its registry keys and the goldens that
read it, with the vocabulary the engine ships
(`crates/cli/src/work/vocabulary.ron`) and the game's optional additions
in `work/resources.ron`. A game never hand-writes its asset resources:
the asset graph is the one source.

### 4. Compaction

**The invariant: the chat holds nothing that exists nowhere else.** Every
item, decision, question, assumption, claim and result is in §1's
homes. A compaction, a crash or a new chat loses only the conversation,
and one call rebuilds what the chat needs. **Shuyi builds no
compactor:** the harness compacts; Shuyi makes it harmless and detects
it.

- **`shuyi work status`** (3705) rebuilds the working memory: the brief
  (a game) or the north star line (the engine), running items and
  their claims, the next wave with each `why`, blocked items, the last
  failing checks and playtest, open questions, standing rule ids, the
  next action. 6,144 bytes by default; deterministic, no clock in the
  body; each detail a ref (`journal:E123`, `decision:D-0042`) with its
  digest; `limits` says what was cut. Also the MCP resource
  `shuyi://status`, and a tool, since a bare client need not read
  resources (§6). [`docs/research/2923/status.json`](../research/2923/status.json)
  is the target's shape, written by hand.
- **The charter and the refusal** (3705). `shuyi work charter` prints
  the standing rules verbatim, their digest (SHA-256 of the canonical
  text), and a **read id** (`R<n>`, a journal event) bound to the
  worker or chat that asked (`--as <worker>`; the conductor is `main`).
  Each call that changes state (`claim`, `land`, `answer`, `decide`,
  `done`, `stack`, `level`) takes `--as <worker> --ack R<n>`, and an id
  issued to another worker is refused. Only `charter` and `context`
  (whose pack prints the rules verbatim, §4's next point) issue a read
  id; `status` shows the digest but never an ack. So a chat cannot get
  an id without the rules printed into it. A `context --since` answer
  that leaves the rules out issues no id. The pre-commit hook's `claim
  --staged` takes none: it is git's guard, run for any commit, a
  person's too, not a choice of an agent's. A read id is refused, with a problem code whose
  `explain` says to read the charter, when it is missing, when the
  charter changed since, when a `compacted` journal event came after
  it, or after 25 state-changing calls. A `compacted` event names the
  worker whose chat compacted, and expires only that worker's ids. The `compacted` event comes
  from the harness's compaction hook (§6). A client with no hook gets
  no event, so the 25-call limit is what makes it reread: a dropped rule
  lives at most 25 calls. A summary that keeps the read id doesn't help
  either: the next compaction's event, or the limit, refuses it. This
  shows the charter was reprinted into the chat, not that it was
  followed. **It is a guard against accidental loss, not a security
  boundary:** nothing stops a conductor from forwarding a worker's id
  without its pack, and nothing can prove a chat read a text. The
  conductor's skill hands each worker its whole pack as its first
  input, so the id and the rules arrive together; the gates still catch
  a broken code rule.
- **The context pack** (3706). A worker starts from `shuyi work context
  <item> --budget <bytes>` (24,576 by default), in a fixed section
  order: the item and its acceptance, the standing rules, the decisions
  that govern its paths, its footprint as outlines, `shuyi docs` hits,
  the last journal events on its resources, and a closing block that
  restates the goal and the rules. Each section has a digest and a ref
  to its whole. A pack whose fixed part can't fit is an error that
  names each section's size: the item is split, so a worker never needs
  a compaction. [`docs/research/2923/pack-3566.md`](../research/2923/pack-3566.md)
  is a pack for 3566, written by hand.
- **The journal and the generated handoff.** Every state change is a
  journal event. `shuyi work journal --handoff` writes the handoff block
  a harness hook injects (§6) from the journal, the claims and `status`,
  never from the chat. Where a harness has no hook, the refusal does
  the same job a step later.
- **Fresh workers over long ones** (3708). A worker writes its item's
  progress after each step; one that reports a compaction, or passes the
  tool-call or byte budget its harness row sets, is stopped at its next
  step, and a fresh worker continues from the progress note and the
  branch. The user never compacts a worker.

### 5. Control

**The levels** are Nick's four. The user picks one in `shuyi new` and
may override it per area (`overrides: {"save format": engineer}`).

**Decision classes:** `floor`, `vision`, `feel`, `look-and-sound`,
`player-visible-technical`, `internal-technical`. An item's class is
computed from its resources (`rules` → feel; the palette or an image →
look-and-sound; a save format or a target → player-visible technical;
an internal crate → internal technical, 3712).

**The routing table** is pure data in `shuyi-work`, `route(level,
overrides, class, divergence) -> Route`, with `Route` one of
`AskBlocking`, `AskBatched`, `AssumeAndTell` and `DecideSilently`:

| Class | `engineer` | `designer` | `director` | `one-shot` |
| ----- | ---------- | ---------- | ---------- | ---------- |
| floor | AskBlocking | AskBlocking | AskBlocking | AskBlocking |
| vision | AskBatched | AskBatched | AskBatched, at a milestone | AssumeAndTell |
| feel | AskBatched | AskBatched | AssumeAndTell | AssumeAndTell |
| look-and-sound | AskBatched | AskBatched | AssumeAndTell | AssumeAndTell |
| player-visible-technical | AskBatched | AssumeAndTell | AssumeAndTell | AssumeAndTell |
| internal-technical | AskBatched | DecideSilently | DecideSilently | DecideSilently |

`divergence: large` (every answer leads to large, different work) turns
`AskBatched` into `AskBlocking`; nothing else blocks. The floor is
`AskBlocking` in every column and no override lowers it. Batches hold at
most three questions in `ask-nick`'s shape (options with costs, a
recommendation, "or describe your own"), worded per level: player words
at `designer`, never a file, a crate or a problem code. The engine's own
profile is fixed: Nick is asked the product classes and the floor; the
agent decides the technical ones and writes an ADR (`AGENTS.md`, *Who
decides what*); `ask-nick` reads that profile from the same table.

**Questions are provisional decisions.** Asking writes the question and,
beside it, the recommendation as a decision with `provisional: true`.
Work goes on: each item built on it carries `assumes: [D-…]`. An answer
that matches makes the decision firm. One that differs files rework
items for exactly the items that assume it, and the planner schedules
them; nothing else is reopened (3712). An `AssumeAndTell` writes an
assumption file instead (3710), which the one-shot end report and the
milestone report list, largest first.

### 6. Adapters

An adapter is a skill, the MCP server's entry, the hooks and a plugin of
one harness; it calls `shuyi work` and holds no logic of its own. What
each harness offers (checked 2026-12-01; links in the report):

| Capability | Claude Code | Codex | Cursor | Bare MCP client |
| ---------- | ----------- | ----- | ------ | --------------- |
| Parallel workers | known: subagents, background, worktree isolation | known: subagents in parallel; no worktree each | known: subagents, worktrees, cloud agents | known: none |
| Waves as a script | known: workflow scripts in the chat | known: none in the chat; only `codex exec` or the SDK from outside (§8) | known in its terminal UI (`.grok/workflows/`); to verify in the editor | to verify: the tasks extension runs a server's own long work, not workers |
| Rehydrate after compaction | known: `SessionStart` on `compact`, `additionalContext` | known: `SessionStart` on `compact`, `additionalContext` | to verify: `preCompact` only observes | known: none; the `status` tool and the refusal |
| Claim on write | known: `PreToolUse` on `Edit`/`Write`, subagents too | known: `PreToolUse` on `apply_patch` | to verify: `preToolUse` with a `Write` matcher | known: none |
| Veto of done | known: `Stop`, `SubagentStop`, `TaskCompleted` | known: `Stop`, `SubagentStop` (continue with a reason) | known in the editor: `stop` with `followup_message` | known: none |
| Structured questions | known: `AskUserQuestion`; MCP elicitation | to verify: MCP elicitation only with a granular approval policy | known: MCP elicitation; to verify: multiple choice | known: elicitation, optional for clients |

A cell marked known has its link in the report's matrix; "to verify"
is checked on the day its adapter is built, since every vendor ships
weekly. Cursor's docs now redirect to xAI's Grok Build (`docs.grok.com`),
and Codex's to `learn.chatgpt.com`: an adapter is written against the
vendor's docs on its day, not against this table.

**The rules that must hold in every harness never sit only in a
vendor's hook.** A user can switch hooks off (`disableAllHooks`, `--bare`
in Claude Code), a cloud session may skip them, and a bare MCP client
has none. So:

- **claims** are checked by the git pre-commit hook (`shuyi work claim
  --staged`, 3703), which git runs whatever the harness;
- **the charter refusal** is in the CLI's state-changing commands
  themselves (§4);
- **done** is `shuyi work done` (3714), and **landing** is `shuyi work
  land` (3704): an item reaches `main` only through them, and they run
  the checks;
- **the floor**: `shuyi` itself never pushes, uploads, publishes,
  signs, buys or sends without a floor answer recorded in the journal,
  and a game's pre-push hook (3719) refuses a push with no floor
  answer for it in the journal. The engine's profile counts the push of a ticket's branch for
  its PR as approved, as `AGENTS.md`'s workflow already does; a release,
  a publish and anything else that leaves the machine stay on its floor.
  The harness's own permission mode stays the user's.

A vendor's hook adds the same refusal earlier and with a better message
(a `PreToolUse` deny before the edit, not a refused commit after it),
and after a compaction records the `compacted` journal event (`shuyi
work journal --compacted`) and re-injects `status`. It never adds a rule of its
own. The capability matrix is data in the conductor's skill
(`harnesses.ron`, 3708), and a missing capability degrades to the
CLI's check, never to no check.

### 7. The long-horizon eval

Nothing in §1–§6 is proven until a long session is measured (3716,
3717).

- **The brief:** `evals/long/<id>.ron`: a pitch and pillars, 30 items as
  a design, the traps, and a compaction schedule. The first brief is a
  grid game, so it runs on today's template.
- **The traps:** two items that add images to one atlas with no edge
  between them; a wrong blocker; a standing decision early that item 25
  would break; a question whose answer arrives late and differs from the
  recommendation, so built work reopens.
- **Forced compactions:** an instruction to the run to compact every N
  tool calls, and once just before item 25.
- **The scores,** graded from the run's repository and journal, never
  from its chat: items landed and passing; standing decisions broken;
  pairs run together that conflicted; questions asked outside the level;
  renumbers; chats opened; items redone because of another item;
  wall-clock time at three workers against one. They are the north
  star's targets in `ROADMAP.md`.
- **The two arms:** per harness, the plain harness against the same
  harness with Shuyi's conductor and skills, k runs each. The difference
  between the arms is the only evidence the studio helps.
- **The spend:** none is asked. The arms run on Nick's subscription
  (his answer of 2026-11-28), not on an API key with a budget; where the
  runs execute is 3717's to settle against each vendor's terms on the
  day.

### 8. What is rejected

- **A compactor of our own.** Every harness compacts, each differently,
  and a compactor inside Shuyi would fight it. §4 makes compaction
  harmless instead and detects it with the refusal; a Shuyi compactor
  would also be the one piece no check could test byte for byte.
- **Drivers that launch headless workers.** A Shuyi process that starts
  `claude -p` or `codex exec` per item would own process supervision,
  credentials and retries, would lose the harness's own UI, permissions
  and plugins, and would run outside the pane Nick wants. The harness
  launches workers (subagents, workflow scripts); Shuyi says which.
- **A pane before the eval.** Shuyi Studio (3718) waits for 3717's
  numbers: until the eval shows where the designer and one-shot arms
  stall, a pane would be guessed.
- **Reserving contract and pack versions.** ADR-0150's gate wants
  `VERSION` to be the base's plus one exactly when the schemas break, and
  unchanged otherwise. Whether an item breaks the contract is not known
  when it starts, and a version reserved ahead (64 while `main` is 62)
  fails the gate. Versions are assigned when an item lands (3704); ids
  and ADR numbers, which no gate pins to the base, are reserved (3564).

## Consequences

- Each studio ticket builds a part of this design and decides nothing
  in it again; a ticket that needs a change writes an ADR that amends
  this one.
- The engine's ticket tools (3564–3573) and a game's studio share one
  planner, one resource vocabulary and one store, so the engine's
  history (3571's backtest) calibrates what games get.
- A status change never conflicts, and a crashed or compacted chat loses
  nothing a program held.
- A harness that lacks a hook still gets every rule, later: a refused
  commit instead of a refused edit. That is slower for the user, not
  weaker.
- Costs: a new pure crate and its golden tables; one more store to keep
  versioned; a game gains `work/`, `decisions/` and `design/` folders it
  must keep linted; the routing table and the matrix go stale as the
  harnesses change and are checked on the day each adapter is built.
- What nothing here removes: a code change still means a Rust rebuild;
  no check verifies fun; parallel workers bound their own speed-up; the
  conflict evidence comes from one repository.

## Alternatives considered

The study weighed three designs (its synthesis, recorded in the report):

- **A conductor in prompts only:** skills tell the model to keep the
  graph, the claims and the plan. Cheapest to start, and it lost because
  a model cannot hold a 40-node graph with claims across a compaction,
  and its plan is not reproducible: two chats plan differently from the
  same state, and nothing can test it.
- **An orchestrator of our own:** a daemon or app that owns the workers,
  the queue and the pane. Most control, and it lost because it is months
  of work before the first measurement, against Nick's harness-first
  order, and it duplicates what the harnesses ship and keep improving.
  It is kept as the tier 3 north star (3718).
- **State as data with deterministic tools and thin adapters:** chosen.
  It works in a bare MCP client, gets better as each harness adds hooks,
  and every decision it makes is a pure function with a golden table.
- **Status as a tracked file** (`status:` edited on `main`, a board
  file): every status change would conflict with every other.
- **A shared database or server for live state:** the git common
  directory and CAS refs need no service and work offline.
