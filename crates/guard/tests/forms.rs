//! The forms each rule reads past (ticket 3741): wrappers, nested shells,
//! the options that take a value, and where a command runs. Each case
//! holds one reading the rules must get right, refused or allowed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use shuyi_guard::{Call, Shell, World, judge};

struct Fake {
    vars: BTreeMap<&'static str, String>,
}

impl World for Fake {
    fn var(&self, name: &str) -> Option<String> {
        self.vars.get(name).cloned()
    }

    fn branch(&self, _dir: &Path) -> Result<String, String> {
        Ok("t3741-guards".into())
    }

    fn open_pr(
        &self,
        _dir: &Path,
        _repo: Option<&str>,
        _branch: &str,
    ) -> Result<Option<u64>, String> {
        Ok(None)
    }

    fn alias(&self, _dir: &Path, _name: &str) -> Option<String> {
        None
    }
}

fn temp() -> String {
    std::env::temp_dir().to_string_lossy().replace('\\', "/")
}

fn world() -> Fake {
    Fake {
        vars: BTreeMap::from([("TEMP", temp()), ("HOME", temp())]),
    }
}

fn repo() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"D:\work\engine")
    } else {
        PathBuf::from("/work/engine")
    }
}

fn verdict(shell: Shell, command: &str) -> Result<(), String> {
    let call = Call {
        shell,
        command: command.to_owned(),
        cwd: Some(repo()),
        cursor: false,
    };
    judge(&call, &world(), &repo())
}

#[track_caller]
fn refused(shell: Shell, command: &str) {
    assert!(verdict(shell, command).is_err(), "`{command}` passed");
}

#[track_caller]
fn passes(shell: Shell, command: &str) {
    if let Err(message) = verdict(shell, command) {
        panic!("`{command}` was refused: {message}");
    }
}

#[test]
fn wrappers_and_nested_shells() {
    refused(Shell::Bash, "cmd /c \"git push -f\"");
    refused(Shell::Bash, "timeout 1.5 git push -f");
    refused(Shell::Bash, "xargs -0 git push");
    refused(Shell::PowerShell, "pwsh -Command git push -f");
    // Each nested script is read, and the depth comes back down after it.
    passes(Shell::Bash, &["bash -c 'true'"; 12].join("; "));
}

#[test]
fn start_process_and_set_item() {
    refused(
        Shell::PowerShell,
        "Start-Process -WindowStyle Hidden git -ArgumentList 'push -f'",
    );
    refused(
        Shell::PowerShell,
        "Start-Process -ArgumentList 'push -f' -Wait git",
    );
    passes(
        Shell::PowerShell,
        "Start-Process git -ArgumentList 'status' -Wait",
    );
    let child = format!(
        "Start-Process git -WorkingDirectory '{}' -ArgumentList 'reset --hard'",
        temp()
    );
    passes(Shell::PowerShell, &child);
    refused(
        Shell::PowerShell,
        "Start-Process git -ArgumentList 'reset --hard'",
    );
    refused(
        Shell::PowerShell,
        "Set-Item -Path env:GIT_CONFIG_PARAMETERS -Value \"'core.hooksPath'=x\"",
    );
    refused(
        Shell::PowerShell,
        "Set-Item -Force env:GIT_CONFIG_PARAMETERS \"'core.hooksPath'=x\"",
    );
    passes(
        Shell::PowerShell,
        "Set-Item -Path env:GIT_CONFIG_PARAMETERS -Value x",
    );
    // `-Value` first: the path is still the word that is no option.
    refused(
        Shell::PowerShell,
        "Set-Item -Value \"'core.hooksPath'=x\" -Path env:GIT_CONFIG_PARAMETERS",
    );
    passes(
        Shell::PowerShell,
        "Set-Item -Path HKCU:/x -Value \"'core.hooksPath'=x\"",
    );
}

#[test]
fn where_a_command_runs() {
    passes(Shell::Bash, "cd ~/x && git reset --hard");
    passes(Shell::Bash, "cd ~ && git clean -f");
    refused(Shell::Bash, "cd ~other && git reset --hard");
    passes(Shell::Bash, "cd '\\tmp\\x' && git reset --hard");
    passes(Shell::Bash, "cd \"${TEMP}\" && git reset --hard");
}

#[test]
fn git_options_that_take_a_value() {
    // A global option's value is no subcommand.
    passes(Shell::Bash, "git --work-tree stash pop");
    refused(Shell::Bash, "git --git-dir x stash pop");
    refused(Shell::Bash, "git --config-env core.hooksPath=X commit -m x");
    passes(Shell::Bash, "git --config-env user.name=X commit -m x");
    // `--no-verify` is read only where it skips a hook.
    passes(Shell::Bash, "git log --no-verify");
    refused(Shell::Bash, "git config --global --file x core.hooksPath y");
    refused(Shell::Bash, "git config --edit");
    refused(Shell::Bash, "git config --add core.hooksPath");
    passes(Shell::Bash, "git config --type bool --get core.hooksPath");
}

#[test]
fn push_and_commit_options() {
    // After `--`, every word is a refspec.
    passes(Shell::Bash, "git push origin -- --force");
    // An option's value is no refspec.
    passes(Shell::Bash, "git push --push-option ci.skip +main");
    passes(Shell::Bash, "git push -o -f origin");
    refused(Shell::Bash, "git push -o ci.skip -f");
    refused(Shell::Bash, "git push -uf -o ci.skip");
    // A word that starts with text can't be an option.
    passes(Shell::Bash, "git commit -m x \"a$file\"");
    // `-S` takes the rest of its word, a key, as `-m` takes the next.
    passes(Shell::Bash, "git commit -Skeyn -m x");
    passes(Shell::Bash, "git commit -m -n");
    refused(Shell::Bash, "git commit -an -m x");
    refused(Shell::Bash, "git commit --message x -n");
}

/// What a command reads as a script, an environment variable or a
/// location, and what it doesn't.
#[test]
fn scripts_environments_and_locations() {
    refused(Shell::Bash, "env A=1 git push -f");
    passes(Shell::Bash, "echo GIT_CONFIG_COUNT 1");
    passes(
        Shell::PowerShell,
        "pwsh -ExecutionPolicy Bypass -Command \"git status\"",
    );
    passes(Shell::PowerShell, "pwsh -Cwd 'git stash pop'");
    passes(Shell::Bash, "bash script.sh 'git push -f'");
    // After `popd` the folder isn't known.
    refused(
        Shell::Bash,
        &format!("cd '{}' && popd && git reset --hard", temp()),
    );
    // `-C` moves the command, and only it.
    passes(Shell::Bash, &format!("git -C '{}' reset --hard", temp()));
    refused(Shell::Bash, "git --no-pager push -f");
}

#[test]
fn start_process_and_set_item_values() {
    let scratch = Call {
        shell: Shell::PowerShell,
        command: "Start-Process git -WorkingDirectory /work/engine -ArgumentList 'reset --hard'"
            .to_owned(),
        cwd: Some(PathBuf::from(temp())),
        cursor: false,
    };
    assert!(judge(&scratch, &world(), &repo()).is_err());
    refused(Shell::PowerShell, "Start-Process git 'push -f'");
    refused(
        Shell::PowerShell,
        "Set-Item env:GIT_CONFIG_PARAMETERS \"'core.hooksPath'=x\" extra",
    );
    // The second word that is no option is the value.
    passes(Shell::PowerShell, "Set-Item env:GIT_CONFIG_PARAMETERS x");
}

#[test]
fn git_config_reads_and_writes() {
    passes(Shell::Bash, "git config alias. 'push -f'");
    passes(Shell::Bash, "git config user.name 'push -f'");
    passes(Shell::Bash, "git config --remove-section user");
    passes(Shell::Bash, "git config --get core.hooksPath x");
}

#[test]
fn each_subcommands_own_options() {
    passes(Shell::Bash, "git rebase --onto --no-verify main");
    passes(Shell::Bash, "git pull --depth --no-verify");
    passes(Shell::Bash, "git cherry-pick -m --no-verify x");
    passes(Shell::Bash, "git merge -- --no-verify");
    passes(Shell::Bash, "git clean -f --dry-run");
    passes(Shell::Bash, "git clean -f -n");
    refused(Shell::Bash, "git push origin --push-option=x +main");
    passes(Shell::Bash, "git push -nf");
    refused(Shell::Bash, "git commit -m x -$flags");
    refused(Shell::Bash, "git commit --amend --no-verify");
    passes(Shell::Bash, "git commit --message --no-verify");
}

/// Git Bash's `/t` is a drive on Windows only: elsewhere it is the root's
/// folder `t`, no scratch.
#[test]
fn a_drive_is_windows_only() {
    let call = Call {
        shell: Shell::Bash,
        command: "cd /t && git reset --hard".to_owned(),
        cwd: Some(PathBuf::from(temp())),
        cursor: false,
    };
    assert!(judge(&call, &world(), &repo()).is_err());
}

/// The other side: with the temporary folder at drive `t:`, Git Bash's
/// `/t` is that folder on Windows, and the root's folder `t` elsewhere.
#[test]
fn a_drive_is_a_drive_on_windows() {
    let world = Fake {
        vars: BTreeMap::from([("TEMP", "t:/".to_owned())]),
    };
    let call = Call {
        shell: Shell::Bash,
        command: "cd /t && git reset --hard".to_owned(),
        cwd: Some(repo()),
        cursor: false,
    };
    assert_eq!(judge(&call, &world, &repo()).is_ok(), cfg!(windows));
}
