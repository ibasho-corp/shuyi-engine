# The MCP server with a real client (CI's `mcp-client` job, CI only)

The `mcp-client` job (ticket 3462) checks `shuyi mcp` with the official
MCP Python SDK's client, `tools/mcp-check/check.py`, on 2025-11-25 and
on 2026-07-28 (its tasks and its `roots/list`), and fails naming the
call. It needs Python 3 and the SDK in a venv, so it isn't one of these
gates. By hand (on Windows, `pip install mcp==2.3.0`: the hashed
`requirements.txt` is Linux's):

```bash
python3 -m venv target/mcp-check && target/mcp-check/bin/pip install --require-hashes -r tools/mcp-check/requirements.txt
cargo build -p shuyi-cli --bin shuyi
target/mcp-check/bin/python tools/mcp-check/check.py --shuyi target/debug/shuyi --project examples/hello-grid
```
