//! Splits a POSIX shell's command line (Bash, `sh`, Git Bash) into simple
//! commands: `;`, `&&`, `||`, `|`, `&`, newlines, subshells, `$(…)` and
//! backticks (whose commands run too), quotes, redirections and here-docs
//! (whose bodies are data). What it can't read is an error: the guard then
//! refuses, never passes.

use crate::words::{Cmd, Item, Part, Word, is_name};

/// The commands of `text`, in the order the shell meets them.
pub fn split(text: &str) -> Result<Vec<Item>, String> {
    let mut lexer = Lexer::new(text);
    lexer.list(End::Eof)?;
    lexer.spent()?;
    Ok(lexer.out)
}

/// How many reads of a character a text of `len` characters may take: a
/// few for each, read again where a word or a group is looked at twice.
/// A reader that stops moving spends it and ends, never hangs: a hook that
/// hangs is a hook the harness times out, and its command runs.
pub(crate) fn fuel(len: usize) -> usize {
    len * 32 + 256
}

/// Words that start or end a compound command, skipped where a command
/// starts: the commands inside are read as any other.
const KEYWORDS: &[&str] = &[
    "if", "then", "else", "elif", "fi", "do", "done", "while", "until", "!", "{", "}", "time",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Eof,
    Paren,
}

struct Heredoc {
    delimiter: String,
    strip_tabs: bool,
    quoted: bool,
}

struct Lexer {
    chars: Vec<char>,
    /// What [`fuel`] gave, less each read.
    fuel: std::cell::Cell<usize>,
    pos: usize,
    out: Vec<Item>,
    heredocs: Vec<Heredoc>,
    case_depth: usize,
    /// Whether the last word read had a quote or a backslash in it: a
    /// quoted `{` is text, not a group.
    quoted: bool,
    /// Whether `||` came before the command being read: it runs only if
    /// what came before failed.
    after_or: bool,
}

impl Lexer {
    fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        Self {
            fuel: std::cell::Cell::new(fuel(chars.len())),
            chars,
            pos: 0,
            out: Vec::new(),
            heredocs: Vec::new(),
            case_depth: 0,
            quoted: false,
            after_or: false,
        }
    }

    /// The character at the reader, or `None` at the end, or once the
    /// fuel is spent.
    fn peek(&self) -> Option<char> {
        let left = self.fuel.get();
        if left == 0 {
            return None;
        }
        self.fuel.set(left - 1);
        self.chars.get(self.pos).copied()
    }

    /// An error once the fuel is spent: the reading stopped short.
    fn spent(&self) -> Result<(), String> {
        if self.fuel.get() == 0 {
            return Err("the command is too long to read, or its reading goes round".into());
        }
        Ok(())
    }

    fn at(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.chars.get(self.pos + i) == Some(&c))
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        self.pos += usize::from(c.is_some());
        c
    }

    fn blanks(&mut self) {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\r') => self.pos += 1,
                Some('\\') if self.chars.get(self.pos + 1) == Some(&'\n') => self.pos += 2,
                _ => return,
            }
        }
    }

    /// Ends the command being read, and what came before the next is a
    /// plain separator unless the caller says `||`.
    fn finish(&mut self, cmd: &mut Cmd) {
        if !cmd.words.is_empty() || !cmd.assigns.is_empty() {
            cmd.after_or = self.after_or;
            self.out.push(Item::Cmd(std::mem::take(cmd)));
        }
        self.after_or = false;
    }

    /// Reads commands up to `end`.
    fn list(&mut self, end: End) -> Result<(), String> {
        let mut cmd = Cmd::default();
        loop {
            self.blanks();
            let Some(c) = self.peek() else {
                self.finish(&mut cmd);
                return match end {
                    End::Eof => Ok(()),
                    End::Paren => Err("a `(` or `$(` is never closed".into()),
                };
            };
            match c {
                ')' if end == End::Paren => {
                    self.pos += 1;
                    self.finish(&mut cmd);
                    return Ok(());
                }
                // A `case` pattern's end.
                ')' if self.case_depth > 0 => {
                    self.pos += 1;
                    self.finish(&mut cmd);
                }
                ')' => return Err("a `)` closes nothing".into()),
                '\n' => {
                    self.pos += 1;
                    self.finish(&mut cmd);
                    self.heredoc_bodies()?;
                }
                '#' => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.pos += 1;
                    }
                }
                '&' if self.at("&>") => self.redirect()?,
                ';' | '|' | '&' => {
                    let start = self.pos;
                    while matches!(self.peek(), Some(';' | '|' | '&')) {
                        self.pos += 1;
                    }
                    // `&&`: the next command runs only if this one
                    // succeeded; `||`: only if it failed.
                    let op = &self.chars[start..self.pos];
                    let or = op == ['|', '|'];
                    cmd.and_then = op == ['&', '&'];
                    self.finish(&mut cmd);
                    self.after_or = or;
                }
                '(' if self.at("((") && cmd.words.is_empty() => self.skip_arithmetic()?,
                '(' if cmd.words.is_empty() => {
                    self.pos += 1;
                    self.group(End::Paren)?;
                }
                // `name()`: a function's definition; its body follows.
                '(' if self.at("()") => {
                    self.pos += 2;
                    cmd = Cmd::default();
                }
                '(' => return Err("a `(` in the middle of a command".into()),
                '<' | '>' if self.chars.get(self.pos + 1) == Some(&'(') => {
                    self.pos += 2;
                    self.group(End::Paren)?;
                    self.add(
                        &mut cmd,
                        Word {
                            parts: vec![Part::Sub],
                        },
                    );
                }
                '<' | '>' => self.redirect()?,
                _ => {
                    let word = self.word()?;
                    let is_fd = word
                        .literal()
                        .is_some_and(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()));
                    if is_fd && matches!(self.peek(), Some('<' | '>')) {
                        self.redirect()?;
                    } else {
                        self.add(&mut cmd, word);
                    }
                }
            }
        }
    }

    /// A subshell or a substitution: its commands, between a push and a pop.
    fn group(&mut self, end: End) -> Result<(), String> {
        let after_or = std::mem::take(&mut self.after_or);
        self.out.push(Item::Push);
        self.list(end)?;
        self.out.push(Item::Pop);
        self.after_or = after_or;
        Ok(())
    }

    fn add(&mut self, cmd: &mut Cmd, word: Word) {
        let literal = word.literal();
        // An unquoted `{` starts a group where a command starts, or a
        // function's body after `function name`.
        let opens_group = cmd.words.is_empty()
            || cmd.words.first().and_then(Word::literal).as_deref() == Some("function");
        if literal.as_deref() == Some("{") && !self.quoted && opens_group {
            self.finish(cmd);
            return;
        }
        if cmd.words.is_empty() {
            match literal.as_deref() {
                Some("case") => self.case_depth += 1,
                Some("esac") => {
                    self.case_depth = self.case_depth.saturating_sub(1);
                    return;
                }
                Some(keyword) if KEYWORDS.contains(&keyword) => return,
                _ => {}
            }
            // `NAME=`, `NAME+=` and an array's element, `NAME[i]=`.
            if let Some(Part::Text(first)) = word.parts.first()
                && let Some((name, value)) = first.split_once('=')
            {
                let name = name.trim_end_matches('+');
                let name = name
                    .strip_suffix(']')
                    .and_then(|n| n.split_once('['))
                    .map_or(name, |(base, _)| base);
                if is_name(name) {
                    let mut rest = Word::text(value);
                    rest.parts.extend(word.parts[1..].iter().cloned());
                    cmd.assigns.push((name.to_owned(), rest));
                    return;
                }
            }
        }
        cmd.words.push(word);
    }

    fn word(&mut self) -> Result<Word, String> {
        let mut word = Word::default();
        let start = self.pos;
        let read = self.word_parts(&mut word);
        self.quoted = self.chars[start..self.pos]
            .iter()
            .any(|c| matches!(c, '\'' | '"' | '\\'));
        read.map(|()| word)
    }

    fn word_parts(&mut self, word: &mut Word) -> Result<(), String> {
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\r' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>' => break,
                '\\' => {
                    self.pos += 1;
                    match self.bump() {
                        Some('\n') | None => {}
                        Some(c) => word.push_char(c),
                    }
                }
                '\'' => {
                    self.pos += 1;
                    let text = self.until_quote()?;
                    word.push_str(&text);
                }
                '"' => {
                    self.pos += 1;
                    self.double(word, false)?;
                }
                '$' => self.dollar(word)?,
                '`' => {
                    self.backtick()?;
                    word.parts.push(Part::Sub);
                }
                _ => {
                    self.pos += 1;
                    word.push_char(c);
                }
            }
        }
        Ok(())
    }

    fn until_quote(&mut self) -> Result<String, String> {
        let mut text = String::new();
        loop {
            match self.bump() {
                None => return Err("a `'` is never closed".into()),
                Some('\'') => return Ok(text),
                Some(c) => text.push(c),
            }
        }
    }

    /// Inside `"…"`, or a here-doc's body when `heredoc` (whose `"` are
    /// text, and which ends where the text does).
    fn double(&mut self, word: &mut Word, heredoc: bool) -> Result<(), String> {
        loop {
            match self.peek() {
                None if heredoc => return Ok(()),
                None => return Err("a `\"` is never closed".into()),
                Some('"') if !heredoc => {
                    self.pos += 1;
                    return Ok(());
                }
                Some('\\') => {
                    self.pos += 1;
                    match self.bump() {
                        Some(c @ ('$' | '`' | '"' | '\\')) => word.push_char(c),
                        Some('\n') | None => {}
                        Some(c) => {
                            word.push_char('\\');
                            word.push_char(c);
                        }
                    }
                }
                Some('$') => self.dollar(word)?,
                Some('`') => {
                    self.backtick()?;
                    word.parts.push(Part::Sub);
                }
                Some(c) => {
                    self.pos += 1;
                    word.push_char(c);
                }
            }
        }
    }

    fn dollar(&mut self, word: &mut Word) -> Result<(), String> {
        self.pos += 1;
        match self.peek() {
            Some('(') if self.at("((") => {
                self.skip_arithmetic()?;
                word.parts.push(Part::Sub);
            }
            Some('(') => {
                self.pos += 1;
                self.group(End::Paren)?;
                word.parts.push(Part::Sub);
            }
            Some('{') => {
                self.pos += 1;
                let inner = self.braced()?;
                // A default value can run a command: `${x:-$(…)}`.
                if inner.contains("$(") || inner.contains('`') {
                    self.scan(&inner)?;
                }
                // `${NAME}` is the variable; any operation on it
                // (`${p#/tmp}`, `${#p}`, `${p:-x}`) gives what only the
                // run knows.
                word.parts.push(if is_name(&inner) {
                    Part::Var(inner)
                } else {
                    Part::Sub
                });
            }
            Some('\'') => {
                self.pos += 1;
                let mut text = String::new();
                loop {
                    match self.bump() {
                        None => return Err("a `$'` is never closed".into()),
                        Some('\'') => break,
                        Some('\\') => match self.bump() {
                            Some('n') => text.push('\n'),
                            Some('t') => text.push('\t'),
                            Some(c) => text.push(c),
                            None => {}
                        },
                        Some(c) => text.push(c),
                    }
                }
                word.push_str(&text);
            }
            Some('"') => {
                self.pos += 1;
                self.double(word, false)?;
            }
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                let mut name = String::new();
                while let Some(c) = self
                    .peek()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                {
                    name.push(c);
                    self.pos += 1;
                }
                word.parts.push(Part::Var(name));
            }
            Some(c) if c.is_ascii_digit() || "@*#?$!-".contains(c) => {
                self.pos += 1;
                word.parts.push(Part::Var(c.to_string()));
            }
            _ => word.push_char('$'),
        }
        Ok(())
    }

    /// `${…}`'s inside, its `{` read, up to its `}`.
    fn braced(&mut self) -> Result<String, String> {
        let mut depth = 1;
        let mut inner = String::new();
        loop {
            match self.bump() {
                None => return Err("a `${` is never closed".into()),
                Some('}') if depth == 1 => return Ok(inner),
                Some(c) => {
                    depth += usize::from(c == '{');
                    depth -= usize::from(c == '}');
                    inner.push(c);
                }
            }
        }
    }

    /// `((…))` or `$((…))`, at its first `(`: arithmetic, which runs no
    /// command the guard looks for.
    /// Its `$(…)` and backticks run before the sum: they are read as a
    /// here-doc's body's are.
    fn skip_arithmetic(&mut self) -> Result<(), String> {
        let mut depth = 0usize;
        let start = self.pos;
        loop {
            match self.bump() {
                None => return Err("a `((` is never closed".into()),
                Some('(') => depth += 1,
                Some(')') => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Some(_) => {}
            }
        }
        let inner: String = self.chars[start + 2..self.pos - 2].iter().collect();
        if inner.contains("$(") || inner.contains('`') {
            self.scan(&inner)?;
        }
        // Arithmetic can set a variable (`(( TEMP = 1 ))`): the rules read
        // it as a `let`.
        if inner.contains('=') {
            self.out.push(Item::Cmd(Cmd {
                words: vec![Word::text("let"), Word::text(&inner)],
                ..Cmd::default()
            }));
        }
        Ok(())
    }

    /// `` `…` ``, at its first backtick: its commands.
    fn backtick(&mut self) -> Result<(), String> {
        self.pos += 1;
        let mut inner = String::new();
        loop {
            match self.bump() {
                None => return Err("a backtick is never closed".into()),
                Some('`') => break,
                Some('\\') => match self.bump() {
                    Some(c @ ('`' | '$' | '\\')) => inner.push(c),
                    Some(c) => {
                        inner.push('\\');
                        inner.push(c);
                    }
                    None => {}
                },
                Some(c) => inner.push(c),
            }
        }
        let mut sub = Lexer::new(&inner);
        sub.list(End::Eof)?;
        sub.spent()?;
        self.out.push(Item::Push);
        self.out.append(&mut sub.out);
        self.out.push(Item::Pop);
        Ok(())
    }

    /// The commands in `text` read as a here-doc's body: its `$(…)` and
    /// backticks run.
    fn scan(&mut self, text: &str) -> Result<(), String> {
        let mut sub = Lexer::new(text);
        sub.double(&mut Word::default(), true)?;
        sub.spent()?;
        self.out.append(&mut sub.out);
        Ok(())
    }

    fn redirect(&mut self) -> Result<(), String> {
        const OPERATORS: &[&str] = &[
            "&>>", "&>", "<<<", "<<-", "<<", "<>", "<&", ">&", ">>", ">|", "<", ">",
        ];
        let op = OPERATORS
            .iter()
            .find(|op| self.at(op))
            .copied()
            .unwrap_or(">");
        self.pos += op.len();
        self.blanks();
        let start = self.pos;
        let target = self.word()?;
        if target.parts.is_empty() {
            return Err(format!("a `{op}` has nothing to read or write"));
        }
        if op == "<<" || op == "<<-" {
            let delimiter = unquote(&self.chars[start..self.pos]);
            self.heredocs.push(Heredoc {
                delimiter,
                strip_tabs: op == "<<-",
                quoted: self.quoted,
            });
        }
        Ok(())
    }

    /// The bodies of the here-docs whose line just ended.
    fn heredoc_bodies(&mut self) -> Result<(), String> {
        for doc in std::mem::take(&mut self.heredocs) {
            let mut body = String::new();
            while self.peek().is_some() {
                let start = self.pos;
                while self.peek().is_some_and(|c| c != '\n') {
                    self.pos += 1;
                }
                let line: String = self.chars[start..self.pos].iter().collect();
                self.pos += usize::from(self.peek().is_some());
                let line = line.trim_end_matches('\r');
                let check = if doc.strip_tabs {
                    line.trim_start_matches('\t')
                } else {
                    line
                };
                if check == doc.delimiter {
                    break;
                }
                body.push_str(line);
                body.push('\n');
            }
            // An unquoted delimiter's body expands: its `$(…)` run, and one
            // that can't be read is refused.
            if !doc.quoted {
                self.scan(&body)?;
            }
        }
        Ok(())
    }
}

/// A here-doc's delimiter: its text with the shell's quotes removed and
/// nothing expanded (`<<$TAG` ends at a line `$TAG`). Only quotes that
/// quote are removed: `"E'OF"` is `E'OF`.
fn unquote(raw: &[char]) -> String {
    let mut out = String::new();
    let mut chars = raw.iter().copied();
    while let Some(c) = chars.next() {
        match c {
            '\'' => out.extend(chars.by_ref().take_while(|c| *c != '\'')),
            '"' => {
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(next @ ('$' | '`' | '"' | '\\')) => out.push(next),
                            // A line's continuation is no character.
                            Some('\n') => {}
                            Some(next) => {
                                out.push('\\');
                                out.push(next);
                            }
                            None => out.push('\\'),
                        },
                        _ => out.push(c),
                    }
                }
            }
            '\\' => out.extend(chars.next().filter(|next| *next != '\n')),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commands(text: &str) -> Vec<Vec<String>> {
        split(text)
            .unwrap()
            .into_iter()
            .filter_map(|item| match item {
                Item::Cmd(cmd) => Some(cmd.words.iter().map(Word::shown).collect()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn separators_split_commands() {
        assert_eq!(
            commands("a 1; b 2 && c || d | e & f\ng"),
            [
                vec!["a", "1"],
                vec!["b", "2"],
                vec!["c"],
                vec!["d"],
                vec!["e"],
                vec!["f"],
                vec!["g"]
            ]
        );
    }

    #[test]
    fn quotes_hold_words_together() {
        assert_eq!(
            commands(r#"git commit -m "never push --force; ok" 'a b' c\ d"#),
            [vec![
                "git",
                "commit",
                "-m",
                "never push --force; ok",
                "a b",
                "c d"
            ]]
        );
    }

    #[test]
    fn substitutions_and_subshells_are_read() {
        assert_eq!(
            commands("echo \"$(git push -f)\" `git stash pop`; (cd x && git clean -f)"),
            [
                vec!["git", "push", "-f"],
                vec!["git", "stash", "pop"],
                vec!["echo", "$(…)", "$(…)"],
                vec!["cd", "x"],
                vec!["git", "clean", "-f"],
            ]
        );
    }

    #[test]
    fn a_heredocs_body_is_data() {
        let text =
            "git commit -m \"$(cat <<'EOF'\nnever git push --force (here\nEOF\n)\"\ngit status";
        assert_eq!(
            commands(text),
            [
                vec!["cat"],
                vec!["git", "commit", "-m", "$(…)"],
                vec!["git", "status"]
            ]
        );
    }

    #[test]
    fn an_unquoted_heredoc_runs_its_substitutions() {
        assert_eq!(
            commands("cat <<EOF\n$(git push -f)\nEOF\n"),
            [vec!["cat"], vec!["git", "push", "-f"]]
        );
    }

    #[test]
    fn redirections_and_assignments_leave_the_words() {
        let items = split("A=1 B=\"x y\" git push 2>&1 >out.txt").unwrap();
        let Item::Cmd(cmd) = &items[0] else { panic!() };
        assert_eq!(cmd.assigns.len(), 2);
        assert_eq!(cmd.assigns[1].1.literal().as_deref(), Some("x y"));
        assert_eq!(
            cmd.words.iter().map(Word::shown).collect::<Vec<_>>(),
            ["git", "push"]
        );
    }

    #[test]
    fn keywords_and_groups_reach_the_commands_inside() {
        assert_eq!(
            commands("if true; then { git push -f; }; fi; for x in a; do git stash pop; done"),
            [
                vec!["true"],
                vec!["git", "push", "-f"],
                vec!["for", "x", "in", "a"],
                vec!["git", "stash", "pop"]
            ]
        );
    }

    #[test]
    fn a_quoted_brace_is_text_and_a_heredocs_delimiter_isnt_expanded() {
        assert_eq!(
            commands("printf '%s\\n' '{' git stash pop"),
            [vec!["printf", "%s\\n", "{", "git", "stash", "pop"]]
        );
        assert_eq!(
            commands("cat <<$TAG\n$TAG x\n$TAG\ngit status"),
            [vec!["cat"], vec!["git", "status"]]
        );
        assert!(split("cat <<EOF\n$(open\nEOF\n").is_err());
        // A quote inside the other kind is text.
        assert_eq!(
            commands("cat <<\"E'OF\"\ndata\nE'OF\ngit stash clear"),
            [vec!["cat"], vec!["git", "stash", "clear"]]
        );
        assert_eq!(
            unquote(&"'a\"b'\\c\"d\\$e\"".chars().collect::<Vec<_>>()),
            "a\"bcd$e"
        );
    }

    #[test]
    fn and_marks_a_command_the_next_waits_for() {
        let waits: Vec<bool> = split("cd x && a; b || c\nd")
            .unwrap()
            .into_iter()
            .filter_map(|item| match item {
                Item::Cmd(cmd) => Some(cmd.and_then),
                _ => None,
            })
            .collect();
        assert_eq!(waits, [true, false, false, false, false]);
        let ors: Vec<bool> = split("a || cd x && b; c")
            .unwrap()
            .into_iter()
            .filter_map(|item| match item {
                Item::Cmd(cmd) => Some(cmd.after_or),
                _ => None,
            })
            .collect();
        assert_eq!(ors, [false, true, false, false]);
    }

    #[test]
    fn what_cant_be_read_is_an_error() {
        for text in ["echo 'open", "echo \"open", "echo $(open", "a )", "echo `x"] {
            assert!(split(text).is_err(), "{text}");
        }
        // A `(` in a command's middle is no function's `()`.
        assert!(split("echo (x").is_err());
        // After `esac`, a `)` closes nothing.
        assert!(split("case x in a) b;; esac; c )").is_err());
    }

    /// The literal text of each word of the one command `text` holds;
    /// `None` for a word only the run knows.
    fn literals(text: &str) -> Vec<Option<String>> {
        let items = split(text).unwrap();
        let [Item::Cmd(cmd)] = items.as_slice() else {
            panic!("{text}: {items:?}")
        };
        cmd.words.iter().map(Word::literal).collect()
    }

    #[test]
    fn line_continuations_comments_and_redirections() {
        assert_eq!(commands("git \\\n  push -f"), [vec!["git", "push", "-f"]]);
        assert_eq!(commands("ab \\\nc d"), [vec!["ab", "c", "d"]]);
        assert_eq!(
            commands("git status # git push -f\ngit log"),
            [vec!["git", "status"], vec!["git", "log"]]
        );
        // `&>` writes a file; it is no `&`.
        assert_eq!(commands("git push &>out -f"), [vec!["git", "push", "-f"]]);
        assert_eq!(
            commands("diff <(git stash pop) x"),
            [vec!["git", "stash", "pop"], vec!["diff", "$(…)", "x"]]
        );
    }

    #[test]
    fn case_function_and_here_doc_shapes() {
        assert_eq!(
            commands("case x in a) b;; esac"),
            [vec!["case", "x", "in", "a"], vec!["b"]]
        );
        assert_eq!(
            commands("f() { git push -f; }"),
            [vec!["git", "push", "-f"]]
        );
        // A here-doc the text ends before its delimiter: the body to the end.
        assert_eq!(commands("cat <<EOF\nno end"), [vec!["cat"]]);
    }

    #[test]
    fn dollars_name_what_they_should() {
        assert_eq!(
            literals("echo a$/b x$1 y$@ z${a:-${b}}w \"a\\$b\" $\"l s\""),
            [
                Some("echo".into()),
                Some("a$/b".into()),
                None,
                None,
                None,
                Some("a$b".into()),
                Some("l s".into()),
            ]
        );
        assert_eq!(commands("echo z${a:-${b}}w"), [vec!["echo", "z$(…)w"]]);
        assert_eq!(commands("echo ${HOME}"), [vec!["echo", "${HOME}"]]);
        assert_eq!(
            commands("echo ${x:-`git stash pop`}"),
            [vec!["git", "stash", "pop"], vec!["echo", "$(…)"]]
        );
    }

    /// The reading ends, as an error, once its fuel is spent: a reader that
    /// stops moving can't hang the hook.
    #[test]
    fn a_reading_that_goes_round_ends() {
        let mut lexer = Lexer::new("git status; git log");
        lexer.fuel.set(5);
        let _ = lexer.list(End::Eof);
        assert!(lexer.spent().is_err());
        // A long command still reads whole.
        let long = format!("git commit -m \"{}\" && git push", "a word ".repeat(2_000));
        assert_eq!(split(&long).unwrap().len(), 2);
        assert_eq!(fuel(10), 576);
    }

    #[test]
    fn what_each_error_says() {
        assert!(split("a )").unwrap_err().contains("closes nothing"));
        assert!(split("echo (x").unwrap_err().contains("in the middle"));
    }

    #[test]
    fn words_and_their_edges() {
        // A backslash before anything but a newline escapes it.
        assert_eq!(commands("git \\push"), [vec!["git", "push"]]);
        // Only a number just before `>` is a stream's.
        assert_eq!(commands("echo hi>out"), [vec!["echo", "hi"]]);
        assert_eq!(
            commands("function f { git push -f; }"),
            [vec!["function", "f"], vec!["git", "push", "-f"]]
        );
        assert_eq!(commands("echo $((1+2))"), [vec!["echo", "$(…)"]]);
        assert_eq!(commands("echo x$1"), [vec!["echo", "x${1}"]]);
        assert_eq!(
            literals("echo $'a b'"),
            [Some("echo".into()), Some("a b".into())]
        );
        assert!(is_name("_x") && !is_name("1x") && !is_name(""));
        let items = split("_x=1 git status").unwrap();
        let [Item::Cmd(cmd)] = items.as_slice() else {
            panic!("{items:?}")
        };
        assert_eq!(cmd.assigns.len(), 1);
    }

    #[test]
    fn here_docs_end_where_they_should() {
        // A `"` in a body is text, and the body's `$(…)` still runs.
        assert_eq!(
            commands("cat <<EOF\nsay \"hi\" $(git stash pop)\nEOF\n"),
            [vec!["cat"], vec!["git", "stash", "pop"]]
        );
        // `>` writes a file: no body follows.
        assert_eq!(
            commands("echo > out\ngit stash pop"),
            [vec!["echo"], vec!["git", "stash", "pop"]]
        );
        // `<<-` drops the delimiter line's tabs.
        assert_eq!(
            commands("cat <<-EOF\n\tbody\n\tEOF\ngit stash pop"),
            [vec!["cat"], vec!["git", "stash", "pop"]]
        );
    }
}
