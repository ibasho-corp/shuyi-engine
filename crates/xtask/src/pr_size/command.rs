//! What a shell command asks of git, as far as the `pr-size` hook needs it:
//! whether it commits, pushes or opens a PR, and whether its commit records
//! more than the index (ticket 3950).
//!
//! The command is split as a POSIX shell splits it, enough for the forms an
//! agent writes: quotes, a backslash, the separators (`;`, `&&`, `||`, `|`,
//! `&`, a newline, parentheses) and redirections, a here-document's body
//! included. A `git commit`'s options then consume their operands (`-m`,
//! `-F`, `-C`, `-c`, `-t`, attached or apart, and their long forms), so a
//! message is never read as a path, and every word left is a pathspec.

/// A piece of a shell command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// A word, its quotes removed.
    Word(String),
    /// A separator between two commands.
    Break,
    /// A redirection, and whether it takes the next word (`> file`,
    /// `<<'EOF'`) or not (`2>&1`).
    Redirect { takes_word: bool },
}

/// `command` split into tokens. A here-document's body, from the line after
/// its `<<` to the line that ends it, is dropped.
pub fn tokens(command: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    // Where each here-document opened on this line has its `<<` in `out`.
    let mut heredocs: Vec<usize> = Vec::new();
    let mut chars = command.chars().peekable();
    let end_word = |out: &mut Vec<Token>, word: &mut String, in_word: &mut bool| {
        if *in_word {
            out.push(Token::Word(std::mem::take(word)));
            *in_word = false;
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    word.push(q);
                }
            }
            '"' => {
                in_word = true;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' if matches!(chars.peek(), Some('"' | '\\' | '$' | '`')) => {
                            word.extend(chars.next());
                        }
                        _ => word.push(q),
                    }
                }
            }
            // A backslash before a newline joins the lines and adds nothing.
            '\\' => match chars.next() {
                Some('\n') | None => {}
                Some(next) => {
                    in_word = true;
                    word.push(next);
                }
            },
            // A `#` that starts a word opens a comment, to the line's end.
            '#' if !in_word => {
                while chars.peek().is_some_and(|q| *q != '\n') {
                    chars.next();
                }
            }
            '<' | '>' => {
                // A word of digits before it is the descriptor, not a word.
                if in_word && word.chars().all(|d| d.is_ascii_digit()) {
                    word.clear();
                    in_word = false;
                }
                end_word(&mut out, &mut word, &mut in_word);
                let mut operator = c.to_string();
                while let Some(&next) = chars.peek().filter(|q| matches!(q, '<' | '>' | '-')) {
                    operator.push(next);
                    chars.next();
                }
                // `<<` and `<<-` open a here-document; `<<<` takes one word.
                let heredoc = matches!(operator.as_str(), "<<" | "<<-");
                let dup = chars.peek() == Some(&'&');
                if dup {
                    chars.next();
                    while chars
                        .peek()
                        .is_some_and(|d| d.is_ascii_alphanumeric() || *d == '-')
                    {
                        chars.next();
                    }
                }
                if heredoc {
                    heredocs.push(out.len());
                }
                out.push(Token::Redirect { takes_word: !dup });
            }
            '\n' => {
                end_word(&mut out, &mut word, &mut in_word);
                out.push(Token::Break);
                skip_heredoc_bodies(&mut out, &mut heredocs, &mut chars);
            }
            ';' | '&' | '|' | '(' | ')' => {
                end_word(&mut out, &mut word, &mut in_word);
                if out.last() != Some(&Token::Break) {
                    out.push(Token::Break);
                }
            }
            c if c.is_whitespace() => end_word(&mut out, &mut word, &mut in_word),
            c => {
                in_word = true;
                word.push(c);
            }
        }
    }
    end_word(&mut out, &mut word, &mut in_word);
    out
}

/// At the end of a line: skips the body of each here-document opened on it,
/// in order, up to the line that is its terminator (the word after `<<`).
fn skip_heredoc_bodies(
    out: &mut [Token],
    heredocs: &mut Vec<usize>,
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
) {
    let terminators: Vec<String> = heredocs
        .drain(..)
        .filter_map(|at| match out.get(at + 1) {
            Some(Token::Word(word)) => Some(word.clone()),
            _ => None,
        })
        .collect();
    for terminator in &terminators {
        let mut line = String::new();
        for c in chars.by_ref() {
            if c == '\n' {
                if line.trim_start_matches('\t') == terminator.as_str() {
                    break;
                }
                line.clear();
            } else {
                line.push(c);
            }
        }
    }
}

/// The PR step a shell command runs, for the hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrStep {
    /// `git commit` alone: answered only when it crosses a threshold. It
    /// records the index, unless the command stages first (`git add`,
    /// `git commit -a`) or names paths (`git commit -- big.rs`, `--only`,
    /// `--include`), when it may record the working tree.
    Commit { beyond_the_index: bool },
    /// `git push` or `gh pr create`, with a commit or not: always answered.
    PushOrPr,
}

/// The PR step `command` runs: `git commit`, `git push` or `gh pr create`.
/// The hooks' `if` rules also fire on commands Claude Code can't analyze (a
/// `$VAR`, a `$(...)`), so the hook checks for itself.
pub fn pr_step(command: &str) -> Option<PrStep> {
    let tokens = tokens(command);
    let word = |i: usize, w: &str| matches!(tokens.get(i), Some(Token::Word(x)) if x == w);
    let starts = |w1: &str, w2: &str| {
        (0..tokens.len())
            .filter(|&i| word(i, w1) && word(i + 1, w2))
            .collect::<Vec<_>>()
    };
    if !starts("git", "push").is_empty()
        || (0..tokens.len()).any(|i| word(i, "gh") && word(i + 1, "pr") && word(i + 2, "create"))
    {
        return Some(PrStep::PushOrPr);
    }
    let commits = starts("git", "commit");
    if commits.is_empty() {
        return None;
    }
    let beyond_the_index = !starts("git", "add").is_empty()
        || commits
            .iter()
            .any(|&at| commit_goes_beyond_the_index(&tokens[at + 2..]));
    Some(PrStep::Commit { beyond_the_index })
}

/// Whether a `git commit` with these arguments (up to the next separator)
/// records more than the index: `-a`, `--all`, `-o`, `--only`, `-i`,
/// `--include`, `--pathspec-from-file`, or a pathspec.
fn commit_goes_beyond_the_index(args: &[Token]) -> bool {
    // Long options whose operand may be the next word.
    const LONG_OPERANDS: [&str; 11] = [
        "--trailer",
        "--message",
        "--file",
        "--reuse-message",
        "--reedit-message",
        "--fixup",
        "--squash",
        "--author",
        "--date",
        "--cleanup",
        "--template",
    ];
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let word = match arg {
            Token::Break => return false,
            Token::Redirect { takes_word } => {
                if *takes_word {
                    args.next();
                }
                continue;
            }
            Token::Word(word) => word.as_str(),
        };
        if word == "--" {
            return args.any(|a| matches!(a, Token::Word(_)));
        }
        if let Some(long) = word.strip_prefix("--") {
            let name = long.split('=').next().unwrap_or(long);
            if matches!(name, "all" | "only" | "include" | "pathspec-from-file") {
                return true;
            }
            if !long.contains('=') && LONG_OPERANDS.contains(&word) {
                args.next();
            }
            continue;
        }
        let Some(cluster) = word.strip_prefix('-').filter(|c| !c.is_empty()) else {
            // A word that no option took is a pathspec.
            return true;
        };
        for (i, flag) in cluster.char_indices() {
            match flag {
                'a' | 'o' | 'i' => return true,
                // Takes the rest of the cluster, or else the next word.
                'm' | 'F' | 'C' | 'c' | 't' => {
                    if i + 1 == cluster.len() {
                        args.next();
                    }
                    break;
                }
                // Takes the rest of the cluster, if any.
                'u' | 'S' => break,
                _ => {}
            }
        }
    }
    false
}
