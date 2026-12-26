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
//!
//! The hook also reads the step's `--body` (`-b`) or `--body-file` (`-F`),
//! and refuses a body `cargo xtask pr-body` fails (ticket 3948), read
//! against the step's head; a body it can't read (`$`, a backtick, stdin's
//! `-`) is left to CI's `tickets` job.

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

/// The body a `gh` step gives: its text, or the file it is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    Text(String),
    File(String),
}

/// The commit a body is read against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Against {
    /// `HEAD`: a `gh pr create` from the current branch.
    Head,
    /// A `gh pr create --head <branch>`.
    Branch(String),
    /// A `gh pr edit`: the head the PR has on GitHub, which may be behind
    /// the local branch.
    PullRequest,
}

/// What one `gh pr create` or `gh pr edit` gives that the hook can read:
/// its title's step, and its body with the commit it is read against.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    title: Option<Step>,
    body: Option<(Body, Against)>,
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

/// One shell word, or what stands between two commands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    /// A word, with its quotes removed, and whether it holds nothing the
    /// shell would expand (no `$`, no backtick, no open quote).
    Word {
        text: String,
        readable: bool,
    },
    Sep(Sep),
}

/// What stands between two commands, as far as where the later one runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sep {
    /// `;`, `&&` or a new line: the later runs where the earlier left it.
    Then,
    /// `|`, `||` or a lone `&`: either side may run apart (a pipeline's
    /// part, a background job) or not at all.
    Apart,
    /// `(`: a subshell starts, which keeps its own directory.
    Open,
    /// `)`: the subshell ends, and its directory with it.
    Close,
}

/// The shell a command is written for: Claude Code's `Bash` tool runs bash,
/// its `PowerShell` tool PowerShell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shell {
    Bash,
    PowerShell,
}

impl Shell {
    /// The shell of a `PreToolUse` input's `tool_name`.
    fn of_tool(tool_name: &str) -> Self {
        if tool_name == "PowerShell" {
            Shell::PowerShell
        } else {
            Shell::Bash
        }
    }
}

/// The words of `command`, split as `shell` splits them as far as the hook
/// needs: whitespace between words; `;`, `&`, `|`, `(`, `)` and new lines
/// between commands; single and double quotes joined into their word.
///
/// - In bash: a backslash escapes the next character, and with a new line
///   is removed (a continued line); a heredoc's body is left out, its `<<`
///   and delimiter too, and `None` when its end can't be found: no word of
///   the command can then be told from its body.
/// - In PowerShell: a backslash is a plain character (a path's), a doubled
///   quote inside quotes is one quote, parentheses open no scope, and a
///   here-string (`@'`, `@"`) or a typographic quote (`‘’‚‛“”„`, which
///   PowerShell reads as quotes) makes the whole command `None`.
fn tokens(command: &str, shell: Shell) -> Option<Vec<Token>> {
    let bash = shell == Shell::Bash;
    let mut tokens = Vec::new();
    let mut text = String::new();
    let mut in_word = false;
    let mut readable = true;
    // The delimiters of the heredocs opened on this line, and whether each
    // strips leading tabs (`<<-`).
    let mut heredocs: Vec<(String, bool)> = Vec::new();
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
            ';' | '&' | '|' | '(' | ')' => {
                end(&mut tokens, &mut text, &mut in_word, &mut readable);
                let doubled = chars.clone().next() == Some(c) && matches!(c, '&' | '|');
                if doubled {
                    chars.next();
                }
                tokens.push(Token::Sep(match c {
                    '|' => Sep::Apart,
                    '&' if !doubled => Sep::Apart,
                    '(' if bash => Sep::Open,
                    ')' if bash => Sep::Close,
                    // `;`, `&&`, and PowerShell's parentheses.
                    _ => Sep::Then,
                }));
            }
            '\n' => {
                end(&mut tokens, &mut text, &mut in_word, &mut readable);
                tokens.push(Token::Sep(Sep::Then));
                for (delimiter, strip_tabs) in heredocs.drain(..) {
                    skip_heredoc_body(&mut chars, &delimiter, strip_tabs)?;
                }
            }
            '@' if !bash && matches!(chars.clone().next(), Some('\'' | '"')) => return None,
            // PowerShell's typographic quotes delimit as `'` and `"` do.
            '\u{2018}'..='\u{201E}' if !bash => return None,
            '<' if bash && chars.clone().next() == Some('<') => {
                end(&mut tokens, &mut text, &mut in_word, &mut readable);
                chars.next();
                match chars.clone().next() {
                    // `<<<`: a here-string, whose word is an argument.
                    Some('<') => {
                        chars.next();
                    }
                    _ => heredocs.push(heredoc_delimiter(&mut chars)?),
                }
            }
            '\'' => {
                in_word = true;
                readable &= single_quoted(&mut chars, &mut text, shell);
            }
            '"' => {
                in_word = true;
                readable &= double_quoted(&mut chars, &mut text, shell);
            }
            '\\' if !bash => {
                in_word = true;
                text.push(c);
            }
            '$' | '`' => {
                in_word = true;
                readable = false;
                text.push(c);
            }
            '\\' => match chars.next() {
                // A continued line: the pair is removed, and starts no word.
                Some('\n') | None => {}
                Some(next) => {
                    in_word = true;
                    text.push(next);
                }
            },
            _ => {
                in_word = true;
                text.push(c);
            }
        }
    }
    end(&mut tokens, &mut text, &mut in_word, &mut readable);
    // A heredoc opened on the last line has no body to end it.
    heredocs.is_empty().then_some(tokens)
}

/// Reads a single-quoted part whose opening `'` was just read into `text`,
/// and says whether it closed. PowerShell's `''` inside is one `'`.
fn single_quoted(chars: &mut std::str::Chars<'_>, text: &mut String, shell: Shell) -> bool {
    while let Some(q) = chars.next() {
        if q != '\'' {
            text.push(q);
        } else if shell == Shell::PowerShell && chars.clone().next() == Some('\'') {
            chars.next();
            text.push('\'');
        } else {
            return true;
        }
    }
    false
}

/// Reads a double-quoted part whose opening `"` was just read into `text`,
/// and says whether it is readable: closed, with no `$` or backtick.
/// PowerShell's `""` is one `"`, and its backslash a plain character.
fn double_quoted(chars: &mut std::str::Chars<'_>, text: &mut String, shell: Shell) -> bool {
    let bash = shell == Shell::Bash;
    let mut readable = true;
    while let Some(q) = chars.next() {
        match q {
            '"' if !bash && chars.clone().next() == Some('"') => {
                chars.next();
                text.push('"');
            }
            '"' => return readable,
            '\\' if !bash => text.push(q),
            '\\' => match chars.next() {
                Some('\n') => {}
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
    false
}

/// The delimiter of a heredoc whose `<<` was just read, with its quotes
/// removed, and whether it strips leading tabs (`<<-`). `None` when there
/// is none.
fn heredoc_delimiter(chars: &mut std::str::Chars<'_>) -> Option<(String, bool)> {
    let strip_tabs = chars.clone().next() == Some('-');
    if strip_tabs {
        chars.next();
    }
    while chars.clone().next().is_some_and(|c| c == ' ' || c == '\t') {
        chars.next();
    }
    // Quotes removed as bash removes them: only where they are syntax.
    let mut delimiter = String::new();
    while let Some(c) = chars.clone().next() {
        if c.is_whitespace() || ";&|()<>".contains(c) {
            break;
        }
        chars.next();
        match c {
            '\'' => delimiter.extend(chars.by_ref().take_while(|&q| q != '\'')),
            '"' => {
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(next @ ('"' | '\\' | '$' | '`')) => delimiter.push(next),
                            Some(next) => {
                                delimiter.push('\\');
                                delimiter.push(next);
                            }
                            None => break,
                        },
                        _ => delimiter.push(q),
                    }
                }
            }
            '\\' => delimiter.extend(chars.next()),
            _ => delimiter.push(c),
        }
    }
    (!delimiter.is_empty()).then_some((delimiter, strip_tabs))
}

/// Skips a heredoc's body, up to and with the line that is `delimiter`.
/// `None` when no line is.
fn skip_heredoc_body(
    chars: &mut std::str::Chars<'_>,
    delimiter: &str,
    strip_tabs: bool,
) -> Option<()> {
    loop {
        let mut line = String::new();
        let mut ended = false;
        for c in chars.by_ref() {
            if c == '\n' {
                ended = true;
                break;
            }
            line.push(c);
        }
        let line = line.trim_end_matches('\r');
        let line = if strip_tabs {
            line.trim_start_matches('\t')
        } else {
            line
        };
        if line == delimiter {
            return Some(());
        }
        if !ended {
            return None;
        }
    }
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

/// The `gh pr create` and `gh pr edit` steps of a bash `command` whose
/// title the hook can read, in order.
#[cfg(test)]
fn steps(command: &str) -> Vec<Step> {
    steps_in(command, Shell::Bash)
}

/// The steps of `command` written for `shell`.
#[cfg(test)]
fn steps_in(command: &str, shell: Shell) -> Vec<Step> {
    located_steps(command, Path::new("."), shell)
        .into_iter()
        .filter_map(|(found, _)| found.title)
        .collect()
}

/// The bodies of a bash `command`'s steps, with their heads, in order.
#[cfg(test)]
fn bodies(command: &str) -> Vec<(Body, Against)> {
    located_steps(command, Path::new("."), Shell::Bash)
        .into_iter()
        .filter_map(|(found, _)| found.body)
        .collect()
}

/// The `gh pr create` and `gh pr edit` steps of `command`, each with the
/// directory its branch is read in: `cwd`, or where an earlier `cd`
/// (`pushd`, `Set-Location`, …) of the command moved, within its bash
/// subshell (PowerShell's parentheses keep no directory of their own).
/// `None` when that can't be told: a `cd` the hook can't follow (`popd`, a
/// `$` in its path, one in a pipeline or behind `||`, one after a block
/// opened, as `if`'s or a brace's, whose commands may not run), or an earlier `git
/// switch`, `git checkout`, `git branch -m` or `gh pr checkout`, which moves
/// the branch even from a subshell.
fn located_steps(command: &str, cwd: &Path, shell: Shell) -> Vec<(Found, Option<PathBuf>)> {
    let Some(tokens) = tokens(command, shell) else {
        return Vec::new();
    };
    let mut here = Some(cwd.to_path_buf());
    // The directories of the enclosing shells, while in a subshell.
    let mut outer: Vec<Option<PathBuf>> = Vec::new();
    let mut branch_moved = false;
    // Whether a block has opened (`if`, `for`, `{`, …), whose commands may
    // not run: from then on a `cd` is never followed.
    let mut guarded = false;
    let mut located = Vec::new();
    let mut words: Vec<Token> = Vec::new();
    // The words of the commands before, which may write a body's file.
    let mut earlier: Vec<String> = Vec::new();
    let mut before = Sep::Then;
    for token in tokens.into_iter().chain([Token::Sep(Sep::Then)]) {
        let Token::Sep(after) = token else {
            words.push(token);
            continue;
        };
        guarded |= words.first().is_some_and(opens_a_block);
        if let Some(mut step) = step(&words) {
            // A file an earlier command names may be written before `gh`
            // reads it (`printf … > b.md; gh pr create -F b.md`): what is
            // there now isn't what `gh` sends, so it is left to CI.
            if let Some((Body::File(file), _)) = &step.body
                && earlier.iter().any(|word| word.ends_with(file.as_str()))
            {
                step.body = None;
            }
            located.push((step, here.clone().filter(|_| !branch_moved)));
        } else {
            match moves(&words, here.as_deref()) {
                Move::Stays => {}
                Move::To(dir) if !guarded && before != Sep::Apart && after != Sep::Apart => {
                    here = Some(dir);
                }
                Move::To(_) | Move::Lost => here = None,
                Move::Branch => branch_moved = true,
            }
        }
        match after {
            Sep::Open => outer.push(here.clone()),
            // An unmatched `)`: where the shell is can't be told.
            Sep::Close => here = outer.pop().flatten(),
            Sep::Then | Sep::Apart => {}
        }
        earlier.extend(words.drain(..).filter_map(|word| match word {
            Token::Word { text, .. } => Some(text),
            Token::Sep(_) => None,
        }));
        before = after;
    }
    located
}

/// What one command does to the directory and branch the steps after it
/// run in.
enum Move {
    /// Neither moves.
    Stays,
    /// A `cd` to this directory.
    To(PathBuf),
    /// A move of the directory the hook can't follow.
    Lost,
    /// A move of the branch.
    Branch,
}

/// The words that open or close a block of bash or PowerShell whose
/// commands may not run.
const BLOCK_WORDS: [&str; 17] = [
    "if", "then", "else", "elif", "fi", "for", "foreach", "while", "until", "do", "done", "case",
    "esac", "switch", "function", "try", "catch",
];

/// Whether a command's first word opens or closes a block: a keyword, or a
/// word starting with a brace (`{`, `{Set-Location`, `}`). Only the first
/// word is read: a later one is an argument (`echo for`).
fn opens_a_block(token: &Token) -> bool {
    matches!(token, Token::Word { text, .. }
        if BLOCK_WORDS.contains(&text.as_str()) || text.starts_with(['{', '}']))
}

/// Whether a word stands before a command's own word: a keyword or a lone
/// brace (`then`, `do`, `{`).
fn before_the_command(token: &Token) -> bool {
    matches!(token, Token::Word { text, .. }
        if BLOCK_WORDS.contains(&text.as_str()) || text.chars().all(|c| matches!(c, '{' | '}')))
}

/// The commands that move the directory.
const CDS: [&str; 8] = [
    "cd",
    "chdir",
    "pushd",
    "popd",
    "Set-Location",
    "sl",
    "Push-Location",
    "Pop-Location",
];

/// What one command's words do to where the steps after it run. Only the
/// command's own word is read as a command (`git`, `cd`), after any keyword
/// or brace before it: an argument never is (`cd git`, `echo cd`).
fn moves(words: &[Token], here: Option<&Path>) -> Move {
    // A command behind a keyword or a brace (`then cd x`, `{Set-Location
    // x}`, `do git switch y`) may not run: its move can't be followed, and
    // a branch's is taken as made.
    let behind = words.first().is_some_and(opens_a_block);
    let words = &words[words.iter().take_while(|w| before_the_command(w)).count()..];
    // Each word without its braces (`{Set-Location`, `x}`).
    let texts: Vec<&str> = words
        .iter()
        .map(|token| match token {
            Token::Word { text, .. } => text.trim_matches(['{', '}']),
            Token::Sep(_) => "",
        })
        .collect();
    match texts.as_slice() {
        ["git", rest @ ..] => {
            if moves_the_branch(rest) {
                Move::Branch
            } else {
                Move::Stays
            }
        }
        ["gh", "pr", "checkout", ..] => Move::Branch,
        [first, ..] if behind && CDS.contains(first) => Move::Lost,
        ["popd" | "Pop-Location", ..] => Move::Lost,
        [
            "cd" | "chdir" | "pushd" | "Set-Location" | "sl" | "Push-Location",
            ..,
        ] => {
            let target = words[1..].iter().find(|word| {
                !matches!(word, Token::Word { text, readable: true } if text.starts_with('-'))
            });
            match (target, here) {
                (
                    Some(Token::Word {
                        text,
                        readable: true,
                    }),
                    Some(here),
                ) if !text.starts_with('~') => Move::To(here.join(native_path(text))),
                _ => Move::Lost,
            }
        }
        _ => Move::Stays,
    }
}

/// Whether `git`'s words `rest` move the branch: `switch`, `checkout`, or
/// `branch -m`.
fn moves_the_branch(rest: &[&str]) -> bool {
    rest.iter()
        .any(|word| matches!(*word, "switch" | "checkout"))
        || rest
            .windows(2)
            .any(|pair| pair[0] == "branch" && matches!(pair[1], "-m" | "-M" | "--move"))
}

/// `path` as this system reads it: Git Bash's `/d/x` is `d:/x` on Windows.
fn native_path(path: &str) -> PathBuf {
    let bytes = path.as_bytes();
    let drive = bytes.len() >= 2
        && bytes[0] == b'/'
        && bytes[1].is_ascii_alphabetic()
        && (bytes.len() == 2 || bytes[2] == b'/');
    if cfg!(windows) && drive {
        PathBuf::from(format!("{}:/{}", &path[1..2], path.get(3..).unwrap_or("")))
    } else {
        PathBuf::from(path)
    }
}

/// What one command's words give, when it is a `gh pr create` or `gh pr
/// edit` whose title or body can be read.
fn step(words: &[Token]) -> Option<Found> {
    let text = |token: &Token| match token {
        Token::Word { text, .. } => text.clone(),
        Token::Sep(_) => String::new(),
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
    let mut body: Option<Body> = None;
    let mut silent = false;
    // `--repo` (`-R`): a PR of another repository, whose facts aren't here.
    let mut elsewhere = false;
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
            // A body it can't read is left to CI: the title is still read.
            "--body" | "-b" => body = readable(rest.next()).map(|b| Body::Text(b.to_owned())),
            "--body-file" | "-F" => {
                body = readable(rest.next()).map(|f| Body::File(f.to_owned()));
            }
            flag if flag.starts_with("--title=") => title = Some(value(&flag[8..])?),
            flag if flag.starts_with("--head=") => head = Some(value(&flag[7..])?),
            flag if flag.starts_with("--body=") => body = value(&flag[7..]).map(Body::Text),
            flag if flag.starts_with("--body-file=") => {
                body = value(&flag[12..]).map(Body::File);
            }
            "--repo" | "-R" => {
                elsewhere = true;
                rest.next();
            }
            flag if flag.starts_with("--repo=") => elsewhere = true,
            flag if flag.starts_with("--fill") || flag == "-f" => silent = true,
            flag if SWITCHES.contains(&flag) || (flag.starts_with("--") && flag.contains('=')) => {}
            flag if flag.starts_with('-') => {
                rest.next();
            }
            // A number, URL or branch: `gh pr edit` of another PR.
            _ => silent = true,
        }
    }
    // Stdin's `-` (a heredoc's, a pipe's) can't be read before it runs, and
    // another repository's facts aren't here.
    let body = body.filter(|body| *body != Body::File("-".to_owned()) && !elsewhere);
    if silent || (title.is_none() && body.is_none()) {
        return None;
    }
    let head = head.map(|head| match head.split_once(':') {
        Some((_owner, branch)) => branch.to_owned(),
        None => head,
    });
    let title = title.map(|title| {
        if create {
            Step::Create {
                title,
                head: head.clone(),
            }
        } else {
            Step::Edit { title }
        }
    });
    Some(Found {
        title,
        body: body.map(|body| {
            let against = match (create, head) {
                (false, _) => Against::PullRequest,
                (true, Some(head)) => Against::Branch(head),
                (true, None) => Against::Head,
            };
            (body, against)
        }),
    })
}

/// A Claude Code `PreToolUse` hook's answer that refuses the command with
/// `reason`.
fn deny_json(reason: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    })
    .to_string()
}

/// The hook's answer for its input `stdin`: nothing, or a refusal carrying
/// `pr_kind`'s message. Branches are read in the session's `cwd`, or where
/// the command's own `cd` moved.
pub fn hook_answer(stdin: &str) -> String {
    answer_with(stdin, current_branch, pr_head, check_body)
}

/// [`hook_answer`], with how to read the current branch and the head of
/// the current branch's PR given, and no body checked.
#[cfg(test)]
fn answer(
    stdin: &str,
    current: impl Fn(&Path) -> Option<String>,
    pr_head: impl Fn(&Path) -> Option<String>,
) -> String {
    answer_with(stdin, current, pr_head, |_, _, _| Ok(()))
}

/// `body`'s problems, read in `dir` against the commit `against` names, as
/// `cargo xtask pr-body` reads them. A file, a PR's head or a commit that
/// can't be read leaves the body to CI.
fn check_body(dir: &Path, against: &Against, body: &Body) -> Result<(), String> {
    let head = match against {
        Against::Head => "HEAD".to_owned(),
        Against::Branch(branch) => branch.clone(),
        Against::PullRequest => {
            let pushed = first_line(
                Command::new("gh")
                    .args(["pr", "view", "--json", "headRefOid", "-q", ".headRefOid"])
                    .current_dir(dir),
            );
            match pushed.filter(|oid| !oid.is_empty()) {
                Some(oid) => oid,
                None => return Ok(()),
            }
        }
    };
    let here = first_line(
        Command::new("git")
            .args(["cat-file", "-e", &format!("{head}^{{commit}}")])
            .current_dir(dir),
    );
    if here.is_none() {
        return Ok(());
    }
    let text = match body {
        Body::Text(text) => text.clone(),
        Body::File(file) => match std::fs::read_to_string(dir.join(native_path(file))) {
            Ok(text) => text,
            Err(_) => return Ok(()),
        },
    };
    let Ok(repo) = crate::pr_size::repo_of(dir) else {
        return Ok(());
    };
    let problems = crate::pr_body::run(&repo, &text, None, Some(&head));
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// [`hook_answer`], with how to read the branches and check a body given.
fn answer_with(
    stdin: &str,
    current: impl Fn(&Path) -> Option<String>,
    pr_head: impl Fn(&Path) -> Option<String>,
    body_check: impl Fn(&Path, &Against, &Body) -> Result<(), String>,
) -> String {
    let input = hook_input(stdin);
    let dir = input.cwd.unwrap_or_else(|| PathBuf::from("."));
    let tool: serde_json::Value = serde_json::from_str(stdin).unwrap_or_default();
    let shell = Shell::of_tool(tool["tool_name"].as_str().unwrap_or_default());
    for (found, place) in located_steps(&input.command, &dir, shell) {
        if let (Some((body, against)), Some(place)) = (&found.body, &place)
            && let Err(why) = body_check(place, against, body)
        {
            return deny_json(&format!("pr-body: {why}")) + "\n";
        }
        let Some(step) = found.title else {
            continue;
        };
        let (title, branch) = match step {
            Step::Create {
                title,
                head: Some(head),
            } => (title, Some(head)),
            Step::Create { title, head: None } => (title, place.as_deref().and_then(&current)),
            Step::Edit { title } => (title, place.as_deref().and_then(&pr_head)),
        };
        let Some(branch) = branch.filter(|branch| !branch.is_empty()) else {
            continue;
        };
        if let Err(why) = check(&title, &branch) {
            return deny_json(&format!("pr-title: {why}")) + "\n";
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
