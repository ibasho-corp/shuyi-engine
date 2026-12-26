"""A real MCP client checks `shuyi mcp` (ticket 3462).

Every other test of the MCP server is a client we wrote (the server's own
tests, `crates/cli/tests/it/mcp.rs`): if we misread the spec, they and the
server agree on the mistake. This one is the official Python SDK's client
(`mcp` on PyPI, pinned by hash in `requirements.txt`), over stdio:

- on **2025-11-25** (the `initialize` handshake) it lists the tools,
  checks that `start`, `step`, `scene` and `new` are there with an input
  schema, lists the resources and reads a skill's `SKILL.md` among them
  (ticket 3434), and calls `start`, `step`, `scene` and `stop`;
- on **2026-07-28** (`server/discover`) it declares the tasks extension
  (`io.modelcontextprotocol/tasks`) and the roots capability, lists the
  resources (a Learn page, and no skill), asks `skills/list` (the skills
  extension, `io.modelcontextprotocol/skills`, which the SDK doesn't
  speak: sent as its own request) and reads one file of a skill's manifest,
  its digest checked, calls `start`, answers the server's `input_required`
  `roots/list` through the SDK's own roots callback, gets a task, polls
  `tasks/get` until it is `completed`, then calls `step` and `stop`.

It prints each call and its result's status, and exits 1 on the first
failure, naming the call. CI's `mcp-client` job runs it:

    python tools/mcp-check/check.py --shuyi target/debug/shuyi \
        --project examples/hello-grid
"""

from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import sys
import time
import warnings
from pathlib import Path
from typing import Any, Literal

import mcp_types as types
from mcp import Client, StdioServerParameters
from mcp.client.extension import ClaimContext, ClientExtension, ResultClaim
from pydantic import ConfigDict, Field

# The roots capability is deprecated on 2026-07-28 but still spoken, and the
# server asks for it: the warning says nothing this check acts on.
warnings.filterwarnings("ignore", category=DeprecationWarning)

TASKS = "io.modelcontextprotocol/tasks"
"""The tasks extension's name, as `server/discover` and the capabilities carry it."""

SKILLS = "io.modelcontextprotocol/skills"
"""The skills extension's name, as `server/discover` declares it."""

LISTED = ("start", "step", "scene", "new")
"""The tools that must be listed, each with an input schema."""

POLL_FOR = 45 * 60
"""How long `start`'s task may work, in seconds: a cold CI build of the game."""


class Failed(Exception):
    """A call that failed: its name and why."""

    def __init__(self, call: str, why: str) -> None:
        super().__init__(f"{call}: {why}")
        self.call = call


CURRENT = ["connect"]
"""The call under way, which an error the SDK raises is named after."""


def say(call: str, status: str) -> None:
    """Prints one call and its result's status."""
    print(f"{call:<36} {status}", flush=True)


def leaves(error: BaseException) -> list[BaseException]:
    """The exceptions inside `error`, out of the SDK's task groups."""
    if isinstance(error, BaseExceptionGroup):
        return [leaf for inner in error.exceptions for leaf in leaves(inner)]
    return [error]


class TaskResult(types.Result):
    """A `tools/call` answered as a task (`resultType: "task"`)."""

    model_config = ConfigDict(extra="allow", populate_by_name=True)

    result_type: Literal["task"] = Field(alias="resultType")
    task_id: str = Field(alias="taskId")
    status: str
    poll_interval_ms: int | None = Field(alias="pollIntervalMs", default=None)


class TaskState(types.Result):
    """What `tasks/get` answers: the task, with its result once completed."""

    model_config = ConfigDict(extra="allow", populate_by_name=True)

    task_id: str = Field(alias="taskId")
    status: str
    status_message: str | None = Field(alias="statusMessage", default=None)
    poll_interval_ms: int | None = Field(alias="pollIntervalMs", default=None)
    result: dict[str, Any] | None = None


class GetTaskParams(types.RequestParams):
    task_id: str = Field(alias="taskId")


class GetTask(types.Request[GetTaskParams, Literal["tasks/get"]]):
    method: Literal["tasks/get"] = "tasks/get"
    params: GetTaskParams


class ListSkillsParams(types.RequestParams):
    pass


class ListSkills(types.Request[ListSkillsParams, Literal["skills/list"]]):
    method: Literal["skills/list"] = "skills/list"
    params: ListSkillsParams


class SkillsListed(types.Result):
    """What `skills/list` answers: each skill's `SKILL.md` URI, front matter
    and manifest."""

    model_config = ConfigDict(extra="allow", populate_by_name=True)

    skills: list[dict[str, Any]]
    next_cursor: str | None = Field(alias="nextCursor", default=None)


class Tasks(ClientExtension):
    """MCP's tasks extension, client side: a call answered as a task is
    polled with `tasks/get` until it ends, and its result is the call's."""

    identifier = TASKS

    def __init__(self) -> None:
        self.polls: list[str] = []
        """Each status `tasks/get` answered, in order."""

    def claims(self) -> list[ResultClaim[Any]]:
        return [ResultClaim(result_type="task", model=TaskResult, resolve=self.resolve)]

    async def resolve(self, task: TaskResult, ctx: ClaimContext) -> types.CallToolResult:
        call = f"{ctx.tool_name} (task {task.task_id})"
        say(f"tools/call {ctx.tool_name}", f"task {task.task_id}: {task.status}")
        deadline = time.monotonic() + POLL_FOR
        interval = (task.poll_interval_ms or 1000) / 1000
        while True:
            # Never past the deadline, whatever interval the server asks for.
            await asyncio.sleep(min(interval, max(deadline - time.monotonic(), 0)))
            # Each poll is bounded too: a server that stops answering fails
            # the call by the deadline, not the job's limit.
            try:
                async with asyncio.timeout(max(deadline - time.monotonic(), 1)):
                    state = await ctx.session.send_request(
                        GetTask(params=GetTaskParams(task_id=task.task_id)), TaskState
                    )
            except TimeoutError:
                raise Failed(call, f"tasks/get unanswered after {POLL_FOR} s") from None
            self.polls.append(state.status)
            if state.status != "working" or len(self.polls) == 1:
                say(f"tasks/get {task.task_id}", state.status)
            if state.status == "completed":
                if state.result is None:
                    raise Failed(call, "completed with no result")
                return types.CallToolResult.model_validate(state.result)
            if state.status != "working":
                raise Failed(call, f"ended {state.status}: {state.status_message}")
            if time.monotonic() > deadline:
                raise Failed(call, f"still working after {POLL_FOR} s")
            interval = (state.poll_interval_ms or 1000) / 1000


def checked(call: str, result: types.CallToolResult) -> dict[str, Any]:
    """The structured content of the tool result `result` of `call`, if it
    has a result and no error. `ok` may be false with a result: `scene` on
    the title screen, which has no stage, says so in `limits`."""
    content = result.structured_content
    if content is None:
        raise Failed(call, "no structuredContent")
    if content.get("op") != call:
        raise Failed(call, f"answered as `{content.get('op')}`")
    if content.get("error") is not None or content.get("result") is None:
        why = content.get("error") or json.dumps(content)[:2000]
        raise Failed(call, f"error: {why}")
    say(call, "ok" if content.get("ok") else f"ran, ok: false ({'; '.join(content.get('limits') or [])})")
    return content


async def listed(client: Client, version: str) -> None:
    """Lists the tools on `version` and checks [`LISTED`] are there."""
    tools = (await client.list_tools()).tools
    by_name = {tool.name: tool for tool in tools}
    for name in LISTED:
        tool = by_name.get(name)
        if tool is None:
            raise Failed(f"tools/list ({version})", f"no `{name}` tool")
        if not tool.input_schema or tool.input_schema.get("type") != "object":
            raise Failed(f"tools/list ({version})", f"`{name}` has no inputSchema")
    say(f"tools/list ({version})", f"ok, {len(tools)} tools")


def text_of(read: types.ReadResourceResult, uri: str) -> str:
    """The text `resources/read` of `uri` answered."""
    contents = read.contents
    if len(contents) != 1 or not isinstance(contents[0], types.TextResourceContents):
        raise Failed(f"resources/read {uri}", "not one text")
    if str(contents[0].uri) != uri:
        raise Failed(f"resources/read {uri}", f"answered {contents[0].uri}")
    return contents[0].text


async def resources(client: Client, version: str) -> list[str]:
    """Lists the resources on `version`: their URIs, a Learn page among them."""
    CURRENT[0] = f"resources/list ({version})"
    uris = [str(resource.uri) for resource in (await client.list_resources()).resources]
    if not any(uri.startswith("shuyi://learn/") for uri in uris):
        raise Failed(CURRENT[0], "no Learn page")
    say(CURRENT[0], f"ok, {len(uris)} resources")
    return uris


async def skills(client: Client) -> None:
    """2026-07-28: `skills/list`, then a read of one file of a skill's
    manifest, its digest and size checked."""
    CURRENT[0] = "skills/list"
    listed = await client.session.send_request(ListSkills(params=ListSkillsParams()), SkillsListed)
    if not listed.skills:
        raise Failed("skills/list", "no skill")
    skill = next((s for s in listed.skills if s["frontmatter"]["name"] == "shuyi-input"), None)
    if skill is None or skill["uri"] != "skill://shuyi-input/SKILL.md":
        raise Failed("skills/list", "no skill://shuyi-input/SKILL.md")
    say("skills/list", f"ok, {len(listed.skills)} skills")
    file = skill["resources"][0]
    CURRENT[0] = f"resources/read {file['uri']}"
    text = text_of(await client.read_resource(file["uri"]), file["uri"])
    data = text.encode()
    if file["digest"] != "sha256:" + hashlib.sha256(data).hexdigest() or file["size"] != len(data):
        raise Failed(CURRENT[0], "its bytes aren't the manifest's digest and size")
    say(CURRENT[0], "ok, its digest")


def server(args: argparse.Namespace) -> StdioServerParameters:
    """`shuyi mcp`, run in the game's folder."""
    return StdioServerParameters(
        command=str(Path(args.shuyi).resolve()), args=["mcp"], cwd=str(args.project)
    )


async def call(client: Client, name: str, arguments: dict[str, Any]) -> dict[str, Any]:
    """Calls the tool `name` with `arguments`: its checked structured content."""
    CURRENT[0] = f"tools/call {name}"
    return checked(name, await client.call_tool(name, arguments))


async def handshake(args: argparse.Namespace) -> None:
    """2025-11-25: `initialize`, the tools, then `start`, `step`, `scene`, `stop`."""
    CURRENT[0] = "initialize"
    async with Client(server(args), mode="legacy") as client:
        version = client.protocol_version
        if version != "2025-11-25":
            raise Failed("initialize", f"the server agreed on {version}, not 2025-11-25")
        say("initialize", f"ok, {version}")
        CURRENT[0] = "tools/list"
        await listed(client, version)
        uris = await resources(client, version)
        skill = next((uri for uri in uris if uri.startswith("skill://")), None)
        if skill is None:
            raise Failed(f"resources/list ({version})", "no skill's SKILL.md")
        CURRENT[0] = f"resources/read {skill}"
        if not text_of(await client.read_resource(skill), skill).startswith("---\n"):
            raise Failed(CURRENT[0], "no front matter")
        say(CURRENT[0], "ok")
        await call(client, "start", {"project": str(args.project)})
        await call(client, "step", {"frames": 2})
        await call(client, "scene", {})
        await call(client, "stop", {})


async def stateless(args: argparse.Namespace) -> None:
    """2026-07-28: `server/discover`, the tools, `start` as a task (after
    the server's `roots/list`), then `step` and `stop`."""
    asked: list[str] = []

    async def roots(_context: Any) -> types.ListRootsResult:
        asked.append("roots/list")
        say("roots/list (input_required)", "answered")
        uri = Path(args.project).as_uri()
        return types.ListRootsResult(roots=[types.Root(uri=uri, name="game")])

    tasks = Tasks()
    CURRENT[0] = "server/discover"
    async with Client(
        server(args), mode="auto", extensions=[tasks], list_roots_callback=roots
    ) as client:
        version = client.protocol_version
        if version != "2026-07-28":
            raise Failed("server/discover", f"the server agreed on {version}, not 2026-07-28")
        extensions = client.server_capabilities.extensions or {}
        for extension in (TASKS, SKILLS):
            if extension not in extensions:
                raise Failed("server/discover", f"no {extension} extension")
        say("server/discover", f"ok, {version}")
        CURRENT[0] = "tools/list"
        await listed(client, version)
        if any(uri.startswith("skill://") for uri in await resources(client, version)):
            raise Failed(f"resources/list ({version})", "a skill, which skills/list lists")
        await skills(client)
        # Relative to the root the server asks for.
        await call(client, "start", {"project": "."})
        if not asked:
            raise Failed("start", "the server never asked roots/list")
        if not tasks.polls or tasks.polls[-1] != "completed":
            raise Failed("start", "it wasn't answered as a task polled to `completed`")
        await call(client, "step", {"frames": 2})
        await call(client, "stop", {})


async def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--shuyi", required=True, help="the built `shuyi` program")
    parser.add_argument("--project", required=True, type=Path, help="the game's folder")
    args = parser.parse_args()
    args.project = args.project.resolve()
    try:
        await handshake(args)
        await stateless(args)
    except Exception as error:  # every failure fails the check, named
        for leaf in leaves(error):
            if isinstance(leaf, Failed):
                print(f"FAILED {leaf}", file=sys.stderr)
            else:
                print(f"FAILED {CURRENT[0]}: {type(leaf).__name__}: {leaf}", file=sys.stderr)
        return 1
    print("mcp-check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
