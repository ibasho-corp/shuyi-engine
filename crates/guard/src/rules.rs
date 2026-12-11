//! The floor's rules over the commands a splitter read. Each
//! command's program, global options and subcommand are parsed, never its
//! text searched: a commit message that mentions `push --force` is a
//! message, and `git -C x push -f` is a forced push.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use crate::words::{Cmd, Item, Part, Word};
use crate::{World, bash, powershell};

/// `core.hooksPath`'s value in this repository.
const HOOKS: &str = "scripts/git-hooks";

/// How deep `bash -c`, `eval`, an alias and the like may nest.
const MAX_DEPTH: u8 = 8;

/// The subcommands a rule reads, which a program word that can't be read
/// may hide.
const GUARDED: &[&str] = &[
    "push", "stash", "branch", "config", "commit", "reset", "clean",
];

/// The git subcommands `--no-verify` skips a hook of.
const VERIFIED: &[&str] = &[
    "commit",
    "push",
    "merge",
    "am",
    "rebase",
    "pull",
    "cherry-pick",
    "revert",
];

/// Why a command is refused, and its allowed form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// What was refused, and why.
    pub what: String,
    /// The form the floor allows instead.
    pub allowed: &'static str,
}

const FORCE: &str = "a plain `git push`: the post-commit hook mends a merge of `main` \
    (`cargo xtask mend-merges`), so a push never needs force. A branch whose history \
    really must change is a new branch and a new PR";
const RENAME: &str = "keep the branch's name: renaming an open PR's branch closes the PR \
    on GitHub (work-ticket §2). Rename a branch before its first push";
const STASH: &str = "the stash is shared by every worktree and session: `git stash push -u \
    -m <tag>`, then `git stash apply <sha>` of your own entry (`git stash list \
    --format='%H %gs'`), and `git stash drop stash@{<index>}` after finding its index by the tag; or \
    a work-in-progress commit";
const NO_VERIFY: &str = "let the hooks run. A work-in-progress push on an open ticket's \
    branch: `SHUYI_WIP_PUSH=1 git push`, which skips only the ticket's not-yet-done check \
    (the run-gates skill)";
const HOOKS_PATH: &str = "leave `core.hooksPath` at `scripts/git-hooks` (AGENTS.md, \
    *Environment*); read it with `git config --get core.hooksPath`";
const DISCARD: &str = "set the work aside first (`git stash push -u -m <tag>`, or a \
    work-in-progress commit), `git restore <path>` for one file, or run it in a scratch \
    folder under the system's temporary folder";
const WORKTREE: &str = "name the worktree by its absolute path (`git worktree list` prints \
    them): git reads a relative path or a bare name as the end of any worktree's path, and \
    every worktree shares the list, so `git worktree remove target/api-base` removed another \
    session's tree (ticket 3939)";
const UNKNOWN: &str = "write the value out, so the guard can read it";
/// The allowed form of a command that can't be read.
pub const PARSE: &str = "split it into simpler commands, or run a script file";

fn refuse(what: impl Into<String>, allowed: &'static str) -> Refusal {
    Refusal {
        what: what.into(),
        allowed,
    }
}

/// Where a command runs, when it can be told.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Known(PathBuf),
    Unknown(String),
}

/// The walk over one command line's commands.
pub struct Walk<'a> {
    world: &'a dyn World,
    place: Place,
    /// Whether a `cd` moved `place` in the current `&&` chain: past its
    /// end, the `cd` may have failed, and where the shell is isn't known.
    moved: bool,
    stack: Vec<(Place, bool)>,
    /// The environment set in this command line, by upper-case name.
    env: BTreeMap<String, Option<String>>,
    /// Every variable this command line sets in any way, by lower-case
    /// name: a path through one is unknown.
    touched: BTreeSet<String>,
    /// The largest `GIT_CONFIG_COUNT` set: each key below it must be set
    /// in the same command line, to be read.
    count: u32,
    depth: u8,
    /// Whether the commands are PowerShell's, where `$NAME` is a variable
    /// of its own and only `$env:NAME` the environment.
    powershell: bool,
}

impl<'a> Walk<'a> {
    /// A walk from `cwd`, asking `world`.
    pub fn new(world: &'a dyn World, cwd: PathBuf, powershell: bool) -> Self {
        Self {
            world,
            place: Place::Known(cwd),
            moved: false,
            stack: Vec::new(),
            env: BTreeMap::new(),
            touched: BTreeSet::new(),
            count: 0,
            depth: 0,
            powershell,
        }
    }

    /// The first refusal among `items`.
    pub fn items(&mut self, items: &[Item]) -> Result<(), Refusal> {
        for item in items {
            match item {
                Item::Push => self.stack.push((self.place.clone(), self.moved)),
                Item::Pop => {
                    if let Some((place, moved)) = self.stack.pop() {
                        self.place = place;
                        self.moved = moved;
                    }
                }
                Item::Cmd(cmd) => {
                    self.command(cmd)?;
                    // A `cd` after `||` may not run while what `&&`
                    // chains after it does: `true || cd /tmp && …`.
                    if self.moved && (!cmd.and_then || cmd.after_or) {
                        self.place = Place::Unknown("after a `cd` that may have failed".into());
                        self.moved = false;
                    }
                }
            }
        }
        Ok(())
    }

    /// What only the whole command line tells: each `GIT_CONFIG_KEY_n`
    /// below a `GIT_CONFIG_COUNT` it set is set in it too.
    pub fn finish(&self) -> Result<(), Refusal> {
        for n in 0..self.count.min(64) {
            if !self.env.contains_key(&format!("GIT_CONFIG_KEY_{n}")) {
                return Err(refuse(
                    format!(
                        "setting `GIT_CONFIG_COUNT` to {} without `GIT_CONFIG_KEY_{n}` in the \
                         same command, so its key isn't known",
                        self.count
                    ),
                    HOOKS_PATH,
                ));
            }
        }
        Ok(())
    }

    fn nested(&mut self, script: &Word, powershell: bool) -> Result<(), Refusal> {
        let Some(text) = script.literal() else {
            return Err(refuse(
                format!(
                    "a script whose text is only known when it runs (`{}`)",
                    script.shown()
                ),
                UNKNOWN,
            ));
        };
        if self.depth >= MAX_DEPTH {
            return Err(refuse("scripts nested too deep to read", PARSE));
        }
        let items = if powershell {
            powershell::split(&text)
        } else {
            bash::split(&text)
        }
        .map_err(|why| refuse(format!("a script it can't read ({why})"), PARSE))?;
        self.depth += 1;
        let shell = std::mem::replace(&mut self.powershell, powershell);
        let found = self.items(&items);
        self.powershell = shell;
        self.depth -= 1;
        found
    }

    fn command(&mut self, cmd: &Cmd) -> Result<(), Refusal> {
        for (name, value) in &cmd.assigns {
            self.assign(name, value)?;
        }
        let mut words: &[Word] = &cmd.words;
        // Wrappers that run the rest as a command.
        loop {
            let Some(first) = words.first() else {
                return Ok(());
            };
            let Some(program) = first.literal() else {
                return Self::unknown_program(first, &words[1..]);
            };
            let name = program_name(&program);
            match name.as_str() {
                "command" | "exec" | "nohup" | "time" | "builtin" | "sudo" | "stdbuf" | "nice"
                | "timeout" => words = skip_wrapper_args(&words[1..]),
                "env" => {
                    let mut rest = &words[1..];
                    while let Some(word) = rest.first() {
                        let text = word.literal().unwrap_or_default();
                        if let Some((key, value)) = text.split_once('=')
                            && !key.starts_with('-')
                        {
                            self.assign(key, &Word::text(value))?;
                        } else if !text.starts_with('-') {
                            break;
                        }
                        rest = &rest[1..];
                    }
                    words = rest;
                }
                "xargs" => {
                    // Its arguments come from its input: what it runs can't
                    // be read whole.
                    let rest = skip_options(&words[1..]);
                    let mut run: Vec<Word> = rest.to_vec();
                    run.push(Word {
                        parts: vec![Part::Sub],
                    });
                    return self.simple(&run);
                }
                _ => return self.simple(words),
            }
        }
    }

    fn unknown_program(program: &Word, args: &[Word]) -> Result<(), Refusal> {
        let guarded = args
            .iter()
            .filter_map(Word::literal)
            .find(|arg| GUARDED.contains(&arg.as_str()));
        match guarded {
            Some(sub) => Err(refuse(
                format!(
                    "`{} {sub} …`, whose program is only known when it runs",
                    program.shown()
                ),
                UNKNOWN,
            )),
            None => Ok(()),
        }
    }

    fn simple(&mut self, words: &[Word]) -> Result<(), Refusal> {
        let Some(program) = words.first().and_then(Word::literal) else {
            return match words.first() {
                Some(first) => Self::unknown_program(first, &words[1..]),
                None => Ok(()),
            };
        };
        let name = program_name(&program);
        let args = &words[1..];
        match name.as_str() {
            "git" => self.git(args, 0),
            "gh" => self.gh(args),
            "cd" | "chdir" | "pushd" | "set-location" | "sl" | "push-location" => {
                let target = args
                    .iter()
                    .filter(|w| w.first_char() != Some('-'))
                    .find(|w| !w.parts.is_empty());
                if let Some(target) = target {
                    self.place = self.resolve(target);
                    self.moved = true;
                }
                Ok(())
            }
            "popd" | "pop-location" => {
                self.place = Place::Unknown("popd".into());
                Ok(())
            }
            "export" | "declare" | "typeset" | "local" | "readonly" | "set" => {
                for word in args {
                    if let Some(Part::Text(first)) = word.parts.first()
                        && let Some((key, value)) = first.split_once('=')
                        && !key.starts_with('-')
                    {
                        let mut rest = Word::text(value);
                        rest.parts.extend(word.parts[1..].iter().cloned());
                        self.assign(key, &rest)?;
                    }
                }
                Ok(())
            }
            // Commands that set the variables they name to what only the
            // run knows: a path through one is unknown after them.
            "for" | "select" | "read" | "mapfile" | "readarray" | "getopts" | "unset"
            | "printf" | "let" => {
                self.touched.insert(name.clone());
                for name in args.iter().filter_map(Word::literal) {
                    if crate::words::is_name(&name) {
                        self.touched.insert(name.to_ascii_lowercase());
                    }
                }
                Ok(())
            }
            "set-item" | "si" | "new-item" | "ni" | "set-content" | "sc" => self.set_item(args),
            "bash" | "sh" | "zsh" | "dash" | "ksh" => self.shell(args, false),
            "pwsh" | "powershell" => self.shell(args, true),
            "cmd" => match args.iter().position(|w| {
                w.literal()
                    .is_some_and(|w| w.eq_ignore_ascii_case("/c") || w.eq_ignore_ascii_case("/k"))
            }) {
                Some(i) => self.nested(&join(&args[i + 1..]), false),
                None => Ok(()),
            },
            "eval" => self.nested(&join(args), false),
            "invoke-expression" | "iex" => {
                let script = args
                    .iter()
                    .find(|w| w.first_char() != Some('-'))
                    .cloned()
                    .unwrap_or_default();
                self.nested(&script, true)
            }
            "start-process" | "saps" | "start" => self.start_process(args),
            _ if name.ends_with("::setenvironmentvariable") => match args {
                [key, value, ..] => match key.literal() {
                    Some(key) => self.assign(&key, value),
                    None => Err(refuse(
                        format!("setting an environment variable named by `{}`", key.shown()),
                        UNKNOWN,
                    )),
                },
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }

    fn shell(&mut self, args: &[Word], powershell: bool) -> Result<(), Refusal> {
        for (i, word) in args.iter().enumerate() {
            let Some(text) = word.literal() else { continue };
            let lower = text.to_ascii_lowercase();
            let script = if powershell {
                if lower.starts_with("-e") && "-encodedcommand".starts_with(&lower) {
                    return Err(refuse("an encoded PowerShell command", PARSE));
                }
                lower.starts_with("-c") && "-command".starts_with(&lower)
            } else {
                lower.starts_with('-') && !lower.starts_with("--") && lower.contains('c')
            };
            if script {
                let rest = &args[i + 1..];
                let script = if powershell {
                    join(rest)
                } else {
                    rest.first().cloned().unwrap_or_default()
                };
                return self.nested(&script, powershell);
            }
        }
        Ok(())
    }

    fn start_process(&mut self, args: &[Word]) -> Result<(), Refusal> {
        let parent = self.place.clone();
        let found = self.start_process_inner(args);
        self.place = parent;
        found
    }

    fn start_process_inner(&mut self, args: &[Word]) -> Result<(), Refusal> {
        // `-FilePath` needs no case of its own: its value is the first
        // word that is no option, as a program written without it is.
        let mut program = None;
        let mut run = Vec::new();
        let mut words = args.iter().peekable();
        while let Some(word) = words.next() {
            let text = word.literal().unwrap_or_default().to_ascii_lowercase();
            match text.as_str() {
                "-argumentlist" | "-args" => {
                    while let Some(arg) = words.next_if(|w| !is_start_process_option(w)) {
                        run.push(arg.clone());
                    }
                }
                "-workingdirectory" => {
                    if let Some(dir) = words.next() {
                        self.place = self.resolve(dir);
                    }
                }
                _ if text.starts_with('-') => {
                    if START_PROCESS_VALUES.contains(&text.as_str()) {
                        words.next();
                    }
                }
                _ if program.is_none() => program = Some(word.clone()),
                _ => run.push(word.clone()),
            }
        }
        let Some(program) = program else {
            return Ok(());
        };
        // The child gets one command line: `'push -f'` is two arguments.
        let mut line = String::new();
        for word in &run {
            let Some(text) = word.literal() else {
                return Err(refuse(
                    format!(
                        "`Start-Process` with arguments only known when it runs (`{}`)",
                        word.shown()
                    ),
                    UNKNOWN,
                ));
            };
            line.push(' ');
            line.push_str(&text);
        }
        let items = bash::split(&line).map_err(|why| {
            refuse(
                format!("`Start-Process` arguments it can't read ({why})"),
                PARSE,
            )
        })?;
        let mut words = vec![program];
        if let Some(Item::Cmd(cmd)) = items.into_iter().find(|item| matches!(item, Item::Cmd(_))) {
            words.extend(cmd.assigns.into_iter().map(|(name, value)| {
                let mut word = Word::text(&format!("{name}="));
                word.parts.extend(value.parts);
                word
            }));
            words.extend(cmd.words);
        }
        self.simple(&words)
    }

    fn set_item(&mut self, args: &[Word]) -> Result<(), Refusal> {
        // `-Path` and `-LiteralPath` need no case of their own: their value
        // is the first word that is no option, as a path written without
        // them is.
        let mut path = None;
        let mut value = None;
        let mut words = args.iter();
        while let Some(word) = words.next() {
            let text = word.literal().unwrap_or_default().to_ascii_lowercase();
            match text.as_str() {
                "-value" => value = words.next(),
                _ if text.starts_with('-') => {}
                _ if path.is_none() => path = Some(word),
                _ if value.is_none() => value = Some(word),
                _ => {}
            }
        }
        let Some(path) = path.and_then(Word::literal) else {
            return Ok(());
        };
        let lower = path.to_ascii_lowercase();
        let Some(name) = lower.strip_prefix("env:") else {
            return Ok(());
        };
        let name = name.trim_start_matches(['\\', '/']);
        let unknown = Word {
            parts: vec![Part::Sub],
        };
        self.assign(name, value.unwrap_or(&unknown))
    }

    /// `name=value` in this command line's environment.
    fn assign(&mut self, name: &str, value: &Word) -> Result<(), Refusal> {
        let upper = name.to_ascii_uppercase();
        let literal = value.literal();
        let refused = |why: &str| {
            Err(refuse(
                format!("setting `{name}` to `{}`: {why}", value.shown()),
                HOOKS_PATH,
            ))
        };
        if upper == "GIT_CONFIG_PARAMETERS" {
            match &literal {
                None => return refused("it can carry `core.hooksPath`, and its value isn't known"),
                Some(text) if text.to_ascii_lowercase().contains("hookspath") => {
                    return refused("it changes `core.hooksPath` for every git command");
                }
                Some(_) => {}
            }
        }
        if upper.starts_with("GIT_CONFIG_KEY_") {
            match &literal {
                None => return refused("its key isn't known"),
                Some(key) if key.eq_ignore_ascii_case("core.hooksPath") => {
                    return refused("it changes `core.hooksPath` for every git command");
                }
                Some(_) => {}
            }
        }
        if upper == "GIT_CONFIG_COUNT" {
            let Some(count) = literal
                .as_deref()
                .and_then(|c| c.trim().parse::<u32>().ok())
            else {
                return refused("its count isn't known");
            };
            self.count = self.count.max(count);
        }
        self.touched.insert(name.to_ascii_lowercase());
        self.env.insert(upper, literal);
        Ok(())
    }

    /// A variable's value in a path, when it is known: one of the few the
    /// guard reads from its own environment, and only while this command
    /// line has set no variable at all, in any way (a value the line gives
    /// is never followed: the shell's rules for it are many). In Bash the name is as written (`$TEMP`, never `$temp`);
    /// in PowerShell only `$env:` names, in any case. Which folders are
    /// scratch is never read from here, so setting `TEMP` can't make a
    /// worktree scratch.
    fn variable(&self, name: &str) -> Option<String> {
        const READ: [&str; 6] = [
            "TEMP",
            "TMP",
            "TMPDIR",
            "HOME",
            "USERPROFILE",
            "LOCALAPPDATA",
        ];
        let env = name
            .get(..4)
            .filter(|prefix| prefix.eq_ignore_ascii_case("env:"))
            .map(|_| &name[4..]);
        let upper = match env {
            Some(bare) => bare.to_ascii_uppercase(),
            None if self.powershell => return None,
            None => name.to_owned(),
        };
        // Once the line sets any variable at all, none is followed: a
        // write can reach a name by another one (a nameref, an array's
        // element, arithmetic), and the guard doesn't model them.
        if !self.touched.is_empty() || !READ.contains(&upper.as_str()) {
            return None;
        }
        self.world.var(&upper)
    }

    fn resolve(&self, word: &Word) -> Place {
        let mut text = String::new();
        for part in &word.parts {
            match part {
                Part::Text(t) => text.push_str(t),
                Part::Var(name) => match self.variable(name) {
                    Some(value) => text.push_str(&value),
                    None => return Place::Unknown(word.shown()),
                },
                Part::Sub => return Place::Unknown(word.shown()),
            }
        }
        if text == "~" || text.starts_with("~/") || text.starts_with("~\\") {
            match self
                .world
                .var("HOME")
                .or_else(|| self.world.var("USERPROFILE"))
            {
                Some(home) => text = format!("{home}{}", &text[1..]),
                None => return Place::Unknown(word.shown()),
            }
        }
        let path = native(&text);
        if text.starts_with(['/', '\\']) || path.is_absolute() {
            return Place::Known(normal(&path));
        }
        match &self.place {
            Place::Known(dir) => Place::Known(normal(&dir.join(path))),
            Place::Unknown(why) => Place::Unknown(why.clone()),
        }
    }

    fn git(&mut self, args: &[Word], alias_depth: u8) -> Result<(), Refusal> {
        let saved = self.place.clone();
        let found = self.git_inner(args, alias_depth);
        self.place = saved;
        found
    }

    fn git_inner(&mut self, args: &[Word], alias_depth: u8) -> Result<(), Refusal> {
        // The global options, before the subcommand: `rest` is what is left.
        let mut rest = args;
        while let [word, after @ ..] = rest {
            let Some(text) = word.literal() else {
                return Err(refuse(
                    format!(
                        "`git {} …`, whose option is only known when it runs",
                        word.shown()
                    ),
                    UNKNOWN,
                ));
            };
            if !text.starts_with('-') {
                break;
            }
            rest = after;
            let takes_value = matches!(
                text.as_str(),
                "-C" | "-c"
                    | "--config-env"
                    | "--git-dir"
                    | "--work-tree"
                    | "--namespace"
                    | "--super-prefix"
                    | "--exec-path"
                    | "--attr-source"
            );
            let value = match after {
                [value, after @ ..] if takes_value => {
                    rest = after;
                    Some(value)
                }
                _ => None,
            };
            match (text.as_str(), value) {
                ("-C", Some(dir)) => self.place = self.resolve(dir),
                ("-c", Some(pair)) => self.config_pair(pair, alias_depth)?,
                ("--config-env", Some(pair)) => Self::config_env(pair)?,
                _ => {
                    if let Some(pair) = text.strip_prefix("--config-env=") {
                        Self::config_env(&Word::text(pair))?;
                    }
                }
            }
        }
        let Some((sub, rest)) = rest.split_first() else {
            return Ok(());
        };
        let Some(sub) = sub.literal() else {
            return Ok(());
        };
        if VERIFIED.contains(&sub.as_str()) && sub != "commit" && sub != "push" {
            no_verify(rest, &sub)?;
        }
        match sub.as_str() {
            "push" => push(rest),
            "commit" => commit(rest),
            "stash" => stash(rest),
            "worktree" => worktree(rest),
            "branch" => self.branch(rest),
            "config" => self.config(rest, alias_depth),
            "reset" if has(rest, "--hard") => self.discard("git reset --hard"),
            "clean" if is_forced_clean(rest) => self.discard("git clean -f"),
            _ if !KNOWN.contains(&sub.as_str()) => self.alias(&sub, rest, alias_depth),
            _ => Ok(()),
        }
    }

    fn alias(&mut self, name: &str, rest: &[Word], alias_depth: u8) -> Result<(), Refusal> {
        let Place::Known(dir) = &self.place else {
            return Ok(());
        };
        let Some(expansion) = self.world.alias(dir, name) else {
            return Ok(());
        };
        self.alias_expansion(&expansion, rest, alias_depth)
    }

    fn alias_expansion(
        &mut self,
        expansion: &str,
        rest: &[Word],
        alias_depth: u8,
    ) -> Result<(), Refusal> {
        if alias_depth >= MAX_DEPTH {
            return Err(refuse("aliases nested too deep to read", PARSE));
        }
        if let Some(script) = expansion.strip_prefix('!') {
            let mut text = script.to_owned();
            for word in rest {
                text.push(' ');
                text.push_str(&word.shown());
            }
            return self.nested(&Word::text(&text), false);
        }
        let items = bash::split(expansion)
            .map_err(|why| refuse(format!("an alias it can't read ({why})"), PARSE))?;
        let mut words: Vec<Word> = items
            .into_iter()
            .find_map(|item| match item {
                Item::Cmd(cmd) => Some(cmd.words),
                _ => None,
            })
            .unwrap_or_default();
        words.extend(rest.iter().cloned());
        self.git(&words, alias_depth + 1)
    }

    fn config_pair(&mut self, pair: &Word, alias_depth: u8) -> Result<(), Refusal> {
        let Some(text) = pair.literal() else {
            return Err(refuse(
                format!(
                    "`git -c {}`, whose setting is only known when it runs",
                    pair.shown()
                ),
                UNKNOWN,
            ));
        };
        let (key, value) = text.split_once('=').unwrap_or((&text, "true"));
        self.config_set(key, Some(value), alias_depth)
    }

    fn config_env(pair: &Word) -> Result<(), Refusal> {
        let text = pair.literal().unwrap_or_default();
        let key = text.split_once('=').map_or(text.as_str(), |(key, _)| key);
        if key.eq_ignore_ascii_case("core.hooksPath") || pair.literal().is_none() {
            return Err(refuse(
                format!("`git --config-env {}`", pair.shown()),
                HOOKS_PATH,
            ));
        }
        Ok(())
    }

    /// A setting of `key` to `value` (`None`: unknown, or a removal).
    fn config_set(
        &mut self,
        key: &str,
        value: Option<&str>,
        alias_depth: u8,
    ) -> Result<(), Refusal> {
        // Its one value, which AGENTS.md has each clone set once.
        if key.eq_ignore_ascii_case("core.hooksPath") && value != Some(HOOKS) {
            return Err(refuse("a change to `core.hooksPath`", HOOKS_PATH));
        }
        if key.len() > 6
            && key
                .get(..6)
                .is_some_and(|start| start.eq_ignore_ascii_case("alias."))
        {
            return match value {
                Some(value) => self.alias_expansion(value, &[], alias_depth),
                None => Ok(()),
            };
        }
        Ok(())
    }

    fn config(&mut self, args: &[Word], alias_depth: u8) -> Result<(), Refusal> {
        let mut positional = Vec::new();
        let mut action = None;
        let mut words = args.iter();
        while let Some(word) = words.next() {
            let Some(text) = word.literal() else {
                return Err(refuse(
                    format!("`git config … {}`, only known when it runs", word.shown()),
                    UNKNOWN,
                ));
            };
            match text.as_str() {
                "-f" | "--file" | "--blob" | "--type" | "--default" | "--comment" | "--value" => {
                    words.next();
                }
                _ if positional.is_empty()
                    && action.is_none()
                    && matches!(
                        text.as_str(),
                        "get"
                            | "set"
                            | "unset"
                            | "list"
                            | "edit"
                            | "rename-section"
                            | "remove-section"
                    ) =>
                {
                    action = Some(text);
                }
                _ if text.starts_with('-') => {
                    let option = text.split('=').next().unwrap_or_default();
                    if matches!(
                        option,
                        "--unset"
                            | "--unset-all"
                            | "--add"
                            | "--replace-all"
                            | "--remove-section"
                            | "--rename-section"
                            | "--edit"
                            | "-e"
                            | "--get"
                            | "--get-all"
                            | "--get-regexp"
                            | "--get-urlmatch"
                            | "--list"
                            | "-l"
                    ) {
                        action = Some(option.to_owned());
                    }
                }
                _ => positional.push(text),
            }
        }
        let key = positional.first().map_or("", String::as_str);
        match action.as_deref().unwrap_or("") {
            "edit" | "--edit" | "-e" => Err(refuse(
                "`git config --edit`, which can change `core.hooksPath` out of sight",
                HOOKS_PATH,
            )),
            "remove-section" | "--remove-section" | "rename-section" | "--rename-section"
                if key.eq_ignore_ascii_case("core") =>
            {
                Err(refuse(
                    "removing or renaming git's `core` section",
                    HOOKS_PATH,
                ))
            }
            "unset" | "--unset" | "--unset-all" => self.config_set(key, None, alias_depth),
            "get" | "list" | "--get" | "--get-all" | "--get-regexp" | "--get-urlmatch"
            | "--list" | "-l" | "remove-section" | "--remove-section" | "rename-section"
            | "--rename-section" => Ok(()),
            // `git config <key>` reads; with a value, `set` and `--add` write.
            _ if positional.len() >= 2 => {
                let value = positional[1].clone();
                self.config_set(key, Some(&value), alias_depth)
            }
            "set" | "--add" | "--replace-all" => self.config_set(key, None, alias_depth),
            _ => Ok(()),
        }
    }

    fn branch(&mut self, args: &[Word]) -> Result<(), Refusal> {
        let mut renames = false;
        let mut names = Vec::new();
        for word in args {
            let Some(text) = word.literal() else {
                names.push(None);
                continue;
            };
            if text == "--move" || text == "--move=true" {
                renames = true;
            } else if let Some(cluster) = text.strip_prefix('-').filter(|t| !t.starts_with('-')) {
                renames |= cluster.contains(['m', 'M']);
            } else if !text.starts_with('-') {
                names.push(Some(text));
            }
        }
        if !renames {
            return Ok(());
        }
        let Place::Known(dir) = self.place.clone() else {
            return Err(refuse(
                "a branch's rename in a folder only known when it runs",
                UNKNOWN,
            ));
        };
        let old = match names.as_slice() {
            [] | [_] => self
                .world
                .branch(&dir)
                .map_err(|why| refuse(format!("a branch's rename ({why})"), RENAME))?,
            [Some(old), ..] => old.clone(),
            [None, ..] => {
                return Err(refuse(
                    "a rename of a branch only known when it runs",
                    UNKNOWN,
                ));
            }
        };
        self.open_pr(&dir, None, &old, "git branch -m")
    }

    /// `repo` is `owner/name` when the command names one, else `dir`'s.
    fn open_pr(
        &self,
        dir: &Path,
        repo: Option<&str>,
        branch: &str,
        what: &str,
    ) -> Result<(), Refusal> {
        match self.world.open_pr(dir, repo, branch) {
            Ok(None) => Ok(()),
            Ok(Some(number)) => Err(refuse(
                format!("`{what}` of `{branch}`, the branch of open PR #{number}"),
                RENAME,
            )),
            Err(why) => Err(refuse(
                format!("`{what}` of `{branch}`: whether it has an open PR is unknown ({why})"),
                RENAME,
            )),
        }
    }

    /// `gh api repos/<owner>/<name>/branches/<branch>/rename`: GitHub's own
    /// rename, of that repository's branch (`{owner}/{repo}`: this one's).
    fn gh(&self, args: &[Word]) -> Result<(), Refusal> {
        if args.first().and_then(Word::literal).as_deref() != Some("api") {
            return Ok(());
        }
        for word in &args[1..] {
            let text = word.shown();
            let Some(start) = text.find("branches/") else {
                continue;
            };
            let Some(branch) = text[start + 9..].strip_suffix("/rename") else {
                continue;
            };
            let named = text[..start]
                .trim_start_matches('/')
                .strip_prefix("repos/")
                .map(|repo| repo.trim_end_matches('/'))
                .filter(|repo| *repo != "{owner}/{repo}");
            // The whole path written out: a branch or a repository only
            // known when it runs can't be looked up.
            if word.literal().is_none() || named.is_some_and(|repo| repo.split('/').count() != 2) {
                return Err(refuse(
                    format!("`gh api {text}`, a rename the guard can't read"),
                    RENAME,
                ));
            }
            let Place::Known(dir) = &self.place else {
                return Err(refuse("a branch's rename through GitHub", RENAME));
            };
            return self.open_pr(dir, named, branch, "gh api …/rename");
        }
        Ok(())
    }

    fn discard(&self, what: &str) -> Result<(), Refusal> {
        match &self.place {
            Place::Known(dir) if self.is_scratch(dir) => Ok(()),
            Place::Known(dir) => Err(refuse(
                format!(
                    "`{what}` in `{}`, which is no scratch folder",
                    dir.display()
                ),
                DISCARD,
            )),
            Place::Unknown(why) => Err(refuse(
                format!("`{what}` in a folder only known when it runs (`{why}`)"),
                DISCARD,
            )),
        }
    }

    fn is_scratch(&self, dir: &Path) -> bool {
        let dir = comparable(dir);
        ["TEMP", "TMP", "TMPDIR"]
            .iter()
            .filter_map(|name| self.world.var(name))
            .map(|root| comparable(&normal(&native(&root))))
            .chain(["/tmp".to_owned()])
            .any(|root| !root.is_empty() && (dir == root || dir.starts_with(&format!("{root}/"))))
    }
}

/// The subcommands git has itself: no alias can take their names, so no
/// alias is looked up for them.
const KNOWN: &[&str] = &[
    "add",
    "am",
    "apply",
    "archive",
    "bisect",
    "blame",
    "branch",
    "bundle",
    "cat-file",
    "checkout",
    "cherry-pick",
    "clean",
    "clone",
    "commit",
    "config",
    "describe",
    "diff",
    "fetch",
    "for-each-ref",
    "format-patch",
    "fsck",
    "gc",
    "grep",
    "help",
    "init",
    "log",
    "ls-files",
    "ls-remote",
    "ls-tree",
    "merge",
    "merge-base",
    "mv",
    "notes",
    "pull",
    "push",
    "range-diff",
    "rebase",
    "reflog",
    "remote",
    "reset",
    "restore",
    "rev-list",
    "rev-parse",
    "revert",
    "rm",
    "shortlog",
    "show",
    "show-ref",
    "sparse-checkout",
    "stash",
    "status",
    "submodule",
    "switch",
    "symbolic-ref",
    "tag",
    "update-index",
    "update-ref",
    "var",
    "version",
    "worktree",
    "write-tree",
    "hash-object",
    "count-objects",
    "check-ignore",
    "diff-tree",
    "name-rev",
    "cherry",
    "difftool",
    "mergetool",
    "maintenance",
    "lfs",
];

const START_PROCESS_VALUES: &[&str] = &[
    "-windowstyle",
    "-verb",
    "-redirectstandardoutput",
    "-redirectstandarderror",
    "-redirectstandardinput",
    "-credential",
];

fn is_start_process_option(word: &Word) -> bool {
    word.literal().is_some_and(|w| {
        let w = w.to_ascii_lowercase();
        START_PROCESS_VALUES.contains(&w.as_str())
            || [
                "-wait",
                "-nonewwindow",
                "-passthru",
                "-workingdirectory",
                "-filepath",
            ]
            .contains(&w.as_str())
    })
}

/// `git`, from `/usr/bin/git`, `git.exe` or `C:\…\git.EXE`, in lower case.
fn program_name(program: &str) -> String {
    let base = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let lower = base.to_ascii_lowercase();
    lower
        .strip_suffix(".exe")
        .or_else(|| lower.strip_suffix(".cmd"))
        .unwrap_or(&lower)
        .to_owned()
}

/// A wrapper's own options and numbers (`nice -n 10`, `timeout 5m`,
/// `sudo -u x`), up to the command it runs.
fn skip_wrapper_args(words: &[Word]) -> &[Word] {
    let mut rest = words;
    while let Some(text) = rest.first().and_then(Word::literal) {
        let duration = !text.is_empty()
            && text
                .trim_end_matches(['s', 'm', 'h', 'd'])
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.');
        if ["-u", "-g", "-n", "-s", "-k"].contains(&text.as_str()) {
            rest = rest.get(2..).unwrap_or_default();
        } else if text.starts_with('-') || duration {
            rest = &rest[1..];
        } else {
            break;
        }
    }
    rest
}

fn skip_options(words: &[Word]) -> &[Word] {
    let mut rest = words;
    while rest.first().is_some_and(|w| w.first_char() == Some('-')) {
        rest = &rest[1..];
    }
    rest
}

/// The words of `words` as one script, as a shell would join `-c`'s rest.
fn join(words: &[Word]) -> Word {
    let mut out = Word::default();
    for word in words {
        if !out.parts.is_empty() {
            out.push_char(' ');
        }
        out.parts.extend(word.parts.iter().cloned());
    }
    out
}

fn has(words: &[Word], option: &str) -> bool {
    words
        .iter()
        .filter_map(Word::literal)
        .take_while(|w| w != "--")
        .any(|w| w == option)
}

/// The options of `sub` whose value is the next word, when written apart:
/// each subcommand's own, as `-m` is a merge's message but a rebase's
/// `--merge`, and `-s` a strategy for merge but `--signoff` for `am`.
fn value_options(sub: &str) -> &'static [&'static str] {
    const STRATEGY: [&str; 4] = ["-s", "--strategy", "-X", "--strategy-option"];
    match sub {
        "merge" => &[
            "-m",
            "--message",
            "-F",
            "--file",
            "-s",
            "--strategy",
            "-X",
            "--strategy-option",
            "--cleanup",
            "--into-name",
        ],
        "rebase" => &[
            "-s",
            "--strategy",
            "-X",
            "--strategy-option",
            "--onto",
            "-x",
            "--exec",
        ],
        "pull" => &[
            "-s",
            "--strategy",
            "-X",
            "--strategy-option",
            "--depth",
            "--upload-pack",
        ],
        "cherry-pick" | "revert" => &[
            "-m",
            "--mainline",
            "--strategy",
            "-X",
            "--strategy-option",
            "--cleanup",
        ],
        "am" => &[
            "--exclude",
            "--include",
            "--directory",
            "--patch-format",
            "--resolvemsg",
        ],
        _ => &STRATEGY,
    }
}

/// `--no-verify` among a merge's, a rebase's or a pull's options, the
/// values of their options read as values: `git merge -m "--no-verify"` is
/// a message, and `git rebase -m --no-verify` skips the hook.
fn no_verify(words: &[Word], sub: &str) -> Result<(), Refusal> {
    let values = value_options(sub);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let Some(text) = word.literal() else { continue };
        match text.as_str() {
            "--" => break,
            "--no-verify" => return Err(refuse(format!("`git {sub} --no-verify`"), NO_VERIFY)),
            _ if values.contains(&text.as_str()) => {
                words.next();
            }
            _ => {}
        }
    }
    Ok(())
}

fn is_forced_clean(words: &[Word]) -> bool {
    let mut forced = false;
    for word in words.iter().filter_map(Word::literal) {
        if word == "--" {
            break;
        }
        if word == "--dry-run" || word == "-n" {
            return false;
        }
        if word == "--force" {
            forced = true;
        } else if let Some(cluster) = word.strip_prefix('-').filter(|w| !w.starts_with('-')) {
            if cluster.contains('n') {
                return false;
            }
            forced |= cluster.contains('f');
        }
    }
    forced
}

fn push(args: &[Word]) -> Result<(), Refusal> {
    let force = |shown: &str| Err(refuse(format!("a forced push (`{shown}`)"), FORCE));
    let mut positional = 0;
    let mut options_end = false;
    let mut dry_run = false;
    let mut forced = None;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word.first_char().is_none() {
            return Err(refuse(
                format!("`git push … {}`, only known when it runs", word.shown()),
                UNKNOWN,
            ));
        }
        let text = word.literal().unwrap_or_else(|| word.shown());
        if !options_end && text == "--" {
            options_end = true;
            continue;
        }
        if !options_end && text.starts_with("--") {
            let option = text.split('=').next().unwrap_or_default();
            match option {
                "--force" | "--force-with-lease" | "--force-if-includes" | "--mirror" => {
                    forced.get_or_insert(text.clone());
                }
                "--no-verify" => return Err(refuse("`git push --no-verify`", NO_VERIFY)),
                "--dry-run" => dry_run = true,
                "--repo" | "--push-option" | "--receive-pack" | "--exec" if !text.contains('=') => {
                    words.next();
                }
                _ => {}
            }
            continue;
        }
        if let Some(cluster) = text
            .strip_prefix('-')
            .filter(|c| !options_end && !c.is_empty())
        {
            for (at, c) in cluster.char_indices() {
                match c {
                    'f' => {
                        forced.get_or_insert(text.clone());
                    }
                    'n' => dry_run = true,
                    // `-o <option>`, or `-o<option>` in one word.
                    'o' => {
                        if cluster[at..] == *"o" {
                            words.next();
                        }
                        break;
                    }
                    _ => {}
                }
            }
            continue;
        }
        positional += 1;
        if positional > 1 && text.starts_with('+') {
            forced.get_or_insert(text.clone());
        }
    }
    match forced {
        Some(shown) if !dry_run => force(&shown),
        _ => Ok(()),
    }
}

fn commit(args: &[Word]) -> Result<(), Refusal> {
    const VALUES: &[&str] = &[
        "--message",
        "--file",
        "--reuse-message",
        "--reedit-message",
        "--fixup",
        "--squash",
        "--author",
        "--date",
        "--template",
        "--trailer",
        "--cleanup",
        "--pathspec-from-file",
    ];
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let Some(text) = word.literal() else {
            if word.first_char().is_some_and(|c| c != '-' && c != '\0') {
                continue;
            }
            return Err(refuse(
                format!(
                    "`git commit … {}`, which could be `--no-verify`, only known when it runs",
                    word.shown()
                ),
                UNKNOWN,
            ));
        };
        if text == "--" {
            break;
        }
        if text == "--no-verify" {
            return Err(refuse("`git commit --no-verify`", NO_VERIFY));
        }
        if let Some(option) = text.strip_prefix("--") {
            if !option.contains('=') && VALUES.contains(&text.as_str()) {
                words.next();
            }
            continue;
        }
        if let Some(cluster) = text.strip_prefix('-').filter(|c| !c.is_empty()) {
            for (at, c) in cluster.char_indices() {
                match c {
                    'n' => return Err(refuse(format!("`git commit {text}` (`-n`)"), NO_VERIFY)),
                    // The value is the cluster's rest, or the next word.
                    'm' | 'F' | 'C' | 'c' | 't' => {
                        if cluster[at..].len() == 1 {
                            words.next();
                        }
                        break;
                    }
                    'S' | 'u' => break,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn stash(args: &[Word]) -> Result<(), Refusal> {
    let mut words = args.iter().filter(|w| w.first_char() != Some('-'));
    let Some(sub) = words.next() else {
        return Ok(());
    };
    let Some(sub) = sub.literal() else {
        return Err(refuse(
            format!("`git stash {}`, only known when it runs", sub.shown()),
            UNKNOWN,
        ));
    };
    match sub.as_str() {
        "pop" | "drop" if words.next().is_none() => Err(refuse(
            format!(
                "a bare `git stash {sub}`, which takes the newest entry, maybe another session's"
            ),
            STASH,
        )),
        "clear" => Err(refuse(
            "`git stash clear`, which deletes every session's entries",
            STASH,
        )),
        _ => Ok(()),
    }
}

/// `git worktree remove` or `move` of a worktree named by a relative path
/// or a bare name. Git finds the worktree by the end of its path first
/// (`find_worktree_by_suffix`), among every worktree of the repository,
/// so the name can match another worktree's tree, as `target/api-base`
/// did. A path that starts with a variable or a command's
/// output is let through: what it holds is only known when it runs, and
/// it is almost always an absolute path. After `--` every word is a path,
/// even one that starts with `-`.
///
/// A word that starts with a variable may be an option (`"$FLAG"` holding
/// `--force`), so which word is the worktree can't always be known: every
/// word written out is checked, for `remove` (which takes one path), and
/// every one but the last for `move` (whose last is the new place, which
/// may be relative). A move whose last word is a variable then has its
/// new place checked too: refused, as the guard does with what it can't
/// read.
fn worktree(args: &[Word]) -> Result<(), Refusal> {
    let mut words = positional(args).into_iter();
    let Some(sub) = words.next().and_then(Word::literal) else {
        return Ok(());
    };
    let mut paths: Vec<&Word> = words.collect();
    match sub.as_str() {
        "remove" => {}
        "move" => {
            paths.pop();
        }
        _ => return Ok(()),
    }
    let relative = paths.into_iter().find(|path| match path.parts.first() {
        Some(Part::Text(start)) => !is_absolute(start, cfg!(windows)),
        _ => false,
    });
    match relative {
        None => Ok(()),
        Some(path) => Err(refuse(
            format!(
                "`git worktree {sub} {}`, a path git may match to another worktree",
                path.shown()
            ),
            WORKTREE,
        )),
    }
}

/// The words of `args` that aren't options: those not starting with `-`,
/// a lone `-` (a name to git, not an option), and every word after the
/// first `--`.
fn positional(args: &[Word]) -> Vec<&Word> {
    let mut out = Vec::new();
    let mut options_done = false;
    for word in args {
        let literal = word.literal();
        if options_done {
            out.push(word);
        } else if literal.as_deref() == Some("--") {
            options_done = true;
        } else if word.first_char() != Some('-') || literal.as_deref() == Some("-") {
            out.push(word);
        }
    }
    out
}

/// Whether `text` starts a path git reads as absolute, on Windows or not:
/// the host the guard runs on, as a pre-tool hook runs where the command
/// will. `/…` everywhere (Git Bash's `/c/…` too); on Windows also
/// `\\server\…`, `\…` and a drive's `C:/…` or `C:\…`, which elsewhere are
/// relative names. Never `~…`: the splitter has removed the quotes, and a
/// quoted `'~x'` reaches git as the relative name `~x`.
fn is_absolute(text: &str, windows: bool) -> bool {
    let bytes = text.as_bytes();
    bytes.first() == Some(&b'/')
        || (windows
            && (bytes.first() == Some(&b'\\')
                || matches!(bytes, [drive, b':', b'/' | b'\\', ..] if drive.is_ascii_alphabetic())))
}

/// A path as this system writes it: Git Bash's `/c/Users` is `C:/Users` on
/// Windows.
fn native(text: &str) -> PathBuf {
    match git_bash_drive(text) {
        Some(windows) if cfg!(windows) => PathBuf::from(windows),
        _ => PathBuf::from(text),
    }
}

/// `C:/Users` for Git Bash's `/c/Users` (and `C:/` for `/c`), on any
/// system, so the tests run everywhere; `native` uses it on Windows.
fn git_bash_drive(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let (Some('/'), Some(drive)) = (chars.next(), chars.next()) else {
        return None;
    };
    let rest = chars.as_str();
    (drive.is_ascii_alphabetic() && (rest.is_empty() || rest.starts_with('/')))
        .then(|| format!("{drive}:/{}", rest.trim_start_matches('/')))
}

/// `path` without `.` and `..`.
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// A path to compare: `/` for separators, without a trailing one, and in
/// lower case where the file system ignores case.
fn comparable(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let text = text.trim_end_matches('/');
    if cfg!(windows) {
        text.to_ascii_lowercase()
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_bash_drives_are_windows_drives() {
        assert_eq!(git_bash_drive("/c/Users/x"), Some("c:/Users/x".to_owned()));
        assert_eq!(git_bash_drive("/d"), Some("d:/".to_owned()));
        assert_eq!(git_bash_drive("/d//x"), Some("d:/x".to_owned()));
        assert_eq!(git_bash_drive("/tmp/x"), None);
        assert_eq!(git_bash_drive("/1/x"), None);
        assert_eq!(git_bash_drive("c/x"), None);
        assert_eq!(git_bash_drive("/"), None);
    }

    #[test]
    fn absolute_paths_are_the_hosts() {
        for windows in [true, false] {
            assert!(is_absolute("/work/engine", windows));
            assert!(is_absolute("/c/work/engine", windows));
            for relative in ["target/api-base", "~backup", "~/x", "C:", "./x", ""] {
                assert!(!is_absolute(relative, windows), "{relative}");
            }
        }
        for windows_only in [r"C:\work", "D:/work", r"\\server\share", r"\victim"] {
            assert!(is_absolute(windows_only, true), "{windows_only}");
            assert!(!is_absolute(windows_only, false), "{windows_only}");
        }
    }
}
