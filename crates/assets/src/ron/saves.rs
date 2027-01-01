//! A game's save as RON text: written, read by a build that knows its
//! version, and its forms held by a test ([`check_saved_forms`]).
use crate::prelude::*;

use core::fmt;

use serde::Serialize;
use serde::de::{DeserializeOwned, DeserializeSeed, Deserializer};
use shuyi_core::save::{SaveError, SaveFormat, SaveHeader};

use crate::ron_text::set_field;

/// The save in `text`, if this build can read it: its version first, so a
/// save of another version is told from a damaged one, then the save. An
/// older one its format still reads ([`SaveFormat::OLDEST`]) comes back as
/// this version's, through [`SaveFormat::upgrade`].
///
/// A type that refuses values its rules can't hold as it is read
/// (`#[serde(try_from = "…")]`) refuses them here: a text the player can
/// edit is input to distrust.
///
/// ```
/// use serde::{Deserialize, Serialize};
/// use shuyi_assets::ron::{read_save, write_save};
/// use shuyi_core::save::{SaveError, SaveFormat};
///
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// struct Best {
///     version: u32,
///     score: u32,
/// }
///
/// impl SaveFormat for Best {
///     const NAME: &'static str = "Best";
///     const VERSION: u32 = 2;
/// }
///
/// let best = Best { version: Best::VERSION, score: 90 };
/// let text = write_save(&best)?;
/// assert_eq!(text, "(version:2,score:90)");
/// assert_eq!(read_save(&text), Ok(best));
/// assert_eq!(
///     read_save::<Best>("(version:1,points:90)"),
///     Err(SaveError::TooOld { found: 1, reads: 2 })
/// );
/// # Ok::<(), SaveError>(())
/// ```
///
/// # Errors
///
/// [`SaveError::Newer`] or [`SaveError::TooOld`] for a save of a version
/// the format doesn't read, and [`SaveError::Unreadable`] for a text that is
/// no save of the format.
pub fn read_save<F: SaveFormat + DeserializeOwned>(text: &str) -> Result<F, SaveError> {
    let header = parse::<SaveHeader<F>>(text)?;
    header.check()?;
    ::ron::Options::default()
        .from_str_seed(text, Whole(header))
        .map_err(|e| SaveError::Unreadable(e.to_string()))
}

/// Reads the whole save of a header: `ron` then gives an error its place.
struct Whole<F>(SaveHeader<F>);

impl<'de, F: SaveFormat + DeserializeOwned> DeserializeSeed<'de> for Whole<F> {
    type Value = F;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<F, D::Error> {
        self.0.read(from)
    }
}

/// `text` as a `T`.
fn parse<T: DeserializeOwned>(text: &str) -> Result<T, SaveError> {
    ::ron::from_str(text).map_err(|e| SaveError::Unreadable(e.to_string()))
}

/// `save`'s text, on one line, read back once: a save this build couldn't
/// read again is an error here, before it replaces a good one.
///
/// # Errors
///
/// [`SaveError::Unreadable`] for a save RON can't write, what [`read_save`]
/// says of its text, and [`SaveError::Newer`] or [`SaveError::TooOld`] for
/// one whose `version` isn't [`F::VERSION`](SaveFormat::VERSION), even an
/// older one this build reads: it is in this version's form.
pub fn write_save<F: SaveFormat + Serialize + DeserializeOwned>(
    save: &F,
) -> Result<String, SaveError> {
    let text = ::ron::to_string(save).map_err(|e| SaveError::Unreadable(e.to_string()))?;
    read_save::<F>(&text)?;
    let found = parse::<SaveHeader<F>>(&text)?.version;
    let reads = F::VERSION;
    if found == reads {
        Ok(text)
    } else {
        // A newer one didn't read.
        Err(SaveError::TooOld { found, reads })
    }
}

/// Checks, in a game's test, that the saved form of `F` is the one its
/// [`VERSION`](SaveFormat::VERSION) has always had, over the saves kept
/// beside the tests: a field added, renamed or retyped without a new
/// version fails here, and not on a player's save.
///
/// `files` are those saves, each its name and its text, named
/// `v<N>_<what>.ron` for the version `N` that wrote it. `sample` is a save
/// the test makes, and `write` the function the game writes one with
/// ([`write_save`], or its own):
///
/// - each file of this version must read, and be written back as the same
///   lines, and there must be one;
/// - each file of an older version the format reads, from
///   [`OLDEST`](SaveFormat::OLDEST) on, must read, and be written back in
///   this version. Where a file of this version has the same `<what>`, the
///   two are one save, and must be written as the same lines;
/// - each file older than that must be refused as too old.
///
/// ```
/// use shuyi_assets::ron::{check_saved_forms, write_save};
/// # use serde::{Deserialize, Serialize};
/// # use shuyi_core::save::SaveFormat;
/// # #[derive(Serialize, Deserialize)]
/// # struct Best {
/// #     version: u32,
/// #     score: u32,
/// # }
/// # impl SaveFormat for Best {
/// #     const NAME: &'static str = "Best";
/// #     const VERSION: u32 = 2;
/// # }
///
/// // In a game: ("v1_first.ron", include_str!("../saves/best/v1_first.ron")).
/// let files = [
///     ("v1_first.ron", "(version:1,points:90)"),
///     ("v2_score.ron", "(version:2,score:90)"),
/// ];
/// let sample = Best { version: Best::VERSION, score: 90 };
/// check_saved_forms(files, &sample, write_save);
/// ```
///
/// # Panics
///
/// When a file breaks a rule. The message names each, says what to do (raise
/// `VERSION`, keep the old files, add a new one) and ends with the text of
/// the file to add, ready to copy.
#[track_caller]
pub fn check_saved_forms<F, N, T, E>(
    files: impl IntoIterator<Item = (N, T)>,
    sample: &F,
    write: impl Fn(&F) -> Result<String, E>,
) where
    F: SaveFormat + DeserializeOwned,
    N: AsRef<str>,
    T: AsRef<str>,
    E: fmt::Display,
{
    if let Err(report) = saved_forms(files, sample, write) {
        panic!("{report}");
    }
}

/// [`check_saved_forms`], its message as an error.
fn saved_forms<F, N, T, E>(
    files: impl IntoIterator<Item = (N, T)>,
    sample: &F,
    write: impl Fn(&F) -> Result<String, E>,
) -> Result<(), String>
where
    F: SaveFormat + DeserializeOwned,
    N: AsRef<str>,
    T: AsRef<str>,
    E: fmt::Display,
{
    let (name, version) = (F::NAME, F::VERSION);
    let new = write(sample).map_err(|e| format!("the sample {name} can't be written: {e}"))?;
    read_save::<F>(&new)
        .map_err(|e| format!("the sample {name} doesn't read back from its own text: {e}"))?;

    let mut problems = Vec::new();
    // What the last file of this version and of any version hold, by their
    // names, and the first file of this version whose form changed.
    let mut current = false;
    let mut last = None;
    let mut changed = None;
    // The saves of this version, and those moved up to it, by their files.
    let mut kept = Vec::new();
    let mut moved = Vec::new();
    let back = |text: &str| -> Result<String, String> {
        let save = read_save::<F>(text).map_err(|e| e.to_string())?;
        write(&save).map_err(|e| format!("it can't be written back: {e}"))
    };
    for (file, text) in files {
        let (file, text) = (file.as_ref(), text.as_ref());
        let Some((of, what)) = version_and_what(file) else {
            problems.push(format!("{file}: its name isn't `v<N>_<what>.ron`"));
            continue;
        };
        last = Some(what.to_owned());
        let holds = match parse::<SaveHeader<F>>(text) {
            Ok(header) => header.version,
            Err(e) => {
                problems.push(format!("{file}: {e}"));
                continue;
            }
        };
        if holds != of {
            problems.push(format!("{file}: it holds a save of version {holds}"));
        } else if of > version {
            problems.push(format!(
                "{file}: a build wrote version {of}, and `VERSION` is {version}: never lower it"
            ));
        } else if of == version {
            current = true;
            let form = match back(text) {
                Ok(again) if again.lines().eq(text.lines()) => None,
                Ok(again) => Some(format!("it is written back as {again}")),
                Err(why) => Some(why),
            };
            if let Some(why) = form {
                problems.push(format!("{file}: {why}"));
                changed.get_or_insert_with(|| what.to_owned());
            }
            kept.push((file.to_owned(), what.to_owned(), text.to_owned()));
        } else if of >= F::OLDEST {
            match back(text) {
                Ok(again) => moved.push((file.to_owned(), what.to_owned(), again)),
                Err(why) => problems.push(format!("{file}: {why}")),
            }
        }
        // One older than that is refused as too old, by its header.
    }
    // A changed form is told once, by its own files.
    if changed.is_none() {
        problems.extend(
            moved
                .iter()
                .filter_map(|save| wrongly_moved::<F>(save, &kept)),
        );
    }
    let still = if problems.is_empty() || F::OLDEST >= version {
        String::new()
    } else {
        format!(
            " The files of versions {} to {} must still read, through `SaveFormat::upgrade`.",
            F::OLDEST,
            version - 1
        )
    };

    if let Some(what) = changed {
        let next = version.saturating_add(1);
        // A writer of its own may give a text that isn't RON's: as it is.
        let new = set_field(&new, &[], "version", &next.to_string()).unwrap_or(new);
        problems.push(format!(
            "The saved form of {name} changed, and its version didn't: a player's save of \
             version {version} no longer reads, or reads wrong. Undo the change, or raise \
             `VERSION` to {next}, keep the old files as they are, and add v{next}_{what}.ron. A \
             player's save of version {version} then reads only if `OLDEST` and `upgrade` in \
             `SaveFormat` say how.{still}\n\n{new}"
        ));
    } else if !current {
        let what = last.unwrap_or_else(|| "first".to_owned());
        problems.push(format!(
            "No file holds a {name} of version {version}, which this build writes. Keep the old \
             files as they are, and add v{version}_{what}.ron.{still}\n\n{new}"
        ));
    } else if !still.is_empty() {
        problems.push(still.trim_start().to_owned());
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// A save of a kept file: the file's name, its `<what>` and the text.
type KeptFile = (String, String, String);

/// What is wrong with an older file's save as `upgrade` made it: it isn't of
/// this version, or isn't the one a file of `kept`, this version's, holds
/// under the same `<what>`.
fn wrongly_moved<F: SaveFormat>(
    (file, what, again): &KeptFile,
    kept: &[KeptFile],
) -> Option<String> {
    let version = F::VERSION;
    if !parse::<SaveHeader<F>>(again).is_ok_and(|header| header.is_current()) {
        return Some(format!(
            "{file}: `upgrade` doesn't make it a save of version {version}: {again}"
        ));
    }
    let (other, _, text) = kept
        .iter()
        .find(|(_, of, text)| of == what && !text.lines().eq(again.lines()))?;
    Some(format!(
        "{file}: `upgrade` makes it {again}, and {other} is {}",
        text.trim_end()
    ))
}

/// The `N` and the `<what>` of a file named `v<N>_<what>.ron`.
fn version_and_what(file: &str) -> Option<(u32, &str)> {
    let (version, what) = file
        .strip_suffix(".ron")?
        .strip_prefix('v')?
        .split_once('_')?;
    if what.is_empty() {
        return None;
    }
    Some((version.parse().ok()?, what))
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Toy {
        version: u32,
        gold: u32,
    }

    impl SaveFormat for Toy {
        const NAME: &'static str = "Toy";
        const VERSION: u32 = 2;
    }

    const TOY: Toy = Toy {
        version: 2,
        gold: 7,
    };

    /// [`Toy`] with its field renamed, and its version as it was.
    #[derive(Debug, Serialize, Deserialize)]
    struct Renamed {
        version: u32,
        coins: u32,
    }

    impl SaveFormat for Renamed {
        const NAME: &'static str = "Toy";
        const VERSION: u32 = 2;
    }

    /// [`Toy`] with a field an old save reads without, its version as it was.
    #[derive(Debug, Serialize, Deserialize)]
    struct Added {
        version: u32,
        gold: u32,
        #[serde(default)]
        gems: u32,
    }

    impl SaveFormat for Added {
        const NAME: &'static str = "Toy";
        const VERSION: u32 = 2;
    }

    const V1: (&str, &str) = ("v1_start.ron", "(version:1,money:\"7\")");
    const V2: (&str, &str) = ("v2_start.ron", "(version:2,gold:7)");

    /// What the check says of `files` for [`Toy`].
    fn toy(files: &[(&str, &str)]) -> Result<(), String> {
        saved_forms(files.iter().copied(), &TOY, write_save)
    }

    #[test]
    fn a_save_reads_back_and_another_version_is_told_from_damage() {
        let text = write_save(&TOY).unwrap();
        assert_eq!(text, "(version:2,gold:7)");
        assert_eq!(read_save(&text), Ok(TOY));
        // By the version alone, whatever the rest holds.
        assert_eq!(
            read_save::<Toy>("(version:3,gems:[1])"),
            Err(SaveError::Newer { found: 3, reads: 2 })
        );
        assert_eq!(
            read_save::<Toy>(V1.1),
            Err(SaveError::TooOld { found: 1, reads: 2 })
        );
        for damaged in [
            "",
            "(gold: ",
            "(gold:7)",
            "(version:2)",
            "(version:2,gold:-1)",
        ] {
            assert!(
                matches!(read_save::<Toy>(damaged), Err(SaveError::Unreadable(_))),
                "{damaged:?}"
            );
        }
    }

    #[test]
    fn a_save_that_does_not_read_back_is_not_written() {
        let old = Toy { version: 1, ..TOY };
        assert_eq!(
            write_save(&old),
            Err(SaveError::TooOld { found: 1, reads: 2 })
        );
    }

    #[test]
    fn saved_forms_that_hold_pass() {
        assert_eq!(toy(&[V1, V2]), Ok(()));
        // A file's own line ends are its editor's.
        assert_eq!(toy(&[("v2_start.ron", "(version:2,gold:7)\r\n")]), Ok(()));
        check_saved_forms([V1, V2], &TOY, write_save);
    }

    #[test]
    fn a_field_renamed_without_a_new_version_fails_with_the_text_to_add() {
        let sample = Renamed {
            version: 2,
            coins: 7,
        };
        let report = saved_forms([V1, V2], &sample, write_save).unwrap_err();
        assert!(
            report.starts_with("v2_start.ron: the save can't be read: "),
            "{report}"
        );
        assert!(
            report.contains(
                "raise `VERSION` to 3, keep the old files as they are, and add v3_start.ron. A \
                 player's save of version 2 then reads only if `OLDEST` and `upgrade` in \
                 `SaveFormat` say how.\n\n"
            ),
            "{report}"
        );
        assert!(report.ends_with("\n\n(version:3,coins:7)"), "{report}");
    }

    #[test]
    fn a_field_added_with_a_default_fails_too() {
        let sample = Added {
            version: 2,
            gold: 7,
            gems: 1,
        };
        let report = saved_forms([V2], &sample, write_save).unwrap_err();
        assert!(
            report.starts_with("v2_start.ron: it is written back as (version:2,gold:7,gems:0)\n"),
            "{report}"
        );
        assert!(
            report.ends_with("\n\n(version:3,gold:7,gems:1)"),
            "{report}"
        );
    }

    #[test]
    fn a_version_with_no_file_fails_with_the_text_to_add() {
        let report = toy(&[V1]).unwrap_err();
        assert!(report.starts_with("No file holds a Toy of version 2"));
        assert!(
            report.ends_with("add v2_start.ron.\n\n(version:2,gold:7)"),
            "{report}"
        );
        let report = toy(&[]).unwrap_err();
        assert!(report.contains("add v2_first.ron."), "{report}");
    }

    #[test]
    fn a_file_that_is_not_what_its_name_says_fails() {
        for (file, says) in [
            (("start.ron", V2.1), "its name isn't `v<N>_<what>.ron`"),
            (("v2_.ron", V2.1), "its name isn't `v<N>_<what>.ron`"),
            (("v2_start.txt", V2.1), "its name isn't `v<N>_<what>.ron`"),
            (("v1_start.ron", V2.1), "it holds a save of version 2"),
            (("v2_more.ron", V1.1), "it holds a save of version 1"),
            (("v1_start.ron", "(money:7)"), "the save can't be read"),
            (("v3_start.ron", "(version:3)"), "never lower it"),
        ] {
            let report = toy(&[file, V2]).unwrap_err();
            assert!(
                report.starts_with(&format!("{}: ", file.0)) && report.contains(says),
                "{report}"
            );
            // The form itself holds.
            assert!(!report.contains("changed"), "{report}");
        }
    }

    #[test]
    fn a_sample_its_own_reader_refuses_fails() {
        let old = Toy { version: 1, ..TOY };
        let report = saved_forms([V2], &old, write_save).unwrap_err();
        assert!(report.starts_with("the sample Toy can't be written: "));
        let own = |save: &Toy| ::ron::to_string(save);
        let report = saved_forms([V2], &old, own).unwrap_err();
        assert!(report.starts_with("the sample Toy doesn't read back"));
    }

    #[test]
    fn a_writer_that_refuses_a_kept_save_fails() {
        let write = |save: &Toy| {
            if save.gold == 7 {
                Err("no sevens")
            } else {
                Ok(format!("(version:2,gold:{})", save.gold))
            }
        };
        let report = saved_forms([V2], &Toy { gold: 8, ..TOY }, write).unwrap_err();
        assert!(
            report.starts_with("v2_start.ron: it can't be written back: no sevens\n"),
            "{report}"
        );
    }

    #[test]
    #[should_panic(expected = "No file holds a Toy of version 2")]
    fn the_check_panics_with_the_report() {
        check_saved_forms([V1], &TOY, write_save);
    }

    /// [`Toy`] with its first version read: `money`, a text.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Chain {
        version: u32,
        gold: u32,
    }

    #[derive(Deserialize)]
    #[serde(rename = "Toy")]
    struct ChainV1 {
        money: String,
    }

    impl SaveFormat for Chain {
        const NAME: &'static str = "Toy";
        const VERSION: u32 = 2;
        const OLDEST: u32 = 1;

        fn upgrade<'de, D: Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
            let money = ChainV1::deserialize(from)?.money;
            // A step gone wrong, for the check to find.
            let version = if money == "99" { 1 } else { 2 };
            let gold = money.parse().map_err(serde::de::Error::custom)?;
            Ok(Self { version, gold })
        }
    }

    const CHAIN: Chain = Chain {
        version: 2,
        gold: 7,
    };

    /// What the check says of `files` for [`Chain`], written by `write`.
    fn chain(
        files: &[(&str, &str)],
        write: fn(&Chain) -> Result<String, SaveError>,
    ) -> Result<(), String> {
        saved_forms(files.iter().copied(), &CHAIN, write)
    }

    /// The end of a report on [`Chain`]'s files.
    const STILL: &str =
        "The files of versions 1 to 1 must still read, through `SaveFormat::upgrade`.";

    #[test]
    fn an_older_save_the_format_reads_comes_back_as_this_version() {
        assert_eq!(read_save(V1.1), Ok(CHAIN));
        assert_eq!(read_save(V2.1), Ok(CHAIN));
        assert_eq!(
            read_save::<Chain>("(version:0)"),
            Err(SaveError::TooOld { found: 0, reads: 1 })
        );
        assert_eq!(
            read_save::<Chain>("(version:3)"),
            Err(SaveError::Newer { found: 3, reads: 2 })
        );
        // With its place, as a save of this version has.
        assert_eq!(
            read_save::<Chain>("(version:1,\nmoney:7)")
                .unwrap_err()
                .to_string(),
            "the save can't be read: 2:7: Expected string"
        );
    }

    /// A form whose first version reads as its second.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Same {
        version: u32,
    }
    impl SaveFormat for Same {
        const NAME: &'static str = "Same";
        const VERSION: u32 = 2;
        const OLDEST: u32 = 1;

        fn upgrade<'de, D: Deserializer<'de>>(_: u32, from: D) -> Result<Self, D::Error> {
            Self::deserialize(from)
        }
    }

    #[test]
    fn a_save_that_says_an_older_version_is_not_written() {
        let old = Chain {
            version: 1,
            ..CHAIN
        };
        // Its text has no `money`, so it doesn't read as version 1.
        assert!(matches!(write_save(&old), Err(SaveError::Unreadable(_))));

        assert_eq!(
            write_save(&Same { version: 1 }),
            Err(SaveError::TooOld { found: 1, reads: 2 })
        );
        assert_eq!(write_save(&Same { version: 2 }).unwrap(), "(version:2)");
    }

    #[test]
    fn a_chain_whose_files_all_read_passes() {
        let dropped = ("v0_start.ron", "(version:0,purse:[7])");
        let alone = ("v1_rich.ron", "(version:1,money:\"900\")");
        assert_eq!(chain(&[dropped, V1, alone, V2], write_save), Ok(()));
        // The same save, whatever the file's line ends.
        let ended = ("v2_start.ron", "(version:2,gold:7)\r\n");
        assert_eq!(chain(&[V1, ended], write_save), Ok(()));
    }

    #[test]
    fn a_step_that_fails_or_gives_another_save_fails() {
        let own =
            |save: &Chain| ::ron::to_string(save).map_err(|e| SaveError::Unreadable(e.to_string()));
        for (file, says) in [
            (
                ("v1_start.ron", "(version:1,gold:7)"),
                "v1_start.ron: the save can't be read: ",
            ),
            (
                ("v1_start.ron", "(version:1,money:\"8\")"),
                "v1_start.ron: `upgrade` makes it (version:2,gold:8), and v2_start.ron is \
                 (version:2,gold:7)\n",
            ),
            (
                ("v1_old.ron", "(version:1,money:\"99\")"),
                "v1_old.ron: `upgrade` doesn't make it a save of version 2: (version:1,gold:99)\n",
            ),
        ] {
            let report = chain(&[file, V2], own).unwrap_err();
            assert!(report.starts_with(says), "{report}");
            assert!(report.ends_with(STILL), "{report}");
        }
        // The engine's own writer refuses the last one itself.
        let old = ("v1_old.ron", "(version:1,money:\"99\")");
        let report = chain(&[old, V2], write_save).unwrap_err();
        assert!(
            report.starts_with("v1_old.ron: it can't be written back: "),
            "{report}"
        );
    }

    #[test]
    fn a_changed_form_with_a_chain_says_that_the_old_files_must_still_read() {
        let changed = ("v2_start.ron", "(version:2,coins:7)");
        let report = chain(&[V1, changed], write_save).unwrap_err();
        assert_eq!(report.matches("v1_start.ron").count(), 0, "{report}");
        assert!(
            report.ends_with(&format!(" {STILL}\n\n(version:3,gold:7)")),
            "{report}"
        );
        let report = chain(&[V1], write_save).unwrap_err();
        // Nothing broke but the file that isn't there.
        assert!(
            report.ends_with("add v2_start.ron.\n\n(version:2,gold:7)"),
            "{report}"
        );
    }
}
