//! The contract's version against the base's (ticket 2052, ADR-0150): a
//! PR that changes the contract's schemas (`crates/cli/schemas/`) in a way
//! that breaks a client raises `contract::VERSION`
//! (`crates/cli/src/contract.rs`) by exactly one over the base's, and a PR
//! whose schemas break nothing leaves it as it is. A raise adds one line to
//! `versions.json`, and any other change adds none (ADR-0320), so two PRs
//! that break nothing share no line, and two that each raise it meet there.
//! Two PRs that each
//! raised it from 37 to 38 both passed on their own; on the merge ref, the
//! second's is the base's again, and its breaks then ask for 39.
//! `cargo xtask api` runs it against its base, and records the breaks as
//! findings of `shuyi-cli`, which need a `Breaking:` line;
//! `cargo xtask contract` runs it alone.

pub mod compat;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::api::Runner;

/// The file that holds the contract's version.
pub const FILE: &str = "crates/cli/src/contract.rs";

/// The folder of the contract's schemas.
pub const SCHEMAS: &str = "crates/cli/schemas";

/// The file of `SCHEMAS` that is no schema: a line for each raise of the
/// version.
const VERSIONS: &str = "versions.json";

/// What the check found: the breaks from the base's schemas to the
/// head's, and the error that fails it, if any.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Checked {
    pub breaks: Vec<String>,
    pub error: Option<String>,
}

/// Checks the working tree's version and schemas against `base`'s. A side
/// whose file or line is missing is not compared: the schemas' own test
/// covers that.
pub fn check(root: &Path, base: &str, runner: &dyn Runner) -> Checked {
    let head = fs::read_to_string(root.join(FILE))
        .ok()
        .and_then(|text| version_in(&text));
    let base_version = show(root, base, FILE, runner)
        .as_deref()
        .and_then(version_in);
    let dir = root.join(SCHEMAS);
    let new = dir.is_dir().then(|| schemas_in(&dir));
    let breaks = match (base_schemas(root, base, runner), new) {
        (Some(old), Some(Ok(new))) if !old.is_empty() => compat::breaks_between(&old, &new),
        (_, Some(Err(error))) => {
            return Checked {
                breaks: Vec::new(),
                error: Some(error),
            };
        }
        _ => Vec::new(),
    };
    let error = match (base_version, head) {
        (Some(from), Some(to)) => compare(from, to, &breaks)
            .and_then(|()| {
                let path = format!("{SCHEMAS}/{VERSIONS}");
                let Some(old) = show(root, base, &path, runner) else {
                    return Ok(());
                };
                let new = fs::read_to_string(root.join(&path)).map_err(|e| {
                    format!("{path}: {e}; take {base}'s file (`git checkout {base} -- {path}`)")
                })?;
                let raised = (to != from).then_some(to);
                compare_lines(
                    &lines_in(&old).map_err(|e| format!("{base}'s {path}: {e}"))?,
                    &lines_in(&new).map_err(|e| format!("{path}: {e}"))?,
                    raised,
                )
            })
            .err(),
        _ => None,
    };
    Checked { breaks, error }
}

/// `path`'s text at `revision`, if git has it.
fn show(root: &Path, revision: &str, path: &str, runner: &dyn Runner) -> Option<String> {
    runner
        .run(root, "git", &["show", &format!("{revision}:{path}")])
        .ok()
        .filter(|ran| ran.ok)
        .map(|ran| ran.stdout)
}

/// The schemas at `base`, by file name; `None` when git can't list them.
fn base_schemas(root: &Path, base: &str, runner: &dyn Runner) -> Option<BTreeMap<String, Value>> {
    let listed = runner
        .run(
            root,
            "git",
            &["ls-tree", "--name-only", &format!("{base}:{SCHEMAS}")],
        )
        .ok()
        .filter(|ran| ran.ok)?;
    let mut schemas = BTreeMap::new();
    for name in listed.stdout.lines().map(str::trim) {
        if name.is_empty() || name == VERSIONS || !is_json(name) {
            continue;
        }
        let text = show(root, base, &format!("{SCHEMAS}/{name}"), runner)?;
        schemas.insert(name.to_owned(), serde_json::from_str(&text).ok()?);
    }
    Some(schemas)
}

/// The schemas in `dir`, by file name.
pub fn schemas_in(dir: &Path) -> Result<BTreeMap<String, Value>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut schemas = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == VERSIONS || !is_json(&name) {
            continue;
        }
        let path = entry.path();
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let schema = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        schemas.insert(name, schema);
    }
    Ok(schemas)
}

/// Whether `name` is a JSON file's.
fn is_json(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
}

/// The lines of a `versions.json`'s `text`: each a version and its
/// fingerprint.
fn lines_in(text: &str) -> Result<Vec<(u64, String)>, String> {
    let lines: Vec<Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    lines
        .iter()
        .map(|line| {
            let version = line.get("version").and_then(Value::as_u64);
            let fingerprint = line.get("fingerprint").and_then(Value::as_str);
            version
                .zip(fingerprint.map(str::to_owned))
                .ok_or_else(|| format!("no version and fingerprint in {line}"))
        })
        .collect()
}

/// The rule of `versions.json` (ADR-0320): the base's lines stay as they
/// are, a version `raised` adds one after them, and with none raised nothing
/// is added.
fn compare_lines(
    base: &[(u64, String)],
    head: &[(u64, String)],
    raised: Option<u32>,
) -> Result<(), String> {
    let file = format!("{SCHEMAS}/{VERSIONS}");
    let Some(added) = head.strip_prefix(base) else {
        return Err(format!(
            "{file}: the base's lines are not all there, first and unchanged (ADR-0320): merge \
             `main`, take its file, and add a line after them only if this PR raises `VERSION`"
        ));
    };
    match (raised, added) {
        (None, []) => Ok(()),
        (None, _) => Err(format!(
            "{file}: {} line(s) added, and `VERSION` isn't raised. Only a raise adds a line \
             (ADR-0320): take `main`'s file (`git checkout origin/main -- {file}`)",
            added.len()
        )),
        (Some(version), [(line, fingerprint)])
            if *line == u64::from(version) && base.iter().all(|(_, old)| old != fingerprint) =>
        {
            Ok(())
        }
        (Some(version), _) => Err(format!(
            "{file}: `VERSION` is raised to {version}, which adds exactly one line, of version \
             {version} and a fingerprint no other line has (ADR-0320): `cargo shuyi schema --out \
             {SCHEMAS}` prints it"
        )),
    }
}

/// The number of `pub const VERSION: u32 = N;` in `text`.
pub fn version_in(text: &str) -> Option<u32> {
    text.lines().find_map(|line| {
        line.trim()
            .strip_prefix("pub const VERSION: u32 = ")?
            .strip_suffix(';')?
            .trim()
            .parse()
            .ok()
    })
}

/// The rule: the base's version when nothing breaks, the base's plus one
/// when something does.
pub fn compare(base: u32, head: u32, breaks: &[String]) -> Result<(), String> {
    let next = base.saturating_add(1);
    if head != base && Some(head) != base.checked_add(1) {
        return Err(format!(
            "{FILE}: `VERSION` goes from {base} to {head}; a break raises it by one, to {next}, \
             and any other change leaves it at {base}. Another PR may have raised it first: \
             set it to {next} if this PR's schemas break a client, with its line in \
             `schemas/versions.json`, else to {base} with no line, and fix the PR body and \
             completion notes that name {head}"
        ));
    }
    if breaks.is_empty() && head == next {
        return Err(format!(
            "{FILE}: `VERSION` goes from {base} to {head}, and nothing in the schemas breaks a \
             client (ADR-0150): leave it at {base}, and add no line to \
             `schemas/versions.json`"
        ));
    }
    if !breaks.is_empty() && head == base {
        let listed = breaks.iter().fold(String::new(), |mut out, b| {
            let _ = write!(out, "\n  - {b}");
            out
        });
        return Err(format!(
            "the contract's schemas break a client, and `VERSION` is still {base} (ADR-0150): \
             raise it to {next}, add a line of version {next} to `schemas/versions.json`, \
             and write a `Breaking: shuyi-cli: contract: …` line in the ticket's completion \
             notes. Better, make the change so that it breaks nothing. The breaks:{listed}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::api::{Ran, System};
    use crate::ci_reuse::{git, scratch};

    fn a_break() -> Vec<String> {
        vec!["run.output.json: frames: the field is gone".to_owned()]
    }

    #[test]
    fn an_additive_change_keeps_the_version() {
        assert_eq!(compare(41, 41, &[]), Ok(()));
        let error = compare(41, 42, &[]).unwrap_err();
        assert!(error.contains("leave it at 41"), "{error}");
    }

    #[test]
    fn a_break_raises_it_by_one() {
        assert_eq!(compare(41, 42, &a_break()), Ok(()));
        let error = compare(41, 41, &a_break()).unwrap_err();
        assert!(error.contains("raise it to 42"), "{error}");
        assert!(error.contains("frames: the field is gone"), "{error}");
        assert!(error.contains("Breaking: shuyi-cli"), "{error}");
    }

    #[test]
    fn two_more_fails() {
        let error = compare(41, 43, &a_break()).unwrap_err();
        assert!(error.contains("from 41 to 43"), "{error}");
        assert!(error.contains("to 42"), "{error}");
    }

    #[test]
    fn a_lowered_version_fails() {
        assert!(compare(41, 40, &[]).is_err());
        assert!(compare(41, 0, &a_break()).is_err());
    }

    #[test]
    fn reads_the_constant() {
        let text = "/// The version.\npub const VERSION: u32 = 41;\n";
        assert_eq!(version_in(text), Some(41));
        assert_eq!(version_in("const VERSION: u32 = 41;"), None);
        assert_eq!(version_in("pub const VERSION: u32 = x;"), None);
    }

    fn repo_root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask")
    }

    #[test]
    fn real_contract_has_a_version() {
        let text = fs::read_to_string(repo_root().join(FILE)).unwrap();
        assert!(version_in(&text).is_some());
    }

    /// Answers `git show` of the version's file with `version`, of
    /// `versions.json` with the head's, less its last line when `version` is
    /// one lower, and of a schema with the head's own, but
    /// `scene.output.json` with `scene`;
    /// `git ls-tree` with the head's schemas' names.
    struct Base {
        version: Option<String>,
        scene: Option<Value>,
    }

    impl Runner for Base {
        fn run(&self, _: &Path, _: &str, args: &[&str]) -> Result<Ran, String> {
            let dir = repo_root().join(SCHEMAS);
            let answer = |text: Option<String>| Ran {
                ok: text.is_some(),
                code: None,
                stdout: text.unwrap_or_default(),
                stderr: String::new(),
            };
            if args.first() == Some(&"ls-tree") {
                let names: Vec<String> = schemas_in(&dir)?.into_keys().collect();
                return Ok(answer(Some(names.join("\n"))));
            }
            let Some(path) = args.get(1).and_then(|a| a.split_once(':')).map(|(_, p)| p) else {
                return Ok(answer(None));
            };
            if path == FILE {
                return Ok(answer(self.version.clone()));
            }
            let name = path.rsplit('/').next().unwrap_or_default();
            let text = fs::read_to_string(dir.join(name)).ok();
            if name == VERSIONS
                && self.version.as_deref().and_then(version_in) == Some(head_version() - 1)
            {
                let mut lines: Vec<Value> = serde_json::from_str(&text.unwrap()).unwrap();
                lines.pop();
                return Ok(answer(Some(Value::from(lines).to_string())));
            }
            if name == "scene.output.json"
                && let Some(scene) = &self.scene
            {
                return Ok(answer(Some(scene.to_string())));
            }
            Ok(answer(text))
        }
    }

    fn head_version() -> u32 {
        version_in(&fs::read_to_string(repo_root().join(FILE)).unwrap()).unwrap()
    }

    fn version(v: u32) -> String {
        format!("pub const VERSION: u32 = {v};\n")
    }

    #[test]
    fn checks_the_working_tree_against_the_base() {
        let root = repo_root();
        let head = head_version();
        let same = Base {
            version: Some(version(head)),
            scene: None,
        };
        assert_eq!(check(root, "base", &same), Checked::default());
        let lower = Base {
            version: Some(version(head - 2)),
            scene: None,
        };
        assert!(check(root, "base", &lower).error.is_some());
        let none = Base {
            version: None,
            scene: None,
        };
        assert_eq!(check(root, "base", &none), Checked::default());
    }

    /// The head's `scene.output.json`, with a field the head lacks.
    fn scene_with_a_field_more() -> Value {
        let text = fs::read_to_string(repo_root().join(SCHEMAS).join("scene.output.json")).unwrap();
        let mut scene: Value = serde_json::from_str(&text).unwrap();
        scene["properties"]["gone"] = serde_json::json!({ "type": "integer" });
        scene
    }

    #[test]
    fn a_base_with_a_field_the_head_lost_asks_for_a_raise() {
        let root = repo_root();
        let head = head_version();
        let base = Base {
            version: Some(version(head)),
            scene: Some(scene_with_a_field_more()),
        };
        let checked = check(root, "base", &base);
        assert_eq!(
            checked.breaks,
            ["scene.output.json: gone: the field is gone"]
        );
        let error = checked.error.expect("a break with the same version fails");
        assert!(
            error.contains(&format!("raise it to {}", head + 1)),
            "{error}"
        );
        // The head raised it: it passes, and the break is still listed.
        let base = Base {
            version: Some(version(head - 1)),
            scene: Some(scene_with_a_field_more()),
        };
        let checked = check(root, "base", &base);
        assert_eq!(checked.error, None);
        assert_eq!(checked.breaks.len(), 1);
    }

    #[test]
    fn a_base_with_a_field_less_is_additive() {
        let root = repo_root();
        let head = head_version();
        let text = fs::read_to_string(root.join(SCHEMAS).join("scene.output.json")).unwrap();
        let mut scene: Value = serde_json::from_str(&text).unwrap();
        scene["properties"]
            .as_object_mut()
            .unwrap()
            .remove("limits");
        scene["required"] = serde_json::json!(["contract", "op", "ok"]);
        let base = Base {
            version: Some(version(head)),
            scene: Some(scene.clone()),
        };
        assert_eq!(check(root, "base", &base), Checked::default());
        let raised = Base {
            version: Some(version(head - 1)),
            scene: Some(scene),
        };
        let error = check(root, "base", &raised)
            .error
            .expect("a raise with no break fails");
        assert!(
            error.contains(&format!("leave it at {}", head - 1)),
            "{error}"
        );
    }

    /// No file clashes.
    const NONE: [&str; 0] = [];

    /// A scratch repository with a contract of two operations at version
    /// 62, on `main`.
    struct Contract {
        dir: PathBuf,
    }

    impl Drop for Contract {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    impl Contract {
        fn new() -> Self {
            let contract = Self { dir: scratch() };
            git(&contract.dir, &["init", "-q", "-b", "main"]);
            git(&contract.dir, &["config", "core.autocrlf", "false"]);
            fs::create_dir_all(contract.dir.join(SCHEMAS)).unwrap();
            fs::create_dir_all(contract.dir.join("crates/cli/src")).unwrap();
            contract.version(62);
            contract.lines(&[(61, "aa"), (62, "bb"), (62, "cc")]);
            contract.answers("run", &["frames", "ok"]);
            contract.answers("check", &["errors", "ok"]);
            contract.commit();
            contract
        }

        fn version(&self, version: u32) {
            fs::write(self.dir.join(FILE), self::version(version)).unwrap();
        }

        /// Writes `versions.json` as the checked-in one is laid out.
        fn lines(&self, lines: &[(u32, &str)]) {
            let lines: Vec<Value> = lines
                .iter()
                .map(|(v, f)| serde_json::json!({ "version": v, "fingerprint": f }))
                .collect();
            let text = serde_json::to_string_pretty(&lines).unwrap() + "\n";
            fs::write(self.dir.join(SCHEMAS).join(VERSIONS), text).unwrap();
        }

        /// The schema of `op`'s answer, with these fields.
        fn answers(&self, op: &str, fields: &[&str]) {
            let fields: serde_json::Map<String, Value> = fields
                .iter()
                .map(|f| ((*f).to_owned(), serde_json::json!({ "type": "integer" })))
                .collect();
            let schema = serde_json::json!({ "type": "object", "properties": fields });
            let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
            let name = format!("{op}.output.json");
            fs::write(self.dir.join(SCHEMAS).join(name), text).unwrap();
        }

        fn commit(&self) {
            git(&self.dir, &["add", "-A"]);
            git(&self.dir, &["commit", "-q", "-m", "step"]);
        }

        fn branch(&self, name: &str) {
            git(&self.dir, &["switch", "-q", "-c", name, "main"]);
        }

        /// The error of the working tree against `base`, if any.
        fn error(&self, base: &str) -> Option<String> {
            check(&self.dir, base, &System).error
        }

        /// Merges `branch` into `main`: the files that clash.
        fn merge(&self, branch: &str) -> Vec<String> {
            git(&self.dir, &["switch", "-q", "main"]);
            let args = [
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "merge",
                branch,
            ];
            System.run(&self.dir, "git", &args).unwrap();
            git(&self.dir, &["diff", "--name-only", "--diff-filter=U"])
                .lines()
                .map(str::to_owned)
                .collect()
        }
    }

    #[test]
    fn two_changes_that_break_nothing_merge_with_no_shared_line() {
        let contract = Contract::new();
        contract.branch("one");
        contract.answers("run", &["frames", "more", "ok"]);
        contract.commit();
        assert_eq!(contract.error("main"), None);
        contract.branch("two");
        contract.answers("check", &["also", "errors", "ok"]);
        contract.commit();
        assert_eq!(contract.error("main"), None);

        assert_eq!(contract.merge("one"), NONE);
        // The second merges as it is, and passes against the new `main`.
        assert_eq!(contract.merge("two"), NONE);
        assert_eq!(contract.error("HEAD^1"), None);
        let schemas = schemas_in(&contract.dir.join(SCHEMAS)).unwrap();
        assert!(schemas["run.output.json"]["properties"]["more"].is_object());
        assert!(schemas["check.output.json"]["properties"]["also"].is_object());
    }

    #[test]
    fn two_raises_clash_in_their_lines() {
        let contract = Contract::new();
        let old = [(61, "aa"), (62, "bb"), (62, "cc")];
        for (branch, op, fingerprint) in [("one", "run", "dd"), ("two", "check", "ee")] {
            contract.branch(branch);
            contract.answers(op, &["ok"]);
            let error = contract.error("main").expect("a break with no raise");
            assert!(error.contains("raise it to 63"), "{error}");
            contract.version(63);
            let error = contract.error("main").expect("a raise with no line");
            assert!(error.contains("adds exactly one line"), "{error}");
            contract.lines(&[&old[..], &[(63, fingerprint)]].concat());
            assert_eq!(contract.error("main"), None);
            contract.commit();
        }
        assert_eq!(contract.merge("one"), NONE);
        assert_eq!(contract.merge("two"), [format!("{SCHEMAS}/{VERSIONS}")]);
    }

    #[test]
    fn a_changed_line_a_lost_file_and_a_broken_one_fail() {
        let contract = Contract::new();
        let path = contract.dir.join(SCHEMAS).join(VERSIONS);
        fs::write(&path, "[{\"version\": 62}]").unwrap();
        let error = contract.error("main").unwrap();
        assert!(error.contains("no version and fingerprint"), "{error}");
        fs::remove_file(&path).unwrap();
        let error = contract.error("main").unwrap();
        assert!(error.contains("take main's file"), "{error}");
    }

    #[test]
    fn only_a_raise_adds_a_line_and_the_old_ones_stay() {
        let line = |version: u64, fingerprint: &str| (version, fingerprint.to_owned());
        let base = [line(61, "aa"), line(62, "bb")];
        let with = |added: &[(u64, String)]| [&base[..], added].concat();
        assert_eq!(compare_lines(&base, &base, None), Ok(()));
        assert_eq!(
            compare_lines(&base, &with(&[line(63, "cc")]), Some(63)),
            Ok(())
        );

        let error = compare_lines(&base, &with(&[line(62, "cc")]), None).unwrap_err();
        assert!(error.contains("1 line(s) added"), "{error}");
        for lost in [&base[..1], &base[1..], &[line(61, "aa"), line(62, "cc")]] {
            let error = compare_lines(&base, lost, None).unwrap_err();
            assert!(error.contains("not all there"), "{error}");
        }
        for added in [
            &[][..],
            &[line(62, "cc")],
            &[line(63, "bb")],
            &[line(63, "cc"), line(63, "dd")],
        ] {
            let error = compare_lines(&base, &with(added), Some(63)).unwrap_err();
            assert!(error.contains("adds exactly one line"), "{error}");
        }
    }
}
