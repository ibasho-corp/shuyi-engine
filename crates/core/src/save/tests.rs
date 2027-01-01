use alloc::format;
use alloc::string::{String, ToString};

use proptest::prelude::*;
use serde::Serialize;
use serde::de::value::{Error, U32Deserializer};

use super::*;

struct Toy;

impl SaveFormat for Toy {
    const NAME: &'static str = "ToySave";
    const VERSION: u32 = 3;
}

type Header = SaveHeader<Toy>;

fn read(text: &str) -> Result<Header, String> {
    ron::from_str(text).map_err(|e| e.to_string())
}

#[test]
fn the_header_reads_the_version_whatever_the_rest_holds() {
    let header = read("(version:3,world:(seed:9),units:[1,2])").unwrap();
    assert_eq!(header.version, 3);
    assert!(header.is_current());
    // Named, with the version last, from a build whose fields differ.
    let header = read("ToySave(units:[(a:1)],era:\"old\",version:2)").unwrap();
    assert_eq!(header.version, 2);
    assert!(!header.is_current());
    assert!(!read("(version:4)").unwrap().is_current());
}

#[test]
fn a_header_of_another_version_is_refused_naming_both() {
    let check = |text| read(text).unwrap().check();
    assert_eq!(check("(version:3)"), Ok(()));
    let newer = check("(version:4)").unwrap_err();
    assert_eq!(newer, SaveError::Newer { found: 4, reads: 3 });
    assert_eq!(
        newer.to_string(),
        "the save is of version 4, newer than version 3, which this build reads"
    );
    let older = check("(version:2)").unwrap_err();
    assert_eq!(older, SaveError::TooOld { found: 2, reads: 3 });
    assert_eq!(
        older.to_string(),
        "the save is of version 2, older than version 3, which this build reads"
    );
    assert_eq!(
        SaveError::Unreadable("1:2: no".into()).to_string(),
        "the save can't be read: 1:2: no"
    );
}

#[test]
fn what_is_not_a_save_of_the_format_is_refused() {
    assert!(read("OtherSave(version:3)").is_err());
    assert!(read("not a save").is_err());
    assert!(read("[3]").is_err());
    let missing = read("(units:[1])").unwrap_err();
    assert!(
        missing.contains("missing field named `version`"),
        "{missing}"
    );
    let twice = read("(version:3,version:4)").unwrap_err();
    assert!(twice.contains("duplicate field named `version`"), "{twice}");
}

#[test]
fn headers_compare_and_show_their_version() {
    let header = read("(version:2)").unwrap();
    let copy = header;
    assert_eq!(header, copy);
    assert_ne!(header, read("(version:3)").unwrap());
    assert_eq!(format!("{header:?}"), "SaveHeader { version: 2 }");
}

#[test]
fn the_error_says_a_save_was_expected() {
    let error = Header::deserialize(U32Deserializer::<Error>::new(3)).unwrap_err();
    assert!(
        error.to_string().contains("expected a save with a version"),
        "{error}"
    );
}

/// A save of three versions: `money` became `gold`, then `pos` became `x`
/// and `y`, and the mood `Glum` became `Sad`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Hero {
    version: u32,
    gold: u32,
    x: i32,
    y: i32,
    mood: Mood,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
enum Mood {
    Happy,
    Sad,
}

/// The mood of versions 1 and 2.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Mood")]
enum OldMood {
    Happy,
    Glum,
}

mod v1 {
    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct Hero {
        pub version: u32,
        pub money: u32,
        pub pos: (i32, i32),
        pub mood: super::OldMood,
    }
}

mod v2 {
    #[derive(Debug, Clone, serde::Deserialize)]
    pub struct Hero {
        pub gold: u32,
        pub pos: (i32, i32),
        pub mood: super::OldMood,
    }
}

impl From<v1::Hero> for v2::Hero {
    fn from(old: v1::Hero) -> Self {
        Self {
            gold: old.money,
            pos: old.pos,
            mood: old.mood,
        }
    }
}

impl From<v2::Hero> for Hero {
    fn from(old: v2::Hero) -> Self {
        Self {
            version: 3,
            gold: old.gold,
            x: old.pos.0,
            y: old.pos.1,
            mood: match old.mood {
                OldMood::Happy => Mood::Happy,
                OldMood::Glum => Mood::Sad,
            },
        }
    }
}

impl SaveFormat for Hero {
    const NAME: &'static str = "Hero";
    const VERSION: u32 = 3;
    const OLDEST: u32 = 1;

    fn upgrade<'de, D: Deserializer<'de>>(version: u32, from: D) -> Result<Self, D::Error> {
        let v2 = match version {
            1 => v1::Hero::deserialize(from)?.into(),
            _ => v2::Hero::deserialize(from)?,
        };
        Ok(v2.into())
    }
}

/// A save whose first form, version 0, named no version.
#[derive(Debug, PartialEq, Deserialize)]
struct Late {
    #[serde(default)]
    version: u32,
    volume: u32,
}

impl SaveFormat for Late {
    const NAME: &'static str = "Late";
    const VERSION: u32 = 1;
    const OLDEST: u32 = 0;
    const UNVERSIONED: Option<u32> = Some(0);

    fn upgrade<'de, D: Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
        let mut late = Self::deserialize(from)?;
        late.version = Self::VERSION;
        Ok(late)
    }
}

/// `text`, by its own version, as a game with its own format reads it.
fn load<F: SaveFormat + for<'de> Deserialize<'de>>(text: &str) -> Result<F, SaveError> {
    let header: SaveHeader<F> = ron::from_str(text).unwrap();
    let mut from = ron::Deserializer::from_str(text).unwrap();
    read_version(header.version, &mut from)
}

#[test]
fn a_save_of_each_version_reads_as_this_one() {
    let hero = Hero {
        version: 3,
        gold: 7,
        x: -1,
        y: 2,
        mood: Mood::Sad,
    };
    for text in [
        "(version:1,money:7,pos:(-1,2),mood:Glum)",
        "Hero(version:2,gold:7,pos:(-1,2),mood:Glum)",
        "(version:3,gold:7,x:-1,y:2,mood:Sad)",
    ] {
        assert_eq!(load::<Hero>(text), Ok(hero.clone()), "{text}");
    }
}

#[test]
fn a_version_out_of_the_chain_is_refused_whatever_the_save_holds() {
    let newer = load::<Hero>("(version:4,gems:[1])").unwrap_err();
    assert_eq!(newer, SaveError::Newer { found: 4, reads: 3 });
    assert_eq!(
        newer.to_string(),
        "the save is of version 4, newer than version 3, which this build reads"
    );
    let older = load::<Hero>("(version:0)").unwrap_err();
    assert_eq!(older, SaveError::TooOld { found: 0, reads: 1 });
    assert_eq!(
        older.to_string(),
        "the save is of version 0, older than version 1, which this build reads"
    );
    // The header alone refuses it too, in its reader's own error.
    let read = |version| {
        let mut from = ron::Deserializer::from_str("(version:9)").unwrap();
        SaveHeader::<Hero>::of(version).read(&mut from).unwrap_err()
    };
    assert_eq!(read(4).to_string(), newer.to_string());
    assert_eq!(read(0).to_string(), older.to_string());
}

#[test]
fn an_old_save_that_is_damaged_is_unreadable() {
    let damaged = load::<Hero>("(version:1,gold:7)").unwrap_err();
    assert!(
        matches!(&damaged, SaveError::Unreadable(why) if why.contains("money")),
        "{damaged}"
    );
}

#[test]
fn a_format_with_no_chain_reads_its_own_version_alone() {
    #[derive(Debug, PartialEq, Deserialize)]
    struct Plain {
        version: u32,
    }
    impl SaveFormat for Plain {
        const NAME: &'static str = "Plain";
        const VERSION: u32 = 2;
    }
    assert_eq!(Plain::OLDEST, 2);
    assert_eq!(Plain::UNVERSIONED, None);
    assert_eq!(load("(version:2)"), Ok(Plain { version: 2 }));
    assert_eq!(
        load::<Plain>("(version:1)"),
        Err(SaveError::TooOld { found: 1, reads: 2 })
    );
    assert_eq!(
        load::<Plain>("(version:3)"),
        Err(SaveError::Newer { found: 3, reads: 2 })
    );
    // Called all the same, it says what is missing.
    let from = U32Deserializer::<Error>::new(1);
    let why = Plain::upgrade(1, from).unwrap_err().to_string();
    assert_eq!(why, "Plain has no `upgrade` from version 1");
}

#[test]
fn a_save_with_no_version_is_of_the_one_its_format_says() {
    let late = |volume| Ok(Late { version: 1, volume });
    assert_eq!(load::<Late>("(volume:35)"), late(35));
    assert_eq!(load::<Late>("(volume:35,version:1)"), late(35));
    // A version it names wins, and a text that is no save is still none.
    let header: SaveHeader<Late> = ron::from_str("(version:2)").unwrap();
    assert_eq!(header.version, 2);
    assert!(ron::from_str::<SaveHeader<Late>>("[1]").is_err());
}

proptest! {
    #[test]
    fn any_first_save_reads_as_its_steps_convert_it(
        money: u32,
        pos: (i32, i32),
        glum: bool,
    ) {
        let (mood, now) = if glum {
            (OldMood::Glum, Mood::Sad)
        } else {
            (OldMood::Happy, Mood::Happy)
        };
        let old = v1::Hero { version: 1, money, pos, mood };
        let text = ron::to_string(&old).unwrap();
        let hero = Hero { version: 3, gold: money, x: pos.0, y: pos.1, mood: now };
        prop_assert_eq!(load::<Hero>(&text), Ok(hero));
    }
}
