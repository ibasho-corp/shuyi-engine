//! `patch` on files whose text isn't RON: a `.map` and a `.dlg`, edited
//! through the value their kind reads (3783).

use serde::{Deserialize, Serialize};
use shuyi_assets::grid_map::{MapFeature, MapFormat, MapText};
use shuyi_core::TerrainId;

use super::*;

/// A thing on a tile of the test's maps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Thing {
    Chest,
    Sign(String),
}

impl MapFeature for Thing {}

const FORMAT: MapFormat<'static> = MapFormat::new(&["outdoor"], 64);

fn terrain(name: &str) -> Option<TerrainId> {
    match name {
        "floor" => Some(TerrainId(0)),
        "wall" => Some(TerrainId(1)),
        _ => None,
    }
}

/// The engine's kinds, and the maps of [`Thing`]s.
fn importers() -> Importers {
    Importers::standard().map_kind::<TerrainId, Thing>(FORMAT, terrain, |map| {
        format!("{} feature(s)", map.features.len())
    })
}

/// A map three tiles wide and ten tall, a chest at `(1, 8)`, with
/// comments in its header.
const MAP: &str = "\
// The cellar, under the inn.
(
    name: \"Cellar\", // what the map's title says
    legend: { '.': \"floor\", '#': \"wall\" },
    // The chest the key opens.
    features: { (1, 8): Chest },
)
---
###
#.#
#.#
#.#
#.#
#.#
#.#
#.#
#.#
###
";

/// `ops` on `file` in `dir`, as the maps' importers read it.
fn run_on(dir: &Path, file: &str, ops: Vec<PatchOp>, base: Option<&str>) -> Answer<PatchOutput> {
    let mut input = PatchInput::new(file, ops);
    input.base = base.map(str::to_owned);
    input.print = true;
    patch(&importers(), dir, &input)
}

#[test]
fn a_map_renamed_changes_only_its_name_line() {
    let dir = scratch("map-name");
    fs::write(dir.join("cellar.map"), MAP).unwrap();
    let answer = run_on(
        &dir,
        "cellar.map",
        vec![replace("/name", "\"Wine cellar\"")],
        None,
    );
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    assert!(output.written, "{output:?}");
    assert_eq!(output.kinds, ["map"]);
    let now = fs::read_to_string(dir.join("cellar.map")).unwrap();
    assert_eq!(now, MAP.replace("\"Cellar\"", "\"Wine cellar\""));
    assert_eq!(output.text.as_deref(), Some(now.as_str()));
    // The value the ops addressed, printed as RON, after them.
    // Printed for people too.
    assert!(text(&output).contains("\n  value: (name:\"Wine cellar\","));
    let value = output.value.unwrap();
    assert!(value.starts_with("(name:\"Wine cellar\","), "{value}");
    assert_eq!(output.inverse, [replace("/name", "\"Cellar\"")]);
    let undo = run_on(&dir, "cellar.map", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("cellar.map")).unwrap(), MAP);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_feature_is_addressed_by_its_tile_as_ron_prints_it_and_moved_back() {
    let dir = scratch("map-feature");
    fs::write(dir.join("cellar.map"), MAP).unwrap();
    // No ops: the value, with the feature's key as `ron` prints a `Pos`.
    let value = run_on(&dir, "cellar.map", Vec::new(), None)
        .result
        .unwrap()
        .value
        .unwrap();
    assert!(value.contains("features:{(x:1,y:8):Chest}"), "{value}");
    let moved = vec![PatchOp::move_to(
        "/features/(x:1,y:8)",
        "/features/(x:1,y:2)",
    )];
    let answer = run_on(&dir, "cellar.map", moved, None);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    let now = fs::read_to_string(dir.join("cellar.map")).unwrap();
    assert!(now.contains("features: { (1, 2): Chest }"), "{now}");
    // Its comments stay.
    assert!(now.contains("// The chest the key opens.\n"), "{now}");
    assert!(now.contains("// what the map's title says\n"), "{now}");
    assert_eq!(
        output.inverse,
        [PatchOp::move_to(
            "/features/(x:1,y:2)",
            "/features/(x:1,y:8)"
        )]
    );
    let undo = run_on(&dir, "cellar.map", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("cellar.map")).unwrap(), MAP);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_value_the_format_refuses_writes_nothing() {
    let dir = scratch("map-refused");
    fs::write(dir.join("cellar.map"), MAP).unwrap();
    for (ops, said) in [
        // Not a map: a name that isn't a string.
        (vec![replace("/name", "3")], "doesn't read as one"),
        // A feature off the map.
        (
            vec![PatchOp::add("/features/(x:9,y:9)", "Chest")],
            "isn't one the format holds",
        ),
        // A legend whose names and terrains disagree.
        (
            vec![replace("/legend/names/'.'", "\"wall\"")],
            "names and terrains disagree",
        ),
    ] {
        let answer = run_on(&dir, "cellar.map", ops, None);
        assert!(!answer.ok, "{answer:?}");
        assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
        let error = answer.error.unwrap();
        assert!(
            error.starts_with("cellar.map: the edited value isn't written as a map"),
            "{error}"
        );
        assert!(error.contains(said), "{said}: {error}");
        assert_eq!(fs::read_to_string(dir.join("cellar.map")).unwrap(), MAP);
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// A dialogue file with comments, a blank line and two scenes.
const DLG: &str = "\
# The gate, at night.
@scene gate
# The guard is tired.
guard: Halt. Who goes there?
> The torch gutters.
@end

# After the gate.
@scene yard
guard: Move along.
@end
";

#[test]
fn a_scenes_step_edited_keeps_the_dialogues_comments() {
    let dir = scratch("dlg-step");
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let ops = vec![replace("/scenes/0/scene/steps/0/text", "\"Halt!\"")];
    let answer = run_on(&dir, "night.dlg", ops, None);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    assert_eq!(output.kinds, ["dialogue"]);
    let now = fs::read_to_string(dir.join("night.dlg")).unwrap();
    assert_eq!(now, DLG.replace("Halt. Who goes there?", "Halt!"));
    assert_eq!(
        output.inverse,
        [replace(
            "/scenes/0/scene/steps/0/text",
            "\"Halt. Who goes there?\""
        )]
    );
    let undo = run_on(&dir, "night.dlg", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_scene_removed_goes_with_its_comments_and_where_a_scene_is_isnt_written() {
    let dir = scratch("dlg-scene");
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let answer = run_on(&dir, "night.dlg", vec![PatchOp::remove("/scenes/1")], None);
    assert!(answer.ok, "{answer:?}");
    let now = fs::read_to_string(dir.join("night.dlg")).unwrap();
    assert_eq!(
        now,
        "# The gate, at night.\n@scene gate\n# The guard is tired.\nguard: Halt. Who goes \
         there?\n> The torch gutters.\n@end\n\n# After the gate.\n"
    );
    // A scene's line says where it is: the text decides it.
    let answer = run_on(
        &dir,
        "night.dlg",
        vec![replace("/scenes/0/line", "9")],
        None,
    );
    let error = answer.error.unwrap();
    assert!(error.contains("say where it is"), "{error}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_first_scene_removed_comes_back_first_and_a_scene_keeps_its_place() {
    let dir = scratch("dlg-order");
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let value = |dir: &Path| {
        run_on(dir, "night.dlg", Vec::new(), None)
            .result
            .unwrap()
            .value
            .unwrap()
    };
    let before = value(&dir);
    // Its undo adds it back at index 0: it is written before `yard`.
    let removed = run_on(&dir, "night.dlg", vec![PatchOp::remove("/scenes/0")], None);
    let output = removed.result.unwrap();
    let undo = run_on(&dir, "night.dlg", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    let now = fs::read_to_string(dir.join("night.dlg")).unwrap();
    assert!(
        now.find("@scene gate").unwrap() < now.find("@scene yard").unwrap(),
        "{now}"
    );
    // The comment inside it went with it, as a comment inside a RON value
    // removed does.
    assert!(!now.contains("# The guard is tired."), "{now}");
    // A scene renamed keeps its lines and comments, and its undo gives the
    // same bytes back.
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let renamed = vec![replace("/scenes/0/scene/id", "\"door\"")];
    let output = run_on(&dir, "night.dlg", renamed, None).result.unwrap();
    let now = fs::read_to_string(dir.join("night.dlg")).unwrap();
    assert_eq!(now, DLG.replace("@scene gate", "@scene door"));
    // The value answered is the text's: its lines' ids name the new scene.
    let answered = output.value.as_deref().unwrap();
    assert!(answered.contains("\"door_"), "{answered}");
    assert!(!answered.contains("\"gate_"), "{answered}");
    let undo = run_on(&dir, "night.dlg", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    // Two scenes renamed side by side each keep their lines and comments.
    let both = vec![
        replace("/scenes/0/scene/id", "\"door\""),
        replace("/scenes/1/scene/id", "\"garden\""),
    ];
    let output = run_on(&dir, "night.dlg", both, Some(&hash_of(DLG.as_bytes())))
        .result
        .unwrap();
    let now = fs::read_to_string(dir.join("night.dlg")).unwrap();
    let expected = DLG
        .replace("@scene gate", "@scene door")
        .replace("@scene yard", "@scene garden");
    assert_eq!(now, expected);
    let undo = run_on(&dir, "night.dlg", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    // Two scenes given one id are refused: a scene's id is unique.
    let one = vec![
        replace("/scenes/0/scene/id", "\"door\""),
        replace("/scenes/1/scene/id", "\"door\""),
    ];
    let answer = run_on(&dir, "night.dlg", one, None);
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .contains("two scenes have the id \"door\""),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    // A scene moved is refused: the scenes keep their order in the file.
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let moved = vec![PatchOp::move_to("/scenes/0", "/scenes/1")];
    let answer = run_on(&dir, "night.dlg", moved, None);
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .contains("in the order gate, yard, not yard, gate"),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    assert_eq!(value(&dir), before);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_scene_replaced_whole_is_undone_though_its_lines_moved() {
    let dir = scratch("dlg-whole");
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let value = run_on(&dir, "night.dlg", Vec::new(), None)
        .result
        .unwrap()
        .value
        .unwrap();
    // The scene as printed, its last step taken out, where it is kept.
    let ops = vec![PatchOp::remove("/scenes/0/scene/steps/1")];
    let edited = run_on(&dir, "night.dlg", ops, None).result.unwrap();
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    let scene = |value: &str| {
        let node = ron_text::parse(value).unwrap();
        let scenes = node.field("scenes").unwrap().container().unwrap();
        value[scenes.items()[0].span()].to_owned()
    };
    let whole = vec![replace("/scenes/0", &scene(&edited.value.unwrap()))];
    let answer = run_on(&dir, "night.dlg", whole, None);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    assert!(
        !fs::read_to_string(dir.join("night.dlg"))
            .unwrap()
            .contains("torch")
    );
    // Its undo puts back the old scene, with the lines it had then.
    assert_eq!(output.inverse, [replace("/scenes/0", &scene(&value))]);
    let undo = run_on(&dir, "night.dlg", output.inverse, Some(&output.hash));
    assert!(undo.ok, "{undo:?}");
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_field_the_kind_doesnt_have_is_refused_not_dropped() {
    let dir = scratch("map-field");
    fs::write(dir.join("cellar.map"), MAP).unwrap();
    let answer = run_on(
        &dir,
        "cellar.map",
        vec![PatchOp::add("/owner", "\"Ana\"")],
        None,
    );
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .contains("reads as another value than the one edited"),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("cellar.map")).unwrap(), MAP);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_map_a_format_already_read_is_not_edited_through_a_writer_of_its_own() {
    let dir = scratch("map-registered");
    fs::write(dir.join("cellar.map"), MAP).unwrap();
    // A `map` format registered first reads the maps; `map_kind`'s writer,
    // with other terrains, would write them otherwise.
    let mut importers = Importers::standard();
    let reader = MapText::<TerrainId, Thing>::new(FORMAT, terrain);
    assert!(importers.formats.register(reader).is_ok());
    let swapped = |name: &str| terrain(name).map(|t| TerrainId(1 - t.0));
    let importers = importers.map_kind::<TerrainId, Thing>(FORMAT, swapped, |_| String::new());
    let input = PatchInput::new("cellar.map", vec![replace("/name", "\"Vault\"")]);
    let answer = patch(&importers, &dir, &input);
    assert_eq!(answer.code.as_deref(), Some("SH3004"), "{answer:?}");
    assert_eq!(fs::read_to_string(dir.join("cellar.map")).unwrap(), MAP);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_edit_whose_undo_wouldnt_apply_to_what_is_written_is_refused() {
    let dir = scratch("dlg-undo");
    fs::write(dir.join("night.dlg"), DLG).unwrap();
    // A step removed, and the line of that step, which the text then no
    // longer has, set beside it: the undo would set it first.
    let ops = vec![
        PatchOp::remove("/scenes/0/scene/steps/1"),
        replace("/scenes/0/lines/steps/1", "9"),
    ];
    let answer = run_on(&dir, "night.dlg", ops, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .contains("its undo wouldn't apply to the value written"),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    // A line's text moved into what the text decides (its scene's file),
    // which the text then sets back: the undo would put the file's name in
    // the line, not its text.
    let ops = vec![
        PatchOp::remove("/scenes/0/file"),
        PatchOp::move_to("/scenes/0/scene/steps/0/text", "/scenes/0/file"),
        PatchOp::add("/scenes/0/scene/steps/0/text", "\"Changed\""),
    ];
    let answer = run_on(&dir, "night.dlg", ops, None);
    assert!(
        answer
            .error
            .as_deref()
            .unwrap()
            .contains("it gives another value back"),
        "{answer:?}"
    );
    assert_eq!(fs::read_to_string(dir.join("night.dlg")).unwrap(), DLG);
    fs::remove_dir_all(&dir).unwrap();
}

/// A kind of a game's whose map of names any order holds.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Table {
    names: std::collections::HashMap<String, u32>,
}

impl shuyi_assets::format::AssetKind for Table {
    const NAME: &str = "table";
}

#[test]
fn two_values_are_the_same_by_their_content_in_any_order_and_variant() {
    let tables = Importers::new(shuyi_assets::format::Formats::new())
        .kind_written_back::<Table>(|_| String::new(), |_, source, _| Ok(source.to_owned()));
    let same = |a: &str, b: &str| tables.same_value("table", a, b);
    assert!(same(r#"(names:{"a":1,"b":2})"#, r#"(names:{"b":2,"a":1})"#));
    assert!(!same(
        r#"(names:{"a":1,"b":2})"#,
        r#"(names:{"a":1,"b":3})"#
    ));
    // A map's features are told apart by their variant's name.
    let maps = importers();
    let feature = |thing: &str| {
        format!(
            "(name:\"Cellar\",tiles:(width:1,height:1,cells:[(0)]),features:{{(x:0,y:0):{thing}}},\
             legend:(names:{{'.':\"floor\"}},terrains:{{'.':(0)}}),look:(\"outdoor\",\"noon\",{{}}))"
        )
    };
    assert!(maps.same_value("map", &feature("Chest"), &feature("Chest")));
    assert!(!maps.same_value("map", &feature("Chest"), &feature("Sign(\"x\")")));
    assert!(!maps.same_value("map", &feature("Chest"), &feature("Gone")));
}
