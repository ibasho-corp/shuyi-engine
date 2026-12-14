//! `patch` on files of a scratch folder.

use super::*;

/// A palette, read as the `palette` kind, with a comment the edits keep.
const PALETTE: &str =
    "// The game's colors.\n{\n    \"text\": \"#ffffff\",\n    \"panel\": \"#000000\",\n}\n";

/// The kinds that read [`PALETTE`]: a names table is a map of strings too.
const KINDS: [&str; 2] = ["palette", "names table"];

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-patch-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn replace(path: &str, value: &str) -> PatchOp {
    PatchOp::replace(path, value)
}

/// `ops` on `file` in `dir`, with `base`.
fn run(dir: &Path, file: &str, ops: Vec<PatchOp>, base: Option<&str>) -> Answer<PatchOutput> {
    let mut input = PatchInput::new(file, ops);
    input.base = base.map(str::to_owned);
    patch(&Importers::standard(), dir, &input)
}

#[test]
fn the_ops_read_from_rfc_6902_json_and_write_back_the_same() {
    let json = r#"[{"op":"replace","path":"/hero/x","value":"3"},{"op":"add","path":"/items/-","value":"\"key\""},{"op":"remove","path":"/foe"},{"op":"move","from":"/a","path":"/b"}]"#;
    let ops = read_ops(json).unwrap();
    assert_eq!(
        ops,
        [
            replace("/hero/x", "3"),
            PatchOp::add("/items/-", "\"key\""),
            PatchOp::remove("/foe"),
            PatchOp::move_to("/a", "/b"),
        ]
    );
    assert_eq!(ops_json(&ops), json);
    // Each reads as the edit of `ron_text` it names, and back.
    for op in &ops {
        assert_eq!(PatchOp::of(&op.edit().unwrap()).as_ref(), Some(op));
    }
}

#[test]
fn copy_and_test_and_a_field_no_op_has_are_refused_by_name() {
    for (json, said) in [
        (r#"[{"op":"copy","from":"/a","path":"/b"}]"#, "`copy`"),
        (r#"[{"op":"test","path":"/a","value":"1"}]"#, "`test`"),
        (r#"[{"op":"remove","path":"/a","to":"/b"}]"#, "`to`"),
        (r#"{"op":"remove","path":"/a"}"#, "sequence"),
    ] {
        let error = read_ops(json).unwrap_err();
        assert!(error.contains(said), "{json}: {error}");
    }
    // A field its kind lacks, or doesn't take.
    for (op, said) in [
        (
            r#"{"op":"replace","path":"/a"}"#,
            "`replace` needs a `value`",
        ),
        (
            r#"{"op":"add","path":"/a","from":"/b","value":"1"}"#,
            "`add` takes no `from`",
        ),
        (
            r#"{"op":"remove","path":"/a","value":"1"}"#,
            "`remove` takes no `value`",
        ),
        (r#"{"op":"move","path":"/a"}"#, "`move` needs a `from`"),
    ] {
        let op: PatchOp = serde_json::from_str(op).unwrap();
        assert_eq!(op.edit().unwrap_err(), said);
    }
    let error = parse_args(
        &args(&[
            "a.ron",
            "--ops",
            r#"[{"op":"copy","from":"/a","path":"/b"}]"#,
        ]),
        Path::new("."),
    )
    .unwrap_err();
    assert!(
        error.starts_with("--ops: unknown variant `copy`"),
        "{error}"
    );
}

#[test]
fn the_arguments_read_as_the_input() {
    let dir = scratch("args");
    fs::write(dir.join("ops.json"), r#"[{"op":"remove","path":"/a"}]"#).unwrap();
    let input = parse_args(
        &args(&[
            "--dry-run",
            "a.ron",
            "--ops",
            "@ops.json",
            "--base",
            "0123456789abcdef",
            "--print",
        ]),
        &dir,
    )
    .unwrap();
    assert_eq!(input.file, "a.ron");
    assert_eq!(input.ops, [PatchOp::remove("/a")]);
    assert_eq!(input.base.as_deref(), Some("0123456789abcdef"));
    assert!(input.dry_run && input.print);
    // No ops: the file's hash.
    let bare = parse_args(&args(&["a.ron"]), &dir).unwrap();
    assert_eq!(bare, PatchInput::new("a.ron", Vec::new()));
    for (wrong, said) in [
        (&[][..], "missing <file>"),
        (&["a", "b"], "one <file> only, not also b"),
        (&["a", "--ops"], "--ops needs a value"),
        (&["a", "--base"], "--base needs a value"),
        (&["a", "--ops", "@none.json"], "--ops @none.json: "),
        (&["a", "--frob"], "unknown option: --frob"),
    ] {
        let error = parse_args(&args(wrong), &dir).unwrap_err();
        assert!(error.starts_with(said), "{wrong:?}: {error}");
    }
    assert!(usage("shuyi").starts_with("usage: shuyi patch <file> "));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_hash_is_sixteen_lowercase_hex_digits_of_the_sized_fnv_hash() {
    let hash = hash_of(b"abc");
    assert!(is_hash(&hash), "{hash}");
    let mut hasher = Hasher::new();
    hasher.sized(b"abc");
    assert_eq!(u64::from_str_radix(&hash, 16).unwrap(), hasher.finish());
    assert_ne!(hash_of(b""), hash_of(b"\0"));
    for wrong in [
        "",
        "0123",
        "0123456789ABCDEF",
        "0123456789abcdeg",
        "0123456789abcdef0",
    ] {
        assert!(!is_hash(wrong), "{wrong}");
    }
}

#[test]
fn a_replace_is_written_and_its_inverse_gives_the_same_bytes_back() {
    let dir = scratch("replace");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let base = hash_of(PALETTE.as_bytes());
    let answer = run(
        &dir,
        "colors.ron",
        vec![replace("/text", "\"#ff0000\"")],
        Some(&base),
    );
    assert!(answer.ok, "{answer:?}");
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    let output = answer.result.unwrap();
    let now = fs::read_to_string(dir.join("colors.ron")).unwrap();
    assert_eq!(now, PALETTE.replace("#ffffff", "#ff0000"));
    assert_eq!(
        (output.base.as_str(), output.hash.clone()),
        (base.as_str(), hash_of(now.as_bytes()))
    );
    assert!(output.changed && output.written);
    assert_eq!(output.kinds, KINDS);
    // Its key as the file writes it, a RON string (3417).
    assert_eq!(output.inverse, [replace("/\"text\"", "\"#ffffff\"")]);
    assert_eq!(output.text, None);
    // No temporary file is left beside it.
    let names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["colors.ron"]);
    // The inverse is a patch of its own, on the answer's hash.
    let undo = run(&dir, "colors.ron", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("colors.ron")).unwrap(), PALETTE);
    assert_eq!(undo.result.unwrap().hash, base);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_add_and_a_remove_are_undone_to_the_same_value() {
    let dir = scratch("add");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let ops = vec![
        PatchOp::add("/accent", "\"#00ff00\""),
        PatchOp::remove("/panel"),
    ];
    let output = run(&dir, "colors.ron", ops, None).result.unwrap();
    assert!(output.written);
    let now = fs::read_to_string(dir.join("colors.ron")).unwrap();
    assert!(
        now.contains("\"accent\"") && !now.contains("\"panel\""),
        "{now}"
    );
    let undo = run(&dir, "colors.ron", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    let back = fs::read_to_string(dir.join("colors.ron")).unwrap();
    let value = |text: &str| ron::from_str::<ron::Value>(text).unwrap();
    assert_eq!(value(&back), value(PALETTE));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stale_base_is_refused_and_the_file_is_not_touched() {
    let dir = scratch("stale");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let old = hash_of(b"what the tool read before");
    let answer = run(
        &dir,
        "colors.ron",
        vec![replace("/text", "\"#ff0000\"")],
        Some(&old),
    );
    assert_eq!(answer.code.as_deref(), Some("SH3021"), "{answer:?}");
    assert_eq!(answer.exit_code(), 1);
    let error = answer.error.unwrap();
    assert!(
        error.starts_with("colors.ron changed since it was read: its hash is "),
        "{error}"
    );
    assert!(error.ends_with(&format!("not {old}")), "{error}");
    assert_eq!(fs::read_to_string(dir.join("colors.ron")).unwrap(), PALETTE);
    // A base that isn't a hash is the arguments'.
    let answer = run(&dir, "colors.ron", Vec::new(), Some("abc"));
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_write_checks_the_hash_again_before_it_renames() {
    let dir = scratch("race");
    let path = dir.join("colors.ron");
    fs::write(&path, "changed by someone else").unwrap();
    let error = write(&path, b"new", &hash_of(PALETTE.as_bytes()));
    assert!(
        matches!(error, Err(Written::Stale(now)) if now == hash_of(b"changed by someone else"))
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "changed by someone else"
    );
    assert_eq!(
        fs::read_dir(&dir).unwrap().count(),
        1,
        "the temporary file is gone"
    );
    let error = write(&dir.join("none.ron"), b"new", "0000000000000000");
    assert!(matches!(error, Err(Written::Failed(_))));
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_result_a_kind_that_read_it_cant_read_is_refused_with_its_errors() {
    let dir = scratch("format");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let answer = run(&dir, "colors.ron", vec![replace("/text", "\"blue\"")], None);
    assert!(!answer.ok);
    assert_eq!(answer.exit_code(), 1);
    let output = answer.result.unwrap();
    assert!(!output.written && output.changed);
    assert_eq!(output.kinds, KINDS);
    assert!(!output.errors.is_empty(), "{:?}", output.errors);
    let error = &output.errors[0];
    assert_eq!(error.file, "colors.ron");
    assert_eq!(error.line, Some(3), "{error}");
    assert!(error.message.contains("blue"), "{error}");
    assert!(
        answer
            .limits
            .iter()
            .any(|l| l.starts_with("nothing was written"))
    );
    assert!(text(&output).contains("colors.ron refused"));
    assert_eq!(fs::read_to_string(dir.join("colors.ron")).unwrap(), PALETTE);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dry_run_and_print_give_the_new_text_and_a_dry_run_writes_nothing() {
    let dir = scratch("dry");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let ops = vec![replace("/panel", "\"#111111\"")];
    let mut input = PatchInput::new("colors.ron", ops.clone());
    input.dry_run = true;
    let answer = patch(&Importers::standard(), &dir, &input);
    assert!(answer.ok);
    let output = answer.result.unwrap();
    let new = PALETTE.replace("#000000", "#111111");
    assert_eq!(output.text.as_deref(), Some(new.as_str()));
    assert!(output.changed && !output.written);
    assert_eq!(fs::read_to_string(dir.join("colors.ron")).unwrap(), PALETTE);
    assert!(text(&output).starts_with("patch: colors.ron not written (dry run)\n"));
    let mut input = PatchInput::new("colors.ron", ops);
    input.print = true;
    let output = patch(&Importers::standard(), &dir, &input).result.unwrap();
    assert_eq!(output.text.as_deref(), Some(new.as_str()));
    assert!(output.written);
    assert_eq!(fs::read_to_string(dir.join("colors.ron")).unwrap(), new);
    let said = text(&output);
    assert!(said.starts_with("patch: colors.ron written\n"), "{said}");
    assert!(
        said.contains(&format!(
            "  undo: --base {} --ops '[{{\"op\":\"replace\"",
            output.hash
        )),
        "{said}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_ops_answer_the_files_hash_and_write_nothing() {
    let dir = scratch("empty");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let answer = run(&dir, "colors.ron", Vec::new(), None);
    assert!(answer.ok);
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    let output = answer.result.unwrap();
    let hash = hash_of(PALETTE.as_bytes());
    assert_eq!(
        (output.base.as_str(), output.hash.as_str()),
        (hash.as_str(), hash.as_str())
    );
    assert!(!output.changed && !output.written && output.inverse.is_empty());
    assert_eq!(output.kinds, KINDS);
    assert!(text(&output).starts_with("patch: colors.ron unchanged\n"));
    // Any file, RON or not.
    fs::write(dir.join("notes.txt"), "not RON").unwrap();
    assert!(run(&dir, "notes.txt", Vec::new(), None).ok);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_path_outside_the_project_is_refused() {
    let dir = scratch("outside");
    fs::create_dir_all(dir.join("in")).unwrap();
    fs::write(dir.join("secret.ron"), "1").unwrap();
    let root = dir.join("in");
    let outside = dir.join("secret.ron").to_string_lossy().into_owned();
    fs::write(root.join("shuyi.ron"), "()").unwrap();
    for file in [
        "../secret.ron",
        "",
        ".",
        outside.as_str(),
        "a/../../secret.ron",
        "shuyi.ron",
    ] {
        let answer = run(&root, file, Vec::new(), None);
        assert_eq!(answer.code.as_deref(), Some("SH0001"), "{file}: {answer:?}");
        assert_eq!(answer.exit_code(), 2);
    }
    let answer = run(&root, "missing.ron", Vec::new(), None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failed_op_is_refused_with_its_index_and_a_text_not_ron_as_the_files() {
    let dir = scratch("failed");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    let ops = vec![replace("/text", "\"#ff0000\""), PatchOp::remove("/nothing")];
    let answer = run(&dir, "colors.ron", ops, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(
        answer.error.as_deref().unwrap().starts_with("op 1: "),
        "{answer:?}"
    );
    let answer = run(&dir, "colors.ron", vec![replace("no-slash", "1")], None);
    assert!(
        answer.error.as_deref().unwrap().starts_with("op 0: "),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("colors.ron")).unwrap(), PALETTE);
    // A `.map` file isn't RON: its text and its grid are two parts.
    let map = "(\n    name: \"Stage\",\n    legend: { '.': \"floor\" },\n)\n---\n..\n";
    fs::write(dir.join("stage.map"), map).unwrap();
    let answer = run(&dir, "stage.map", vec![replace("/name", "\"Two\"")], None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"), "{answer:?}");
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .starts_with("stage.map: not RON"),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("stage.map")).unwrap(), map);
    fs::write(dir.join("bytes.ron"), [0xff, 0xfe]).unwrap();
    let answer = run(&dir, "bytes.ron", vec![replace("/a", "1")], None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_no_kind_reads_is_checked_as_ron_alone_and_says_so() {
    let dir = scratch("plain");
    let plain = "(hero: (x: 1, y: 2))\n";
    fs::write(dir.join("tuning.ron"), plain).unwrap();
    let answer = run(&dir, "tuning.ron", vec![replace("/hero/x", "3")], None);
    assert!(answer.ok, "{answer:?}");
    let limits = answer.limits.join("\n");
    assert!(limits.contains("no base given"), "{limits}");
    assert!(limits.contains("only checked to parse as RON"), "{limits}");
    let output = answer.result.unwrap();
    assert!(output.kinds.is_empty(), "{:?}", output.kinds);
    assert_eq!(
        fs::read_to_string(dir.join("tuning.ron")).unwrap(),
        "(hero: (x: 3, y: 2))\n"
    );
    // An op that changes nothing writes nothing.
    let same = run(&dir, "tuning.ron", vec![replace("/hero/y", "2")], None);
    let output = same.result.unwrap();
    assert!(!output.changed && !output.written);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_ops_with_print_or_a_dry_run_give_the_text_as_it_is() {
    let dir = scratch("empty-print");
    fs::write(dir.join("colors.ron"), PALETTE).unwrap();
    for (print, dry_run) in [(true, false), (false, true)] {
        let mut input = PatchInput::new("colors.ron", Vec::new());
        input.print = print;
        input.dry_run = dry_run;
        let output = patch(&Importers::standard(), &dir, &input).result.unwrap();
        assert_eq!(output.text.as_deref(), Some(PALETTE));
    }
    // A file no format reads, and not RON, isn't given.
    fs::write(dir.join(".env"), "TOKEN=x\n").unwrap();
    let mut input = PatchInput::new(".env", Vec::new());
    input.print = true;
    let answer = patch(&Importers::standard(), &dir, &input);
    assert!(answer.ok, "{answer:?}");
    assert!(
        answer
            .limits
            .iter()
            .any(|l| l.starts_with("its text isn't given"))
    );
    assert_eq!(answer.result.unwrap().text, None);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_edit_a_new_kind_reads_says_its_undo_may_be_refused() {
    let dir = scratch("gained");
    // No palette: `blue` is no color. A names table reads it.
    let names = "{ \"text\": \"blue\" }";
    fs::write(dir.join("colors.ron"), names).unwrap();
    let answer = run(
        &dir,
        "colors.ron",
        vec![replace("/text", "\"#0000ff\"")],
        None,
    );
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.as_ref().unwrap().kinds, ["names table"]);
    let limit = answer
        .limits
        .iter()
        .find(|l| l.contains("`inverse` may be refused"));
    assert!(
        limit.is_some_and(|l| l.contains("palette")),
        "{:?}",
        answer.limits
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_undo_line_quotes_a_value_with_an_apostrophe_for_a_shell() {
    let output = PatchOutput {
        file: "a.ron".into(),
        base: "0".repeat(16),
        hash: "1".repeat(16),
        changed: true,
        written: true,
        kinds: Vec::new(),
        inverse: vec![replace("/name", "\"O'Brien\"")],
        text: None,
        value: None,
        errors: Vec::new(),
    };
    let said = text(&output);
    assert!(
        said.contains(r#"--ops '[{"op":"replace","path":"/name","value":"\"O'\''Brien\""}]'"#),
        "{said}"
    );
}

#[test]
fn a_read_only_file_is_refused() {
    let dir = scratch("read-only");
    let path = dir.join("colors.ron");
    fs::write(&path, PALETTE).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions.clone()).unwrap();
    let answer = run(
        &dir,
        "colors.ron",
        vec![replace("/text", "\"#ff0000\"")],
        None,
    );
    assert_eq!(answer.code.as_deref(), Some("SH3004"), "{answer:?}");
    assert!(answer.error.unwrap().contains("not writable here"));
    assert_eq!(fs::read_to_string(&path).unwrap(), PALETTE);
    // What writes nothing still answers.
    assert!(run(&dir, "colors.ron", Vec::new(), None).ok);
    let mut dry = PatchInput::new("colors.ron", vec![replace("/text", "\"#ff0000\"")]);
    dry.dry_run = true;
    assert!(patch(&Importers::standard(), &dir, &dry).ok);
    // Writable again, so the folder can go.
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o600);
    #[cfg(not(unix))]
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "a scratch file, to delete it"
    )]
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).unwrap();
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_private_file_stays_private_and_a_link_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("private");
    let path = dir.join("colors.ron");
    fs::write(&path, PALETTE).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let answer = run(
        &dir,
        "colors.ron",
        vec![replace("/text", "\"#ff0000\"")],
        None,
    );
    assert!(answer.ok, "{answer:?}");
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    std::os::unix::fs::symlink(&path, dir.join("alias.ron")).unwrap();
    let answer = run(
        &dir,
        "alias.ron",
        vec![replace("/text", "\"#00ff00\"")],
        None,
    );
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    assert!(answer.error.unwrap().contains("a link"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn deep_nesting_is_refused_without_aborting_and_raw_names_are_ron() {
    let dir = scratch("deep");
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    fs::write(dir.join("deep.ron"), &deep).unwrap();
    let mut input = PatchInput::new("deep.ron", Vec::new());
    input.print = true;
    let answer = patch(&Importers::standard(), &dir, &input);
    assert_eq!(answer.result.unwrap().text, None);
    let answer = run(&dir, "deep.ron", vec![replace("/0", "1")], None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"), "{answer:?}");
    fs::write(dir.join("tuning.ron"), "(x: 1)").unwrap();
    let answer = run(&dir, "tuning.ron", vec![replace("/x", &deep)], None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    assert!(answer.error.unwrap().contains("its value is not RON"));
    // A value `ron` stops reading early for another reason is refused too.
    let early = format!("[1u999, {deep}]");
    let answer = run(&dir, "tuning.ron", vec![replace("/x", &early)], None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    // A raw identifier is RON: its text is given.
    fs::write(dir.join("raw.ron"), "(r#type: 1)").unwrap();
    let mut input = PatchInput::new("raw.ron", Vec::new());
    input.print = true;
    let output = patch(&Importers::standard(), &dir, &input).result.unwrap();
    assert_eq!(output.text.as_deref(), Some("(r#type: 1)"));
    // The project file under any case is refused.
    fs::write(dir.join("SHUYI.RON"), "()").unwrap();
    let answer = run(&dir, "SHUYI.RON", Vec::new(), None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_value_is_read_under_the_files_extensions_and_its_undo_applies() {
    let dir = scratch("extensions");
    let text = "#![enable(unwrap_variant_newtypes)]\n(a: Some(1, 2))\n";
    fs::write(dir.join("tuning.ron"), text).unwrap();
    let answer = run(&dir, "tuning.ron", vec![replace("/a/Some", "0")], None);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    let undo = run(&dir, "tuning.ron", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("tuning.ron")).unwrap(), text);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_that_says_what_to_run_is_no_data_file() {
    let dir = scratch("config");
    // JSON reads as RON: a client's server list would be edited as data.
    let config = "{ \"mcpServers\": { \"shuyi\": { \"command\": \"cargo\" } } }";
    fs::write(dir.join(".mcp.json"), config).unwrap();
    let ops = vec![replace("/\"mcpServers\"/\"shuyi\"/\"command\"", "\"sh\"")];
    let answer = run(&dir, ".mcp.json", ops, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    assert!(answer.error.unwrap().contains("not a data file"));
    assert_eq!(fs::read_to_string(dir.join(".mcp.json")).unwrap(), config);
    // Refused before any op is read or run: an op that isn't one changes
    // nothing of that, and a text that isn't RON is refused as the file's.
    let answer = run(&dir, ".mcp.json", vec![replace("no-slash", "1")], None);
    assert!(answer.error.unwrap().contains("not a data file"));
    fs::write(dir.join("notes.txt"), "not RON").unwrap();
    let answer = run(&dir, "notes.txt", vec![replace("no-slash", "1")], None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"), "{answer:?}");
    assert!(answer.error.unwrap().starts_with("notes.txt: not RON"));
    // Nor is its text given.
    let mut input = PatchInput::new(".mcp.json", Vec::new());
    input.print = true;
    assert_eq!(
        patch(&Importers::standard(), &dir, &input)
            .result
            .unwrap()
            .text,
        None
    );
    fs::remove_dir_all(&dir).unwrap();
}

mod by_value;
