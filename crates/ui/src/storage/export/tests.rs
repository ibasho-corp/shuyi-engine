use super::*;
use crate::toy::ctx;

fn id(n: u32) -> ProfileId {
    let mut c = ctx();
    let mut id = ProfileId::FIRST;
    for i in 1..n {
        id = c
            .add_profile(&format!("Other {i}"))
            .unwrap_or_else(|e| panic!("{e}"));
    }
    id
}

#[test]
fn a_files_name_holds_the_profiles_name_made_safe_and_its_number() {
    assert_eq!(export_name("g", "Odo Kai", id(2), ""), "g-odo-kai-2.ron");
    assert_eq!(
        export_name("g", "  Mei   Ling! ", id(3), ""),
        "g-mei-ling-3.ron"
    );
    assert_eq!(export_name("g", "Zoë", id(1), ""), "g-zo-1.ron");
    assert_eq!(export_name("g", "Ωμέγα", id(1), ""), "g-1.ron");
    assert_eq!(
        export_name("g", "Odo Kai", id(2), "slot-04"),
        "g-odo-kai-2-slot-04.ron"
    );
}

#[test]
fn the_name_reads_back_out_of_the_files_name() {
    for (file, name) in [
        ("g-odo-kai-2.ron", "Odo Kai"),
        ("g-odo-kai-2 (3).ron", "Odo Kai"),
        ("g-odo-kai-2-slot-04 (3).ron", "Odo Kai"),
        ("g-player-1-1.ron", "Player 1"),
        ("g-1.ron", ""),
        // Four words and a slot: only the slot and the number go.
        ("g-ab-cd-ef-gh-2-slot-04.ron", "Ab Cd Ef Gh"),
        ("g-abcdefghij-klmnop-4.ron", "Abcdefghij K"),
        ("g-abcdefghijk-lm-4.ron", "Abcdefghijk"),
        ("other-odo-2.ron", ""),
        ("gx-odo-2.ron", ""),
        ("g-odo-2-autosave.ron", "Odo 2 Autosa"),
        // Words ending in `slot` that aren't a slot.
        ("g-my-slot-2.ron", "My Slot"),
        ("g-slot-2.ron", "Slot"),
        ("g-2-slot-04.ron", ""),
        ("g-a-2-slot-x.ron", "A 2 Slot X"),
        ("g-a-2-b-3.ron", "A 2 B"),
        // Only a number in brackets at the end is the desktop's.
        ("g-odo-2 (x).ron", "Odo 2 (x)"),
    ] {
        assert_eq!(name_in("g", file), name, "{file}");
    }
    assert_eq!(name_in("my-game", "my-game-odo-kai-2 (3).ron"), "Odo Kai");
    let prefix = "my-game (beta)";
    let file = export_name(prefix, "Odo", id(1), "");
    assert_eq!(name_in(prefix, &file), "Odo");
    assert_eq!(name_in(prefix, "my-game (beta)-odo-1 (2).ron"), "Odo");
}

#[test]
fn a_taken_name_is_numbered_then_the_engines_name() {
    let mut c = ctx();
    let unique = |c: &_, base| unique_name(c, base);
    assert_eq!(unique(&c, "Mei").as_deref(), Some("Mei"));
    let add = |c: &mut crate::toy::ToyCtx, name: &str| {
        c.add_profile(name).unwrap_or_else(|e| panic!("{e}"));
    };
    add(&mut c, "mei");
    assert_eq!(unique(&c, "Mei").as_deref(), Some("Mei 2"));
    add(&mut c, "Mei 2");
    assert_eq!(unique(&c, "Mei").as_deref(), Some("Mei 3"));
    // A name of the longest length is cut to take the number.
    add(&mut c, "Abcdefghijkl");
    assert_eq!(unique(&c, "Abcdefghijkl").as_deref(), Some("Abcdefghij 2"));
    // Nothing read from the file's name: the engine's numbered name.
    assert_eq!(unique(&c, " ").as_deref(), Some("Player 2"));
    while c.profiles().all().len() < MAX_PROFILES {
        let n = c.profiles().all().len();
        add(&mut c, &format!("P{n}"));
    }
    assert_eq!(unique(&c, "Zed"), None);
}

#[test]
fn the_notice_says_where_the_file_went_and_clears() {
    let mut notice = ExportNotice::new();
    // An answer nobody asked for says nothing.
    notice.heard(&Offered::Downloaded);
    assert_eq!(notice.shown(), None);
    notice.offered("a.ron");
    notice.heard(&Offered::Written("C:/x/a (2).ron".to_owned()));
    assert_eq!(
        notice.shown(),
        Some(&Exported::Written("a (2).ron".to_owned()))
    );
    notice.offered("b.ron");
    assert_eq!(notice.shown(), None);
    notice.clear();
    notice.heard(&Offered::Downloaded);
    assert_eq!(
        notice.shown(),
        Some(&Exported::Downloaded("b.ron".to_owned()))
    );
    notice.clear();
    assert_eq!(notice.shown(), None);
    notice.offered("c.ron");
    notice.heard(&Offered::Failed("no".to_owned()));
    assert_eq!(notice.shown(), Some(&Exported::Failed));
    // A file that couldn't be made says so; one offered before it still
    // hears its own answer.
    notice.offered("d.ron");
    notice.clear();
    notice.failed();
    assert_eq!(notice.shown(), Some(&Exported::Failed));
    notice.heard(&Offered::Downloaded);
    assert_eq!(
        notice.shown(),
        Some(&Exported::Downloaded("d.ron".to_owned()))
    );
    // Two offered before either is answered: each answer is its own.
    notice.offered("e.ron");
    notice.offered("f.ron");
    notice.heard(&Offered::Downloaded);
    assert_eq!(
        notice.shown(),
        Some(&Exported::Downloaded("e.ron".to_owned()))
    );
    notice.heard(&Offered::Downloaded);
    assert_eq!(
        notice.shown(),
        Some(&Exported::Downloaded("f.ron".to_owned()))
    );
}
