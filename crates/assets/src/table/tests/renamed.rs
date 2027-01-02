//! Rows renamed and removed since a save was written.
use alloc::collections::BTreeSet;

use super::*;

/// A tool, which lists the ids it had before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Tool {
    id: String,
    #[serde(default)]
    was: Vec<String>,
    #[serde(default)]
    needs: Option<RowRef<Tool>>,
}

impl Row for Tool {
    const NAME: &str = "tool";

    fn id(&self) -> &str {
        &self.id
    }

    fn was(&self) -> &[String] {
        &self.was
    }
}

fn load(files: &[(&str, &str)]) -> Result<TableSet, Vec<String>> {
    let mut formats = Formats::new();
    formats
        .register(Ron::<Table<Tool>>::new())
        .and_then(|()| formats.register(Json::<Table<Tool>>::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    let bundle = bundle(files);
    let load = TableSet::load(&formats, &bundle);
    let load = files
        .iter()
        .fold(load, |load, (path, _)| load.file::<Tool>(path));
    load.finish()
        .map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

fn loaded(files: &[(&str, &str)]) -> TableSet {
    load(files).unwrap_or_else(|errors| panic!("{errors:#?}"))
}

/// The tables of `rows`, one file of RON.
fn tools(rows: &str) -> TableSet {
    loaded(&[("tools.ron", rows)])
}

fn errors(files: &[(&str, &str)]) -> Vec<String> {
    load(files).err().unwrap_or_default()
}

const fn known(index: u32) -> SavedRow<Tool> {
    SavedRow::Known(RowId::new(index))
}

fn lost(id: &str) -> SavedRow<Tool> {
    SavedRow::Lost(id.into())
}

/// Each pair of ids renamed, then each lost.
fn told(changes: &RowChanges) -> (Vec<(&str, &str)>, Vec<&str>) {
    let renamed = changes.renamed.iter();
    (
        renamed.map(|row| (&*row.was, &*row.now)).collect(),
        changes.lost.iter().map(|row| &*row.id).collect(),
    )
}

#[test]
fn an_old_id_in_use_listed_by_two_rows_or_empty_is_refused_at_its_row() {
    let rows = "[
        (id: \"hatchet\", was: [\"axe\", \"axe\"]),
        (id: \"saw\", was: [\"rope\", \"\"]),
        (id: \"rope\"),
        (id: \"knife\", was: [\"knife\"]),
    ]";
    let more =
        "[\n(id: \"chopper\", was: [\"chop\", \"axe\"]),\n(id: \"cleaver\", was: [\"axe\"])]";
    assert_eq!(
        errors(&[("tools.ron", rows), ("tools2.ron", more)]),
        [
            "base/tools.ron:3: a row (tool) lists an empty old id",
            "base/tools.ron:3: the old tool id \"rope\" is the id of the row at base/tools.ron:4: \
             a save can't tell the two apart, so give that row an id never used",
            "base/tools.ron:5: the old tool id \"knife\" is the id of the row at \
             base/tools.ron:5: a save can't tell the two apart, so give that row an id never used",
            "base/tools2.ron:2: the old tool id \"axe\" is listed by two rows, here and at \
             base/tools.ron:2: keep one",
            "base/tools2.ron:3: the old tool id \"axe\" is listed by two rows, here and at \
             base/tools2.ron:2: keep one",
        ]
    );
}

#[test]
fn a_reference_by_an_old_id_is_an_error_that_gives_the_new_one() {
    let rows = r#"[(id: "hatchet", was: ["axe"]), (id: "log", needs: Some("axe"))]"#;
    let message = "base/tools.ron:1:57: no tool \"axe\": its id is \"hatchet\" now";
    assert_eq!(errors(&[("tools.ron", rows)]), [message]);
    // Also beside a file that didn't read, which can't have the id: the row
    // that had it would be refused.
    let told = errors(&[("tools.ron", rows), ("broken.ron", "[(")]);
    assert!(told.contains(&message.to_owned()), "{told:?}");
    let json =
        "[\n{\"id\": \"hatchet\", \"was\": [\"axe\"]},\n{\"id\": \"log\", \"needs\": \"axe\"}]";
    assert_eq!(
        errors(&[("tools.json", json)]),
        ["base/tools.json:3:24: no tool \"axe\": its id is \"hatchet\" now"]
    );
}

#[test]
fn a_row_id_is_read_by_each_id_its_row_had() {
    let set = tools(r#"[(id: "rope"), (id: "hatchet", was: ["axe", "chopper"])]"#);
    let read = |id: &str| with_names(&set, || serde_json::from_str::<RowId<Tool>>(id).ok());
    for id in ["\"axe\"", "\"chopper\"", "\"hatchet\""] {
        assert_eq!(read(id), Some(RowId::new(1)), "{id}");
    }
    assert_eq!(read("\"rope\""), Some(RowId::new(0)));
    // The table's own search is by the ids of now.
    let table = set.table::<Tool>();
    assert_eq!(table.and_then(|table| table.find("axe")), None);
}

#[test]
fn old_ids_are_found_in_each_of_a_tables_files_and_told_apart_by_more_than_their_hash() {
    let ids = ["stop-003aaaxaaax", "stop-000aaaaaaaa"];
    assert_eq!(hash_of(ids[0]), hash_of(ids[1]));
    let one = format!(r#"[(id: "a", was: ["{}"])]"#, ids[0]);
    let two = format!(r#"[(id: "b"), (id: "c", was: ["{}"])]"#, ids[1]);
    let read = |set: &TableSet, id: &str| with_names(set, || ::ron::from_str(&format!("{id:?}")));
    let both = loaded(&[("one.ron", &one), ("two.ron", &two)]);
    assert_eq!(read(&both, ids[0]), Ok(known(0)));
    assert_eq!(read(&both, ids[1]), Ok(known(2)));
    let only = tools(&one);
    assert_eq!(read(&only, ids[1]), Ok(lost(ids[1])));
}

#[test]
fn a_row_id_no_row_ever_had_fails_with_the_id_and_the_files() {
    let read = |set: &TableSet| {
        let read = with_names(set, || serde_json::from_str::<RowId<Tool>>("\"lamp\""));
        read.map_err(|e| e.to_string()).err().unwrap_or_default()
    };
    let one = r#"[(id: "a")]"#;
    let set = tools(one);
    assert_eq!(
        read(&set),
        "no tool \"lamp\" in base/tools.ron at line 1 column 6"
    );
    let set = loaded(&[("tools.ron", one), ("b.ron", "[]"), ("c.ron", "[]")]);
    assert_eq!(
        read(&set),
        "no tool \"lamp\" in base/tools.ron and 2 more at line 1 column 6"
    );
    let set = loaded(&[]);
    assert_eq!(
        read(&set),
        "\"lamp\" names a row of a table that isn't loaded (tool) at line 1 column 6"
    );
}

#[test]
fn a_saved_row_is_the_text_of_its_id_in_ron_and_json_also_as_a_maps_key() {
    let set = tools(r#"[(id: "rope"), (id: "hatchet", was: ["axe"])]"#);
    let bag = BTreeMap::from([(known(1), 2), (lost("la\"mp"), 1)]);
    let json = with_names(&set, || serde_json::to_string(&bag)).unwrap_or_default();
    assert_eq!(json, r#"{"hatchet":2,"la\"mp":1}"#);
    let ron = with_names(&set, || ::ron::to_string(&bag)).unwrap_or_default();
    assert_eq!(ron, r#"{"hatchet":2,"la\"mp":1}"#);
    let old = json.replace("hatchet", "axe");
    let (read, changes) = with_changes(&set, || serde_json::from_str(&old).ok());
    assert_eq!(read, Some(bag.clone()));
    assert_eq!(told(&changes), (vec![("axe", "hatchet")], vec!["la\"mp"]));
    let (read, changes) = with_changes(&set, || ::ron::from_str(&ron).ok());
    assert_eq!(read, Some(bag));
    assert_eq!(told(&changes), (vec![], vec!["la\"mp"]));
}

#[test]
fn a_saved_row_of_a_kind_with_no_table_is_kept() {
    let (read, changes) = with_changes(&loaded(&[]), || ::ron::from_str("\"axe\""));
    assert_eq!(read, Ok(lost("axe")));
    assert_eq!(told(&changes), (vec![], vec!["axe"]));
}

#[test]
fn a_saved_row_outside_its_names_or_in_a_binary_form_is_an_error() {
    for row in [known(0), lost("lamp")] {
        assert!(fails_with(::ron::to_string(&row), NO_NAMES));
        let set = tools(r#"[(id: "rope")]"#);
        let hash = with_names(&set, || shuyi_core::state_hash(&row));
        assert!(fails_with(
            hash,
            "a SavedRow is for a save in a text format"
        ));
    }
    let read = ::ron::from_str::<SavedRow<Tool>>("\"lamp\"");
    assert!(fails_with(read, NO_NAMES));
    assert!(postcard::from_bytes::<SavedRow<Tool>>(&[0]).is_err());
}

#[test]
fn a_saved_rows_own_traits_ask_nothing_of_the_row() {
    /// A row type with no trait.
    struct Bare;
    let known = SavedRow::<Bare>::from(RowId::new(7));
    let gone = SavedRow::<Bare>::Lost("lamp".into());
    assert_eq!((known.row(), gone.row()), (Some(RowId::new(7)), None));
    assert!(known.clone() == known && gone.clone() == gone && known != gone);
    assert_ne!(gone, SavedRow::Lost("rope".into()));
    let sorted = BTreeSet::from([gone.clone(), SavedRow::Known(RowId::new(9)), known.clone()]);
    assert_eq!(
        format!("{sorted:?}"),
        r#"{Known(RowId(7)), Known(RowId(9)), Lost("lamp")}"#
    );
    assert_eq!(known.partial_cmp(&gone), Some(Ordering::Less));
    let state = std::collections::hash_map::RandomState::new();
    assert_eq!(state.hash_one(&known), state.hash_one(known.clone()));
    assert_ne!(state.hash_one(&known), state.hash_one(&gone));
}

#[test]
fn the_changes_are_told_once_in_order_and_by_their_kind() {
    let set = tools(r#"[(id: "hatchet", was: ["axe", "adze"])]"#);
    let text = r#"["oar","axe","lamp","axe","adze","lamp","hatchet"]"#;
    let read = || ::ron::from_str::<Vec<SavedRow<Tool>>>(text);
    let (rows, changes) = with_changes(&set, read);
    assert_eq!(rows.map_or(0, |rows| rows.len()), 7);
    let renamed = vec![("adze", "hatchet"), ("axe", "hatchet")];
    assert_eq!(told(&changes), (renamed, vec!["lamp", "oar"]));
    assert_eq!(
        (changes.renamed[0].kind, changes.lost[0].kind),
        ("tool", "tool")
    );
    assert!(!changes.is_empty());
    // One of the two alone is a change too.
    let one = |id: &str| with_changes(&set, || ::ron::from_str::<SavedRow<Tool>>(id)).1;
    assert!(!one("\"axe\"").is_empty() && !one("\"lamp\"").is_empty());
    assert_eq!(one("\"hatchet\""), RowChanges::default());
    assert!(one("\"hatchet\"").is_empty());
    // A bare id that fails is no lost row: nothing keeps it.
    let failed = with_changes(&set, || ::ron::from_str::<RowId<Tool>>("\"lamp\""));
    assert!(failed.0.is_err() && failed.1.is_empty());
}

#[test]
fn names_inside_a_reading_add_to_its_changes_and_a_reading_inside_keeps_its_own() {
    let set = tools(r#"[(id: "hatchet", was: ["axe"])]"#);
    let read = |id: &str| ::ron::from_str::<SavedRow<Tool>>(&format!("{id:?}")).is_ok();
    let ((named, inner), outer) = with_changes(&set, || {
        let named = with_names(&set, || read("lamp"));
        (named, with_changes(&set, || read("axe")).1)
    });
    assert!(named);
    assert_eq!(told(&inner), (vec![("axe", "hatchet")], vec![]));
    assert_eq!(told(&outer), (vec![], vec!["lamp"]));
}

#[test]
fn a_save_that_lost_every_row_of_many_is_read_and_written_back() {
    let ids: Vec<String> = (0..20_000).map(|n| format!("gone-{n:05}")).collect();
    let json = serde_json::to_string(&ids).unwrap_or_default();
    let set = tools("[]");
    let (rows, changes) = with_changes(&set, || {
        serde_json::from_str::<Vec<SavedRow<Tool>>>(&json).ok()
    });
    assert_eq!(told(&changes).1, ids);
    let again = with_names(&set, || serde_json::to_string(&rows));
    assert_eq!(again.ok(), Some(json));
}

/// What became of a row in an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    Stays,
    Renamed,
    Removed,
}

proptest! {
    /// Loading a save and writing it again keeps what each id means: a row
    /// kept by its id now, one removed letter for letter. The rows of the
    /// first version then read it as the save it was.
    #[test]
    fn a_save_keeps_each_ids_meaning_over_any_update(
        rows in prop::collection::btree_map(
            ".{1,6}",
            prop::sample::select(vec![Fate::Stays, Fate::Renamed, Fate::Removed]),
            1..20,
        ),
        picks in prop::collection::vec(any::<prop::sample::Index>(), 0..30),
    ) {
        // Seven letters or more: no id the rows had.
        let now = |id: &str, fate| match fate {
            Fate::Renamed => format!("renamed {id}"),
            Fate::Stays | Fate::Removed => id.to_owned(),
        };
        let row = |id: String, was: Vec<String>| Tool { id, was, needs: None };
        let first: Vec<Tool> = rows.keys().map(|id| row(id.clone(), vec![])).collect();
        // In another order too.
        let update: Vec<Tool> = rows
            .iter()
            .rev()
            .filter(|&(_, &fate)| fate != Fate::Removed)
            .map(|(id, &fate)| {
                let was = if fate == Fate::Renamed { vec![id.clone()] } else { vec![] };
                row(now(id, fate), was)
            })
            .collect();
        let set = |rows: &Vec<Tool>| tools(&::ron::to_string(rows).unwrap_or_default());
        let (first, update) = (set(&first), set(&update));
        let all: Vec<(&String, &Fate)> = rows.iter().collect();
        let picked: Vec<_> = picks.iter().map(|pick| *pick.get(&all)).collect();
        let ids: Vec<&String> = picked.iter().map(|&(id, _)| id).collect();
        let save = serde_json::to_string(&ids).unwrap_or_default();

        let (read, changes) =
            with_changes(&update, || serde_json::from_str::<Vec<SavedRow<Tool>>>(&save));
        let read = read.map_err(|e| TestCaseError::fail(e.to_string()))?;
        for (row, &(id, &fate)) in read.iter().zip(&picked) {
            let name = row.row().and_then(|row| update.get(row)).map(|row| row.id.clone());
            prop_assert_eq!(name, (fate != Fate::Removed).then(|| now(id, fate)));
        }
        let of = |wanted| {
            let ids = picked.iter().filter(move |&&(_, &fate)| fate == wanted);
            ids.map(|&(id, _)| id.clone()).collect::<BTreeSet<_>>()
        };
        let (renamed, gone) = told(&changes);
        let was: Vec<_> = renamed.iter().map(|&(was, _)| was.to_owned()).collect();
        prop_assert_eq!(was, of(Fate::Renamed).into_iter().collect::<Vec<_>>());
        prop_assert_eq!(gone, of(Fate::Removed).into_iter().collect::<Vec<_>>());

        let again = with_names(&update, || serde_json::to_string(&read)).unwrap_or_default();
        let ids: Vec<String> = picked.iter().map(|&(id, &fate)| now(id, fate)).collect();
        prop_assert_eq!(&again, &serde_json::to_string(&ids).unwrap_or_default());
        // Nothing renamed: the first version reads the very save it wrote.
        if of(Fate::Renamed).is_empty() {
            let back = with_names(&first, || serde_json::from_str::<Vec<RowId<Tool>>>(&again));
            let wrote = with_names(&first, || serde_json::from_str::<Vec<RowId<Tool>>>(&save));
            prop_assert_eq!(back.ok(), wrote.ok());
        }
    }
}
