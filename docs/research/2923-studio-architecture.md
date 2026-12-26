# The studio's architecture: the study, its numbers, and why the spine

Research for ticket 2923, written **2026-12-01** at engine commit
`7ff339fb`. Its decision is
[ADR-0187](../adr/0187-the-studio-state-as-data-a-pure-planner-thin-adapters.md).

On 2026-11-28 a study compared 15 products and three designs for Nick's
north star: one chat pane for a whole game, many tickets at once from a
graph, and no manual context care ([`decisions.md`](../decisions.md),
*the north star*). Its working files were not kept. Its findings
survive in the tickets it wrote (3564–3573, 3701–3721) and in
[`ROADMAP.md`](../ROADMAP.md), *The north star*. This report rebuilds
the study from those tickets, recounts what git and GitHub can recount,
and checks each harness claim against the vendor's docs on the day.

**How to read a number.** Each number is marked **recounted**, meaning
measured on 2026-12-01 with the method given, or **the study's**,
meaning taken from the tickets and not checked. The field of agentic
game engines is in [2924's report](2924-agentic-engines.md) and is not
repeated here.

## 1. What was asked

Nick, 2026-11-28, said what the studio should be: "One chat pane,
never need to start a new session per ticket or manually care about
context windows, auto compact, orchestrate multiple tickets in a DAG,
even when tickets are wrong about blockers / concurrency". His answers
to the study's questions are recorded in `decisions.md`:

- the studio is for games, not for the engine;
- harnesses come first, at tier 2, and an app of our own comes at
  tier 3;
- there are four control levels;
- a floor holds at every level;
- rule 1 holds per worker;
- no token budget is asked about.

## 2. The products compared

The study read each product's docs and its users' reports. It did not
run them. The table gives what the study took from each one, as its
tickets cite it. Rows marked † were checked again on 2026-12-01 (§6).
The other rows are the study's reading.

| Product | What it does about the problem | What the studio takes from it |
| ------- | ------------------------------ | ----------------------------- |
| Claude Code † | subagents, workflow scripts, hooks around tools and compaction, plugins and mods | the first adapter (3708), and the plugin shape (3721) |
| Codex † | subagents, hooks, `AGENTS.md`, `.agents/skills` | the second adapter; `AGENTS.md` is its instruction file |
| Cursor † | parallel agents, worktrees, rules, hooks, plugins | the third adapter |
| MCP Agent Mail | agents leave each other messages and claim files | claims, which in Shuyi grow on first write (3703) |
| `turf` | agents claim files before they edit them | the same; claims made up front miss most of a run |
| Kiro | specs kept as files | intent kept in files (3710) |
| Spec Kit | a specification, then a plan, then tasks, all as files | the same |
| Factory | a validation contract written before the feature; fresh validators | `design/accept/`, and a validator separate from the builder (3714) |
| Replit Agent | a numbered autonomy dial, from Low to Max, since removed | the levels are named by role, not by number (3710) |
| Roblox Assistant | the assistant reads the engine's own data model; a playtester agent | footprints from the asset graph (3711); a validator that plays |
| Unity's assistant | the assistant reads the editor's data | the same |
| Cognition (Devin) | "sub-agents need the decisions, not only the task" | the context pack carries the decisions that govern its paths (3706) |
| Manus | compression must be restorable | answers carry a ref and a digest (3707) |
| Wanaka | a hosted engine with its own agent and pane | the app question (3718) |
| Rosebud | a hosted maker for people who don't code | the same |

Anthropic's pattern for long-running harnesses, which keeps a progress
file that a new context window reads first, is the source of 3573's
`## Progress` section.

What no product had, by the study's reading:

- a check that a constraint survived a compaction;
- control split by who decides what, rather than by permission (read,
  plan, act);
- a scheduler that uses an engine's own asset graph;
- any memory of a user's taste.

These are the gaps the studio's grafts fill (ADR-0187 §2–§5).

## 3. The conflict evidence

### 3.1 The numbers

| Number | The study's | Recounted on 2026-12-01 |
| ------ | ----------- | ----------------------- |
| Renumber commits, in all of the history | 69 (21 of them ADRs) | **42 to 66** by 2026-11-28, with a narrow or a broad match (§3.2); 78 by 2026-12-01: 39 ADR, 29 ticket, 5 both, 5 version counters. By ISO week: 3, 3, 8, 2, 11, then **41** in week 48 and 10 in the first two days of week 49. Only one is on `main`, because squash merges hide them |
| Concurrent ticket PR pairs | 762 | **768** for PRs merged before 2026-11-29; 1,247 by 2026-12-01 |
| Real textual conflicts among them | 61 | **106 to 112** at the same cut (14 to 15%), by two methods that agree on 138 of their pairs; 145 to 150 of 1,247 (12%) by 2026-12-01. **61 is matched** only by method B at the cut, without the pairs that conflict only in ADR or ticket files |
| Conflicts predicted by `blocked_by` | none | **none, trivially.** All 327 pairs linked by `blocked_by` ran one after the other (the blocked PR opened after its blocker merged), so `blocked_by` never relates two concurrent PRs at all |
| Where the conflicts were | registries, goldens, indexes | the ADR index in **128 of 221** pairs (method A), before ADR-0182's bot; then Rust source in 46; then docs, ticket files, and goldens and snapshots (`plans.golden`, `versions.json`, pack `.snap`). `tickets/README.md` and `Cargo.lock` almost never conflicted |
| Missing blockers in 2027's audit | 82 | **82**: `tickets/done/2027-no-handoff-on-one-side-only.md`, one kind among 1,242 findings |
| Reading before code (3513) | about 50k tokens | **about 66k tokens** now: 3513's eight files are 262,430 bytes, against 199,499 when it was written, at 4 bytes a token (a byte estimate, not a tokenizer count) |
| A shared title word as a signal | "sprite" 4.8 times the base rate | not reproduced from titles: pairs sharing any title word conflict at 21.7% against 10.6%, but no single word has enough pairs to rank. The study's lift came from the tickets' text, not their titles, and stays the study's |

### 3.2 How the recount was made

From a fresh bare clone (`main` at `7ff339fb`, 743 `refs/pull/*/head`
fetched) and `gh pr list --state merged`:

- **Ticket PRs:** 543 of the 685 merged PRs, with titles matching
  `^\[\d{4}\]` and based on `main`. They run from 2026-10-19 to
  2026-12-01.
- **Concurrent:** two PRs whose `[createdAt, mergedAt]` intervals
  overlap.
- **Method A:** each merge of `main` into a ticket branch (328 of them)
  is replayed with `git merge-tree --write-tree` on its two parents. 222
  of these merges were conflicted, across 141 PRs. Each conflict is
  traced to the concurrent PRs merged to `main` since the branch last
  synced that touched a conflicted file. A further 71 conflicting pairs
  fall outside the interval rule, because a branch can exist before its
  PR does.
- **Method B:** for X merged before Y, X is reverted from Y's parent,
  and Y's squash commit is cherry-picked onto the result, both with
  `merge-tree`.
- **Renumbers:** commit subjects over all refs.
  - The narrow match is `/renumber|re-number/i`.
  - The broad match adds "took", "taken", "takes" or "holds" next to an
    ADR or ticket id. All 78 broad matches were read, and each is a real
    renumber.
  - Commits lost to force-pushes are in no ref, so the true count may be
    higher.

The scripts were run once, in a scratch folder, and not kept. The
weekly conflict report (3571) is the maintained version of this count.

**What the recount changes:**

- The conflict rate is higher than the study's: about 12 to 15% of
  concurrent pairs, against the roadmap's target of under 3%.
- Half of the conflicting pairs conflicted only in ADR or ticket files.
  ADR-0182's bot (3565) has since removed the largest share, the ADR
  index, and reserved ids (3564) target the next one.
- The renumbers sped up as more sessions ran at once: 41 in week 48
  alone.
- `blocked_by` is not a weak predictor of conflicts: it is no predictor
  at all, because it never links two concurrent PRs. Only an edge the
  planner infers (ADR-0187 §2) can hold such a pair apart.

### 3.3 What predicts a conflict (the study's)

- **The kind of file predicts conflicts. How often it is touched does
  not.**
  - `docs/ROADMAP.md` is touched by 36% of PRs. Outside its index, it
    conflicted in none of 141 pairs.
  - When two concurrent PRs both touched one of these files, they
    conflicted:
    - `crates/cli/schemas/versions.json`: 8 of 8 pairs;
    - `crates/cli/src/contract.rs`: 7 of 8;
    - `crates/assets/src/pack.rs`: 7 of 9;
    - the pinned pack snapshots: 6 of 8.
  - A rule that never runs two tickets touching a registry, a golden or
    a snapshot together held back 12.6% of pairs. It caught 61% of the
    real conflicts.
- **Tickets name only 34% of the files they end up touching.** The
  blind spot is what else has to change:
  - a template change moves `crates/cli` (P = 1.00);
  - a change to the `run-gates` skill moves `crates/xtask` (0.85);
  - a change to `skills/` moves `crates/cli` (0.76).
- **Words help, but only as a reason to hold a pair apart.**
  - Some nouns name a shared format or registry. Pairs where both
    tickets say the word conflict well above the base rate: "sprite"
    4.8 times (13 pairs), "skin" 3.1, "schema" 2.8, "golden" 2.3,
    "contract" 2.1, "pack" 2.0.
  - Broad topics (book, sound, map, MCP) don't do this.
  - Each word has small recall, at most 0.26. A word is a reason to
    hold a pair apart, never the whole prediction (3567, 3568).
- **Baselines on the held-out half of the history:**
  - the named files alone caught 57% of the conflicts and flagged 22%
    of pairs;
  - with co-change added, they caught 78% and flagged 49%.

  No predictor that works before the work starts is enough alone. The
  watcher (3703) and the landing queue (3704) catch the rest.
- **Hand re-blessing after merges.** 158 of 478 PRs re-blessed a pinned
  golden or version by hand after a merge of `main` (3704).

These became `tools/resources.ron`'s seed (3567) and the planner's
score (ADR-0187 §2–§3). 3571's weekly report recomputes them, and the
weights it learns replace the priors.

## 4. Context and compaction (the study's)

- An engine ticket starts with about 50k tokens of reading before any
  code (3513). A context pack replaces that reading with what the item
  needs (3706). [`2923/pack-3566.md`](2923/pack-3566.md) is one pack,
  written by hand. The whole file is 4,264 bytes, against a budget of
  24,576 bytes.
- Users of all three harnesses report that a compaction dropped a
  constraint. These are forum reports, not measurements. No product the
  study found checks that a constraint survived. A charter read id
  that expires at each compaction, and after 25 calls, turns a
  possibly dropped constraint into a refusal (ADR-0187 §4).
- `status` has to rebuild the chat in one small call.
  [`2923/status.json`](2923/status.json) is one, written by hand, at
  3,186 bytes against the budget of 6,144.

## 5. Control levels

The products split control by permission: read, plan, act. None split
it by who decides what. Replit's numbered dial, from Low to Max, left
its users unsure what each step changed, and Replit has since removed
it (the study's control report, from Replit's changelog and forum).
Shuyi's `ask-nick` skill already asks in a fixed shape: at most three
questions, options with costs, a recommendation, and "or describe your
own". So far that shape has only been used with Nick.

Nick chose four levels named by role: `engineer`, `designer`,
`director` and `one-shot`. The floor applies at every level. The study
found three rules, and ADR-0187 §5 writes them as a table:

- questions never stop work unless every answer leads to large,
  different work;
- the agent takes its recommendation and marks the work built on it;
- an answer that differs from the recommendation reopens only that
  work.

## 6. The harnesses on 2026-12-01

The table is checked against each vendor's docs on 2026-12-01. **Known**
means the linked page says so. **To verify** means the docs don't settle
it. Two vendors' docs moved:

- every `cursor.com/docs` page now redirects (308) to xAI's **Grok
  Build** docs at `docs.grok.com/build`. The editor is now the "Agents
  Window" and the CLI is `grok`. Cursor's config names still work.
- Codex's pages redirect from `developers.openai.com/codex` to
  `learn.chatgpt.com/docs`.

Both redirects were confirmed with `curl -I` on the day.

Links: CC = `https://code.claude.com/docs/en/`, CX =
`https://learn.chatgpt.com/docs/`, CU = `https://docs.grok.com/build/`,
MCP = `https://modelcontextprotocol.io/specification/2026-07-28/`.

| Capability | Claude Code | Codex | Cursor (Grok Build) | Bare MCP client |
| ---------- | ----------- | ----- | ------------------- | --------------- |
| Parallel workers | known: subagents, foreground or background, 20 at once by default, `isolation: worktree` ([CC sub-agents](https://code.claude.com/docs/en/sub-agents)) | known: subagents run in parallel, capped by `agents.max_threads`; no worktree each ([CX subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents)) | known: parallel and background subagents; worktrees; cloud agents ([CU subagents](https://docs.grok.com/build/agents-window/subagents.md)) | known: none; sampling is one completion per request, and is deprecated ([MCP sampling](https://modelcontextprotocol.io/specification/2026-07-28/client/sampling)) |
| Waves as a script | known: workflow scripts (`agent()`, `parallel()`, `phase()`) in the chat, saved in `.claude/workflows/` ([CC workflows](https://code.claude.com/docs/en/workflows)) | known: none in the chat, where the model decides the fan-out; `codex exec` and the SDK from outside ([CX non-interactive](https://learn.chatgpt.com/docs/non-interactive-mode)) | known in the terminal UI: `.grok/workflows/*.js`; to verify in the editor ([CU workflows](https://docs.grok.com/build/features/workflows.md)) | to verify: the tasks extension (Beta) runs a server's own long work, not workers ([MCP tasks](https://modelcontextprotocol.io/extensions/tasks/overview)) |
| Rehydrate after compaction | known: `SessionStart` with source `compact` returns `additionalContext`; `PreCompact` can block ([CC hooks](https://code.claude.com/docs/en/hooks)) | known: `SessionStart` on `compact` with `additionalContext`; `PreCompact` and `PostCompact` ([CX hooks](https://learn.chatgpt.com/docs/hooks)) | to verify: the editor's `preCompact` only observes; the terminal UI's `PostCompact` is documented as passive ([CU hooks](https://docs.grok.com/build/agents-window/hooks)) | known: none; `instructions` and resources are optional for a client, so only a tool the model calls works ([MCP discover](https://modelcontextprotocol.io/specification/2026-07-28/server/discover)) |
| Claim on write | known: `PreToolUse` on `Edit\|Write` denies, and fires for subagents' tools too ([CC hooks](https://code.claude.com/docs/en/hooks)) | known: `PreToolUse` on `apply_patch` denies; the docs call it "a useful guardrail, not a complete enforcement boundary" ([CX hooks](https://learn.chatgpt.com/docs/hooks)) | to verify: `preToolUse` takes a `Write` matcher, but no blocked edit is documented ([CU hooks](https://docs.grok.com/build/agents-window/hooks)) | known: none; roots are advisory and deprecated ([MCP roots](https://modelcontextprotocol.io/specification/2026-07-28/client/roots)) |
| Veto of done | known: `Stop` and `SubagentStop` with `decision: block`; `TaskCompleted` ([CC hooks](https://code.claude.com/docs/en/hooks)) | known: `Stop` and `SubagentStop` block and continue with the reason ([CX hooks](https://learn.chatgpt.com/docs/hooks)) | known in the editor: `stop` with `followup_message`, up to 5 loops; to verify in the terminal UI ([CU hooks](https://docs.grok.com/build/agents-window/hooks)) | known: none ([MCP MRTR](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/mrtr)) |
| Structured questions | known: `AskUserQuestion`; MCP elicitation in form and URL modes ([CC tools](https://code.claude.com/docs/en/tools-reference), [CC MCP](https://code.claude.com/docs/en/mcp)) | to verify: elicitation shows only with a granular `approval_policy`; `tool/requestUserInput` is experimental ([CX config](https://learn.chatgpt.com/docs/config-file/config-reference), [CX app-server](https://learn.chatgpt.com/docs/app-server)) | known: MCP elicitation is supported; to verify: the "Ask questions" tool's multiple choice ([CU MCP](https://docs.grok.com/build/agents-window/mcp.md)) | known: elicitation, optional for clients; form mode takes flat fields, with no secrets ([MCP elicitation](https://modelcontextprotocol.io/specification/2026-07-28/client/elicitation)) |
| Reshape the harness's UI | known: plugins with mods that draw panes and bands; status line; output styles ([CC mods](https://code.claude.com/docs/en/plugins/mods/overview)) | known: plugins bundle skills, MCP and hooks; the terminal UI offers config only ([CX plugins](https://learn.chatgpt.com/docs/plugins)) | known: plugins bundle rules, skills, hooks and canvases; Open VSX extensions ([CU plugins](https://docs.grok.com/build/agents-window/plugins.md)) | known: none |

What bears on ADR-0187 §6, that the rules sit in git hooks and the CLI:

- Claude Code's `disableAllHooks` or `--bare` turns its hooks off. Cloud
  sessions skip a repository's hooks in some modes. A mod can approve a
  call that a hook would deny.
- Codex hooks need trust, tied to each hook's hash. Its docs call
  `PreToolUse` a guardrail, not an enforcement boundary.
- Grok Build's two surfaces don't share a hook format. Its cloud agents
  run command hooks only.
- A bare MCP client (revision 2026-07-28, which is stateless and has no
  `initialize`) guarantees a server only `tools/call`.

The study's three designs answered this differently. It chose the one
that needs nothing but a tool call, so it works in every client.

## 7. The three designs

The study's synthesis, as the roadmap and the tickets record it:

1. **A conductor in prompts only.** Skills tell the model to keep the
   graph, the claims and the plan. It needs nothing built. It fails
   because a model cannot hold a 40-node graph with claims across a
   compaction, and two chats plan differently from the same state.
2. **An orchestrator of our own.** A daemon or an app owns the workers,
   the queue and the pane. It gives the most control. It means months
   of work before the first measurement, and it duplicates what the
   harnesses ship.
3. **The spine.** State is data, the tools are deterministic, and each
   harness has a thin adapter. It works in a bare MCP client, gains from
   each hook a harness adds, and every decision in it is a pure function
   with a golden table.

The study chose 3 and grafted three pieces onto it: a pure planner
(3701), a charter read that is refused after a compaction (3705), and
golden replays as the semantic conflict check (3704). Design 2 stayed as
the tier 3 north star (3718). ADR-0187 records the reasons.

## 8. What Shuyi lacks

Today, all of it: no planner, no store, no claims, no `status`, no
packs, no routing, no adapter and no eval. Only the cheap engine-side
pieces are scheduled near term (3564–3573).

Some trade-offs nothing in ADR-0187 removes:

- a code change means a Rust rebuild (the Rhai template, 3498, is
  measured against this);
- there is no editor (3526 decides its path);
- the harnesses will likely ship generic task graphs first, so Shuyi's
  part is what needs game knowledge: the asset graph, deterministic
  checks and replays, design-level questions, and clips;
- parallel workers bound their own speed-up;
- no check verifies fun;
- the conflict evidence comes from one repository.
