//! `shuyi-guard`: reads a harness hook's tool call on stdin and exits 2,
//! the blocking code, with why on stderr, when the floor refuses it.
//! Cursor's hook gets its answer as JSON on stdout too.

use std::io::{Read, Write};
use std::process::ExitCode;

use shuyi_guard::{System, judge, read_call};

fn main() -> ExitCode {
    let mut input = String::new();
    let call = match std::io::stdin().read_to_string(&mut input) {
        Ok(_) => read_call(&input),
        Err(e) => Err(format!("the hook's input can't be read ({e})")),
    };
    let fallback = std::env::current_dir().unwrap_or_default();
    let (verdict, cursor) = match call {
        Ok(None) => (Ok(()), false),
        Ok(Some(call)) => (judge(&call, &System, &fallback), call.cursor),
        Err(why) => (
            Err(format!(
                "shuyi-guard refused this command: {why}, and it fails closed.\nAllowed: a hook \
                 input with the shell command (ticket 3741)."
            )),
            input.contains("\"command\"") && !input.contains("tool_name"),
        ),
    };
    let mut stdout = std::io::stdout().lock();
    match verdict {
        Ok(()) => {
            if cursor {
                let _ = writeln!(stdout, "{}", serde_json::json!({ "permission": "allow" }));
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            if cursor {
                let answer = serde_json::json!({
                    "permission": "deny",
                    "user_message": message,
                    "agent_message": message,
                });
                let _ = writeln!(stdout, "{answer}");
            }
            ExitCode::from(2)
        }
    }
}
