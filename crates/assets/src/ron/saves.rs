//! A game's save as RON text: written, read by the build of its version
//! alone, and its form held by a test ([`check_saved_forms`]).
use crate::prelude::*;

use core::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;
use shuyi_core::save::{SaveError, SaveFormat, SaveHeader};

use crate::ron_text::set_field;

/// The save in `text`, if this build can read it: its version first, so a
/// save of another version is told from a damaged one, then the save.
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
/// [`SaveError::Newer`] or [`SaveError::TooOld`] for a save of another
/// version than [`F::VERSION`](SaveFormat::VERSION), and
/// [`SaveError::Unreadable`] for a text that is no save of the format.
pub fn read_save<F: SaveFormat + DeserializeOwned>(text: &str) -> Result<F, SaveError> {
    parse::<SaveHeader<F>>(text)?.check()?;
    parse(text)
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
/// [`SaveError::Unreadable`] for a save RON can't write, and what
/// [`read_save`] says of its text: one whose `version` isn't
/// [`F::VERSION`](SaveFormat::VERSION), say.
pub fn write_save<F: SaveFormat + Serialize + DeserializeOwned>(
    save: &F,
) -> Result<String, SaveError> {
    let text = ::ron::to_string(save).map_err(|e| SaveError::Unreadable(e.to_string()))?;
    read_save::<F>(&text)?;
    Ok(text)
}

/// Checks, in a game's test, that the saved form of `F` is the one its
/// [`VERSION`](SaveFormat::VERSION) has always had, over the saves kept
/// beside the tests: a field added, renamed or retyped without a new
/// version fails here, and not on a player's save.
///
/// `files` are those saves, each its name and its text, named
/// `v<N>_<what>.ron` for the version `N` that wrote it. `sample` is a save
/// the test makes, and `write` the function the game writes one with
/// ([`write_save`], or its own). Each file of this version must read, and
/// be written back as the same lines, and there must be one. Each file of
/// an older version must be refused as older.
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
            let form = match read_save::<F>(text) {
                Err(e) => Some(format!("{file}: {e}")),
                Ok(save) => match write(&save) {
                    Err(e) => Some(format!("{file}: it can't be written back: {e}")),
                    Ok(again) if again.lines().eq(text.lines()) => None,
                    Ok(again) => Some(format!("{file}: it is written back as {again}")),
                },
            };
            if let Some(form) = form {
                problems.push(form);
                changed.get_or_insert_with(|| what.to_owned());
            }
        }
        // An older one was just refused as older, by its header.
    }

    if let Some(what) = changed {
        let next = version.saturating_add(1);
        // A writer of its own may give a text that isn't RON's: as it is.
        let new = set_field(&new, &[], "version", &next.to_string()).unwrap_or(new);
        problems.push(format!(
            "The saved form of {name} changed, and its version didn't: a player's save of \
             version {version} no longer reads, or reads wrong. Undo the change, or raise \
             `VERSION` to {next}, keep the old files as they are, and add v{next}_{what}.ron:\n\n{new}"
        ));
    } else if !current {
        let what = last.unwrap_or_else(|| "first".to_owned());
        problems.push(format!(
            "No file holds a {name} of version {version}, which this build writes. Keep the old \
             files as they are, and add v{version}_{what}.ron:\n\n{new}"
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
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
                "raise `VERSION` to 3, keep the old files as they are, and add v3_start.ron:"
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
            report.ends_with("add v2_start.ron:\n\n(version:2,gold:7)"),
            "{report}"
        );
        let report = toy(&[]).unwrap_err();
        assert!(report.contains("add v2_first.ron:"), "{report}");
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
}
