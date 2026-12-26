//! Splits a PowerShell command line into simple commands: `;`, `&&`, `||`,
//! `|`, newlines, `( )`, `$( )` and `{ }` blocks (whose commands are read as
//! any other), quotes and here-strings, `&` the call operator, redirections,
//! `--%`, a method's call (`[Environment]::SetEnvironmentVariable(…)`) and
//! an assignment (`$env:NAME = …`). What it can't read is an error: the
//! guard then refuses.

use crate::words::{Cmd, Item, Part, Word};

/// The commands of `text`, in the order PowerShell meets them.
pub fn split(text: &str) -> Result<Vec<Item>, String> {
    let mut lexer = Lexer::new(text);
    lexer.list(End::Eof)?;
    lexer.spent()?;
    Ok(lexer.out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Eof,
    Paren,
    Brace,
}

struct Lexer {
    chars: Vec<char>,
    /// What [`crate::bash::fuel`] gave, less each read: a reader that
    /// stops moving ends, never hangs.
    fuel: std::cell::Cell<usize>,
    pos: usize,
    out: Vec<Item>,
    /// Whether `||` came before the command being read.
    after_or: bool,
}

impl Lexer {
    fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        Self {
            fuel: std::cell::Cell::new(crate::bash::fuel(chars.len())),
            chars,
            pos: 0,
            out: Vec::new(),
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

    fn peek_at(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.pos + ahead).copied()
    }

    fn at(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.peek_at(i) == Some(c))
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
                Some('`') if self.peek_at(1) == Some('\n') => self.pos += 2,
                Some('`') if self.at("`\r\n") => self.pos += 3,
                _ => return,
            }
        }
    }

    fn finish(&mut self, cmd: &mut Cmd) {
        let mut cmd = std::mem::take(cmd);
        let after_or = std::mem::take(&mut self.after_or);
        if cmd.words.is_empty() {
            return;
        }
        cmd.after_or = after_or;
        // `$x = <command>` and `$env:NAME = <value>`, with or without
        // spaces around the `=`.
        if let Some(Part::Var(name)) = cmd.words[0].parts.first().cloned() {
            let first = cmd.words.remove(0);
            let mut value: Option<Vec<Word>> = None;
            if let Some(Part::Text(rest)) = first.parts.get(1)
                && let Some(after) = rest.strip_prefix('=').or_else(|| rest.strip_prefix("+="))
            {
                let mut word = Word::text(after);
                word.parts.extend(first.parts[2..].iter().cloned());
                let mut words = vec![word];
                words.append(&mut cmd.words);
                value = Some(words);
            } else if first.parts.len() == 1
                && cmd
                    .words
                    .first()
                    .and_then(Word::literal)
                    .is_some_and(|w| w == "=" || w == "+=")
            {
                cmd.words.remove(0);
                value = Some(std::mem::take(&mut cmd.words));
            }
            match value {
                Some(words) => {
                    let lower = name.to_ascii_lowercase();
                    if let Some(env) = lower.strip_prefix("env:") {
                        let word = match words.as_slice() {
                            [one] => one.clone(),
                            _ => Word {
                                parts: vec![Part::Sub],
                            },
                        };
                        let env = name[name.len() - env.len()..].to_owned();
                        self.out.push(Item::Cmd(Cmd {
                            assigns: vec![(env, word)],
                            words: Vec::new(),
                            and_then: cmd.and_then,
                            after_or: cmd.after_or,
                        }));
                    } else if !words.is_empty() {
                        self.out.push(Item::Cmd(Cmd {
                            assigns: Vec::new(),
                            words,
                            and_then: cmd.and_then,
                            after_or: cmd.after_or,
                        }));
                    }
                    return;
                }
                None => cmd.words.insert(0, first),
            }
        }
        self.out.push(Item::Cmd(cmd));
    }

    fn list(&mut self, end: End) -> Result<(), String> {
        let mut cmd = Cmd::default();
        loop {
            self.blanks();
            let Some(c) = self.peek() else {
                self.finish(&mut cmd);
                return match end {
                    End::Eof => Ok(()),
                    End::Paren => Err("a `(` or `$(` is never closed".into()),
                    End::Brace => Err("a `{` is never closed".into()),
                };
            };
            match c {
                ')' if end == End::Paren => {
                    self.pos += 1;
                    self.finish(&mut cmd);
                    return Ok(());
                }
                '}' if end == End::Brace => {
                    self.pos += 1;
                    self.finish(&mut cmd);
                    return Ok(());
                }
                ')' | '}' => return Err(format!("a `{c}` closes nothing")),
                '|' if self.at("||") => {
                    self.pos += 2;
                    self.finish(&mut cmd);
                    // The next command runs only if this one failed.
                    self.after_or = true;
                }
                '\n' | ';' | '|' => {
                    self.pos += 1;
                    self.finish(&mut cmd);
                }
                '&' if self.at("&&") => {
                    self.pos += 2;
                    // The next command runs only if this one succeeded.
                    cmd.and_then = true;
                    self.finish(&mut cmd);
                }
                // The call operator, before a command; a job's `&` after one.
                '&' => {
                    self.pos += 1;
                    if !cmd.words.is_empty() {
                        self.finish(&mut cmd);
                    }
                }
                ',' => self.pos += 1,
                '#' => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.pos += 1;
                    }
                }
                '<' if self.at("<#") => {
                    self.pos += 2;
                    while !self.at("#>") {
                        if self.bump().is_none() {
                            return Err("a `<#` comment is never closed".into());
                        }
                    }
                    self.pos += 2;
                }
                '(' | '{' => {
                    self.pos += 1;
                    self.group(if c == '(' { End::Paren } else { End::Brace })?;
                    cmd.words.push(Word {
                        parts: vec![Part::Sub],
                    });
                }
                '@' if matches!(self.peek_at(1), Some('(' | '{')) => {
                    self.pos += 2;
                    let end = if self.chars[self.pos - 1] == '(' {
                        End::Paren
                    } else {
                        End::Brace
                    };
                    self.group(end)?;
                    cmd.words.push(Word {
                        parts: vec![Part::Sub],
                    });
                }
                '>' => self.redirect()?,
                '-' if self.at("--%") => self.stop_parsing(&mut cmd),
                _ => {
                    let word = self.word()?;
                    // `2>`, `*>`: a stream's number or `*` just before a
                    // redirection is its stream, no word.
                    let stream = word.literal().is_some_and(|w| {
                        w == "*" || w.len() == 1 && w.chars().all(|c| c.is_ascii_digit())
                    });
                    if stream && self.peek() == Some('>') {
                        self.redirect()?;
                    } else {
                        cmd.words.push(word);
                    }
                }
            }
        }
    }

    /// `--%`, at its first `-`: the rest of the line is arguments as
    /// written, split at blanks. The same test of a blank in both loops: a
    /// blank the first stops at, the second must pass, or the loop never
    /// ends (a non-breaking space).
    fn stop_parsing(&mut self, cmd: &mut Cmd) {
        self.pos += 3;
        // It holds to the line's end or a pipe, where `list` goes on.
        while self.peek().is_some_and(|c| c != '\n' && c != '|') {
            let start = self.pos;
            while self.peek().is_some_and(|c| !c.is_whitespace() && c != '|') {
                self.pos += 1;
            }
            let text: String = self.chars[start..self.pos].iter().collect();
            if !text.is_empty() {
                cmd.words.push(Word::text(&text));
            }
            while self.peek().is_some_and(|c| c.is_whitespace() && c != '\n') {
                self.pos += 1;
            }
        }
    }

    fn group(&mut self, end: End) -> Result<(), String> {
        let after_or = std::mem::take(&mut self.after_or);
        self.out.push(Item::Push);
        self.list(end)?;
        self.out.push(Item::Pop);
        self.after_or = after_or;
        Ok(())
    }

    fn word(&mut self) -> Result<Word, String> {
        let mut word = Word::default();
        if self.at("@'") || self.at("@\"") {
            self.here_string(&mut word)?;
            return Ok(word);
        }
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\r' | '\n' | ';' | '|' | '&' | ')' | '}' | ',' | '{' => break,
                '>' if !word.parts.is_empty() => break,
                // A method's call: `[Environment]::SetEnvironmentVariable(…)`.
                '(' if word
                    .literal()
                    .is_some_and(|w| w.ends_with(|c: char| c.is_alphanumeric() || c == '_')) =>
                {
                    self.pos += 1;
                    self.call(&word)?;
                    word.parts.push(Part::Sub);
                }
                '(' => {
                    self.pos += 1;
                    self.group(End::Paren)?;
                    word.parts.push(Part::Sub);
                }
                '`' => {
                    self.pos += 1;
                    match self.bump() {
                        Some('\n') | None => {}
                        Some(c) => word.push_char(c),
                    }
                }
                '\'' => {
                    self.pos += 1;
                    self.single(&mut word)?;
                }
                '"' => {
                    self.pos += 1;
                    self.double(&mut word, false)?;
                }
                '$' => self.dollar(&mut word)?,
                _ => {
                    self.pos += 1;
                    word.push_char(c);
                }
            }
        }
        Ok(word)
    }

    /// A method's arguments, its `(` read: their commands, then a command
    /// of the method and its arguments, which the rules read as a call.
    fn call(&mut self, method: &Word) -> Result<(), String> {
        let start = self.out.len();
        self.group(End::Paren)?;
        let mut words = vec![method.clone()];
        let first = self.out[start..].iter().find_map(|item| match item {
            Item::Cmd(cmd) => Some(cmd.words.clone()),
            _ => None,
        });
        words.extend(first.unwrap_or_default());
        self.out.push(Item::Cmd(Cmd {
            assigns: Vec::new(),
            words,
            and_then: false,
            after_or: false,
        }));
        Ok(())
    }

    fn single(&mut self, word: &mut Word) -> Result<(), String> {
        loop {
            match self.bump() {
                None => return Err("a `'` is never closed".into()),
                Some('\'') if self.peek() == Some('\'') => {
                    self.pos += 1;
                    word.push_char('\'');
                }
                Some('\'') => return Ok(()),
                Some(c) => word.push_char(c),
            }
        }
    }

    /// Inside `"…"`, or a here-string's body when `here` (where `"` is text
    /// and the text's end is the end).
    fn double(&mut self, word: &mut Word, here: bool) -> Result<(), String> {
        loop {
            match self.peek() {
                None if here => return Ok(()),
                None => return Err("a `\"` is never closed".into()),
                Some('"') if !here && self.peek_at(1) == Some('"') => {
                    self.pos += 2;
                    word.push_char('"');
                }
                Some('"') if !here => {
                    self.pos += 1;
                    return Ok(());
                }
                Some('`') => {
                    self.pos += 1;
                    if let Some(c) = self.bump() {
                        word.push_char(c);
                    }
                }
                Some('$') => self.dollar(word)?,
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
            Some('(') => {
                self.pos += 1;
                self.group(End::Paren)?;
                word.parts.push(Part::Sub);
            }
            Some('{') => {
                self.pos += 1;
                let mut name = String::new();
                loop {
                    match self.bump() {
                        None => return Err("a `${` is never closed".into()),
                        Some('}') => break,
                        Some(c) => name.push(c),
                    }
                }
                word.parts.push(Part::Var(name));
            }
            Some(c) if c.is_alphanumeric() || c == '_' => {
                let mut name = String::new();
                while let Some(c) = self
                    .peek()
                    .filter(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                {
                    name.push(c);
                    self.pos += 1;
                }
                word.parts.push(Part::Var(name));
            }
            Some(c @ ('?' | '$' | '^')) => {
                self.pos += 1;
                word.parts.push(Part::Var(c.to_string()));
            }
            _ => word.push_char('$'),
        }
        Ok(())
    }

    /// `@'…'@` or `@"…"@`, each mark at its line's start.
    fn here_string(&mut self, word: &mut Word) -> Result<(), String> {
        let quote = self.chars[self.pos + 1];
        self.pos += 2;
        // The body starts on the next line.
        while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
            self.pos += 1;
        }
        if self.bump() != Some('\n') {
            return Err("a here-string's text must start on the next line".into());
        }
        self.pos -= 1;
        let close: String = ['\n', quote, '@'].iter().collect();
        let start = self.pos + 1;
        while !self.at(&close) {
            if self.bump().is_none() {
                return Err("a here-string is never closed".into());
            }
        }
        let body: String = self.chars[start.min(self.pos)..self.pos]
            .iter()
            .collect::<String>()
            .trim_end_matches('\r')
            .to_owned();
        self.pos += 3;
        if quote == '\'' {
            word.push_str(&body);
            return Ok(());
        }
        let mut sub = Lexer::new(&body);
        sub.double(word, true)?;
        sub.spent()?;
        self.out.append(&mut sub.out);
        Ok(())
    }

    fn redirect(&mut self) -> Result<(), String> {
        while self.peek() == Some('>') {
            self.pos += 1;
        }
        if self.peek() == Some('&') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 2;
            return Ok(());
        }
        self.blanks();
        let target = self.word()?;
        if target.parts.is_empty() {
            return Err("a `>` has nothing to write to".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commands(text: &str) -> Vec<Vec<String>> {
        split(text)
            .unwrap()
            .into_iter()
            .filter_map(|item| match item {
                Item::Cmd(cmd) => Some(
                    cmd.assigns
                        .iter()
                        .map(|(name, value)| format!("{name}={}", value.shown()))
                        .chain(cmd.words.iter().map(Word::shown))
                        .collect(),
                ),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn separators_and_blocks_split_commands() {
        assert_eq!(
            commands(
                "git status; git push -f && a || b | c\nGet-ChildItem | ForEach-Object { git stash pop }"
            ),
            [
                vec!["git", "status"],
                vec!["git", "push", "-f"],
                vec!["a"],
                vec!["b"],
                vec!["c"],
                vec!["Get-ChildItem"],
                vec!["git", "stash", "pop"],
                vec!["ForEach-Object", "$(…)"],
            ]
        );
    }

    #[test]
    fn quotes_and_the_call_operator() {
        assert_eq!(
            commands(
                r#"& "C:\Program Files\Git\cmd\git.exe" commit -m "it's ""fine"" `$x" 'a''b'"#
            ),
            [vec![
                r"C:\Program Files\Git\cmd\git.exe",
                "commit",
                "-m",
                "it's \"fine\" $x",
                "a'b"
            ]]
        );
    }

    #[test]
    fn assignments_to_the_environment_and_to_variables() {
        assert_eq!(
            commands(
                "$env:GIT_CONFIG_COUNT = '1'; $env:GIT_CONFIG_KEY_0='core.hooksPath'; $out = git push -f"
            ),
            [
                vec!["GIT_CONFIG_COUNT=1"],
                vec!["GIT_CONFIG_KEY_0=core.hooksPath"],
                vec!["git", "push", "-f"]
            ]
        );
    }

    #[test]
    fn a_methods_call_is_a_command() {
        assert_eq!(
            commands("[Environment]::SetEnvironmentVariable('GIT_CONFIG_PARAMETERS', \"x\")"),
            [
                vec!["GIT_CONFIG_PARAMETERS", "x"],
                vec![
                    "[Environment]::SetEnvironmentVariable",
                    "GIT_CONFIG_PARAMETERS",
                    "x"
                ],
                vec!["[Environment]::SetEnvironmentVariable$(…)"],
            ]
        );
    }

    #[test]
    fn here_strings_and_comments_are_data() {
        let text =
            "git commit -m @'\nnever git push --force\n'@\n# git stash pop\n<# git push -f #>";
        assert_eq!(
            commands(text),
            [vec!["git", "commit", "-m", "never git push --force"]]
        );
    }

    #[test]
    fn stop_parsing_ends_at_any_blank() {
        assert_eq!(
            commands("git --%\u{a0}push\u{a0}-f\ngit status"),
            [vec!["git", "push", "-f"], vec!["git", "status"]]
        );
        assert_eq!(
            commands("git --% status | git stash clear"),
            [vec!["git", "status"], vec!["git", "stash", "clear"]]
        );
    }

    #[test]
    fn what_cant_be_read_is_an_error() {
        for text in [
            "echo 'open",
            "echo \"open",
            "echo $(open",
            "a )",
            "{ x",
            "@'\nx",
        ] {
            assert!(split(text).is_err(), "{text}");
        }
    }

    #[test]
    fn continuations_comments_and_redirections() {
        assert_eq!(commands("git `\n push"), [vec!["git", "push"]]);
        assert_eq!(commands("git `\r\n push"), [vec!["git", "push"]]);
        assert_eq!(commands("<# c #> git push -f"), [vec!["git", "push", "-f"]]);
        // A `<` that opens no comment is text.
        assert_eq!(commands("echo <x"), [vec!["echo", "<x"]]);
        assert_eq!(commands("git push 2>err -f"), [vec!["git", "push", "-f"]]);
        assert_eq!(commands("git push 2>&1 -f"), [vec!["git", "push", "-f"]]);
        assert_eq!(commands("git push >a1b -f"), [vec!["git", "push", "-f"]]);
        assert!(split("echo x > >y").is_ok());
        assert_eq!(commands("echo a`;b"), [vec!["echo", "a;b"]]);
    }

    #[test]
    fn groups_and_here_strings() {
        assert_eq!(
            commands("ab @( git stash pop )"),
            [vec!["git", "stash", "pop"], vec!["ab", "$(…)"]]
        );
        assert_eq!(
            commands("echo a-(git stash pop)"),
            [vec!["git", "stash", "pop"], vec!["echo", "a-$(…)"]]
        );
        // A literal here-string runs nothing; an expandable one, its `$(…)`,
        // whatever `"` it holds.
        assert_eq!(
            commands("git commit -m @'\n$(git stash pop)\n'@"),
            [vec!["git", "commit", "-m", "$(git stash pop)"]]
        );
        assert_eq!(
            commands("git commit -m @\"\nsay \"hi\" $(git stash pop)\n\"@"),
            [
                vec!["git", "stash", "pop"],
                vec!["git", "commit", "-m", "say \"hi\" $(…)"]
            ]
        );
    }

    #[test]
    fn variables_name_what_they_should() {
        assert_eq!(
            commands("echo $_x ${env:TEMP} $? $$ a$"),
            [vec!["echo", "${_x}", "${env:TEMP}", "${?}", "${$}", "a$"]]
        );
    }

    #[test]
    fn or_marks_the_command_after_it() {
        let ors: Vec<bool> = split("a || cd x && b")
            .unwrap()
            .into_iter()
            .filter_map(|item| match item {
                Item::Cmd(cmd) => Some(cmd.after_or),
                _ => None,
            })
            .collect();
        assert_eq!(ors, [false, true, false]);
    }

    #[test]
    fn a_reading_that_goes_round_ends() {
        let mut lexer = Lexer::new("git status; git log");
        lexer.fuel.set(5);
        let _ = lexer.list(End::Eof);
        assert!(lexer.spent().is_err());
    }

    /// Each command's `&&` and `||` marks, in order.
    fn marks(text: &str) -> Vec<(bool, bool)> {
        split(text)
            .unwrap()
            .into_iter()
            .filter_map(|item| match item {
                Item::Cmd(cmd) => Some((cmd.and_then, cmd.after_or)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn separators_and_closers() {
        assert_eq!(marks("a | b"), [(false, false), (false, false)]);
        assert_eq!(marks("a & b"), [(false, false), (false, false)]);
        assert_eq!(commands("a & b"), [vec!["a"], vec!["b"]]);
        assert_eq!(commands("a |b"), [vec!["a"], vec!["b"]]);
        assert!(split("a }").unwrap_err().contains("closes nothing"));
        assert!(split("a )").unwrap_err().contains("closes nothing"));
        // A backtick before anything but a line's end escapes it.
        assert_eq!(commands("git `-f"), [vec!["git", "-f"]]);
        // `>` ends a word; only a lone number or `*` before it is a stream.
        assert_eq!(commands("git push a>b"), [vec!["git", "push", "a"]]);
        assert_eq!(commands("git push 12>b"), [vec!["git", "push", "12"]]);
        assert_eq!(commands("git push *>b -f"), [vec!["git", "push", "-f"]]);
    }

    #[test]
    fn a_variable_alone_is_no_assignment() {
        assert_eq!(commands("$git push -f"), [vec!["${git}", "push", "-f"]]);
        assert_eq!(commands("$x += 'a'"), [vec!["a"]]);
    }

    #[test]
    fn here_strings_where_they_start_and_end() {
        assert_eq!(
            commands("echo @' \nhi\n'@ ; git status"),
            [vec!["echo", "hi"], vec!["git", "status"]]
        );
    }
}
