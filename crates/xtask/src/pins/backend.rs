//! Rules 5 and 6 of `check-pins`: macroquad and the crates its vendored JS
//! serves are pinned exactly, at the vendored files' versions, and
//! `crates/app/WORKAROUNDS.md` is whole (ticket 3346).

use std::fs;
use std::path::Path;

/// The register of macroquad's workarounds and miniquad's plugins.
pub(super) const REGISTER: &str = "crates/app/WORKAROUNDS.md";

/// The web shell's folder, where the plugins are.
const WEB: &str = "crates/cli/web/";

/// The vendored files' rows for `NOTICES.txt`, with their versions.
const NOTICES: &str = "crates/cli/src/notices.rs";

/// The web shell's README, whose `Pinned:` lines name each pin.
const WEB_README: &str = "crates/cli/web/README.md";

/// What a plugin calls to register itself with miniquad's loader.
const ADD_PLUGIN: &str = "miniquad_add_plugin";

/// The crate whose JS objects no new code passes.
const SAPP: &str = "sapp_jsutils";

/// A crate that must be pinned exactly: its name, the manifest that names
/// it, and the vendored file whose `NOTICES` row names its version (`None`
/// for quad-snd, whose plugin rides in macroquad's bundle: the README's
/// line alone names its version).
struct Pinned {
    name: &'static str,
    manifest: &'static str,
    vendored: Option<&'static str>,
}

const PINNED: [Pinned; 3] = [
    Pinned {
        name: "macroquad",
        manifest: "Cargo.toml",
        vendored: Some("crates/cli/web/mq_js_bundle.js"),
    },
    Pinned {
        name: "quad-snd",
        manifest: "crates/app/Cargo.toml",
        vendored: None,
    },
    Pinned {
        name: "sapp-jsutils",
        manifest: "crates/app/Cargo.toml",
        vendored: Some("crates/cli/web/sapp_jsutils.js"),
    },
];

/// Rules 5 and 6 over the repository at `root`, whose files (paths from
/// the root, `/`-separated) are `files`.
pub(super) fn check(root: &Path, files: &[String]) -> Vec<String> {
    let read = |path: &str| fs::read_to_string(root.join(path));
    let mut errors = Vec::new();
    let mut text_of = |path: &str| match read(path) {
        Ok(text) => Some(text),
        Err(e) => {
            errors.push(format!("{path}: {e}"));
            None
        }
    };
    let notices = text_of(NOTICES);
    let readme = text_of(WEB_README);
    let register = text_of(REGISTER);
    let mut manifests = Vec::new();
    for pinned in &PINNED {
        if !manifests.iter().any(|(path, _)| *path == pinned.manifest) {
            let text = text_of(pinned.manifest);
            manifests.push((pinned.manifest, text));
        }
    }
    if let (Some(notices), Some(readme)) = (&notices, &readme) {
        for pinned in &PINNED {
            let manifest = manifests
                .iter()
                .find(|(path, _)| *path == pinned.manifest)
                .and_then(|(_, text)| text.as_deref());
            if let Some(manifest) = manifest {
                errors.extend(check_pin(pinned, manifest, notices, readme));
            }
        }
    }
    if let Some(register) = register {
        errors.extend(check_register(&register, files, |path| read(path).ok()));
    }
    errors
}

/// The version requirement of `name` in a manifest: its line and the
/// requirement, from `name = "…"` or `name = { version = "…", … }` on one
/// line, in any table.
fn requirement<'a>(text: &'a str, name: &str) -> Option<(usize, &'a str)> {
    text.lines().enumerate().find_map(|(i, line)| {
        let (key, value) = line.trim().split_once('=')?;
        if key.trim() != name {
            return None;
        }
        let value = value.trim();
        let version = if let Some(rest) = value.strip_prefix('"') {
            rest.split_once('"').map(|(version, _)| version)
        } else {
            super::inline_version(value)
        }?;
        Some((i + 1, version))
    })
}

/// The version a `NOTICES` row gives the vendored `file`: the first
/// `version: "…"` after its `file: "…"`.
fn notices_version<'a>(notices: &'a str, file: &str) -> Option<&'a str> {
    let at = notices.find(&format!("file: \"{file}\""))?;
    let rest = &notices[at..];
    let version = &rest[rest.find("version: \"")? + "version: \"".len()..];
    version.split_once('"').map(|(version, _)| version)
}

/// The version the README's `Pinned:` line gives `name`:
/// `` `name = "=1.2.3"` ``, without its `=`.
fn readme_version<'a>(readme: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("`{name} = \"=");
    let at = readme.find(&needle)? + needle.len();
    readme[at..].split_once("\"`").map(|(version, _)| version)
}

/// Rule 5 for one crate.
fn check_pin(pinned: &Pinned, manifest: &str, notices: &str, readme: &str) -> Vec<String> {
    let (name, path) = (pinned.name, pinned.manifest);
    let Some((line, required)) = requirement(manifest, name) else {
        return vec![format!(
            "{path}: names no `{name}` with a version on one line; it must be pinned \
             exactly (ticket 3346)"
        )];
    };
    let Some(version) = required.strip_prefix('=') else {
        return vec![format!(
            "{path}:{line}: `{name}` requires \"{required}\"; pin it exactly (\"=x.y.z\"): \
             the vendored JS in {WEB} is one version's, and a game's own lock would take \
             another"
        )];
    };
    let mut errors = Vec::new();
    match readme_version(readme, name) {
        None => errors.push(format!(
            "{WEB_README}: has no `Pinned:` line naming `{name} = \"={version}\"`"
        )),
        Some(theirs) if theirs != version => errors.push(format!(
            "{path}:{line}: `{name}` is pinned at {version}, but {WEB_README} says the \
             vendored JS is from {theirs}: re-vendor it, or move both"
        )),
        Some(_) => {}
    }
    if let Some(file) = pinned.vendored {
        match notices_version(notices, file) {
            None => errors.push(format!("{NOTICES}: has no row with a version for {file}")),
            Some(theirs) if theirs != version => errors.push(format!(
                "{path}:{line}: `{name}` is pinned at {version}, but {NOTICES}'s row says \
                 {file} is from {theirs}: re-vendor it, or move both"
            )),
            Some(_) => {}
        }
    }
    errors
}

/// A row of one of the register's tables: its line and its cells.
struct Row<'a> {
    line: usize,
    cells: Vec<&'a str>,
}

/// The rows of the table under the heading `## {heading}`, header and
/// rule left out.
fn table<'a>(register: &'a str, heading: &str) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    let mut inside = false;
    for (i, line) in register.lines().enumerate() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == heading;
            continue;
        }
        let line = line.trim();
        if !inside || !line.starts_with('|') {
            continue;
        }
        let inner = line.trim_start_matches('|').trim_end_matches('|');
        rows.push(Row {
            line: i + 1,
            cells: inner.split('|').map(str::trim).collect(),
        });
    }
    // The header and its rule.
    rows.into_iter().skip(2).collect()
}

/// A cell that is one `` `code` ``, without its backticks.
fn code(cell: &str) -> Option<&str> {
    cell.strip_prefix('`')?.strip_suffix('`')
}

/// Every `` `….rs` `` in a cell.
fn rust_files(cell: &str) -> Vec<&str> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .filter(|part| has_extension(part, "rs"))
        .collect()
}

/// Whether `path`'s extension is `ext`, in any case.
fn has_extension(path: &str, ext: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(ext))
}

/// Whether Rust source names the `sapp_jsutils` crate (a path through it,
/// a `use` of it, renamed or not, or an `extern crate`), not only its JS
/// file.
fn names_sapp(text: &str) -> bool {
    text.contains(&format!("{SAPP}::"))
        || text.contains(&format!("use {SAPP}"))
        || text.contains(&format!("crate {SAPP}"))
}

/// Rule 6: the register's rows against the files. `read` gives a file's
/// text by its path from the root, `None` when there is none.
fn check_register(
    register: &str,
    files: &[String],
    read: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut errors = Vec::new();
    let workarounds = table(register, "Workarounds");
    if workarounds.is_empty() {
        errors.push(format!("{REGISTER}: has no `## Workarounds` table"));
    }
    for row in &workarounds {
        let at = format!("{REGISTER}:{}", row.line);
        let (Some(file), Some(marker)) = (
            row.cells.first().copied().and_then(code),
            row.cells.get(1).copied().and_then(code),
        ) else {
            errors.push(format!(
                "{at}: a workaround's row starts with its file and its marker, each in \
                 backticks"
            ));
            continue;
        };
        match read(file) {
            None => errors.push(format!("{at}: `{file}` doesn't exist")),
            Some(text) if !text.contains(marker) => errors.push(format!(
                "{at}: `{file}` no longer holds `{marker}`: the workaround moved (move its \
                 row with it) or was removed (take its row out)"
            )),
            Some(_) => {}
        }
    }

    let plugins = table(register, "Plugins");
    let mut listed = Vec::new();
    let mut passing = Vec::new();
    for row in &plugins {
        let at = format!("{REGISTER}:{}", row.line);
        let (Some(plugin), Some(rust), Some(passes)) = (
            row.cells.first().copied().and_then(code),
            row.cells.get(1),
            row.cells.get(2),
        ) else {
            errors.push(format!(
                "{at}: a plugin's row is its file in backticks, its Rust side and whether \
                 it passes `{SAPP}` objects"
            ));
            continue;
        };
        listed.push(plugin);
        match read(plugin) {
            None => errors.push(format!("{at}: `{plugin}` doesn't exist")),
            Some(text) if !text.contains(ADD_PLUGIN) => errors.push(format!(
                "{at}: `{plugin}` no longer calls `{ADD_PLUGIN}`: take its row out"
            )),
            Some(_) => {}
        }
        for file in rust_files(rust) {
            if read(file).is_none() {
                errors.push(format!("{at}: `{file}` doesn't exist"));
            }
        }
        match passes.to_ascii_lowercase().as_str() {
            "yes" => passing.extend(rust_files(rust)),
            "no" => {}
            other => errors.push(format!(
                "{at}: whether it passes `{SAPP}` objects is `yes` or `no`, not `{other}`"
            )),
        }
    }

    for file in files {
        let Some(name) = file.strip_prefix(WEB) else {
            continue;
        };
        let is_plugin = !name.contains('/')
            && has_extension(name, "js")
            && read(file).is_some_and(|text| text.contains(ADD_PLUGIN));
        if is_plugin && !listed.contains(&file.as_str()) {
            errors.push(format!(
                "{file}: calls `{ADD_PLUGIN}` but has no row in {REGISTER}'s `## Plugins` \
                 table: add it, with its Rust side"
            ));
        }
    }

    for file in files {
        let is_rust = file.starts_with("crates/") && has_extension(file, "rs");
        if is_rust
            && !passing.contains(&file.as_str())
            && read(file).is_some_and(|text| names_sapp(&text))
        {
            errors.push(format!(
                "{file}: names the `{SAPP}` crate, which no new code uses (ADR-0136 §13 \
                 moves every plugin off it): pass strings and bytes at a pointer and a \
                 length, as `crates/app/src/storage/web.rs` does"
            ));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "[workspace.dependencies]\nmacroquad = { version = \"=0.4.16\", \
                        features = [\"audio\"] }\n";
    const APP: &str = "[dependencies]\n# quad-snd = \"0.1\"\nquad-snd = \"=0.2.8\"\n\n\
                       [target.'cfg(target_arch = \"wasm32\")'.dependencies]\n\
                       sapp-jsutils = \"=0.1.7\"\n";
    const NOTICES_TEXT: &str = "    EngineFile {\n        file: \"crates/cli/web/mq_js_bundle.js\",\n\
                                \x20       work: \"macroquad\",\n        version: \"0.4.16\",\n    },\n\
                                \x20   EngineFile {\n        file: \"crates/cli/web/sapp_jsutils.js\",\n\
                                \x20       version: \"0.1.7\",\n    },\n";
    const README: &str = "- Pinned: `macroquad = \"=0.4.16\"`, and `quad-snd = \"=0.2.8\"`.\n\
                          - Pinned: `sapp-jsutils = \"=0.1.7\"`.\n";

    fn pin(name: &str) -> &'static Pinned {
        PINNED.iter().find(|p| p.name == name).unwrap()
    }

    #[test]
    fn requirements_are_read_from_any_table_and_comments_are_skipped() {
        assert_eq!(requirement(ROOT, "macroquad"), Some((2, "=0.4.16")));
        assert_eq!(requirement(APP, "quad-snd"), Some((3, "=0.2.8")));
        assert_eq!(requirement(APP, "sapp-jsutils"), Some((6, "=0.1.7")));
        assert_eq!(requirement(APP, "macroquad"), None);
        assert_eq!(
            requirement("x = { workspace = true }\n", "x"),
            None,
            "a workspace entry names no version of its own"
        );
    }

    #[test]
    fn the_vendored_rows_versions_are_read() {
        assert_eq!(
            notices_version(NOTICES_TEXT, "crates/cli/web/mq_js_bundle.js"),
            Some("0.4.16")
        );
        assert_eq!(
            notices_version(NOTICES_TEXT, "crates/cli/web/sapp_jsutils.js"),
            Some("0.1.7")
        );
        assert_eq!(notices_version(NOTICES_TEXT, "crates/cli/web/x.js"), None);
        assert_eq!(readme_version(README, "macroquad"), Some("0.4.16"));
        assert_eq!(readme_version(README, "quad-snd"), Some("0.2.8"));
        assert_eq!(readme_version(README, "miniquad"), None);
    }

    #[test]
    fn an_exact_pin_equal_to_the_vendored_row_passes() {
        for (name, manifest) in [
            ("macroquad", ROOT),
            ("quad-snd", APP),
            ("sapp-jsutils", APP),
        ] {
            let seen = check_pin(pin(name), manifest, NOTICES_TEXT, README);
            assert!(seen.is_empty(), "{name}: {seen:?}");
        }
    }

    #[test]
    fn a_loose_requirement_fails() {
        let loose = ROOT.replace("=0.4.16", "0.4");
        assert_eq!(
            check_pin(pin("macroquad"), &loose, NOTICES_TEXT, README),
            vec![
                "Cargo.toml:2: `macroquad` requires \"0.4\"; pin it exactly (\"=x.y.z\"): the \
                 vendored JS in crates/cli/web/ is one version's, and a game's own lock would \
                 take another"
                    .to_string()
            ]
        );
        let caret = APP.replace("=0.1.7", "^0.1.7");
        assert_eq!(
            check_pin(pin("sapp-jsutils"), &caret, NOTICES_TEXT, README).len(),
            1
        );
        let missing = check_pin(pin("quad-snd"), "[dependencies]\n", NOTICES_TEXT, README);
        assert_eq!(missing.len(), 1);
        assert!(missing[0].starts_with("crates/app/Cargo.toml: names no `quad-snd`"));
    }

    #[test]
    fn an_exact_pin_of_another_version_fails_against_both_rows() {
        let other = ROOT.replace("=0.4.16", "=0.4.17");
        assert_eq!(
            check_pin(pin("macroquad"), &other, NOTICES_TEXT, README),
            vec![
                "Cargo.toml:2: `macroquad` is pinned at 0.4.17, but crates/cli/web/README.md \
                 says the vendored JS is from 0.4.16: re-vendor it, or move both"
                    .to_string(),
                "Cargo.toml:2: `macroquad` is pinned at 0.4.17, but crates/cli/src/notices.rs's \
                 row says crates/cli/web/mq_js_bundle.js is from 0.4.16: re-vendor it, or move \
                 both"
                    .to_string(),
            ]
        );
        // quad-snd has no row of its own; the README's line holds it.
        let snd = APP.replace("=0.2.8", "=0.2.9");
        assert_eq!(
            check_pin(pin("quad-snd"), &snd, NOTICES_TEXT, README),
            vec![
                "crates/app/Cargo.toml:3: `quad-snd` is pinned at 0.2.9, but \
                 crates/cli/web/README.md says the vendored JS is from 0.2.8: re-vendor it, \
                 or move both"
                    .to_string()
            ]
        );
    }

    #[test]
    fn a_readme_or_notices_without_the_row_fails() {
        let seen = check_pin(pin("sapp-jsutils"), APP, "", "");
        assert_eq!(
            seen,
            vec![
                "crates/cli/web/README.md: has no `Pinned:` line naming `sapp-jsutils = \
                 \"=0.1.7\"`"
                    .to_string(),
                "crates/cli/src/notices.rs: has no row with a version for \
                 crates/cli/web/sapp_jsutils.js"
                    .to_string(),
            ]
        );
    }

    const REGISTER_TEXT: &str = "\
# Register

## Workarounds

| File | Marker | What | Added | Removed | Test |
|---|---|---|---|---|---|
| `crates/app/src/drops.rs` | `\"MINIQUADAPP\"` | a | b | c | d |

## Plugins

| Plugin | Rust side | Passes |
|---|---|---|
| `crates/cli/web/mq_js_bundle.js` | none: vendored | no |
| `crates/cli/web/storage.js` | `crates/app/src/storage/web.rs` | no |
| `crates/cli/web/page-files.js` | `crates/app/src/page.rs` | yes |

## Later

| `not/a/row.rs` | `x` |
";

    /// A fixture tree: path, text.
    fn tree() -> Vec<(String, String)> {
        let sapp_use = format!("fn f() -> {SAPP}::JsObject {{ todo!() }}\n");
        [
            (
                "crates/app/src/drops.rs",
                "const C: &str = \"MINIQUADAPP\";\n",
            ),
            (
                "crates/cli/web/mq_js_bundle.js",
                "miniquad_add_plugin({});\n",
            ),
            (
                "crates/cli/web/storage.js",
                "miniquad_add_plugin({ name: 's' });\n",
            ),
            (
                "crates/cli/web/page-files.js",
                "miniquad_add_plugin({ name: 'p' });\n",
            ),
            ("crates/cli/web/index.html", "miniquad_add_plugin\n"),
            ("crates/cli/web/node/x.js", "miniquad_add_plugin\n"),
            ("crates/cli/web/languages_note.js", "// no plugin\n"),
            ("crates/app/src/storage/web.rs", "// bytes at a pointer\n"),
            ("crates/app/src/page.rs", sapp_use.as_str()),
            (
                "crates/cli/src/web.rs",
                "include_str!(\"../web/sapp_jsutils.js\");\n",
            ),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_string(), text.to_string()))
        .collect()
    }

    fn run_on(register: &str, tree: &[(String, String)]) -> Vec<String> {
        let files: Vec<String> = tree.iter().map(|(path, _)| path.clone()).collect();
        check_register(register, &files, |path| {
            tree.iter()
                .find(|(p, _)| p == path)
                .map(|(_, text)| text.clone())
        })
    }

    #[test]
    fn a_register_that_matches_its_files_passes() {
        let seen = run_on(REGISTER_TEXT, &tree());
        assert!(seen.is_empty(), "{seen:#?}");
    }

    #[test]
    fn a_missing_marker_fails_with_its_file_named() {
        let mut tree = tree();
        tree[0].1 = "const C: &str = \"WINITAPP\";\n".to_string();
        assert_eq!(
            run_on(REGISTER_TEXT, &tree),
            vec![
                "crates/app/WORKAROUNDS.md:7: `crates/app/src/drops.rs` no longer holds \
                 `\"MINIQUADAPP\"`: the workaround moved (move its row with it) or was \
                 removed (take its row out)"
                    .to_string()
            ]
        );
        tree.remove(0);
        assert_eq!(
            run_on(REGISTER_TEXT, &tree),
            vec![
                "crates/app/WORKAROUNDS.md:7: `crates/app/src/drops.rs` doesn't exist".to_string()
            ]
        );
    }

    #[test]
    fn an_unlisted_plugin_fails_with_its_file_named() {
        let mut tree = tree();
        tree.push((
            "crates/cli/web/clock.js".to_string(),
            "miniquad_add_plugin({ name: 'clock' });\n".to_string(),
        ));
        assert_eq!(
            run_on(REGISTER_TEXT, &tree),
            vec![
                "crates/cli/web/clock.js: calls `miniquad_add_plugin` but has no row in \
                 crates/app/WORKAROUNDS.md's `## Plugins` table: add it, with its Rust side"
                    .to_string()
            ]
        );
    }

    #[test]
    fn a_listed_plugin_that_no_longer_is_one_fails() {
        let mut tree = tree();
        tree[2].1 = "// moved to wasm-bindgen\n".to_string();
        assert_eq!(
            run_on(REGISTER_TEXT, &tree),
            vec![
                "crates/app/WORKAROUNDS.md:14: `crates/cli/web/storage.js` no longer calls \
                 `miniquad_add_plugin`: take its row out"
                    .to_string()
            ]
        );
    }

    #[test]
    fn an_unlisted_sapp_jsutils_file_fails_with_its_file_named() {
        let mut tree = tree();
        tree.push((
            "crates/app/src/clock.rs".to_string(),
            format!("use {SAPP}::JsObject;\n"),
        ));
        tree.push((
            "crates/app/src/old.rs".to_string(),
            format!("extern crate {SAPP};\n"),
        ));
        tree.push((
            "crates/app/src/renamed.rs".to_string(),
            format!("use {SAPP} as js;\nfn f() -> js::JsObject {{ todo!() }}\n"),
        ));
        // Outside `crates/`, and the JS file's name alone, never count.
        tree.push((
            "examples/x.rs".to_string(),
            format!("use {SAPP}::JsObject;\n"),
        ));
        tree.push((
            "crates/cli/src/shell.rs".to_string(),
            format!("include_str!(\"../web/{SAPP}.js\"); // `{SAPP}.js`'s objects\n"),
        ));
        let seen = run_on(REGISTER_TEXT, &tree);
        let tail = "names the `sapp_jsutils` crate, which no new code uses (ADR-0136 §13 \
                    moves every plugin off it): pass strings and bytes at a pointer and a \
                    length, as `crates/app/src/storage/web.rs` does";
        assert_eq!(
            seen,
            vec![
                format!("crates/app/src/clock.rs: {tail}"),
                format!("crates/app/src/old.rs: {tail}"),
                format!("crates/app/src/renamed.rs: {tail}"),
            ]
        );
    }

    #[test]
    fn a_plugin_marked_no_may_not_name_sapp_jsutils() {
        let mut tree = tree();
        tree[7].1 = format!("use {SAPP}::JsObject;\n");
        let seen = run_on(REGISTER_TEXT, &tree);
        assert_eq!(seen.len(), 1, "{seen:#?}");
        assert!(seen[0].starts_with("crates/app/src/storage/web.rs: names the"));
    }

    #[test]
    fn a_malformed_row_or_a_missing_table_fails() {
        let register = "## Workarounds\n\n| File | Marker |\n|---|---|\n| drops.rs | x |\n\n\
                        ## Plugins\n\n| P | R | S |\n|---|---|---|\n\
                        | `crates/cli/web/storage.js` | `crates/app/src/gone.rs` | maybe |\n";
        let tree: Vec<(String, String)> = tree()
            .into_iter()
            .filter(|(path, _)| {
                !path.ends_with("mq_js_bundle.js") && !path.ends_with("page-files.js")
            })
            .collect();
        assert_eq!(
            run_on(register, &tree),
            vec![
                "crates/app/WORKAROUNDS.md:5: a workaround's row starts with its file and its \
                 marker, each in backticks"
                    .to_string(),
                "crates/app/WORKAROUNDS.md:11: `crates/app/src/gone.rs` doesn't exist".to_string(),
                "crates/app/WORKAROUNDS.md:11: whether it passes `sapp_jsutils` objects is \
                 `yes` or `no`, not `maybe`"
                    .to_string(),
                "crates/app/src/page.rs: names the `sapp_jsutils` crate, which no new code \
                 uses (ADR-0136 §13 moves every plugin off it): pass strings and bytes at a \
                 pointer and a length, as `crates/app/src/storage/web.rs` does"
                    .to_string(),
            ]
        );
        assert_eq!(
            run_on("# Nothing\n", &[]),
            vec!["crates/app/WORKAROUNDS.md: has no `## Workarounds` table".to_string()]
        );
    }
}
