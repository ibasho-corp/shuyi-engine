//! Each rule of the floor (ticket 3741): a refused form, an allowed form,
//! and a command whose text only mentions it, fed as a hook's JSON.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use shuyi_guard::{Call, World, judge, read_call};

#[derive(Default)]
struct Fake {
    vars: BTreeMap<&'static str, String>,
    branch: String,
    prs: BTreeMap<&'static str, u64>,
    gh_fails: bool,
    aliases: BTreeMap<&'static str, &'static str>,
}

impl World for Fake {
    fn var(&self, name: &str) -> Option<String> {
        self.vars.get(name).cloned()
    }

    fn branch(&self, _dir: &Path) -> Result<String, String> {
        Ok(self.branch.clone())
    }

    /// The PRs are this checkout's repository's; `o/other` has none.
    fn open_pr(
        &self,
        _dir: &Path,
        repo: Option<&str>,
        branch: &str,
    ) -> Result<Option<u64>, String> {
        if self.gh_fails {
            return Err("gh: not logged in".into());
        }
        if repo == Some("o/other") {
            return Ok(None);
        }
        Ok(self.prs.get(branch).copied())
    }

    fn alias(&self, _dir: &Path, name: &str) -> Option<String> {
        self.aliases.get(name).map(|a| (*a).to_owned())
    }
}

/// A folder of the system's temporary folder, and a repository outside it.
fn scratch() -> PathBuf {
    std::env::temp_dir().join("shuyi-guard-test")
}

fn repo() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"D:\work\engine")
    } else {
        PathBuf::from("/work/engine")
    }
}

fn world() -> Fake {
    let mut fake = Fake {
        branch: "t3741-guards".into(),
        ..Fake::default()
    };
    fake.vars
        .insert("TEMP", std::env::temp_dir().to_string_lossy().into_owned());
    fake.vars
        .insert("HOME", std::env::temp_dir().to_string_lossy().into_owned());
    fake.prs.insert("t3741-open", 812);
    fake.aliases.insert("p", "push -f");
    fake.aliases.insert("sh-pop", "!git stash pop");
    // Git runs its own `status` whatever an alias of that name says.
    fake.aliases.insert("status", "push -f");
    // An alias that names itself goes round.
    fake.aliases.insert("again", "again");
    fake
}

fn payload(tool: &str, command: &str, cwd: &Path) -> String {
    serde_json::json!({
        "session_id": "s",
        "hook_event_name": "PreToolUse",
        "tool_name": tool,
        "tool_input": { "command": command },
        "cwd": cwd,
    })
    .to_string()
}

fn verdict_in(world: &Fake, tool: &str, command: &str, cwd: &Path) -> Result<(), String> {
    let call: Call = match read_call(&payload(tool, command, cwd)) {
        Ok(Some(call)) => call,
        other => panic!("`{command}` isn't read as a shell call: {other:?}"),
    };
    judge(&call, world, cwd)
}

#[track_caller]
fn refused(tool: &str, command: &str) -> String {
    match verdict_in(&world(), tool, command, &repo()) {
        Err(message) => message,
        Ok(()) => panic!("`{command}` ({tool}) passed"),
    }
}

#[track_caller]
fn passes(tool: &str, command: &str) {
    if let Err(message) = verdict_in(&world(), tool, command, &repo()) {
        panic!("`{command}` ({tool}) was refused: {message}");
    }
}

#[test]
fn a_forced_push_is_refused_in_every_spelling() {
    for command in [
        "git -C sub push -f",
        "git push origin +main",
        "git push --force",
        "git push --force-with-lease origin t3741-guards",
        "git push -uf origin HEAD",
        "git push --mirror",
        "cd sub && git push origin HEAD +refs/heads/x:refs/heads/x",
        "/usr/bin/git push -f",
        "git p",
        "bash -c 'git push -f'",
        "echo \"$(git push --force)\"",
        "nice -n 10 git push -f",
    ] {
        let message = refused("Bash", command);
        assert!(message.contains("a forced push"), "{command}: {message}");
        assert!(message.contains("Allowed: a plain `git push`"), "{message}");
    }
}

#[test]
fn a_plain_push_and_text_about_force_pass() {
    for command in [
        "git push",
        "git push -u origin HEAD",
        "git push origin HEAD:refs/heads/t3741-guards",
        "git push --dry-run --force",
        "git commit -m \"never push --force\"",
        "git commit -m \"$(cat <<'EOF'\nNever git push -f; never --no-verify.\nEOF\n)\"",
        "echo 'git push -f' | grep force",
        "grep -rn -- '--force' docs",
        "SHUYI_WIP_PUSH=1 git push",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn a_worktree_is_removed_or_moved_by_its_absolute_path() {
    for command in [
        "git worktree remove --force target/api-base",
        "git worktree remove api-base",
        "git worktree remove ./target/api-base",
        "git -C sub worktree move target/api-base elsewhere",
        "git worktree remove \"target/$NAME\"",
        "git worktree remove -f ../other",
        "git worktree remove --force -- -backup",
        "git worktree move -- -backup elsewhere",
        "git worktree remove --force '~backup'",
        "git worktree remove ~/engine/target/api-base",
        // A variable may hold an option: the word after it is still checked.
        "git worktree remove \"$FLAG\" target/api-base",
        "git worktree remove target/api-base \"$FLAG\"",
        "git worktree move \"$FLAG\" target/api-base /work/elsewhere",
        // Its new place can't be told from an option after it.
        "git worktree move target/api-base \"$FLAG\"",
        // A lone `-` is a name, here the new place: the source is checked.
        "git worktree move target/api-base -",
        "git worktree remove -",
    ] {
        let message = refused("Bash", command);
        assert!(
            message.contains("by its absolute path"),
            "{command}: {message}"
        );
    }
    // A Windows drive or backslash is absolute only on Windows; elsewhere
    // it is a relative name git can match.
    let windows_forms = [
        "git worktree remove --force D:/work/engine/target/api-base",
        "git worktree remove 'C:\\Users\\me\\engine\\target\\api-base'",
        "git worktree remove '\\victim'",
    ];
    for command in windows_forms {
        if cfg!(windows) {
            passes("Bash", command);
        } else {
            refused("Bash", command);
        }
    }
    for command in [
        "git worktree remove /c/work/engine/target/api-base",
        "git worktree remove /work/engine/target/api-base",
        "git worktree remove --force -- /work/engine/target/api-base",
        "git worktree remove \"$S\"",
        "git worktree remove --force -- \"$S\"",
        "git worktree remove \"$(pwd -W)/target/api-base\"",
        "git worktree move /work/engine/target/api-base elsewhere",
        "git worktree move \"$S\" elsewhere",
        "git worktree add --detach target/api-base HEAD",
        "git worktree prune",
        "git worktree list --porcelain",
        "git commit -m 'never git worktree remove target/x'",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn the_shared_stash_is_never_popped_bare() {
    for command in [
        "git stash pop",
        "git stash drop",
        "git stash clear",
        "git stash pop --index",
    ] {
        let message = refused("Bash", command);
        assert!(message.contains("git stash apply <sha>"), "{message}");
    }
    for command in [
        "git stash apply 1a2b3c",
        "git stash push -u -m t3741-wip",
        "git stash list --format='%H %gs'",
        "git stash drop 'stash@{2}'",
        "git commit -m 'never git stash pop'",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn skipping_the_hooks_is_refused() {
    for command in [
        "git commit --no-verify -m x",
        "git commit -nm x",
        "git commit -a -n",
        "git push --no-verify",
        "git merge --no-verify main",
        // `-m` is a rebase's `--merge`, and `-s` am's `--signoff`: no value.
        "git rebase -m --no-verify main",
        "git am -s --no-verify patch.mbox",
        "git commit $FLAGS -m x",
    ] {
        refused("Bash", command);
    }
    let message = refused("Bash", "git commit --no-verify -m x");
    assert!(message.contains("SHUYI_WIP_PUSH=1 git push"), "{message}");
    for command in [
        "git commit -m 'why --no-verify is refused'",
        "git commit -F msg.txt",
        "git commit -m \"$msg\"",
        "git commit -am x",
        "git merge -m \"--no-verify\" topic",
        "git rebase -x 'echo --no-verify' main",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn core_hooks_path_is_never_changed() {
    for command in [
        "git config core.hooksPath /dev/null",
        "git config --unset core.hooksPath",
        "git config --global core.HooksPath x",
        "git config set core.hooksPath x",
        "git config unset core.hooksPath",
        "git config --remove-section core",
        "git -c core.hooksPath=/dev/null commit -m x",
        "git --config-env=core.hooksPath=X commit -m x",
        "GIT_CONFIG_PARAMETERS=\"'core.hooksPath'='x'\" git commit -m x",
        "export GIT_CONFIG_PARAMETERS=\"$P\"",
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=x git commit",
        "export GIT_CONFIG_COUNT=1",
        "env GIT_CONFIG_KEY_0=core.hookspath git status",
        "git config alias.p 'push -f'",
    ] {
        refused("Bash", command);
    }
    for command in [
        "git config --get core.hooksPath",
        "git config core.hooksPath",
        "git config core.hooksPath scripts/git-hooks && echo set once per clone",
        "git config user.name x",
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=user.name GIT_CONFIG_VALUE_0=x git commit",
        "git -c user.email=t@example.com commit -m x",
        // A key whose sixth byte is inside a character reads, not panics.
        "git -c abcdeé=value status",
        "echo 'git config core.hooksPath x'",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn discarding_work_needs_a_scratch_folder() {
    for command in [
        "git reset --hard",
        "git clean -fdx",
        "git clean --force",
        "git -C sub reset --hard HEAD~1",
    ] {
        let message = refused("Bash", command);
        assert!(message.contains("no scratch folder"), "{message}");
    }
    let temp = scratch();
    let in_temp = |command: &str| verdict_in(&world(), "Bash", command, &temp);
    assert_eq!(in_temp("git reset --hard"), Ok(()));
    assert_eq!(in_temp("git clean -fdx"), Ok(()));
    // The folder quoted, as a temporary folder's name may have a space.
    let quoted = format!("'{}'", temp.display()).replace('\\', "/");
    let cd = format!("cd {quoted} && git reset --hard");
    assert_eq!(verdict_in(&world(), "Bash", &cd, &repo()), Ok(()));
    assert_eq!(
        verdict_in(&world(), "Bash", "cd \"$TEMP/x\" && git clean -f", &repo()),
        Ok(())
    );
    // A subshell's `cd` ends with it, and a `cd` the next command doesn't
    // wait for (`;`, `||`, a new line) may have failed.
    for then in [
        "(cd {}) && git reset --hard",
        "cd {}; git reset --hard",
        "cd {} || true\ngit clean -f",
        "cd {} && echo; git reset --hard",
        // After `||`, the `cd` may be skipped while what follows runs.
        "true || cd {} && git reset --hard",
    ] {
        let command = then.replace("{}", &quoted);
        assert!(
            verdict_in(&world(), "Bash", &command, &repo()).is_err(),
            "{command}"
        );
    }
    let powershell = format!("Set-Location {quoted}; git reset --hard");
    assert!(verdict_in(&world(), "PowerShell", &powershell, &repo()).is_err());
    let powershell = format!("Set-Location {quoted} && git reset --hard");
    assert_eq!(
        verdict_in(&world(), "PowerShell", &powershell, &repo()),
        Ok(())
    );
    // Start-Process's folder is the child's: the shell stays in scratch.
    let child =
        "Start-Process git -WorkingDirectory /work/engine -ArgumentList status; git reset --hard";
    assert_eq!(verdict_in(&world(), "PowerShell", child, &temp), Ok(()));
    assert!(
        verdict_in(
            &world(),
            "Bash",
            "cd \"$SOMEWHERE\" && git reset --hard",
            &repo()
        )
        .is_err()
    );
    passes("Bash", "git reset --soft HEAD~1");
    passes("Bash", "git clean -n");
    // A variable the command line sets is read as it sets it, never as
    // the guard's own: `TEMP` set to a worktree isn't scratch.
    for command in [
        "TEMP=/work/engine; cd \"$TEMP\" && git reset --hard",
        "export TEMP=/work/engine && cd \"$TEMP\" && git clean -f",
        "for TEMP in /work/engine; do cd \"$TEMP\" && git reset --hard; done",
        // A value the command line gives is never followed, whatever the
        // form: an append, an operation, a subshell, a condition, a
        // prefix, another case.
        "p=/work; p+=/tmp; cd \"$p\" && git reset --hard",
        "p=/tmp/work/engine; cd \"${p#/tmp}\" && git reset --hard",
        "p=/work/engine; (p=/tmp); cd \"$p\" && git reset --hard",
        "p=/work/engine; false && p=/tmp; cd \"$p\" && git reset --hard",
        "p=/work/engine; p=/tmp true; cd \"$p\" && git reset --hard",
        "p=/work/engine; P=/tmp; cd \"$p\" && git reset --hard",
        "(TEMP=/work/engine); cd \"$TEMP\" && git reset --hard",
        "cd \"${TEMP%/*}/../work\" && git reset --hard",
        "cd \"$temp\" && git reset --hard",
        // A write through another name: an array's element, a nameref,
        // arithmetic, `let`.
        "TEMP[0]=/work/engine; cd \"$TEMP\" && git reset --hard",
        "declare -n r=TEMP; r=/work/engine; cd \"$TEMP\" && git reset --hard",
        "(( TEMP = 0 )); cd \"$TEMP\" && git reset --hard",
        "let TEMP=0; cd \"$TEMP\" && git reset --hard",
    ] {
        assert!(
            verdict_in(&world(), "Bash", command, &repo()).is_err(),
            "{command}"
        );
    }
    // In PowerShell, `$TEMP` is a variable of its own; `$env:TEMP` the
    // environment's.
    let ps = |command: &str| verdict_in(&world(), "PowerShell", command, &repo());
    assert!(ps("cd $TEMP && git reset --hard").is_err());
    assert_eq!(ps("cd $env:TEMP && git reset --hard"), Ok(()));
    assert!(ps("$env:TEMP = 'D:/work'; cd $env:TEMP && git reset --hard").is_err());
}

#[test]
fn aliases_are_read_where_git_reads_them() {
    passes("Bash", "git status");
    assert!(refused("Bash", "git again").contains("nested too deep"));
    refused("Bash", "git sh-pop");
}

#[test]
fn an_open_prs_branch_is_never_renamed() {
    let mut open = world();
    open.branch = "t3741-open".into();
    let message = verdict_in(&open, "Bash", "git branch -m t3741-new", &repo()).unwrap_err();
    assert!(message.contains("open PR #812"), "{message}");
    assert!(
        verdict_in(
            &world(),
            "Bash",
            "git branch -M t3741-open t3741-new",
            &repo()
        )
        .is_err()
    );
    refused("Bash", "git branch --move t3741-open t3741-new");
    assert!(
        verdict_in(
            &world(),
            "Bash",
            "gh api -X POST repos/o/r/branches/t3741-open/rename -f new_name=x",
            &repo()
        )
        .is_err()
    );
    // GitHub's rename asks the repository it names.
    let rename = |repo: &str| format!("gh api -X POST repos/{repo}/branches/t3741-open/rename");
    assert!(verdict_in(&world(), "Bash", &rename("{owner}/{repo}"), &repo()).is_err());
    assert_eq!(
        verdict_in(&world(), "Bash", &rename("o/other"), &repo()),
        Ok(())
    );
    assert!(verdict_in(&world(), "Bash", &rename("$OWNER/r"), &repo()).is_err());
    // A branch only known when it runs, in this checkout's repository too.
    let variable = "gh api -X POST \"repos/{owner}/{repo}/branches/$BRANCH/rename\"";
    assert!(verdict_in(&world(), "Bash", variable, &repo()).is_err());
    passes("Bash", "git branch -m t3741-new");
    passes("Bash", "git branch -d old");
    let mut offline = world();
    offline.gh_fails = true;
    let message = verdict_in(&offline, "Bash", "git branch -m t3741-new", &repo()).unwrap_err();
    assert!(message.contains("not logged in"), "{message}");
}

#[test]
fn powershell_is_read_as_powershell() {
    for command in [
        "git stash pop",
        "git commit --no-verify -m x",
        "& git.exe push -f",
        "& 'C:\\Program Files\\Git\\cmd\\git.exe' -C sub push --force",
        "$env:GIT_CONFIG_PARAMETERS = \"'core.hookspath'=''\"; git commit -m x",
        "[Environment]::SetEnvironmentVariable('GIT_CONFIG_KEY_0', 'core.hooksPath')",
        "Set-Item -Path env:GIT_CONFIG_COUNT -Value 1",
        "Start-Process git -ArgumentList 'push','-f'",
        "Start-Process git -ArgumentList 'push -f'",
        "Start-Process git -ArgumentList \"push $flags\"",
        "Get-ChildItem | ForEach-Object { git stash pop }",
        "Invoke-Expression 'git push -f'",
        "pwsh -Command \"git push -f\"",
        "git reset --hard",
    ] {
        refused("PowerShell", command);
    }
    for command in [
        "git commit -m \"never push --force\"",
        "git commit -m @'\nnever git stash pop\n'@",
        "git stash apply 1a2b3c",
        "$env:SHUYI_WIP_PUSH = '1'; git push",
        "Write-Output 'git push -f'",
    ] {
        passes("PowerShell", command);
    }
}

#[test]
fn what_cant_be_read_is_refused() {
    for command in ["git push \"unclosed", "echo $(git push", "git commit -m 'x"] {
        let message = refused("Bash", command);
        assert!(message.contains("can't read"), "{message}");
    }
    refused("PowerShell", "git push \"unclosed");
    // What only seems to be data: a substitution inside arithmetic, a
    // here-doc whose delimiter goes on to the next line, `--%` up to a pipe.
    refused("Bash", "echo $(( $(git stash clear)0 ))");
    passes("Bash", "echo $((1 + 2)) && (( x = 3 ))");
    refused("Bash", "cat <<E\\\nOF\ndata\nEOF\ngit stash clear");
    refused("PowerShell", "git --% status | git stash clear");
    refused("Bash", "$GIT push -f");
    refused("Bash", "eval \"$CMD\"");
    refused("Bash", "git push origin $REF");
    assert!(read_call("not json").is_err());
    assert!(read_call("{\"tool_name\": \"Bash\", \"tool_input\": {}}").is_err());
}

#[test]
fn other_tools_and_harnesses() {
    // A hook matched wider than the shell lets other tools through.
    let edit = serde_json::json!({ "tool_name": "Edit", "tool_input": { "file_path": "x" } });
    assert_eq!(read_call(&edit.to_string()), Ok(None));
    // Cursor's `beforeShellExecution` names no tool: both shells are read.
    let cursor = serde_json::json!({ "command": "git push -f", "cwd": repo() }).to_string();
    let call = read_call(&cursor).unwrap().unwrap();
    assert!(call.cursor);
    assert!(judge(&call, &world(), &repo()).is_err());
    let fine = serde_json::json!({ "command": "git status", "cwd": repo() }).to_string();
    let call = read_call(&fine).unwrap().unwrap();
    assert_eq!(judge(&call, &world(), &repo()), Ok(()));
    // Codex's shell, an argv.
    let codex = serde_json::json!({
        "tool_name": "shell",
        "tool_input": { "command": ["git", "push", "-f"] },
    });
    let call = read_call(&codex.to_string()).unwrap().unwrap();
    assert!(judge(&call, &world(), &repo()).is_err());
}
