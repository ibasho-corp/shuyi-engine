use super::*;

/// Claude Code's `PreToolUse` input for a shell `command` run in `D:/w`.
fn input(command: &str) -> String {
    serde_json::json!({
        "cwd": "D:/w",
        "tool_name": "Bash",
        "tool_input": { "command": command },
    })
    .to_string()
}

/// The hook's answer to `command`, on current branch `current`, where the
/// current branch's PR has head `pr_head`.
fn answer_on(command: &str, current: &str, pr_head: Option<&str>) -> String {
    let current = current.to_owned();
    let pr_head = pr_head.map(str::to_owned);
    answer(
        &input(command),
        move |_| Some(current.clone()),
        move |_| pr_head.clone(),
    )
}

/// The refusal's reason, or `None` when the hook stays silent.
fn refusal(answer: &str) -> Option<String> {
    if answer.is_empty() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(answer).expect("the answer is JSON");
    let output = &value["hookSpecificOutput"];
    assert_eq!(output["hookEventName"], "PreToolUse");
    assert_eq!(output["permissionDecision"], "deny");
    Some(
        output["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .to_owned(),
    )
}

fn create(title: &str, head: Option<&str>) -> Step {
    Step::Create {
        title: title.to_owned(),
        head: head.map(str::to_owned),
    }
}

#[test]
fn steps_read_every_title_form() {
    for (command, title) in [
        ("gh pr create --title \"[3918] A x\" --body b", "[3918] A x"),
        ("gh pr create --title '[3918] A x'", "[3918] A x"),
        ("gh pr create --title=\"[3918] A x\"", "[3918] A x"),
        ("gh pr create --title=[3918]", "[3918]"),
        ("gh pr create -t \"[3918] A x\" -B main", "[3918] A x"),
        ("gh pr create -t \"say \\\"hi\\\"\"", "say \"hi\""),
        ("cd D:/w && gh pr create -t '[3918] A'", "[3918] A"),
    ] {
        assert_eq!(steps(command), vec![create(title, None)], "{command}");
    }
}

#[test]
fn steps_read_the_head_after_its_owner() {
    assert_eq!(
        steps("gh pr create --head t3918-y -t '[3918] x'"),
        vec![create("[3918] x", Some("t3918-y"))]
    );
    assert_eq!(
        steps("gh pr create -H someone:t3918-y --title='[3918] x'"),
        vec![create("[3918] x", Some("t3918-y"))]
    );
}

#[test]
fn steps_leave_out_a_title_they_cannot_read() {
    for command in [
        "gh pr create --title \"$TITLE\"",
        "gh pr create --title \"[3918] `date`\"",
        "gh pr create --title $(cat t)",
        "gh pr create --title \"[3918] open",
        "gh pr create --fill",
        "gh pr create --title '[3918] x' --fill",
        "gh pr create -f -t '[3918] x'",
        "gh pr create --body b",
        "gh pr create --title",
        "gh pr create --title ; echo",
        "gh pr edit 860 --title '[advisory] x'",
        "gh pr edit t3917-y --title '[3918] x'",
        "gh pr view --json title",
        "git push",
        "echo gh pr create --title",
    ] {
        assert_eq!(steps(command), vec![], "{command}");
    }
}

#[test]
fn steps_skip_flags_and_their_values() {
    assert_eq!(
        steps("gh pr edit --add-label x --remove-milestone -t '[3918] y' -B main"),
        vec![Step::Edit {
            title: "[3918] y".to_owned()
        }]
    );
    assert_eq!(
        steps("gh pr create --draft -r someone --body-file b.md -t '[3918] y'"),
        vec![create("[3918] y", None)]
    );
}

#[test]
fn the_hook_refuses_an_advisory_without_its_issue() {
    let why = refusal(&answer_on(
        "gh pr create --title \"[advisory] serde_json\"",
        "advisory/x",
        None,
    ))
    .expect("refused");
    assert!(why.starts_with("pr-title: neither the title"), "{why}");
    assert!(why.contains("`[advisory #N] …`"), "{why}");
    assert_eq!(
        answer_on(
            "gh pr create --title \"[advisory #1] x\"",
            "advisory/x",
            None
        ),
        ""
    );
}

#[test]
fn the_hook_checks_the_head_branch_not_the_current_one() {
    let why = refusal(&answer_on(
        "gh pr create --title \"[3918] x\"",
        "t3917-y",
        None,
    ))
    .expect("refused");
    assert!(why.contains("names ticket 3917"), "{why}");
    assert_eq!(
        answer_on(
            "gh pr create --title \"[3918] x\" --head t3918-y",
            "t3917-y",
            None
        ),
        ""
    );
}

#[test]
fn the_hook_reads_an_edit_against_its_prs_head() {
    let command = "gh pr edit --title '[3918] x'";
    assert!(refusal(&answer_on(command, "claude/x-1", Some("t3917-y"))).is_some());
    assert_eq!(answer_on(command, "t3917-y", Some("t3918-y")), "");
    // No PR, or `gh` failed: silent.
    assert_eq!(answer_on(command, "t3917-y", None), "");
}

#[test]
fn the_hook_is_silent_on_what_it_cannot_read() {
    for command in [
        "gh pr create --title \"$T\"",
        "gh pr create --fill",
        "gh pr view",
        "gh pr view --json headRefName",
        "cargo test",
    ] {
        assert_eq!(
            answer_on(command, "t3917-y", Some("t3917-y")),
            "",
            "{command}"
        );
    }
    // A detached HEAD.
    assert_eq!(answer_on("gh pr create -t 'x'", "", None), "");
    // No input at all.
    assert_eq!(answer("", |_| Some("t3917-y".into()), |_| None), "");
}

#[test]
fn a_continued_line_is_one_command() {
    let command = "gh pr create \\\n  --title '[advisory] x'";
    assert_eq!(steps(command), vec![create("[advisory] x", None)]);
    assert!(refusal(&answer_on(command, "advisory/x", None)).is_some());
    assert_eq!(
        steps("gh pr create --title \"[3918] \\\nx\""),
        vec![create("[3918] x", None)]
    );
}

#[test]
fn a_heredocs_body_is_not_read_as_commands() {
    let command = "gh pr create --title '[advisory #1] x' --body-file - <<'EOF'\n\
                   gh pr create --title '[advisory] x'\n\
                   EOF\n\
                   echo done";
    assert_eq!(steps(command), vec![create("[advisory #1] x", None)]);
    assert_eq!(answer_on(command, "advisory/x", None), "");
    let dashed = "cat <<-END > b.md\n\tgh pr create -t 'x'\n\tEND\ngh pr create -t 'y'";
    assert_eq!(steps(dashed), vec![create("y", None)]);
    // A here-string's word is an argument, and opens no body.
    assert_eq!(
        steps("cat <<< x; gh pr create -t 'y'"),
        vec![create("y", None)]
    );
    // A heredoc with no end: nothing can be told from its body.
    for command in [
        "gh pr create -t 'x' --body-file - <<EOF\ngh pr create -t 'y'",
        "gh pr create -t 'x' --body-file - <<EOF",
        "gh pr create -t 'x' <<",
    ] {
        assert_eq!(steps(command), vec![], "{command}");
    }
}

/// The hook's answer to a bash `command` run in `D:/w`, where the branch of
/// a directory ending in `other` is `t3918-y` and of any other `t3917-y`.
fn answer_in_worktrees(command: &str) -> String {
    answer_in_worktrees_by("Bash", command)
}

/// [`answer_in_worktrees`], with Claude Code's tool `tool`.
fn answer_in_worktrees_by(tool: &str, command: &str) -> String {
    // As text: on Linux a PowerShell path's `\` is no separator.
    let branch_of = |dir: &Path| {
        Some(if dir.to_string_lossy().ends_with("other") {
            "t3918-y".to_owned()
        } else {
            "t3917-y".to_owned()
        })
    };
    let input = serde_json::json!({
        "cwd": "D:/w",
        "tool_name": tool,
        "tool_input": { "command": command },
    })
    .to_string();
    answer(&input, branch_of, branch_of)
}

#[test]
fn powershell_keeps_its_own_rules() {
    let ps = |command: &str| answer_in_worktrees_by("PowerShell", command);
    // Parentheses keep no directory of their own.
    assert_eq!(
        ps("gh pr edit --add-label r; (Set-Location ../other); gh pr edit -t '[3918] x'"),
        ""
    );
    assert!(refusal(&ps("(Set-Location ../other); gh pr edit -t '[3917] x'")).is_some());
    // A backslash is a path's.
    assert_eq!(ps("cd D:\\other; gh pr create -t '[3918] x'"), "");
    // Doubled quotes inside quotes.
    assert_eq!(
        steps_in("gh pr create -t 'it''s [3918]'", Shell::PowerShell),
        vec![create("it's [3918]", None)]
    );
    assert_eq!(
        steps_in("gh pr create -t \"say \"\"hi\"\"\"", Shell::PowerShell),
        vec![create("say \"hi\"", None)]
    );
    // A here-string's body can't be told from commands.
    let here = "$b = @'\ngh pr create -t '[advisory] x'\n'@\ngh pr create -t 'y' --body $b";
    assert_eq!(steps_in(here, Shell::PowerShell), vec![]);
    // Bash keeps the subshell's scope.
    assert!(
        refusal(&answer_in_worktrees(
            "gh pr edit --add-label r; (cd ../other); gh pr edit -t '[3918] x'"
        ))
        .is_some()
    );
}

#[test]
fn the_branch_is_read_where_the_command_moved() {
    for command in [
        "cd ../other && gh pr create --title '[3918] x'",
        "cd D:/other; gh pr edit --title '[3918] x'",
        "Set-Location -Path ../other; gh pr create -t '[3918] x'",
    ] {
        assert_eq!(answer_in_worktrees(command), "", "{command}");
    }
    assert!(
        refusal(&answer_in_worktrees(
            "cd ../w2 && gh pr create -t '[3918] x'"
        ))
        .is_some()
    );
    assert!(refusal(&answer_in_worktrees("gh pr create -t '[3918] x'")).is_some());
}

#[test]
fn a_move_the_hook_cannot_follow_leaves_only_the_head_checked() {
    for command in [
        "cd \"$W\" && gh pr create -t '[3918] x'",
        "cd && gh pr create -t '[3918] x'",
        "cd ~/w && gh pr create -t '[3918] x'",
        "git switch t3918-y && gh pr create -t '[3918] x'",
        "git checkout -b t3918-y; gh pr create -t '[3918] x'",
        "git branch -m t3918-y && gh pr edit -t '[3918] x'",
        "gh pr checkout 1 && gh pr edit -t '[3918] x'",
    ] {
        assert_eq!(answer_in_worktrees(command), "", "{command}");
    }
    // `--head` names the branch whatever moved.
    let why = refusal(&answer_in_worktrees(
        "git switch t3917-y && gh pr create -t '[3918] x' --head t3917-y",
    ));
    assert!(why.is_some());
}

#[test]
fn a_heredoc_delimiter_keeps_the_quotes_bash_keeps() {
    let command = "cat <<'E\"OF' > b.md\nEOF\ngh pr create -t 'x'\nE\"OF\ngh pr create -t 'y'";
    assert_eq!(steps(command), vec![create("y", None)]);
    let command = "cat <<\"E\\\"OF\" > b.md\nEOF\ngh pr create -t 'x'\nE\"OF\ngh pr create -t 'y'";
    assert_eq!(steps(command), vec![create("y", None)]);
    let command = "cat <<E\\OF > b.md\ngh pr create -t 'x'\nEOF\ngh pr create -t 'y'";
    assert_eq!(steps(command), vec![create("y", None)]);
}

#[test]
fn a_subshells_cd_ends_with_it() {
    // From `t3917-y`; `../other` is on `t3918-y`.
    for command in [
        "gh pr edit --add-label r; (cd ../other); gh pr edit -t '[3917] x'",
        "(cd ../other && gh pr create -t '[3918] x'); gh pr create -t '[3917] x'",
        "( (cd ../other) ); gh pr create -t '[3917] x'",
    ] {
        assert_eq!(answer_in_worktrees(command), "", "{command}");
    }
    assert!(
        refusal(&answer_in_worktrees(
            "(cd ../other); gh pr create -t '[3918] x'"
        ))
        .is_some()
    );
    // A branch moved in a subshell stays moved.
    assert_eq!(
        answer_in_worktrees("(git switch t3918-y); gh pr create -t '[3918] x'"),
        ""
    );
}

#[test]
fn a_cd_whose_reach_cannot_be_told_reads_no_branch() {
    for command in [
        "pushd ../other; popd; gh pr edit -t '[3917] x'",
        "Push-Location ../other; Pop-Location; gh pr edit -t '[3917] x'",
        "cd ../other | cat; gh pr create -t '[3917] x'",
        "cd ../other || exit 1; gh pr create -t '[3918] x'",
        "cd ../other & gh pr create -t '[3917] x'",
        ") gh pr create -t '[3917] x'",
    ] {
        assert_eq!(answer_in_worktrees(command), "", "{command}");
    }
    // `&&` runs the next where the `cd` left it.
    assert_eq!(
        answer_in_worktrees("cd ../other && gh pr create -t '[3918] x'"),
        ""
    );
}

#[test]
fn a_cd_in_a_block_that_may_not_run_reads_no_branch() {
    // From `t3917-y`; `../other` is on `t3918-y`. Whether the block runs
    // can't be told, so neither title is checked against a branch.
    for title in ["[3917] x", "[3918] x"] {
        for (tool, command) in [
            (
                "PowerShell",
                "gh pr edit --add-label r; if ($false) { (Set-Location ../other) }; gh pr edit -t 'T'",
            ),
            (
                "PowerShell",
                "if ($x) {Set-Location ../other}; gh pr edit -t 'T'",
            ),
            (
                "PowerShell",
                "foreach ($d in $ds) { Set-Location $d }; gh pr edit -t 'T'",
            ),
            ("Bash", "if false; then cd ../other; fi; gh pr edit -t 'T'"),
            ("Bash", "{ cd ../other; }; gh pr edit -t 'T'"),
            (
                "Bash",
                "while false; do cd ../other; done; gh pr edit -t 'T'",
            ),
            (
                "Bash",
                "if true; then :; fi; cd ../other; gh pr edit -t 'T'",
            ),
        ] {
            let command = command.replace('T', title);
            assert_eq!(answer_in_worktrees_by(tool, &command), "", "{command}");
        }
    }
    // A branch moved in a block is taken as moved.
    for command in [
        "if true; then git switch t3918-y; fi; gh pr create -t '[3917] x'",
        "if true; then gh pr checkout 1; fi; gh pr create -t '[3917] x'",
        "{ git checkout t3918-y; }; gh pr create -t '[3917] x'",
    ] {
        assert_eq!(answer_in_worktrees(command), "", "{command}");
    }
    // An unconditional parenthesized `Set-Location` is still followed.
    assert!(
        refusal(&answer_in_worktrees_by(
            "PowerShell",
            "(Set-Location ../other); gh pr edit -t '[3917] x'"
        ))
        .is_some()
    );
}

#[test]
fn only_a_commands_own_word_is_read_as_a_command() {
    // From `t3917-y`; a directory ending in `other` is on `t3918-y`.
    // An argument `for` opens no block: the `cd` is still followed.
    assert!(
        refusal(&answer_in_worktrees(
            "echo for; cd ../other; gh pr create -t '[3917] x'"
        ))
        .is_some()
    );
    assert!(
        refusal(&answer_in_worktrees(
            "echo '{'; cd ../other; gh pr create -t '[3917] x'"
        ))
        .is_some()
    );
    // A directory named `git`, or an argument `cd`, moves no branch.
    assert_eq!(
        answer_in_worktrees("cd git/other && gh pr create -t '[3918] x'"),
        ""
    );
    assert!(
        refusal(&answer_in_worktrees(
            "echo cd ../other; gh pr create -t '[3918] x'"
        ))
        .is_some()
    );
    assert!(
        refusal(&answer_in_worktrees(
            "echo git switch t3918-y; gh pr create -t '[3918] x'"
        ))
        .is_some()
    );
}

#[test]
fn a_powershell_typographic_quote_leaves_the_hook_silent() {
    for command in [
        "gh pr create -t \u{2018}[3918] x\u{2019}",
        "gh pr create -t \u{201C}[3918] x\u{201D}",
    ] {
        assert_eq!(steps_in(command, Shell::PowerShell), vec![], "{command}");
    }
}

#[test]
fn a_git_bash_drive_path_is_read_on_windows() {
    let path = native_path("/d/shuyi");
    if cfg!(windows) {
        assert_eq!(path, PathBuf::from("d:/shuyi"));
    } else {
        assert_eq!(path, PathBuf::from("/d/shuyi"));
    }
    assert_eq!(native_path("../w"), PathBuf::from("../w"));
    assert_eq!(native_path("/dev/x"), PathBuf::from("/dev/x"));
}

#[test]
fn check_matches_ci() {
    assert!(check("[3918] x", "t3918-y").is_ok());
    assert!(check("[3918] x", "claude/x-1a2b").is_ok());
    assert!(check("Ticket 3918: x", "t3918-y").is_ok());
    assert!(check("[3918] x", "t3917-y").is_err());
    assert!(check("A thing", "claude/x-1a2b").is_err());
}

#[test]
fn the_note_names_the_forms_only_for_a_branch_naming_no_ticket() {
    let text = note("claude/x-1a2b").expect("a note");
    assert!(text.contains("`claude/x-1a2b`"), "{text}");
    assert!(text.ends_with(tickets::title_forms()), "{text}");
    assert_eq!(note("t3918-y"), None);
    assert_eq!(note("sonar/batch"), None);
    assert_eq!(note("dependabot/cargo/x"), None);
    assert_eq!(note(""), None);
}

#[test]
fn options_take_one_form() {
    let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        Options::parse(&args(&["[3918] x", "--branch", "t3918-y"])),
        Some(Options {
            title: Some("[3918] x".into()),
            branch: Some("t3918-y".into()),
            ..Options::default()
        })
    );
    assert!(Options::parse(&args(&["--hook"])).is_some_and(|o| o.hook));
    assert!(Options::parse(&args(&["--note", "--branch", "b"])).is_some_and(|o| o.note));
    for bad in [
        &[][..],
        &["--hook", "x"],
        &["--hook", "--branch", "b"],
        &["--note", "x"],
        &["x", "y"],
        &["x", "--branch"],
        &["x", "--bogus"],
    ] {
        assert_eq!(Options::parse(&args(bad)), None, "{bad:?}");
    }
}

#[test]
fn steps_read_the_body_and_its_file() {
    let text = |t: &str| (Body::Text(t.to_owned()), Against::Head);
    let file = |f: &str| (Body::File(f.to_owned()), Against::Head);
    let edited = |f: &str| (Body::File(f.to_owned()), Against::PullRequest);
    assert_eq!(
        bodies("gh pr create -t 'x' --body 'a b'"),
        vec![text("a b")]
    );
    assert_eq!(bodies("gh pr create -t 'x' -b 'a'"), vec![text("a")]);
    assert_eq!(bodies("gh pr create -t 'x' --body='a'"), vec![text("a")]);
    assert_eq!(
        bodies("gh pr create --body-file b.md -t 'x'"),
        vec![file("b.md")]
    );
    // An edit is read against the PR's head on GitHub.
    assert_eq!(bodies("gh pr edit -F b.md"), vec![edited("b.md")]);
    assert_eq!(bodies("gh pr edit --body-file=b.md"), vec![edited("b.md")]);
    // The head a body is read against.
    assert_eq!(
        bodies("gh pr create -H me:t3948-x -F b.md"),
        vec![(
            Body::File("b.md".to_owned()),
            Against::Branch("t3948-x".to_owned())
        )]
    );
    // A body edited without a title is still a step; its title isn't.
    assert_eq!(steps("gh pr edit -F b.md"), vec![]);
    // What it can't read: the title is still read.
    for command in [
        "gh pr create -t 'x' --body \"$(cat b.md)\"",
        "gh pr create -t 'x' --body-file - <<'EOF'\nbody\nEOF",
        "gh pr create -t 'x' --body \"$B\"",
    ] {
        assert_eq!(bodies(command), vec![], "{command}");
        assert_eq!(steps(command), vec![create("x", None)], "{command}");
    }
    // Another repository's PR: its facts aren't here.
    for command in [
        "gh pr edit --repo o/other --body 'x'",
        "gh pr edit -R o/other -F b.md",
        "gh pr create --repo=o/other -t 'x' -b 'y'",
    ] {
        assert_eq!(bodies(command), vec![], "{command}");
    }
    // A file an earlier command may write isn't read before it runs.
    for command in [
        "printf '%s\\n' 'ok' > b.md; gh pr create -t 'x' -F b.md",
        "cp draft.md b.md && gh pr edit -F b.md",
    ] {
        assert_eq!(bodies(command), vec![], "{command}");
    }
    assert_eq!(
        bodies("cd D:/w && gh pr edit -F b.md"),
        vec![edited("b.md")]
    );
    // Another PR's edit, or `--fill`: silent.
    for command in ["gh pr edit 860 -F b.md", "gh pr create --fill -F b.md"] {
        assert_eq!(bodies(command), vec![], "{command}");
    }
}

/// The hook refuses a body its check fails, before the title, and passes
/// one it doesn't; a body-only edit is checked too.
#[test]
fn the_hook_refuses_a_body_the_check_fails() {
    let input = |command: &str| {
        serde_json::json!({
            "cwd": "D:/w",
            "tool_name": "Bash",
            "tool_input": { "command": command },
        })
        .to_string()
    };
    let fails_on_at = |_: &Path, _: &Against, body: &Body| match body {
        Body::Text(text) if text.contains('@') => Err("line 1: a mention".to_owned()),
        _ => Ok(()),
    };
    let current = |_: &Path| Some("t3948-x".to_owned());
    let why = refusal(&answer_with(
        &input("gh pr create -t '[3948] x' --body 'hi @x'"),
        current,
        |_| None,
        fails_on_at,
    ))
    .expect("refused");
    assert_eq!(why, "pr-body: line 1: a mention");
    for command in [
        "gh pr create -t '[3948] x' --body 'hi'",
        "gh pr edit --body 'hi'",
    ] {
        assert_eq!(
            answer_with(&input(command), current, |_| None, fails_on_at),
            ""
        );
    }
    assert!(
        refusal(&answer_with(
            &input("gh pr edit --body '@x'"),
            current,
            |_| None,
            fails_on_at
        ))
        .is_some()
    );
}

/// The hook's answer on a real `gh pr create --body-file`: a repository
/// whose branch completes nothing, and a body file with a bare mention.
#[test]
fn the_hook_checks_a_body_file_in_its_repository() {
    let dir = std::env::temp_dir().join(format!("pr-title-body-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("a.txt"), "a\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "t3948-x"]);
    std::fs::write(dir.join("bad.md"), "Thanks @someone.\n").unwrap();
    std::fs::write(dir.join("good.md"), "Thanks `@someone`.\n").unwrap();
    let input = |file: &str| {
        serde_json::json!({
            "cwd": dir.to_string_lossy(),
            "tool_name": "Bash",
            "tool_input": { "command": format!("gh pr create -t '[3948] x' --body-file {file}") },
        })
        .to_string()
    };
    let current = |_: &Path| Some("t3948-x".to_owned());
    let bad = answer_with(&input("bad.md"), current, |_| None, check_body);
    let good = answer_with(&input("good.md"), current, |_| None, check_body);
    let _ = std::fs::remove_dir_all(&dir);
    let why = refusal(&bad).expect("refused");
    assert!(why.starts_with("pr-body: line 1"), "{why}");
    assert!(why.contains("`@someone`"), "{why}");
    assert_eq!(good, "");
}
