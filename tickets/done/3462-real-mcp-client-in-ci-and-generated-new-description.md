---
id: "3462"
title: "A real MCP client checks the server in CI, and the `new` tool's description is generated from the templates and the input"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3462 — A real MCP client checks the server in CI, and the `new` tool's description is generated

## Context

The retro of PRs #489–#680 (2026-11-28) found two gaps in the MCP
server's checks. Both are of one kind: what a client sees is written or
tested by us alone.

**(a) Only our own client speaks to the server.** 3435 (done) gave the
server protocol 2026-07-28 (`STATELESS`, `crates/cli/src/mcp/server.rs:75`),
3436 (done) ran the long tools as tasks, and 3440 (done) ran forwarded
calls as tasks. Every test of it is a client we wrote:

- `crates/cli/src/mcp/server/tests/tasks.rs` drives `Server::handle`
  with a fake `Forward`, in process;
- `crates/cli/tests/it/mcp.rs` (`Client`, line 36) spawns `shuyi mcp`
  and writes JSON-RPC by hand, on the older protocols (it never names
  2026-07-28 or `tasks/get`).

Neither PR checked a client that someone else wrote. 3436's acceptance
criterion (its line 160) and 3440's (lines 104–113) read
`[x] ~~Checked by hand in Claude Code …~~ (not done …)`: each session
drove the server over stdio with messages it wrote itself. If we
misread the spec, our tests and our server agree on the same mistake,
and the first client to notice is a person's.

**(b) The `new` tool's description is kept by hand.** `const NEW` in
`crates/cli/src/mcp.rs` (lines 437–446) names the template's short names
(`grid`, `blank`) and `NewInput`'s fields (`name`, `id`, `storage`,
`engine`, `private_url`, `force`, …) as literal text. The short names
live in `templates/shuyi-default/template.ron` (`short_names`, line 41),
and `new::usage` already reads them from `template::built_in()` through
`short_names` (`crates/cli/src/contract/new.rs:394`, called at line 683).
`NewInput` is `crates/cli/src/contract/new.rs:97`. The test of the
description (`crates/cli/src/mcp/tests.rs:151-153`) checks two
substrings, "from the session's folder" and "`questions`". A new short
name or a new field leaves the description wrong, and nothing fails.

The wizard's command line has two more hand-kept lists, in
`crates/cli/src/contract/new/questions.rs`: `TAKES_A_VALUE` (line 44,
`new`'s options that take a value, so `parse` passes the value on
unread) and the flags `parse` matches for `Flags` (line 60; the arms at
lines 93–118). 3429 (done) checks every flag the usage names against the
op's input (`crates/cli/src/contract/flags.rs`: `CLI_ONLY` at line 22,
`RENAMED` at line 87). But it reads the usage text, not these lists: a
value flag added to `parse_args` and the usage but not to
`TAKES_A_VALUE` makes `new --name --github` read `--github` as a name,
and the test still passes.

## Nick input

None.

## Scope

**In:**

- **(a) The client.** A folder `tools/mcp-check/`, made as
  `tools/web-check/` is: `requirements.in`, a hash-pinned
  `requirements.txt` from `pip-compile --generate-hashes`, and
  `check.py`. It uses an official MCP SDK's client (the Python SDK,
  `mcp` on PyPI, unless step 1 finds it can't), over stdio, against the
  built `shuyi mcp` in `examples/hello-grid`. It:
  - initializes on **2025-11-25**, lists the tools, and checks that
    `start`, `step`, `scene` and `new` are among them, each with an
    `inputSchema`;
  - calls `start` (with `project`), then `step`, then `scene`, and
    checks each result has `structuredContent` with no `error`;
  - on **2026-07-28**, if the pinned SDK speaks it: declares the tasks
    extension, calls `start` as a task, polls `tasks/get` until the task
    is `completed`, then calls `step`; and answers the server's
    `input_required` `roots/list` request (3435's `ROOTS`) through the
    SDK's own roots handler;
  - prints each call and its result's status, and exits 1 on the first
    failure, naming the call.
- **A CI job `mcp-client`** in `.github/workflows/ci.yml`, run when
  `needs.changes.outputs.code == 'true'`, as `web-render` sets up Python
  (a venv, `pip install --require-hashes -r …`). It builds `shuyi` once
  (`cargo build -p shuyi-cli --bin shuyi`), runs `check.py`, and is
  added to `ci-result`'s `needs`. A Dependabot `pip` entry for
  `/tools/mcp-check`, as `/tools/web-check` has.
- **Licences (ADR-0002 §8).** Nothing in `tools/mcp-check` ships in a
  game, but each package in `requirements.txt` is under one of §8's code
  licences, and none is denied. Read each package's licence from its
  PyPI metadata (`pip show`, or the `License` and classifiers) and list
  them in the completion notes. The Python SDK is MIT. If a package is
  denied or unknown, use another SDK release or the TypeScript SDK, and
  say why.
- **A test fails first.** The PR shows the job failing on a broken
  server: a local run with `tasks/get` answering a wrong status (or any
  one-line break the client catches), in the completion notes.
- **(b) The description, generated.** `NEW` becomes the fixed text
  around two generated lists: the short names from
  `template::built_in()`'s `short_names` (through `new::short_names`, so
  `usage` and the tool say the same), and the optional fields from
  `NewInput`'s schema (the `new` tool's `inputSchema` `properties`, less
  the ones the prose already explains: `dir`, `template`, `answers`,
  `set`, `questions`). `description` returns `&'static str` today: keep
  that with a `LazyLock<String>`, or change it to return `Cow<'static,
  str>`, whichever is smaller. The short names' glosses ("a title and a
  turn-based grid stage…") go, since `template.ron` keeps them only as
  comments; `questions: true` lists what each answer does.
- **The description's test** (`crates/cli/src/mcp/tests.rs`, beside the
  one at line 151): every short name of the built-in template and every
  property of `NewInput`'s schema appears in the description, in
  backticks. It fails on today's `NEW` if a property is taken out of
  the text (shown in the completion notes).
- **The wizard's flags under 3429's test** (`crates/cli/src/contract/flags.rs`):
  - every flag the `new` usage shows with a value (`--name NAME`) is in
    `TAKES_A_VALUE`, is one `questions::parse` reads a value for
    (`--owner`, `--visibility`, `--assets-visibility`, `--private`,
    `--private-folder`), or is a concern's flag
    (`wizard::concern_flag`), and every entry of `TAKES_A_VALUE` is shown
    with a value;
  - every flag `questions::parse` matches is in the usage and in
    `CLI_ONLY` or `RENAMED`. To read `parse`'s flags, give `questions.rs`
    a `const FLAGS: &[(&str, bool)]` (the flag, whether it takes a
    value) that `parse` matches through, and `TAKES_A_VALUE` stays for
    `parse_args`' own;
  - each GitHub question's flag (the last argument of the question
    builders, `github_question` at line 217 to
    `assets_visibility_question` at line 298: `"--github"`, `"--visibility"`,
    `"--private"`, `"--assets-visibility"` and the folders' question's)
    is one of `FLAGS`.
- **Behaviour for a game:** none. The `new` tool's description changes
  wording; no type, flag or answer changes. No break.

**Out (do not do):**

- Taking out the by-hand checks of 3434 and 3437: Claude Code's own
  interface is what they check, and this client is not it.
- A lint that refuses a struck acceptance criterion: another ticket of
  this retro.
- 3427's test that each description names its input's required
  properties: the generated `new` text names every property, so it
  passes whichever lands first, and 3427 needs no change.
- Other tools' descriptions (3427's).
- Running the client on Windows or macOS: stdio is the same; one Linux
  job.

**Either order with 3434:** if 3434 is done, `check.py` also asks
`resources/list` on 2025-11-25 and reads one `skill://` resource it
lists; and, if the pinned SDK speaks 2026-07-28, asks `resources/list`
there (a Learn page listed) and `skills/list` if it speaks the skills
extension, reading one `skill://` URI `skills/list` names. The
2026-07-28 calls the pinned SDK can't make go to step 1's follow-up
ticket, which lists them. If not, nothing to do (3434 adds those calls
to `check.py`).

**Either order with 3437:** if 3437 is done and the pinned SDK speaks
2026-07-28, `check.py` also declares `elicitation` there, calls `new`
with a scratch `dir`, accepts the first form with its defaults through
the SDK's elicitation handler, and checks that the game is made; if the
SDK doesn't speak it, that call goes to step 1's follow-up ticket. If
not, nothing to do (3437 adds that call to `check.py`).

**Estimated size:** about 900 lines (code 400, tests 350, docs 150),
`requirements.txt` not counted.

**Split:** past 900 lines, split off part (b) (the description and the
wizard's flags) into a new ticket.

## Implementation steps

1. **Pick the client.** Read the Python SDK's release notes (and the
   TypeScript SDK's, `@modelcontextprotocol/sdk`): the newest release
   that speaks 2025-11-25 over stdio, and whether it speaks 2026-07-28
   and its tasks. Pin that one. If no release speaks 2026-07-28, the
   job checks 2025-11-25 alone, the completion notes say so, and you
   write a follow-up ticket (`write-ticket`) for the 2026-07-28 calls,
   blocked by nothing, which says to try the SDK's newer release.
   No issue or PR on the SDK (`AGENTS.md`, rule 12).
2. Write `tools/mcp-check/check.py` and its requirements; run it
   locally against `cargo run -p shuyi-cli -- mcp` in
   `examples/hello-grid` (under WSL or Linux if the Windows venv is
   awkward). Break the server on purpose once and see it fail.
3. Add the `mcp-client` job, the `ci-result` need and the Dependabot
   entry.
4. Generate `NEW`; write its test.
5. Add `FLAGS` to `questions.rs` and the three checks to `flags.rs`'s
   tests; see each fail once on a flag removed from a list.
6. Docs: `docs/contract.md`'s *The MCP server* says a real client checks
   it in CI (one sentence, the job's name); `docs/README.md`'s row for
   CI's checks, if one lists the jobs.

## Acceptance criteria

- [x] The `mcp-client` job runs on a code PR, passes on this branch,
      and is in `ci-result`'s `needs`.
- [x] `check.py` lists the tools and calls `start`, `step` and `scene`
      on 2025-11-25 through an official SDK's client, pinned by hash.
- [x] On 2026-07-28, `start` runs as a task that `check.py` polls to
      `completed`, then `step` answers; or the completion notes say no
      pinned SDK release speaks 2026-07-28 and name the follow-up
      ticket.
- [x] A broken server fails the job, naming the call (completion notes).
- [x] Every package in `tools/mcp-check/requirements.txt` has one of
      ADR-0002 §8's code licences, listed in the completion notes: all
      but `typing-extensions` (PSF-2.0, permissive, not denied), as in
      `tools/web-check` (see the notes).
- [x] The `new` tool's description names every short name of the
      built-in template and every property of `NewInput`'s schema, and
      no short name or field is a literal in `crates/cli/src/mcp.rs`
      (beside the five its words explain, `NEW_EXPLAINED`, as the scope
      says).
- [x] A value flag of `new`'s usage left out of `TAKES_A_VALUE` and
      `FLAGS` fails a test, and so does a flag of `FLAGS` the usage
      doesn't show (each tried once; completion notes).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- CI: the `mcp-client` job.
- Unit: the description's names and fields; the flags' three checks.
- Manual: the job failing on a broken server, once.

## Completion notes

**(a) The client.** `tools/mcp-check/` (`requirements.in`, a hash-pinned
`requirements.txt`, `check.py`) runs the official MCP Python SDK's
client, `mcp` 2.3.0 (2026-10-02, the newest release), over stdio
against `shuyi mcp` in `examples/hello-grid`:

- **2025-11-25** (`mode="legacy"`, the `initialize` handshake): checks
  the agreed version, lists the tools (`start`, `step`, `scene` and
  `new`, each with an object `inputSchema`), then calls `start` (an
  absolute `project`), `step`, `scene` and `stop`.
- **2026-07-28** (`mode="auto"`: `server/discover`): checks the agreed
  version and the tasks extension in the server's capabilities, lists
  the tools, then calls `start` with `project: "."`. The server answers
  `input_required` with its `roots/list` (3435's `ROOTS`); the SDK's own
  driver answers it through its `list_roots_callback` and calls again,
  and that call answers a task. A `ClientExtension` of check.py's
  (`Tasks`: the identifier `io.modelcontextprotocol/tasks`, a
  `ResultClaim` of `resultType: "task"`) is the extension's client
  side: the SDK declares it in each request's `clientCapabilities` and
  hands it the task, which it polls with `tasks/get` until `completed`,
  answering the task's result. Then `step` and `stop`.

Step 1: 2.3.0 speaks 2026-07-28 (`MODERN_PROTOCOL_VERSIONS`, its
`server/discover` probe, `input_required` and client extensions), so no
follow-up ticket for the 2026-07-28 calls. It has no tasks extension of
its own (only 2025-11-25's task types), hence check.py's, about 60
lines, through the SDK's extension interface. The TypeScript SDK wasn't
needed.

Each result is checked for `structuredContent` naming its op, with a
`result` and no `error`. `scene` on Hello, Grid's title screen answers
`ok: false` with a result and the limit "no scene: no stage is open",
which check.py prints and accepts: the ticket asks for no `error`, and
that answer is right.

The run on this branch, locally (Windows, the SDK from PyPI unhashed):

```text
initialize                           ok, 2025-11-25
tools/list (2025-11-25)              ok, 27 tools
start                                ok
step                                 ok
scene                                ran, ok: false (no scene: no stage is open (the top screen is `title`))
stop                                 ok
server/discover                      ok, 2026-07-28
tools/list (2026-07-28)              ok, 27 tools
roots/list (input_required)          answered
tools/call start                     task shuyi-1: working
tasks/get shuyi-1                    working
tasks/get shuyi-1                    completed
start                                ok
step                                 ok
stop                                 ok
mcp-check: ok
```

**A broken server fails it.** With `tasks.rs`'s `json` answering
`"complete"` for a completed task (one word, then reverted), the same
run ends with exit code 1:

```text
tasks/get shuyi-1                    complete
FAILED start (task shuyi-1): ended complete: None
```

**The job.** `mcp-client` in `ci.yml` (on `code`: `setup-linux.sh`, a
venv, `pip install --require-hashes`, `cargo build -p shuyi-cli --bin
shuyi`, then check.py), in `ci-result`'s `needs` after `playtest` (the
sound give-up's footprint quotes the words around `web-render`), and a
`gates.rs` entry marking it CI's alone, with how to run it by hand. A
Dependabot `pip` entry for `/tools/mcp-check`, grouped as web-check's
is.

**Licences** (PyPI's metadata: `license_expression`, else `license` and
the classifiers, read 2026-11-29): annotated-types 0.8.0 MIT, anyio
4.16.0 MIT, attrs 26.1.0 MIT, cffi 2.1.1 MIT-0, click 8.5.1
BSD-3-Clause, cryptography 50.0.2 Apache-2.0 OR BSD-3-Clause, h11
0.16.0 MIT, httpcore2 2.16.2 BSD-3-Clause, httpx2 2.16.2 BSD-3-Clause,
idna 3.20 BSD-3-Clause, jsonschema 4.26.0 MIT,
jsonschema-specifications 2025.9.1 MIT, mcp 2.3.0 MIT, mcp-types 2.3.0
MIT, opentelemetry-api 1.45.2 Apache-2.0, pycparser 3.12 BSD-3-Clause,
pydantic 2.14.4 MIT, pydantic-core 2.50.5 MIT, pyjwt 2.15.1 MIT,
python-multipart 0.0.34 Apache-2.0, referencing 0.37.0 MIT, rpds-py
2026.9.1 MIT, sse-starlette 3.7.1 BSD-3-Clause, starlette 1.10.0
BSD-3-Clause, truststore 0.10.5 MIT, typing-extensions 4.16.0 PSF-2.0,
typing-inspection 0.4.5 MIT, uvicorn 0.55.0 BSD-3-Clause. None is
denied. `typing-extensions` is PSF-2.0, permissive but not on §8's
list: pydantic needs it, so every SDK release has it, as
`tools/web-check`'s Playwright does (ticket 2019); nothing here ships
in a game.

**(b) The description.** `NEW` is a `LazyLock<String>` that
`new_description` makes: fixed words around the built-in template's
short names (`new::short_names`, now public and returning the names,
which `new`'s usage and its "no template" error join) and the input
schema's properties less `NEW_EXPLAINED` (`dir`, `template`, `answers`,
`set`, `questions`). The short names' glosses and `engine`'s and
`force`'s went; the words say each field is described in the input
schema. The test `the_new_tools_description_names_every_short_name_and_field`
checks every short name and every property in backticks, and that each
of `NEW_EXPLAINED` is a property. On today's `NEW` with `storage` taken
out of its words, it fails: "storage: Make a new game in `dir` …".

**The wizard's flags.** `questions.rs` has `FLAGS`: each flag `parse`
reads itself, with whether it takes a value. `parse` looks a flag up
there and `Flags::read` matches it, so a flag `parse` reads is one of
`FLAGS`; `TAKES_A_VALUE` stays for `parse_args`' own. Three tests in
`contract/flags/tests.rs`, beside 3429's:

- `new_s_value_flags_are_the_ones_its_wizard_reads_a_value_for`: each
  flag the usage's synopsis shows with a value (a word in capitals, or
  choices with `|`) is in `TAKES_A_VALUE`, in `FLAGS` with `true` or a
  concern's flag; each of those is shown with one, and none of `FLAGS`
  without a value is;
- `every_flag_the_wizard_reads_is_in_new_s_usage_and_placed`: each of
  `FLAGS` is in the usage, in `CLI_ONLY` or `RENAMED`, and changes
  `Flags` when given;
- `each_github_question_s_flag_is_one_the_wizard_reads`: the six GitHub
  questions' flags.

Tried once: with `--storage` taken out of `TAKES_A_VALUE` and
`("--made-up", false)` added to `FLAGS`, two tests failed, saying "`new
--storage` is shown with a value, but the wizard doesn't read one" and
"the wizard reads `--made-up`, which `new`'s usage never names" (with
"neither `CLI_ONLY` nor `RENAMED` places" and "answers nothing").

**Deviations.**

- `requirements.txt` was made by pip-compile under WSL (Linux, Python
  3.12, CI's platform), not on Windows: `mcp` needs `pywin32` on
  Windows, which pip-compile would pin with no marker, and Linux can't
  install it. On Windows the SDK installs unhashed (`pip install
  mcp==2.3.0`), as the `run-gates` skill now says.
- The ticket's line numbers had moved (`NEW` was at `mcp.rs:761`, not
  437); every name held. The ticket is a day old.
- `check.py` also calls `stop` in each session, so the game ends with
  it.

**Docs.** `docs/contract.md`'s *The MCP server* says a real client
checks it, naming the job; the `run-gates` skill has a section on the
job, CI's alone, and how to run it by hand. `docs/README.md` names no
CI job in a row: no change there.

**Size.** `cargo xtask pr-size`: about 1,230 counted lines, 569 of
them `requirements.txt` (data), which the ticket's estimate leaves out;
about 660 without it, under the split's 900.

**3434 and 3437**: their clauses that waited on this ticket now say what
holds ("**From 3462 (done):**"): each adds its calls to `check.py`.

Behaviour: shuyi-cli: the `new` tool's description lists the template's short names (`blank` or `grid`, in the template's order) and the input's fields beyond the five it explains, without the short names' glosses. Searched the game for `private_url`, `TAKES_A_VALUE` and `short_names`: one hit, a UI test's own `short_names`, not this.

No break: `new::short_names` is new in the public API (it was private) and returns the names; nothing else public changes.

Book: none, the book never quotes the `new` tool's description or the wizard's parser, and `short_names` is a helper it has no place for.

Skills: none, no schema, template, format or problem code changed: `new`'s input is the same, and only the tool's description moved.

Follow-ups: none
