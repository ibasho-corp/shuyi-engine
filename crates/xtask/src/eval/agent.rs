//! An agent of the eval's runs in CI (ticket 2525): one small adapter type
//! each, its command line and how its stream reads. The first is Claude
//! Code ([`ClaudeCode`]), on Nick's subscription (`D-2026-12-14.11`); each
//! other agent is a ticket of its own (3986, Codex).

use std::path::Path;

use serde_json::Value;

/// What a run's stream said: the model, the MCP servers' state, and the
/// last result, if it got that far.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stream {
    /// The model the agent reported at its start.
    pub model: Option<String>,
    /// Each MCP server, by name, with its status (`connected`).
    pub mcp: Vec<(String, String)>,
    /// The final result event, if there is one.
    pub result: Option<Outcome>,
}

/// A run's final result event.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    /// The agent's own estimate of the run's cost, in US dollars.
    pub cost_usd: Option<f64>,
    /// The turns the run took.
    pub turns: Option<u64>,
    /// Its tokens.
    pub tokens: Tokens,
}

/// A run's tokens, as its result event gives them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    /// Input tokens, outside the cache.
    pub input: u64,
    /// Output tokens.
    pub output: u64,
    /// Input read from the cache.
    pub cache_read: u64,
    /// Input written to the cache.
    pub cache_write: u64,
}

impl Stream {
    /// Whether the MCP server `name` connected.
    pub fn connected(&self, name: &str) -> bool {
        self.mcp.iter().any(|(n, s)| n == name && s == "connected")
    }
}

/// What one run asks of the agent.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask<'a> {
    /// The first message: the task's prompt, the run line and the cap.
    pub message: &'a str,
    /// The model id.
    pub model: &'a str,
    /// Its spend cap, in US dollars.
    pub per_run_usd: f64,
    /// The MCP configuration file.
    pub mcp_config: &'a Path,
    /// The MCP servers it names.
    pub servers: &'a [String],
}

/// An agent's adapter.
pub trait Adapter {
    /// The program to run.
    fn program(&self) -> &'static str;
    /// The environment variable that holds its credential: only the
    /// agent's process gets it, in an environment cleared of every other
    /// (an `ANTHROPIC_API_KEY` would win over a subscription's token).
    fn key(&self) -> &'static str;
    /// The arguments of one non-interactive run, its stream on stdout.
    fn args(&self, ask: &Ask<'_>) -> Vec<String>;
    /// The arguments that print its version.
    fn version_args(&self) -> Vec<String>;
    /// What its stream says.
    fn read(&self, stream: &str) -> Stream;
}

/// The adapter of id `id`.
pub fn adapter(id: &str) -> Option<&'static dyn Adapter> {
    match id {
        "claude-code" => Some(&ClaudeCode),
        _ => None,
    }
}

/// Claude Code's non-interactive mode, `claude -p` (read 2026-12-14 at
/// <https://code.claude.com/docs/en/headless> and its CLI reference).
pub struct ClaudeCode;

impl Adapter for ClaudeCode {
    fn program(&self) -> &'static str {
        "claude"
    }

    /// A subscription's token, from `claude setup-token`.
    fn key(&self) -> &'static str {
        "CLAUDE_CODE_OAUTH_TOKEN"
    }

    fn args(&self, ask: &Ask<'_>) -> Vec<String> {
        let mut tools = vec!["Bash", "Edit", "Write", "WebFetch", "WebSearch"]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        tools.extend(ask.servers.iter().map(|s| format!("mcp__{s}")));
        [
            "-p",
            ask.message,
            "--model",
            ask.model,
            "--max-budget-usd",
            &format!("{:.2}", ask.per_run_usd),
            "--output-format",
            "stream-json",
            "--verbose",
            "--permission-mode",
            "acceptEdits",
            "--allowedTools",
            &tools.join(","),
            "--permission-prompts",
            "none",
            "--mcp-config",
            &ask.mcp_config.to_string_lossy(),
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn version_args(&self) -> Vec<String> {
        vec!["--version".to_owned()]
    }

    /// One JSON event a line: `system`/`init` with the model and
    /// `mcp_servers`, and a last `result` with `total_cost_usd`,
    /// `num_turns` and `usage`. A line that isn't JSON is skipped.
    fn read(&self, stream: &str) -> Stream {
        let mut out = Stream::default();
        for line in stream.lines() {
            let Ok(event) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let field = |name: &str| event.get(name).and_then(Value::as_str);
            match (field("type"), field("subtype")) {
                (Some("system"), Some("init")) => {
                    out.model = field("model").map(str::to_owned);
                    out.mcp = event
                        .get("mcp_servers")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|s| {
                            Some((
                                s.get("name")?.as_str()?.to_owned(),
                                s.get("status")?.as_str()?.to_owned(),
                            ))
                        })
                        .collect();
                }
                (Some("result"), _) => {
                    let usage = event.get("usage");
                    let count = |name: &str| {
                        usage
                            .and_then(|u| u.get(name))
                            .and_then(Value::as_u64)
                            .unwrap_or(0)
                    };
                    out.result = Some(Outcome {
                        cost_usd: event.get("total_cost_usd").and_then(Value::as_f64),
                        turns: event.get("num_turns").and_then(Value::as_u64),
                        tokens: Tokens {
                            input: count("input_tokens"),
                            output: count("output_tokens"),
                            cache_read: count("cache_read_input_tokens"),
                            cache_write: count("cache_creation_input_tokens"),
                        },
                    });
                }
                _ => {}
            }
        }
        out
    }
}
