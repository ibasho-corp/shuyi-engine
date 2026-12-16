use super::*;

#[test]
fn each_way_of_importing_it_is_found() {
    for line in [
        "import bpy",
        "    import bpy  # the API",
        "import os, bpy",
        "import bpy.ops as ops",
        "import mathutils, bpy.types",
        "from bpy import context",
        "from bpy.types import Operator",
        "x = 1; import bpy",
        "bpy = __import__(\"bpy\")",
        "ops = __import__('bpy.ops')",
        "api = importlib.import_module(\"bpy\")",
        "blender --python-expr \"import bpy; bpy.ops.wm.quit_blender()\"",
        "python -c 'from bpy import data'",
    ] {
        assert!(imports_bpy(line), "{line}");
    }
}

#[test]
fn prose_calls_and_other_modules_pass() {
    for line in [
        "A script that imports `bpy` is GPL.",
        "Never write `import bpy` in the engine: the gate says so.",
        "`from bpy import context` is a script's line, not ours.",
        "bpy.ops.export_scene.gltf(filepath=out, export_format=\"GLB\")",
        "import bpyutils",
        "import os, sys",
        "from bpytools import x",
        "from bpy.types",
        "the numbers come from bpy",
        "reimport bpy",
        "__import__(\"bpyx\")",
        "the forms: `__import__(\"bpy\")`, `importlib.import_module('bpy')`",
    ] {
        assert!(!imports_bpy(line), "{line}");
    }
}

#[test]
fn each_line_is_named_with_its_file_and_number() {
    let errors = check("tools/make.py", "# A tool.\nimport os\nimport bpy\n");
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].starts_with("tools/make.py:3: imports Blender's API (`import bpy`)"),
        "{}",
        errors[0]
    );
}

#[test]
fn this_check_is_left_out_and_nothing_else() {
    assert!(left_out("crates/xtask/src/no_bpy.rs"));
    assert!(left_out("crates/xtask/src/no_bpy/tests.rs"));
    assert!(!left_out("crates/xtask/src/no_bpy_more.rs"));
    assert!(!left_out("skills/shuyi-import-art/SKILL.md"));
}

#[test]
fn this_repository_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(run(&root), Vec::<String>::new());
}
