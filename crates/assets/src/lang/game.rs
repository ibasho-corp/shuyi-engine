//! A game's languages read from its bundle ([`from_bundle`]): the source's
//! screen text and every pack in the languages' folder, from their text or
//! as a pack of the files bakes them.
use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};

use super::formats::{PlacedEnglish, PlacedEnglishRon};
use super::{
    INFO_FILE, Lang, LangPackRon, NOT_A_LANGUAGE_FILE, NUMBERS_FILE, UI_FILE, is_copy_file,
    numbers, pack_code,
};
use crate::bundle::Bundle;
use crate::error::ContentError;
use crate::format::{Formats, join};
use crate::import_settings::is_settings_file;

/// `path` inside the folder `dir`: the name of the folder in `dir` it is
/// in, and its path there. `None` for a file outside `dir` or directly in
/// it.
fn in_language<'a>(dir: &str, path: &'a str) -> Option<(&'a str, &'a str)> {
    path.strip_prefix(dir)?.strip_prefix('/')?.split_once('/')
}

/// The path of each pack's `lang.ron` in the languages' folder `dir` of
/// `bundle` (`lang/ja/lang.ron`), in path order: what a game's bake names
/// one by one ([`Bake::asset`](crate::pack::Bake::asset)), as a pack's
/// other files are of its kind too by their extension.
pub fn pack_files(bundle: &Bundle, dir: &str) -> Vec<&'static str> {
    let mut files = bundle.files_under(dir);
    files.retain(|path| in_language(dir, path).is_some_and(|(_, name)| name == INFO_FILE));
    files
}

/// Whether the file at `path` is one the languages in the folder `dir` are
/// read from, or an error among them: not a language's own copy of a
/// game's file ([`localized_path`](super::localized_path)) nor an import
/// settings file. A game that reloads its text as files change asks it of
/// a file no read has met, a new language's.
pub fn is_text_file(dir: &str, path: &str) -> bool {
    in_language(dir, path).is_some_and(|(_, name)| !is_copy_file(name)) && !is_settings_file(path)
}

/// The languages of the game in `bundle`: its source's screen text and a
/// pack for every folder in `dir` (`lang`), each named by its tag, as
/// `packs` says: the language the game is written in, the file its text is
/// in ([`LangPackRon::source_file`]; `<dir>/<code>/ui.ron` without one),
/// and the dialogue's limits and tokens, if the game has any
/// ([`LangPackRon::unlimited`]). A bundle with no such folder gives the
/// source alone. How the source writes numbers is
/// `<dir>/<code>/numbers.ron`, wherever its text is
/// ([`Lang::numbers_in`]).
///
/// The source is read once, however many packs there are, and `check`, the
/// game's own check of its text by key, sees it. A file a pack of the files
/// baked ([`Bake`](crate::pack::Bake)) is read from its binary form with
/// no text parsed: its checks were the bake's. Files keep to the limits of
/// `formats`.
///
/// # Errors
///
/// Every problem of every file, as [`from_files_in`](super::from_files_in)
/// finds them, each naming its file. With the source broken the packs are
/// not checked, as each entry would be an unknown key.
///
/// # Example
///
/// ```
/// use shuyi_assets::bundle::{Bundle, Layer};
/// use shuyi_assets::format::Formats;
/// use shuyi_assets::lang::{LangCode, LangPackRon, from_bundle};
///
/// static FILES: &[(&str, &[u8])] = &[
///     ("en.ron", br#"{ "title.name": "Box Pusher" }"#),
///     ("lang/fr/lang.ron", br#"(name: "Fran\u{e7}ais", made_by: Machine)"#),
///     ("lang/fr/ui.ron", br#"[(key: "title.name", source: "Box Pusher", text: "Pousse-caisse")]"#),
/// ];
/// let bundle = Bundle::new(vec![Layer::table("files", FILES)]);
/// let packs = LangPackRon::unlimited().source_file("en.ron");
/// let lang = from_bundle(&Formats::new(), &bundle, "lang", packs, |_| Ok(())).unwrap();
/// let french = LangCode::new("fr").unwrap();
/// assert_eq!(lang.text(&french, "title.name"), "Pousse-caisse");
/// ```
pub fn from_bundle(
    formats: &Formats,
    bundle: &Bundle,
    dir: &str,
    mut packs: LangPackRon,
    check: impl FnOnce(&BTreeMap<String, String>) -> Result<(), Vec<ContentError>>,
) -> Result<Lang, Vec<ContentError>> {
    let mut errors = Vec::new();
    let source = packs.source.clone();
    let source_path = packs.english_path(dir);
    let numbers_path = join(&join(dir, source.code.as_str()), NUMBERS_FILE);
    let mut tags = BTreeSet::new();
    for path in bundle.files_under(dir) {
        if is_settings_file(path) || path == source_path || path == numbers_path {
            continue;
        }
        match in_language(dir, path) {
            Some((tag, _)) if tag != source.code.as_str() => {
                tags.insert(tag);
            }
            _ => errors.push(ContentError::new(
                bundle.display_path(path),
                NOT_A_LANGUAGE_FILE,
            )),
        }
    }
    let read = formats
        .read_by(&PlacedEnglishRon, bundle, &source_path)
        .and_then(|english| {
            check(&english.0)?;
            Ok(english)
        });
    let PlacedEnglish(english, places) = match read {
        Ok(english) => english,
        Err(e) => {
            errors.extend(e);
            return Err(errors);
        }
    };
    let own_numbers = if bundle.has(&numbers_path) {
        match bundle.source(&numbers_path) {
            Ok((shown, text)) => numbers::read((&shown, &text), &mut errors),
            Err(e) => {
                errors.push(e);
                None
            }
        }
    } else {
        None
    };
    packs.english = Some(english);
    let mut read = BTreeMap::new();
    for tag in tags {
        let folder = join(dir, tag);
        let code = match pack_code(tag) {
            Ok(code) => code,
            Err(message) => {
                errors.push(ContentError::new(bundle.display_path(&folder), message));
                continue;
            }
        };
        let info = join(&folder, INFO_FILE);
        if !bundle.has(&info) {
            let lacks = [info, join(&folder, UI_FILE)];
            let lacks = lacks.iter().filter(|path| !bundle.has(path));
            errors.extend(lacks.map(|path| ContentError::not_found(bundle.display_path(path))));
            continue;
        }
        match formats.read_by(&packs, bundle, &info) {
            Ok(pack) => {
                read.insert(code, pack);
            }
            Err(e) => errors.extend(e),
        }
    }
    let english = packs.english.unwrap_or_default();
    // Each pack's texts were checked as it was read or baked.
    let tag = source.code.as_str();
    let of_source = numbers::among(tag, (&source, own_numbers.as_ref()), &read);
    let shown = bundle.display_path(&source_path);
    let text = bundle.file(&source_path).unwrap_or_default();
    numbers::check(
        (&shown, &text),
        english.iter(),
        (tag, of_source),
        &mut errors,
    );
    if !errors.is_empty() {
        return Err(errors);
    }
    let data = packs.data.unwrap_or_default();
    Ok(Lang {
        numbers: own_numbers,
        ..Lang::with_source(english, data, read)
            .with_places(places)
            .with_source_lang(source)
    })
}
