//! A kept save read by later versions of its game, which renamed a row or
//! removed one (ticket 4339).

use serde::{Deserialize, Serialize};
use shuyi_assets::ron::{Ron, check_saved_forms, read_save, write_save};
use shuyi_assets::table::{
    Row, RowChanges, RowId, SavedRow, Table, TableSet, with_changes, with_names,
};
use shuyi_assets::{Bundle, Formats, Layer};
use shuyi_core::save::{SaveError, SaveFormat};

#[derive(Debug, Serialize, Deserialize)]
struct Item {
    id: String,
    #[serde(default)]
    was: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Town {
    id: String,
}

impl Row for Item {
    const NAME: &str = "item";

    fn id(&self) -> &str {
        &self.id
    }

    fn was(&self) -> &[String] {
        &self.was
    }
}

impl Row for Town {
    const NAME: &str = "town";

    fn id(&self) -> &str {
        &self.id
    }
}

/// The save as the game's first version made it, with numbers alone.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Bare {
    version: u32,
    at: RowId<Town>,
    bag: Vec<(RowId<Item>, u32)>,
    worn: Option<RowId<Item>>,
}

/// The save as a later version makes it: it keeps rows that are gone. Its
/// text is the same, and so is its version.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    version: u32,
    at: RowId<Town>,
    bag: Vec<(SavedRow<Item>, u32)>,
    worn: Option<SavedRow<Item>>,
}

impl SaveFormat for Bare {
    const NAME: &'static str = "Save";
    const VERSION: u32 = 1;
}

impl SaveFormat for Kept {
    const NAME: &'static str = "Save";
    const VERSION: u32 = 1;
}

const FILE: &str = include_str!("../fixtures/rows/saves/v1_first.ron");

/// The game's tables, with these items.
fn set(items: &'static str) -> TableSet {
    let towns: (&str, &[u8]) = ("towns.ron", br#"[(id: "bath"), (id: "york")]"#);
    let files = vec![("items.ron", items.as_bytes()), towns];
    let bundle = Bundle::new(vec![Layer::table("base", files.leak())]);
    let mut formats = Formats::new();
    formats
        .register(Ron::<Table<Item>>::new())
        .and_then(|()| formats.register(Ron::<Table<Town>>::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    let load = TableSet::load(&formats, &bundle);
    load.file::<Item>("items")
        .file::<Town>("towns")
        .finish()
        .unwrap_or_else(|errors| panic!("{errors:?}"))
}

fn first() -> TableSet {
    set(r#"[(id: "axe"), (id: "rope")]"#)
}

fn renamed() -> TableSet {
    set(r#"[(id: "rope"), (id: "hatchet", was: ["axe"])]"#)
}

fn removed() -> TableSet {
    set(r#"[(id: "rope")]"#)
}

fn read(set: &TableSet, text: &str) -> (Kept, RowChanges) {
    let (save, changes) = with_changes(set, || read_save(text));
    (save.unwrap_or_else(|e| panic!("{e}")), changes)
}

fn write(set: &TableSet, save: &Kept) -> String {
    with_names(set, || write_save(save)).unwrap_or_else(|e| panic!("{e}"))
}

/// A save whose bag holds `axe` twice around a rope.
fn holding(axe: &SavedRow<Item>, rope: u32) -> Kept {
    let rope = SavedRow::Known(RowId::new(rope));
    Kept {
        version: 1,
        at: RowId::new(1),
        bag: vec![(axe.clone(), 1), (rope.clone(), 3), (axe.clone(), 2)],
        worn: Some(rope),
    }
}

#[test]
fn a_kept_save_reads_as_it_did_and_a_saved_row_changes_nothing_of_its_text() {
    let set = first();
    let axe = RowId::new(0);
    let rope = RowId::new(1);
    let bare = Bare {
        version: 1,
        at: RowId::new(1),
        bag: vec![(axe, 1), (rope, 3), (axe, 2)],
        worn: Some(rope),
    };
    assert_eq!(with_names(&set, || read_save(FILE)), Ok(bare));
    let (save, changes) = read(&set, FILE);
    assert_eq!(save, holding(&axe.into(), 1));
    assert!(changes.is_empty());
    with_names(&set, || {
        check_saved_forms([("v1_first.ron", FILE)], &save, write_save);
    });
}

#[test]
fn a_kept_save_reads_after_a_row_is_renamed_and_says_so_once() {
    let set = renamed();
    let (save, changes) = read(&set, FILE);
    assert_eq!(save, holding(&RowId::new(1).into(), 0));
    let [row] = &*changes.renamed else {
        panic!("{changes:?}");
    };
    assert_eq!((row.kind, &*row.was, &*row.now), ("item", "axe", "hatchet"));
    assert_eq!(changes.lost.len(), 0);
    // The rules' own type, with no row lost, reads it as well.
    let bare = with_names(&set, || read_save::<Bare>(FILE));
    assert!(bare.is_ok_and(|bare| bare.bag[0].0 == RowId::new(1)));
    // Written again it names the row as it is now.
    let (again, changes) = read(&set, &write(&set, &save));
    assert_eq!(again, save);
    assert!(changes.is_empty());
}

#[test]
fn a_row_removed_is_kept_in_the_save_until_the_game_has_it_again() {
    let set = removed();
    let (save, changes) = read(&set, FILE);
    assert_eq!(save, holding(&SavedRow::Lost("axe".into()), 0));
    let [row] = &*changes.lost else {
        panic!("{changes:?}");
    };
    assert_eq!((row.kind, &*row.id), ("item", "axe"));
    assert_eq!(changes.renamed.len(), 0);

    let first = first();
    let (back, changes) = read(&first, &write(&set, &save));
    assert_eq!(back, read(&first, FILE).0);
    assert!(changes.is_empty());
    // It comes back under another name too.
    let (back, _) = read(&renamed(), &write(&set, &save));
    assert_eq!(back, holding(&RowId::new(1).into(), 0));
}

#[test]
fn a_bare_id_of_a_removed_row_refuses_the_save_and_names_it() {
    let refused = with_names(&removed(), || read_save::<Bare>(FILE));
    let Err(SaveError::Unreadable(why)) = refused else {
        panic!("{refused:?}");
    };
    assert!(why.contains("no item \"axe\" in base/items.ron"), "{why}");
}
