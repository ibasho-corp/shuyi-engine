use std::path::Path;

use super::*;

/// The errors of one file at `path` holding `text`.
fn errors(path: &str, text: &str) -> Vec<String> {
    check(&[(path.to_owned(), text.to_owned())])
}

/// A test file whose one test runs `body`.
fn test_file(body: &str) -> String {
    format!(
        "use std::process::Command;\n\
         fn workspace() -> std::path::PathBuf {{\n    \
             std::path::Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"../..\")\n\
         }}\n\
         #[test]\n\
         fn builds() {{\n{body}\n}}\n"
    )
}

#[test]
fn an_ungated_workspace_flag_fails_naming_the_file_and_line() {
    let text = test_file(
        r#"    let output = Command::new("cargo").args(["test", "--workspace", "--no-run"]).output();"#,
    );
    let found = errors("crates/cli/tests/it/builds.rs", &text);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/cli/tests/it/builds.rs:7: "),
        "{found:#?}"
    );
    assert!(found[0].contains(VARIABLE), "{found:#?}");
}

#[test]
fn a_gated_workspace_flag_passes() {
    let text = test_file(
        r#"    if std::env::var("SHUYI_WORKSPACE_TESTS").as_deref() != Ok("1") {
        return;
    }
    let output = Command::new("cargo").args(["test", "--workspace", "--no-run"]).output();"#,
    );
    assert_eq!(
        errors("crates/cli/tests/it/builds.rs", &text),
        Vec::<String>::new()
    );
}

#[test]
fn an_ungated_cargo_test_from_the_root_with_no_package_fails() {
    let text = test_file(
        r#"    let output = Command::new("cargo")
        .args(["test", "--no-run"])
        .current_dir(workspace())
        .output();"#,
    );
    let found = errors("crates/cli/tests/it/builds.rs", &text);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/cli/tests/it/builds.rs:9: "),
        "{found:#?}"
    );
}

#[test]
fn the_same_command_with_a_package_passes() {
    let text = test_file(
        r#"    let output = Command::new("cargo")
        .args(["test", "-p", "shuyi-cli", "--no-run"])
        .current_dir(workspace())
        .output();"#,
    );
    assert_eq!(
        errors("crates/cli/tests/it/builds.rs", &text),
        Vec::<String>::new()
    );
}

#[test]
fn a_command_built_over_statements_from_a_bound_root_fails() {
    let text = "#[cfg(test)]\nmod tests {\n    #[test]\n    fn builds() {\n        \
                let root = std::path::Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"../..\");\n        \
                let mut cargo = shuyi_cli::cargo_command();\n        \
                cargo.arg(\"build\");\n        \
                cargo.current_dir(&root);\n    }\n}\n";
    let found = errors("crates/cli/src/lib.rs", text);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/cli/src/lib.rs:8: "),
        "{found:#?}"
    );
}

#[test]
fn a_command_in_another_folder_or_of_another_kind_passes() {
    let text = test_file(
        r#"    let dir = std::env::temp_dir();
    let output = Command::new("cargo").arg("test").current_dir(&dir).output();
    let meta = Command::new("cargo").arg("metadata").current_dir(workspace()).output();"#,
    );
    assert_eq!(
        errors("crates/cli/tests/it/builds.rs", &text),
        Vec::<String>::new()
    );
}

#[test]
fn code_outside_the_tests_is_not_read() {
    let text = "pub const ARGS: &[&str] = &[\"test\", \"--workspace\"];\n\
                #[cfg(test)]\nmod tests {\n    #[test]\n    fn passes() {}\n}\n";
    assert_eq!(
        errors("crates/xtask/src/golden.rs", text),
        Vec::<String>::new()
    );
}

#[test]
fn a_test_module_in_its_own_file_is_read() {
    let lib = "#[cfg(test)]\nmod checks;\nmod plain;\n";
    let checks = "#[test]\nfn builds() {\n    let _ = [\"--workspace\"];\n}\n";
    let files = [
        ("crates/a/src/lib.rs", lib),
        ("crates/a/src/checks.rs", checks),
        ("crates/a/src/plain.rs", checks),
    ]
    .map(|(path, text)| (path.to_owned(), text.to_owned()));
    let found = check(&files);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/a/src/checks.rs:3: "),
        "{found:#?}"
    );
}

#[test]
fn the_flag_in_a_comment_or_inside_a_longer_string_passes() {
    let text = test_file(
        "    // cargo test \"--workspace\"\n    \
         let fixture = r#\"Command::new(\"cargo\").args([\"test\", \"--workspace\"])\"#;\n    \
         let brace = '{';",
    );
    assert_eq!(
        errors("crates/cli/tests/it/builds.rs", &text),
        Vec::<String>::new()
    );
}

#[test]
fn a_brace_in_a_character_ends_no_test_module() {
    let text = "#[cfg(test)]\nmod checks {\n    const CLOSE: char = '}';\n    \
                fn helper<'a>(_: &'a str) {}\n    #[test]\n    fn builds() {\n        \
                let _ = [\"--workspace\"];\n    }\n}\n";
    let found = errors("crates/cli/src/lib.rs", text);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/cli/src/lib.rs:7: "),
        "{found:#?}"
    );
}

#[test]
fn a_file_module_declared_inside_an_inline_test_module_is_read() {
    let lib = "#[cfg(test)]\nmod checks {\n    mod nested;\n}\n";
    let nested = "fn builds() {\n    let _ = [\"--workspace\"];\n}\n";
    let files = [
        ("crates/a/src/lib.rs", lib),
        ("crates/a/src/checks/nested.rs", nested),
    ]
    .map(|(path, text)| (path.to_owned(), text.to_owned()));
    let found = check(&files);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/a/src/checks/nested.rs:2: "),
        "{found:#?}"
    );
}

#[test]
fn a_root_bound_again_to_a_package_folder_is_no_root() {
    let text = test_file(
        r#"    let root = workspace();
    let root = root.join("crates/cli");
    let output = Command::new("cargo").arg("test").current_dir(&root).output();"#,
    );
    assert_eq!(
        errors("crates/cli/tests/it/builds.rs", &text),
        Vec::<String>::new()
    );
}

#[test]
fn a_file_module_inside_nested_inline_modules_keeps_their_path() {
    let lib = "#[cfg(test)]\nmod checks {\n    mod nested {\n        mod child;\n    }\n}\n";
    let child = "fn builds() {\n    let _ = [\"--workspace\"];\n}\n";
    let files = [
        ("crates/a/src/lib.rs", lib),
        ("crates/a/src/checks/nested/child.rs", child),
        ("crates/a/src/checks/child.rs", child),
    ]
    .map(|(path, text)| (path.to_owned(), text.to_owned()));
    let found = check(&files);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/a/src/checks/nested/child.rs:2: "),
        "{found:#?}"
    );
}

#[test]
fn a_root_shadowed_in_an_inner_block_is_the_root_again_after_it() {
    let text = test_file(
        r#"    let root = workspace();
    {
        let root = root.join("crates/cli");
    }
    let output = Command::new("cargo").arg("test").current_dir(&root).output();"#,
    );
    let found = errors("crates/cli/tests/it/builds.rs", &text);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("crates/cli/tests/it/builds.rs:11: "),
        "{found:#?}"
    );
}

/// A `ci.yml` whose test step has `env`.
fn ci(env: &str) -> String {
    format!(
        "on: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      \
         - name: The tests\n{env}        run: cargo nextest run --workspace --locked\n"
    )
}

#[test]
fn ci_with_the_variable_passes() {
    let text = ci("        env:\n          SHUYI_WORKSPACE_TESTS: \"1\"\n");
    assert_eq!(check_ci(&text), Vec::<String>::new());
}

#[test]
fn ci_without_the_variable_fails() {
    let found = check_ci(&ci(""));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("job `test`"), "{found:#?}");
    let found = check_ci(&ci(
        "        env:\n          SHUYI_WORKSPACE_TESTS: \"0\"\n",
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
}

#[test]
fn ci_with_no_nextest_step_fails() {
    let text = "on: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      \
                - run: cargo test --workspace\n";
    assert_eq!(check_ci(text).len(), 1);
}

#[test]
fn the_repository_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("xtask is at <repo>/crates/xtask");
    let found = run(root);
    assert!(found.is_empty(), "{found:#?}");
}
