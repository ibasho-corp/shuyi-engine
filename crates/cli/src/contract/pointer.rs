//! The one reader of a JSON Pointer given on a command line.
//! Git Bash on Windows rewrites an argument that starts with `/` into a
//! path under Git's own folder before `cargo` sees it, so `--path /won`
//! arrives as `C:/Program Files/Git/won`. [`read`] reads it back.
//!
//! Every pointer argument of the command line is read here: a test lists
//! them, and fails a usage with a `<pointer>` it doesn't. A pointer inside JSON (`patch --ops`, the MCP
//! server's inputs) reaches the program as it was written.

use std::ffi::OsString;

/// What the shell that ran the command may have done to its arguments.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shell {
    /// Whether `MSYSTEM` is set: Git Bash, or MSYS2's shell.
    msys: bool,
    /// Git's own folder, from `EXEPATH`, with `/` between its parts.
    git: Option<String>,
}

impl Shell {
    /// The shell of the environment `var` reads.
    pub(crate) fn of_env(var: impl Fn(&str) -> Option<OsString>) -> Self {
        let exe_path = var("EXEPATH").and_then(|path| path.into_string().ok());
        Self::of(var("MSYSTEM").is_some(), exe_path.as_deref())
    }

    /// The shell with `MSYSTEM` set if `msys`, and `EXEPATH` as given:
    /// Git's folder, or one of its `bin` folders.
    pub(crate) fn of(msys: bool, exe_path: Option<&str>) -> Self {
        let git = exe_path.map(|path| {
            let mut path = path.replace('\\', "/").trim_end_matches('/').to_owned();
            for part in ["/bin", "/usr", "/mingw64"] {
                let cut = path.len().saturating_sub(part.len());
                if path
                    .get(cut..)
                    .is_some_and(|end| end.eq_ignore_ascii_case(part))
                {
                    path.truncate(cut);
                }
            }
            path
        });
        Self { msys, git }
    }
}

/// How to stop Git Bash from rewriting arguments.
pub(crate) const HELP: &str = "Git Bash rewrites an argument that starts with `/` into a Windows \
    path: run the command again with `MSYS_NO_PATHCONV=1` before it";

/// The pointer `arg` stands for: `arg` itself, or, when Git Bash rewrote
/// it, what was typed, with the answer's limit that says so. An error when
/// what was typed can't be told.
pub(crate) fn read(arg: &str, shell: &Shell) -> Result<(String, Option<String>), String> {
    let path = arg.replace('\\', "/");
    let drive = matches!(path.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    if !shell.msys || !drive {
        return Ok((arg.to_owned(), None));
    }
    let typed = shell.git.as_deref().and_then(|git| {
        let (start, rest) = path.split_at_checked(git.len())?;
        (start.eq_ignore_ascii_case(git) && rest.starts_with('/')).then_some(rest)
    });
    // Git Bash keeps `/bin` in `usr/bin`, so that one names either.
    match typed {
        Some(typed) if typed != "/usr/bin" && !typed.starts_with("/usr/bin/") => {
            let limit = format!(
                "`{arg}` was read as `{typed}`: Git Bash rewrites an argument that starts with \
                 `/` (`MSYS_NO_PATHCONV=1` stops it)"
            );
            Ok((typed.to_owned(), Some(limit)))
        }
        _ => Err(format!(
            "`{arg}` is no JSON Pointer: Git Bash rewrote it, and what was typed can't be told"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::Op;
    use crate::contract::cli::usage_of;

    /// Every command-line argument that takes a JSON Pointer, its op and
    /// flag: each is read with [`read`].
    const ARGUMENTS: &[(Op, &str)] = &[(Op::Scene, "--path")];

    fn git_bash(exe_path: &str) -> Shell {
        Shell::of(true, Some(exe_path))
    }

    #[test]
    fn a_pointer_git_bash_rewrote_is_read_back_and_said() {
        for exe in [
            r"C:\Program Files\Git\bin",
            "C:/Program Files/Git",
            r"C:\Program Files\Git\usr\bin",
            r"c:\program files\git\mingw64\bin\",
        ] {
            let shell = git_bash(exe);
            for (arg, typed) in [
                ("C:/Program Files/Git/won", "/won"),
                ("C:/Program Files/Git/hero/x~1y", "/hero/x~1y"),
                ("C:/Program Files/Git/", "/"),
                ("C:/Program Files/Git/usr/x", "/usr/x"),
            ] {
                let (read, limit) = read(arg, &shell).unwrap();
                assert_eq!(read, typed, "{exe}: {arg}");
                assert!(limit.unwrap().contains(typed), "{exe}: {arg}");
            }
        }
    }

    #[test]
    fn what_was_typed_and_cannot_be_told_names_git_bash() {
        let shell = git_bash(r"C:\Program Files\Git\bin");
        for arg in [
            "C:/Program Files/Git/usr/bin/x",
            "C:/Program Files/Git/usr/bin",
            "C:/Users/a/AppData/Local/Temp/a",
            "C:/Program Files/Gitx/a",
            "E:/",
        ] {
            let error = read(arg, &shell).unwrap_err();
            assert!(error.contains("Git Bash"), "{arg}: {error}");
        }
        assert!(read("C:/won", &Shell::of(true, None)).is_err());
        assert!(HELP.contains("MSYS_NO_PATHCONV=1"));
    }

    #[test]
    fn any_other_pointer_and_any_other_shell_leave_it_as_it_is() {
        let shell = git_bash(r"C:\Program Files\Git\bin");
        for arg in ["", "/won", "/a/0", "won", "é:/x", "1:/x", "C"] {
            assert_eq!(read(arg, &shell).unwrap(), (arg.to_owned(), None));
        }
        let other = Shell::of(false, Some(r"C:\Program Files\Git\bin"));
        let arg = "C:/Program Files/Git/won";
        assert_eq!(read(arg, &other).unwrap(), (arg.to_owned(), None));
    }

    #[test]
    fn the_shell_is_read_from_msystem_and_exepath() {
        let var = |msys: bool| {
            move |name: &str| match name {
                "MSYSTEM" => msys.then(|| OsString::from("MINGW64")),
                "EXEPATH" => Some(OsString::from("C:/Git/bin")),
                _ => None,
            }
        };
        let (typed, _) = read("C:/Git/won", &Shell::of_env(var(true))).unwrap();
        assert_eq!(typed, "/won");
        let (same, _) = read("C:/Git/won", &Shell::of_env(var(false))).unwrap();
        assert_eq!(same, "C:/Git/won");
    }

    #[test]
    fn every_pointer_argument_is_listed() {
        let mut found = Vec::new();
        for op in Op::ALL {
            let usage = usage_of(*op, "shuyi", &[], &[]);
            for line in usage.lines().filter(|l| l.contains("<pointer>")) {
                let flag = line.split_whitespace().next().unwrap_or_default();
                found.push((*op, flag.to_owned()));
            }
        }
        for (op, flag) in &found {
            let listed = ARGUMENTS.iter().any(|(o, f)| o == op && f == flag);
            assert!(listed, "{} {flag} takes a pointer: read it here", op.name());
        }
        assert!(found.iter().any(|(op, _)| *op == Op::Scene), "{found:?}");
    }
}
