use std::collections::BTreeMap;

use super::*;

/// The checked-in glTF 2.0 (a triangle, written by hand).
const TRIANGLE: &[u8] = include_bytes!("../../../tests/fixtures/blender/triangle.gltf");

/// A machine with these programs' outputs, these files and these
/// folders' names, on `os`.
#[derive(Default)]
struct Machine {
    programs: BTreeMap<String, String>,
    files: Vec<PathBuf>,
    folders: BTreeMap<PathBuf, Vec<String>>,
    os: &'static str,
}

impl Probe for Machine {
    fn output(&self, program: &str, args: &[&str]) -> Option<String> {
        let line = std::iter::once(program)
            .chain(args.iter().copied())
            .collect::<Vec<_>>()
            .join(" ");
        self.programs.get(&line).cloned()
    }

    fn exists(&self, path: &Path) -> bool {
        self.files.iter().any(|file| file == path)
    }

    fn read(&self, _path: &Path) -> Option<String> {
        None
    }

    fn names_in(&self, path: &Path) -> Vec<String> {
        self.folders.get(path).cloned().unwrap_or_default()
    }

    fn files(&self, _path: &Path) -> Option<Vec<String>> {
        Some(Vec::new())
    }

    fn os(&self) -> &str {
        self.os
    }
}

fn windows(versions: &[&str]) -> Machine {
    let foundation = PathBuf::from("C:/Program Files/Blender Foundation");
    Machine {
        folders: BTreeMap::from([(foundation, versions.iter().map(|&v| v.to_owned()).collect())]),
        os: "windows",
        ..Machine::default()
    }
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|&w| w.to_owned()).collect()
}

#[test]
fn shuyi_ron_first_then_path_then_the_newest_install() {
    let mut machine = windows(&["Blender 4.2", "Blender 4.10", "Blender 5.3", "notes"]);
    let installed = |v: &str| {
        PathBuf::from(format!(
            "C:/Program Files/Blender Foundation/{v}/blender.exe"
        ))
    };
    machine.files = vec![installed("Blender 4.2"), installed("Blender 4.10")];
    // 5.3's folder holds no program: the next newest, 4.10 before 4.2.
    assert_eq!(find(&machine, None), Ok(installed("Blender 4.10")));
    machine
        .programs
        .insert("blender --version".to_owned(), "Blender 4.0.2\n".to_owned());
    assert_eq!(find(&machine, None), Ok(PathBuf::from("blender")));
    let pinned = PathBuf::from("D:/game/tools/blender.exe");
    let error = find(&machine, Some(&pinned)).unwrap_err();
    assert!(error.contains("which isn't there"), "{error}");
    machine.files.push(pinned.clone());
    assert_eq!(find(&machine, Some(&pinned)), Ok(pinned));
}

#[test]
fn each_system_has_its_install_folders_and_none_found_says_so() {
    let steam = PathBuf::from("C:/Program Files (x86)/Steam/steamapps/common/Blender/blender.exe");
    let mut machine = windows(&[]);
    assert_eq!(install_paths(&machine), std::slice::from_ref(&steam));
    machine.files.push(steam.clone());
    assert_eq!(find(&machine, None), Ok(steam));
    let mac = Machine {
        os: "macos",
        ..Machine::default()
    };
    assert_eq!(
        install_paths(&mac),
        [PathBuf::from(
            "/Applications/Blender.app/Contents/MacOS/Blender"
        )]
    );
    let linux = Machine {
        os: "linux",
        ..Machine::default()
    };
    assert_eq!(install_paths(&linux).len(), 2);
    assert_eq!(
        find(&linux, None),
        Err("no Blender: none on PATH, nor in the usual install folders".to_owned())
    );
}

#[test]
fn the_version_is_the_first_line_it_prints() {
    let mut machine = Machine::default();
    machine.programs.insert(
        "blender --version".to_owned(),
        "\nBlender 5.3.0\n\tbuild date: 2026-11-02\n".to_owned(),
    );
    assert_eq!(
        version(&machine, Path::new("blender")).as_deref(),
        Some("Blender 5.3.0")
    );
    assert_eq!(version(&Machine::default(), Path::new("blender")), None);
}

#[test]
fn a_script_promises_files_under_out() {
    let script =
        "# Walls.\n# shuyi-output: walls.glb\nimport sys\n  #   shuyi-output:  parts\\door.gltf \n";
    assert_eq!(
        promises(script),
        Ok(vec![
            (2, "walls.glb".to_owned()),
            (4, "parts/door.gltf".to_owned())
        ])
    );
    assert_eq!(promises("print('no promise')\n"), Ok(Vec::new()));
    for bad in ["../up.glb", "/abs.glb", "", "a/../b.glb"] {
        let error = promises(&format!("x = 1\n# shuyi-output: {bad}\n")).unwrap_err();
        assert!(error.starts_with("line 2: "), "{bad}: {error}");
    }
}

#[test]
fn the_log_gives_tracebacks_errors_and_warnings() {
    let log = [
        "Blender 5.3.0 (hash 1234)",
        "Read prefs: factory settings",
        "Traceback (most recent call last):",
        "  File \"C:\\game\\art\\robot.py\", line 14, in <module>",
        "    make(mesh)",
        "  File \"C:\\game\\art\\helpers.py\", line 3, in make",
        "    raise ValueError(\"no mesh\")",
        "ValueError: no mesh",
        "Error: Python: script failed",
        "WARNING: the exporter skipped an empty mesh",
        "Warn (bpy.rna): deprecated",
        "Errors are fine in a word: errorless",
        "Blender quit",
    ];
    let (problems, warnings) = read_log(&log, "art/robot.py");
    let read: Vec<(Option<u32>, &str)> = problems
        .iter()
        .map(|p| (p.line, p.message.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            (Some(14), "ValueError: no mesh"),
            (None, "Error: Python: script failed")
        ]
    );
    assert!(problems.iter().all(|p| p.file == "art/robot.py"
        && p.code.as_deref() == Some("SH3024")
        && p.help.is_some()));
    assert_eq!(
        warnings,
        [
            "WARNING: the exporter skipped an empty mesh",
            "Warn (bpy.rna): deprecated"
        ]
    );
    // A traceback cut short still counts, at no line of the script.
    let (problems, _) = read_log(&["Traceback (most recent call last):"], "s.py");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, None);
    assert_eq!(problems[0].message, "a Python traceback");
}

/// A `.glb` of `length` bytes whose header says `version` and `said`.
fn glb(magic: [u8; 4], version: u32, said: u32, length: usize) -> Vec<u8> {
    let mut bytes = magic.to_vec();
    bytes.extend(version.to_le_bytes());
    bytes.extend(said.to_le_bytes());
    bytes.resize(length, 0);
    bytes
}

#[test]
fn the_checked_in_gltf_reads_as_gltf_2() {
    assert_eq!(gltf_2(TRIANGLE, false), Ok(()));
    let json: serde_json::Value = serde_json::from_slice(TRIANGLE).unwrap();
    assert_eq!(json["meshes"][0]["name"], "triangle");
    // As a `.glb`, it has no binary header.
    let error = gltf_2(TRIANGLE, true).unwrap_err();
    assert!(
        error.starts_with("no glTF 2.0 header: it starts `{"),
        "{error}"
    );
}

#[test]
fn a_gltf_that_isnt_2_0_says_why() {
    assert_eq!(gltf_2(&glb(*b"glTF", 2, 20, 20), true), Ok(()));
    let cases: [(Vec<u8>, &str); 4] = [
        (glb(*b"glTF", 1, 20, 20), "its header says version 1, not 2"),
        (
            glb(*b"glTF", 2, 64, 20),
            "its header says 64 bytes, and the file has 20",
        ),
        (
            glb(*b"PK\x03\x04", 2, 20, 20),
            "no glTF 2.0 header: it starts `PK\\u{3}\\u{4}`, not `glTF`",
        ),
        (
            b"glTF".to_vec(),
            "no glTF 2.0 header: 4 bytes, fewer than its 12",
        ),
    ];
    for (bytes, why) in cases {
        assert_eq!(gltf_2(&bytes, true), Err(why.to_owned()));
    }
    assert_eq!(
        gltf_2(br#"{"asset":{"version":"1.0"}}"#, false),
        Err("its `asset.version` is \"1.0\", not \"2.0\"".to_owned())
    );
    assert_eq!(
        gltf_2(br#"{"asset":{}}"#, false),
        Err("it has no `asset.version`".to_owned())
    );
    assert!(
        gltf_2(b"glTF\x02", false)
            .unwrap_err()
            .starts_with("not glTF's JSON")
    );
    assert_eq!(gltf_kind("a/B.GLB"), Some(true));
    assert_eq!(gltf_kind("a.gltf"), Some(false));
    assert_eq!(gltf_kind("a.png"), None);
}

#[test]
fn run_then_the_script_then_out_and_seed() {
    let input = parse_args(&args(&["run", "art/robot.py", "--seed", "7", "--out", "o"])).unwrap();
    assert_eq!(
        (input.script.as_str(), input.out.as_deref(), input.seed),
        ("art/robot.py", Some("o"), Some(7))
    );
    let input = parse_args(&args(&["run", "s.py"])).unwrap();
    assert_eq!((input.out, input.seed), (None, None));
    for (wrong, why) in [
        (&[][..], "blender run <script.py>"),
        (
            &["make", "s.py"][..],
            "no blender command make: the command is `run`",
        ),
        (&["run"][..], "a Blender script (.py)"),
        (&["run", "a.py", "b.py"][..], "one script"),
        (
            &["run", "s.py", "--seed", "x"][..],
            "--seed: a whole number, not x",
        ),
        (&["run", "s.py", "--out"][..], "--out needs a value"),
        (
            &["run", "s.py", "--out", "a", "--out", "b"][..],
            "--out given twice",
        ),
        (&["run", "s.py", "--wav", "a"][..], "no flag --wav"),
    ] {
        assert_eq!(parse_args(&args(wrong)), Err(why.to_owned()), "{wrong:?}");
    }
}

#[test]
fn a_scripts_name_is_read_at_either_slash_on_any_system() {
    assert_eq!(file_name("C:\\game\\art\\robot.py"), "robot.py");
    assert_eq!(file_name("/home/you/game/art/robot.py"), "robot.py");
    assert_eq!(file_name("art/robot.py"), "robot.py");
    assert_eq!(file_name("robot.py"), "robot.py");
    let frame = "  File \"/tmp/x/robot.py\", line 9, in <module>";
    assert_eq!(frame_line(frame, "robot.py"), Some(9));
    assert_eq!(frame_line(frame, "other.py"), None);
}

#[test]
fn paths_are_shown_from_the_working_folder_with_slashes() {
    assert_eq!(shown("", "a.glb"), "a.glb");
    assert_eq!(shown(".", "a.glb"), "a.glb");
    assert_eq!(shown("art\\out\\", "a.glb"), "art/out/a.glb");
}
