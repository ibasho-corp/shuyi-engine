//! `cargo xtask pr-title`: a PR's title checked against its head branch
//! before the PR exists, as CI's `tickets` job checks it after (ticket 3918,
//! ADR-0092).
//!
//! - `--hook` reads Claude Code's `PreToolUse` input on stdin. When the
//!   command is `gh pr create` or `gh pr edit` with a `--title` it can read,
//!   it runs [`tickets::pr_kind`] on that title and the PR's head branch,
//!   and refuses the command with `pr_kind`'s message on an error. It is
//!   silent on anything it can't read: another command, a title holding `$`
//!   or a backtick, `--fill`, no `--title`, `gh pr edit` of another PR than
//!   the current branch's, a detached HEAD.
//! - `pr-title "<title>" [--branch <b>]` runs the same check by hand (exit 1
//!   on an error), for a person or a harness without the hook.
//! - `--note [--branch <b>]` prints, when the branch names no ticket, the
//!   titles its PR may take: the pre-push hook's note. It never fails.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::pr_size::hook_input;
use crate::tickets::{self, PrKind};

/// What the command was asked.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub hook: bool,
    pub note: bool,
    pub title: Option<String>,
    pub branch: Option<String>,
}

impl Options {
    /// The options `args` give, or `None` when they don't make one of the
    /// three forms (`--hook`; `--note [--branch <b>]`; `<title> [--branch
    /// <b>]`).
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Options::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--hook" => options.hook = true,
                "--note" => options.note = true,
                "--branch" => options.branch = Some(rest.next()?.clone()),
                flag if flag.starts_with("--") => return None,
                _ if options.title.is_some() => return None,
                title => options.title = Some(title.to_owned()),
            }
        }
        let forms = [options.hook, options.note, options.title.is_some()];
        let one_form = forms.iter().filter(|&&form| form).count() == 1;
        (one_form && !(options.hook && options.branch.is_some())).then_some(options)
    }
}

/// Whether a PR titled `title` on head branch `branch` passes CI's reading
/// of it, or why not (`pr_kind`'s message).
pub fn check(title: &str, branch: &str) -> Result<(), String> {
    tickets::pr_kind(Some(title), branch).map(|_| ())
}

/// The note the pre-push hook prints for `branch`: the titles its PR may
/// take, when the branch names no ticket. `None` when it names one, or when
/// there is no branch (a detached HEAD).
pub fn note(branch: &str) -> Option<String> {
    if branch.is_empty() || tickets::pr_kind(None, branch) != Ok(PrKind::None) {
        return None;
    }
    Some(format!(
        "pr-title: branch `{branch}` names no ticket, so its PR's title must. {}",
        tickets::title_forms()
    ))
}

/// A `gh` step whose title the hook can read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// `gh pr create`, with its `--head` (`-H`) when given, after any
    /// `owner:` prefix.
    Create { title: String, head: Option<String> },
    /// `gh pr edit` of the current branch's PR.
    Edit { title: String },
}

/// One shell word, or a break between two commands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    /// A word, with its quotes removed, and whether it holds nothing the
    /// shell would expand (no `$`, no backtick, no open quote).
    Word {
        text: String,
        readable: bool,
    },
    Break,
}

/// The words of `command`, split as a shell splits them as far as the hook
/// needs: whitespace between words; `;`, `&`, `|`, `(`, `)` and new lines
/// between commands; single and double quotes joined into their word.
fn tokens(command: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut text = String::new();
    let mut in_word = false;
    let mut readable = true;
    let mut chars = command.chars();
    let end =
        |tokens: &mut Vec<Token>, text: &mut String, in_word: &mut bool, readable: &mut bool| {
            if *in_word {
                tokens.push(Token::Word {
                    text: std::mem::take(text),
                    readable: *readable,
                });
            }
            *in_word = false;
            *readable = true;
        };
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() && c != '\n' => {
                end(&mut tokens, &mut text, &mut in_word, &mut readable);
            }
            ';' | '&' | '|' | '(' | ')' | '\n' => {
                end(&mut tokens, &mut text, &mut in_word, &mut readable);
                tokens.push(Token::Break);
            }
            '\'' => {
                in_word = true;
                let mut closed = false;
                for q in chars.by_ref() {
                    if q == '\'' {
                        closed = true;
                        break;
                    }
                    text.push(q);
                }
                readable &= closed;
            }
            '"' => {
                in_word = true;
                let mut closed = false;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => {
                            closed = true;
                            break;
                        }
                        '\\' => match chars.next() {
                            Some(next @ ('"' | '\\')) => text.push(next),
                            Some(next) => {
                                readable &= !matches!(next, '$' | '`');
                                text.push('\\');
                                text.push(next);
                            }
                            None => break,
                        },
                        '$' | '`' => {
                            readable = false;
                            text.push(q);
                        }
                        _ => text.push(q),
                    }
                }
                readable &= closed;
            }
            '$' | '`' => {
                in_word = true;
                readable = false;
                text.push(c);
            }
            '\\' => {
                in_word = true;
                if let Some(next) = chars.next() {
                    text.push(next);
                }
            }
            _ => {
                in_word = true;
                text.push(c);
            }
        }
    }
    end(&mut tokens, &mut text, &mut in_word, &mut readable);
    tokens
}

/// The flags of `gh pr create` and `gh pr edit` that take no value. Every
/// other flag takes the next word.
const SWITCHES: [&str; 13] = [
    "-d",
    "--draft",
    "--dry-run",
    "-e",
    "--editor",
    "-f",
    "--fill",
    "--fill-first",
    "--fill-verbose",
    "--no-maintainer-edit",
    "-w",
    "--web",
    "--remove-milestone",
];

/// A word's text when there is a word and it is readable, else `None`.
fn readable(token: Option<&Token>) -> Option<&str> {
    match token? {
        Token::Word {
            text,
            readable: true,
        } => Some(text),
        _ => None,
    }
}

/// The `gh pr create` and `gh pr edit` steps of `command` whose title the
/// hook can read, in order.
pub fn steps(command: &str) -> Vec<Step> {
    let tokens = tokens(command);
    tokens
        .split(|token| *token == Token::Break)
        .filter_map(step)
        .collect()
}

/// The step one command's words make, when it is a `gh pr create` or `gh
/// pr edit` whose title can be read.
fn step(words: &[Token]) -> Option<Step> {
    let text = |token: &Token| match token {
        Token::Word { text, .. } => text.clone(),
        Token::Break => String::new(),
    };
    let start = words.windows(3).position(|three| {
        text(&three[0]) == "gh"
            && text(&three[1]) == "pr"
            && matches!(text(&three[2]).as_str(), "create" | "edit")
    })?;
    let create = text(&words[start + 2]) == "create";
    // A title or head given but unreadable makes the step silent at once.
    let mut title: Option<String> = None;
    let mut head: Option<String> = None;
    let mut silent = false;
    let mut rest = words[start + 3..].iter();
    while let Some(word) = rest.next() {
        let Token::Word {
            text: word,
            readable: word_readable,
        } = word
        else {
            break;
        };
        let value = |inline: &str| word_readable.then(|| inline.to_owned());
        match word.as_str() {
            "--title" | "-t" => title = Some(readable(rest.next())?.to_owned()),
            "--head" | "-H" => head = Some(readable(rest.next())?.to_owned()),
            flag if flag.starts_with("--title=") => title = Some(value(&flag[8..])?),
            flag if flag.starts_with("--head=") => head = Some(value(&flag[7..])?),
            flag if flag.starts_with("--fill") || flag == "-f" => silent = true,
            flag if SWITCHES.contains(&flag) || (flag.starts_with("--") && flag.contains('=')) => {}
            flag if flag.starts_with('-') => {
                rest.next();
            }
            // A number, URL or branch: `gh pr edit` of another PR.
            _ => silent = true,
        }
    }
    let title = title?;
    if silent {
        return None;
    }
    if create {
        let head = head.map(|head| match head.split_once(':') {
            Some((_owner, branch)) => branch.to_owned(),
            None => head,
        });
        Some(Step::Create { title, head })
    } else {
        Some(Step::Edit { title })
    }
}

/// A Claude Code `PreToolUse` hook's answer that refuses the command with
/// `reason`.
fn deny_json(reason: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": format!("pr-title: {reason}"),
        }
    })
    .to_string()
}

/// The hook's answer for its input `stdin`: nothing, or a refusal carrying
/// `pr_kind`'s message. Branches are read in the session's `cwd`.
pub fn hook_answer(stdin: &str) -> String {
    answer(stdin, current_branch, pr_head)
}

/// [`hook_answer`], with how to read the current branch and the head of
/// the current branch's PR given.
fn answer(
    stdin: &str,
    current: impl Fn(&Path) -> Option<String>,
    pr_head: impl Fn(&Path) -> Option<String>,
) -> String {
    let input = hook_input(stdin);
    let dir = input.cwd.unwrap_or_else(|| PathBuf::from("."));
    for step in steps(&input.command) {
        let (title, branch) = match step {
            Step::Create {
                title,
                head: Some(head),
            } => (title, Some(head)),
            Step::Create { title, head: None } => (title, current(&dir)),
            Step::Edit { title } => (title, pr_head(&dir)),
        };
        let Some(branch) = branch.filter(|branch| !branch.is_empty()) else {
            continue;
        };
        if let Err(why) = check(&title, &branch) {
            return deny_json(&why) + "\n";
        }
    }
    String::new()
}

/// The first line a command prints, when it succeeds.
fn first_line(command: &mut Command) -> Option<String> {
    let output = command.output().ok()?;
    output.status.success().then(|| {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned()
    })
}

/// The branch checked out in `dir`: empty on a detached HEAD, `None` when
/// git fails.
pub fn current_branch(dir: &Path) -> Option<String> {
    first_line(
        Command::new("git")
            .args(["branch", "--show-current"])
            .current_dir(dir),
    )
}

/// The head branch of the PR `gh pr edit` would pick in `dir`, the current
/// branch's (`gh` follows its `merge` ref), or `None` when `gh` can't say.
fn pr_head(dir: &Path) -> Option<String> {
    first_line(
        Command::new("gh")
            .args(["pr", "view", "--json", "headRefName", "-q", ".headRefName"])
            .current_dir(dir),
    )
}

#[cfg(test)]
mod tests;
