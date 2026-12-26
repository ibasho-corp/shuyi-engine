//! What the two shells' splitters give the rules: the simple commands of a
//! command line, in order, each its words after the quotes are gone.

/// A part of a word: text, or something only the shell knows when it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Text, its quotes removed.
    Text(String),
    /// A variable's value: `$NAME`, `${NAME}`, `$env:NAME`.
    Var(String),
    /// A command's output, `$(…)` or `` `…` ``, or arithmetic.
    Sub,
}

/// One word of a command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Word {
    /// Its parts, in order.
    pub parts: Vec<Part>,
}

impl Word {
    /// A word of plain text.
    pub fn text(text: &str) -> Self {
        Self {
            parts: vec![Part::Text(text.to_owned())],
        }
    }

    pub(crate) fn push_char(&mut self, c: char) {
        if let Some(Part::Text(text)) = self.parts.last_mut() {
            text.push(c);
        } else {
            self.parts.push(Part::Text(c.to_string()));
        }
    }

    pub(crate) fn push_str(&mut self, s: &str) {
        for c in s.chars() {
            self.push_char(c);
        }
    }

    /// The word's text when nothing in it is only known at run time.
    pub fn literal(&self) -> Option<String> {
        let mut out = String::new();
        for part in &self.parts {
            match part {
                Part::Text(text) => out.push_str(text),
                Part::Var(_) | Part::Sub => return None,
            }
        }
        Some(out)
    }

    /// Whether the word's first character is known: what it starts with
    /// (`-`, `+`) can be read even when its end is a variable's.
    pub fn first_char(&self) -> Option<char> {
        match self.parts.first() {
            None => Some('\0'),
            Some(Part::Text(text)) => text.chars().next(),
            Some(_) => None,
        }
    }

    /// The word as the person wrote it, near enough for a message.
    pub fn shown(&self) -> String {
        let mut out = String::new();
        for part in &self.parts {
            match part {
                Part::Text(text) => out.push_str(text),
                Part::Var(name) => {
                    out.push_str("${");
                    out.push_str(name);
                    out.push('}');
                }
                Part::Sub => out.push_str("$(…)"),
            }
        }
        out
    }
}

/// A simple command: its leading `NAME=value` words, then the program and
/// its arguments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cmd {
    /// `NAME=value` before the program, in order.
    pub assigns: Vec<(String, Word)>,
    /// The program, then its arguments.
    pub words: Vec<Word>,
    /// Whether `&&` follows it: the next command runs only if this one
    /// succeeded, so a `cd` here holds for it.
    pub and_then: bool,
    /// Whether `||` comes before it: it runs only if what came before
    /// failed, so a `cd` here may not run while what `&&` chains after it
    /// does.
    pub after_or: bool,
}

/// What a splitter gives, in the order the shell meets it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A simple command.
    Cmd(Cmd),
    /// A subshell, a substitution or a script block starts: a `cd` inside
    /// it ends with it.
    Push,
    /// It ends.
    Pop,
}

/// Whether `name` can be a shell variable's name.
pub fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
