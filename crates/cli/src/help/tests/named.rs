//! The guard over a new game's texts: each `shuyi <command>` in the code of
//! the Markdown files `shuyi new` and `shuyi add` copy is a command, and
//! each `--option` after it is one the command's help names.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::{lists_the_games_options, text};
use super::{every_command, words};
use crate::contract::{Op, flags_in};

/// The templates' start options (the grid stage's, of `BasicTools`), which
/// the commands that take a game's options take in a new game.
const GAME_OPTIONS: [&str; 1] = ["--seed"];

/// The code of `markdown`: each fenced line (with the lines a `\` joins to
/// it) and each inline span, which may wrap, with the line it starts on.
fn code(markdown: &str) -> Vec<(usize, String)> {
    let mut code: Vec<(usize, String)> = Vec::new();
    let mut fenced = false;
    let mut joins = false;
    let mut span: Option<(usize, String)> = None;
    for (i, line) in markdown.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") || trimmed.is_empty() {
            span = None;
            fenced ^= !trimmed.is_empty();
            joins = false;
        } else if fenced {
            let part = trimmed.trim_end_matches('\\');
            match code.last_mut() {
                Some((_, last)) if joins => last.push_str(part),
                _ => code.push((i + 1, part.to_owned())),
            }
            joins = trimmed.ends_with('\\');
        } else {
            for (n, part) in trimmed.split('`').enumerate() {
                if n > 0 {
                    span = match span.take() {
                        Some(closed) => {
                            code.push(closed);
                            None
                        }
                        None => Some((i + 1, String::new())),
                    };
                }
                if let Some((_, open)) = &mut span {
                    open.push_str(part);
                    open.push(' ');
                }
            }
        }
    }
    code
}

/// The words of one command line that are its own: up to where the shell
/// starts another command, or a comment.
fn own<'a>(rest: &'a [&'a str]) -> &'a [&'a str] {
    let end = (0..rest.len()).find(|&i| {
        let word = rest[i];
        let pipes = word == "|" && rest.get(i + 1).is_some_and(|next| !next.starts_with('-'));
        pipes || matches!(word, "shuyi" | "&&" | ";") || word.starts_with('#')
    });
    &rest[..end.unwrap_or(rest.len())]
}

/// What is wrong with command `name` followed by `rest`.
fn wrong(name: &str, rest: &[&str]) -> Vec<String> {
    if !every_command().contains(&name) {
        return vec![format!("`shuyi {name}`: no such command")];
    }
    let usage = text(name, &words(rest), None, None);
    let named = flags_in(&usage);
    let mut problems = Vec::new();
    for option in rest.iter().flat_map(|word| flags_in(word)) {
        let takes = named.contains(&option)
            || option == "--help"
            // Every operation of the contract answers in JSON too.
            || (option == "--json" && Op::named(name).is_some())
            || usage.contains("--<feature>")
            || (lists_the_games_options(name) && GAME_OPTIONS.contains(&option.as_str()));
        if !takes {
            problems.push(format!("`shuyi {name}` has no option {option}"));
        }
    }
    problems
}

/// Every command or option `markdown`, the file at `path`, names that
/// doesn't exist, with its file and line.
fn check(path: &str, markdown: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (line, code) in code(markdown) {
        let words: Vec<&str> = code.split_whitespace().collect();
        for (i, pair) in words.windows(2).enumerate() {
            if pair[0] != "shuyi" || !pair[1].starts_with(|c: char| c.is_ascii_lowercase()) {
                continue;
            }
            let name = pair[1].trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            for problem in wrong(name, own(&words[i + 2..])) {
                problems.push(format!("{path}:{line}: {problem}"));
            }
        }
    }
    problems
}

/// The Markdown files under `dir`.
fn markdown_in(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_in(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

#[test]
fn every_command_and_option_a_new_games_texts_name_exists() {
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    markdown_in(&engine.join("templates"), &mut files);
    markdown_in(&engine.join("skills"), &mut files);
    files.sort();
    let mut problems = Vec::new();
    for file in &files {
        let path = file.strip_prefix(&engine).unwrap().display().to_string();
        let markdown = fs::read_to_string(file).unwrap();
        problems.extend(check(&path.replace('\\', "/"), &markdown));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));

    let tools = engine.join(
        "templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs",
    );
    let tools = fs::read_to_string(tools).unwrap();
    // `--seed` is `BasicTools`' (`with_seed`), which the stage asks for.
    for option in GAME_OPTIONS {
        let builder = option.replace("--", ".with_");
        assert!(
            tools.contains(&format!("{builder}(")),
            "the grid stage no longer takes {option}"
        );
    }
}

#[test]
fn an_option_the_command_lacks_fails_with_its_file_and_line() {
    let table = "# Rules\n\n| `cargo shuyi frame-png stage.png --script \"Enter Right\"` | x |\n";
    assert_eq!(
        check("a.md", table),
        ["a.md:3: `shuyi frame-png` has no option --script"]
    );
}

#[test]
fn a_command_that_doesnt_exist_fails_in_a_templates_text_and_a_skills() {
    for (path, markdown, line) in [
        (
            "templates/a/AGENTS.md",
            "```sh\ncargo shuyi frobnicate\n```\n",
            2,
        ),
        (
            "skills/a/SKILL.md",
            "Run `cargo shuyi\nfrobnicate` first.\n",
            1,
        ),
    ] {
        assert_eq!(
            check(path, markdown),
            [format!(
                "{path}:{line}: `shuyi frobnicate`: no such command"
            )]
        );
    }
}

#[test]
fn a_games_option_a_comment_and_a_piped_commands_options_pass() {
    let fine = "```sh\ncargo shuyi web --release --extra\ncargo shuyi frame-png a.png \\\n  --seed 3 | tee --append log # --nope\n```\n";
    assert_eq!(check("a.md", fine), Vec::<String>::new());
}
