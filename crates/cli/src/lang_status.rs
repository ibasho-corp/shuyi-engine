//! `lang-status <tag>`: what a language pack of the game lacks:
//! the **missing** keys (no entry), the **stale** ones (an entry made
//! from source text that has since changed) and the **orphaned** dialogue
//! entries (their line was reworded or cut, so it has a new id or none),
//! each with the untranslated line of its scene nearest to what it
//! translated. All show in the game as a shorter tag's pack or the source
//! language has them ([`Lang::chain`]) and fail no gate; this lists them
//! for whoever translates. After a part's stale keys come its entries
//! with **missing forms**, when it has any: a plural or selectordinal with
//! no branch for a category the pack's language has, so a number of that
//! category shows `other` ([`LangStatus::missing_forms`](shuyi_assets::lang::LangStatus::missing_forms); French's,
//! Spanish's, Italian's and Portuguese's `many` of a million isn't asked).
//! Then, for the screen text, its entries **too long** for their place:
//! wider than their key's `max_cells` in the source's `ui.ron`
//! ([`Lang::overflow`]), each message's widest form, measured with the
//! font atlas's wide glyphs. They fail no gate either. Screen text comes first, then the
//! data's, then the dialogue's, each with its counts. Test text (the
//! `test*.dlg` scenes, data ids starting with `test`) is left out, and
//! counted, except in the report of the test pack (code `test`); `--only`
//! and `--file` narrow the report. The game gives its languages
//! ([`crate::GameTools::lang`]).

use std::fmt::Write as _;

use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::{
    Lang, LangCode, LangPack, LineText, MadeBy, MissingForms, Orphan, Overflow,
};

/// The code of the pack whose report keeps the test text.
pub const TEST_PACK: &str = "test";

/// The three parts of a pack's text, in the order the report gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// `#[non_exhaustive]` (ADR-0039, kind 6): new parts come, so a `match`
// outside this crate keeps a `_` arm.
#[non_exhaustive]
pub enum Part {
    /// `ui.ron`: the screens' text.
    Screen,
    /// `data.ron`: names, tips, titles and notes.
    Data,
    /// `dialogue/`: lines and captions.
    Dialogue,
}

impl Part {
    const ALL: [Self; 3] = [Self::Screen, Self::Data, Self::Dialogue];

    fn heading(self) -> &'static str {
        match self {
            Self::Screen => "screen text",
            Self::Data => "data",
            Self::Dialogue => "dialogue",
        }
    }
}

/// What to narrow the report to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Options {
    /// Only this part (`--only ui|data|dialogue`).
    pub only: Option<Part>,
    /// Only the lines and captions of this `.dlg` file, by stem
    /// (`--file ch01`); this is dialogue only.
    pub file: Option<String>,
}

/// The pack code and options of `lang-status`'s arguments.
pub fn parse_args(args: &[String]) -> Result<(String, Options), String> {
    let mut code = None;
    let mut options = Options::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--only" => {
                options.only = Some(match args.next().map(String::as_str) {
                    Some("ui") => Part::Screen,
                    Some("data") => Part::Data,
                    Some("dialogue") => Part::Dialogue,
                    _ => return Err("--only takes ui, data or dialogue".to_owned()),
                });
            }
            "--file" => match args.next() {
                Some(stem) => options.file = Some(stem.trim_end_matches(".dlg").to_owned()),
                None => return Err("--file takes a .dlg file name, like ch01".to_owned()),
            },
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            _ if code.is_none() => code = Some(arg.clone()),
            _ => return Err("only one language code".to_owned()),
        }
    }
    if options.file.is_some() && options.only.is_some_and(|part| part != Part::Dialogue) {
        return Err("--file is dialogue; it can't go with --only ui or data".to_owned());
    }
    let code = code.ok_or("no language code")?;
    Ok((code, options))
}

/// Whether the report lists a key ([`Scope::listed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Listed {
    Yes,
    /// Not in the parts or the file asked for.
    No,
    /// Test text, left out of every pack's report but the test pack's.
    TestText,
}

/// What the report counts and prints for one pack.
struct Scope<'a> {
    lang: &'a Lang,
    options: &'a Options,
    /// Whether test text counts (it does for the test pack only).
    tests: bool,
    /// Missing and stale test texts left out so far.
    left_out: usize,
}

impl Scope<'_> {
    fn part_of(&self, key: &str) -> Part {
        if self.lang.has(key) {
            Part::Screen
        } else if self.lang.source().lines.contains_key(key) {
            Part::Dialogue
        } else {
            Part::Data
        }
    }

    fn shows(&self, part: Part) -> bool {
        let file = self.options.file.as_ref().map(|_| Part::Dialogue);
        self.options
            .only
            .or(file)
            .is_none_or(|wanted| wanted == part)
    }

    /// Whether the report lists `key`; counts it when it is left out as
    /// test text.
    fn keeps(&mut self, key: &str) -> bool {
        match self.listed(key) {
            Listed::Yes => true,
            Listed::No => false,
            Listed::TestText => {
                self.left_out += 1;
                false
            }
        }
    }

    /// Whether the report lists `key`, or leaves it out as test text.
    fn listed(&self, key: &str) -> Listed {
        let part = self.part_of(key);
        if !self.shows(part) {
            return Listed::No;
        }
        let line = self.lang.source().lines.get(key);
        if let (Some(stem), Some(line)) = (&self.options.file, line)
            && line.file != *stem
        {
            return Listed::No;
        }
        // Test text is the `test*.dlg` scenes' and the data whose id
        // starts with `test` (`names.test_guide`, `chapters.test.title`).
        let test = match (part, line) {
            (Part::Dialogue, Some(line)) => line.file.starts_with("test"),
            (Part::Data, _) => key
                .split('.')
                .nth(1)
                .is_some_and(|id| id.starts_with("test")),
            _ => false,
        };
        if test && !self.tests {
            Listed::TestText
        } else {
            Listed::Yes
        }
    }

    fn keeps_orphan(&self, orphan: &Orphan) -> bool {
        if !self.shows(Part::Dialogue) {
            return false;
        }
        match &self.options.file {
            None => true,
            Some(stem) => orphan
                .nearest
                .as_ref()
                .and_then(|key| self.lang.source().lines.get(key))
                .is_some_and(|line| line.file == *stem),
        }
    }
}

/// The report for the pack `code` of `lang` (a tag in any spelling
/// [`LangCode::parse`] reads: `pt_br` is `pt-BR`), or why there is none.
/// `variants` are a line's variants, in the pack files' order; `widths`
/// measure the screen text against its places (the font atlas's,
/// [`CellWidths::of`], or [`CellWidths::NARROW`]).
pub fn report<S: AsRef<str>>(
    lang: &Lang,
    variants: &[S],
    widths: &CellWidths,
    code: &str,
    options: &Options,
) -> Result<String, String> {
    let known = || {
        let codes: Vec<&str> = lang.codes().map(LangCode::as_str).collect();
        format!("the packs are: {}", codes.join(", "))
    };
    let code = LangCode::parse(code).map_err(|_| format!("no language \"{code}\"; {}", known()))?;
    let (Some(pack), Some(status)) = (lang.pack(&code), lang.status(&code)) else {
        return Err(format!("no language pack \"{code}\"; {}", known()));
    };
    let made_by = match &pack.info.made_by {
        MadeBy::Machine => "machine-made".to_owned(),
        MadeBy::Human(credit) => format!("by {credit}"),
    };
    let mut scope = Scope {
        lang,
        options,
        tests: code.as_str() == TEST_PACK,
        left_out: 0,
    };
    let missing: Vec<&String> = status.missing.iter().filter(|k| scope.keeps(k)).collect();
    let stale: Vec<&String> = status.stale.iter().filter(|k| scope.keeps(k)).collect();
    // Not counted as left out: an entry with missing forms is translated.
    let missing_forms: Vec<&MissingForms> = status
        .missing_forms
        .iter()
        .filter(|m| scope.listed(&m.key) == Listed::Yes)
        .collect();
    let overflow = if scope.shows(Part::Screen) {
        lang.overflow(&code, widths).unwrap_or_default()
    } else {
        Vec::new()
    };
    let orphans: Vec<&Orphan> = status
        .orphans
        .iter()
        .filter(|o| scope.keeps_orphan(o))
        .collect();
    let mut out = format!(
        "lang-status {code} ({}, {made_by}): {} missing, {} stale, {} orphaned",
        pack.info.name,
        missing.len(),
        stale.len(),
        orphans.len()
    );
    if scope.left_out > 0 {
        // Writing to a `String` can't fail.
        let _ = write!(out, "; {} test texts left out", scope.left_out);
    }
    out.push('\n');
    for part in Part::ALL.into_iter().filter(|&part| scope.shows(part)) {
        let of_part = |keys: &[&String]| -> Vec<String> {
            keys.iter()
                .filter(|k| scope.part_of(k) == part)
                .map(|k| (*k).clone())
                .collect()
        };
        let (missing, stale) = (of_part(&missing), of_part(&stale));
        let orphans: &[&Orphan] = if part == Part::Dialogue {
            &orphans
        } else {
            &[]
        };
        let _ = write!(
            out,
            "{}: {} missing, {} stale",
            part.heading(),
            missing.len(),
            stale.len()
        );
        match part {
            Part::Screen => {
                let _ = write!(out, ", {} too long", overflow.len());
            }
            Part::Dialogue => {
                let _ = write!(out, ", {} orphaned", orphans.len());
            }
            Part::Data => {}
        }
        out.push('\n');
        write_missing(&mut out, lang, &missing);
        write_stale(&mut out, lang, pack, &stale);
        let forms: Vec<&MissingForms> = missing_forms
            .iter()
            .copied()
            .filter(|m| scope.part_of(&m.key) == part)
            .collect();
        write_missing_forms(&mut out, pack, &forms);
        if part == Part::Screen {
            write_overflow(&mut out, &overflow);
        }
        if !orphans.is_empty() {
            out.push_str("orphaned:\n");
        }
        for orphan in orphans {
            write_orphan(&mut out, lang, variants, orphan);
        }
    }
    Ok(out)
}

fn write_missing(out: &mut String, lang: &Lang, missing: &[String]) {
    if !missing.is_empty() {
        out.push_str("missing:\n");
    }
    for key in missing {
        let source = lang.source_text(key).unwrap_or_default();
        let _ = writeln!(out, "  {key}\n    source: {source:?}");
    }
}

fn write_stale(out: &mut String, lang: &Lang, pack: &LangPack, stale: &[String]) {
    if !stale.is_empty() {
        out.push_str("stale:\n");
    }
    for key in stale {
        let entry = pack.entry(key).map(|e| &e.source);
        let was = entry.or_else(|| pack.line(key).map(|e| &e.source));
        let was = was.map_or("", String::as_str);
        let now = lang.source_text(key).unwrap_or_default();
        let _ = writeln!(out, "  {key}\n    was: {was:?}\n    now: {now:?}");
    }
}

fn write_missing_forms(out: &mut String, pack: &LangPack, forms: &[&MissingForms]) {
    if !forms.is_empty() {
        out.push_str("missing forms:\n");
    }
    for entry in forms {
        let lacks: Vec<&str> = entry.lacks.iter().map(|c| c.name()).collect();
        let text = pack.entry(&entry.key).map_or("", |e| e.text.as_str());
        let _ = writeln!(
            out,
            "  {}\n    lacks: {}\n    text: {text:?}",
            entry.key,
            lacks.join(", ")
        );
    }
}

fn write_overflow(out: &mut String, overflow: &[Overflow]) {
    if !overflow.is_empty() {
        out.push_str("too long:\n");
    }
    for entry in overflow {
        let _ = writeln!(
            out,
            "  {}\n    {} cells; the place has {}\n    text: {:?}",
            entry.key, entry.width, entry.max_cells, entry.text
        );
    }
}

fn write_orphan<S: AsRef<str>>(out: &mut String, lang: &Lang, variants: &[S], orphan: &Orphan) {
    let _ = writeln!(out, "  {}\n    was: {:?}", orphan.key, orphan.source);
    match &orphan.text {
        LineText::One(text) => {
            let _ = writeln!(out, "    text: {text:?}");
        }
        LineText::Variants(texts) => {
            // In the pack files' order.
            for variant in variants {
                let variant = variant.as_ref();
                let text = texts.get(variant).map_or("", String::as_str);
                let _ = writeln!(out, "    text_{variant}: {text:?}");
            }
        }
    }
    match &orphan.nearest {
        Some(key) => {
            let now = lang.source_text(key).unwrap_or_default();
            let _ = writeln!(out, "    nearest: {key}\n    now: {now:?}");
        }
        None => out.push_str("    nearest: no untranslated line in its scene\n"),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use shuyi_assets::dialogue::{DialogueLimits, DialogueTable, NoTokens, parse_dlg};
    use shuyi_assets::lang::{
        LangFile, PackRules, SourceText, english_from_source, from_files, pack_from_sources,
    };

    use super::*;

    /// A data text the rules never refuse.
    fn no_problem(_: &str, _: &str) -> Option<String> {
        None
    }

    /// A game's pack rules: no tokens, no variants.
    const RULES: PackRules<'static> = PackRules::new(
        no_problem,
        &NoTokens,
        DialogueLimits::new(40, 3).with_max_text(200),
        &shuyi_assets::font::CellWidths::NARROW,
    );

    /// No variants: one text per line.
    const ONE_TEXT: [&str; 0] = [];

    fn report(lang: &Lang, code: &str, options: &Options) -> Result<String, String> {
        super::report(lang, &ONE_TEXT, &CellWidths::NARROW, code, options)
    }

    fn lang(info: &str, ui: &str) -> Lang {
        let english = r#"{"a.one": "One", "a.two": "Two", "a.three": "Three"}"#;
        let english = english_from_source("en/ui.ron", english).unwrap();
        let pack = pack_from_sources(("l", info), ("u", ui), &english, &RULES).unwrap();
        let packs = BTreeMap::from([(LangCode::new("xx").unwrap(), pack)]);
        Lang::new(english, packs)
    }

    #[test]
    fn lists_missing_and_stale_keys() {
        let ui = r#"[
            (key: "a.one", source: "One", text: "Un"),
            (key: "a.two", source: "Too", text: "Deux"),
        ]"#;
        let lang = lang(r#"(name: "Xx", made_by: Machine)"#, ui);
        assert_eq!(
            report(&lang, "xx", &Options::default()).unwrap(),
            "lang-status xx (Xx, machine-made): 1 missing, 1 stale, 0 orphaned\n\
             screen text: 1 missing, 1 stale, 0 too long\n\
             missing:\n  a.three\n    source: \"Three\"\n\
             stale:\n  a.two\n    was: \"Too\"\n    now: \"Two\"\n\
             data: 0 missing, 0 stale\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
    }

    #[test]
    fn a_complete_pack_is_one_line() {
        let ui = r#"[
            (key: "a.one", source: "One", text: "Un"),
            (key: "a.two", source: "Two", text: "Deux"),
            (key: "a.three", source: "Three", text: "Trois"),
        ]"#;
        let lang = lang(r#"(name: "Xx", made_by: Human("A. Translator"))"#, ui);
        assert_eq!(
            report(&lang, "xx", &Options::default()).unwrap(),
            "lang-status xx (Xx, by A. Translator): 0 missing, 0 stale, 0 orphaned\n\
             screen text: 0 missing, 0 stale, 0 too long\n\
             data: 0 missing, 0 stale\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
    }

    /// An entry made too long on purpose for its key's place is listed,
    /// measured with the atlas's widths; `--only data` leaves it out.
    #[test]
    fn lists_the_screen_text_too_long_for_its_place() {
        let english = r#"{
            "a.one": (text: "One", max_cells: 4, note: "A button."),
            "a.two": (text: "Two", max_cells: 5),
            "a.three": "Three",
        }"#;
        let ui = r#"[
            (key: "a.one", source: "One", text: "Einhundert"),
            (key: "a.two", source: "Two", text: "にばん"),
            (key: "a.three", source: "Three", text: "Dreihundertdreiunddreißig"),
        ]"#;
        let files = [
            ("en/ui.ron", english),
            ("xx/lang.ron", r#"(name: "Xx", made_by: Machine)"#),
            ("xx/ui.ron", ui),
        ]
        .map(|(path, source)| LangFile::new(path, Some(source)));
        let lang = from_files(&files, None, str::to_owned, &RULES).unwrap();
        let wide = CellWidths::wide("にばん".chars());
        let said = super::report(&lang, &ONE_TEXT, &wide, "xx", &Options::default()).unwrap();
        assert_eq!(
            said,
            "lang-status xx (Xx, machine-made): 0 missing, 0 stale, 0 orphaned\n\
             screen text: 0 missing, 0 stale, 2 too long\n\
             too long:\n\
             \x20 a.one\n    10 cells; the place has 4\n    text: \"Einhundert\"\n\
             \x20 a.two\n    6 cells; the place has 5\n    text: \"にばん\"\n\
             data: 0 missing, 0 stale\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
        let only_data = Options {
            only: Some(Part::Data),
            ..Options::default()
        };
        let said = super::report(&lang, &ONE_TEXT, &wide, "xx", &only_data).unwrap();
        assert!(!said.contains("too long"), "{said}");
    }

    /// A `ru` plural without `few` is listed and its pack loads; a `fr`
    /// plural without `many` (a million's) isn't; `--only data` leaves
    /// the screen text's out.
    #[test]
    fn lists_the_plurals_that_lack_a_form_of_their_language() {
        let english = r#"{"a.keys": "{n, plural, one {# key} other {# keys}}", "a.one": "One"}"#;
        let source = "{n, plural, one {# key} other {# keys}}";
        let ru = format!(
            r#"[(key: "a.keys", source: "{source}",
                 text: "{{n, plural, one {{# ключ}} many {{# ключей}} other {{# ключа}}}}"),
                (key: "a.one", source: "One", text: "Один")]"#
        );
        let fr = format!(
            r#"[(key: "a.keys", source: "{source}",
                 text: "{{n, plural, one {{# clé}} other {{# clés}}}}"),
                (key: "a.one", source: "One", text: "Un")]"#
        );
        let info = r#"(name: "Xx", made_by: Machine)"#;
        let files = [
            ("en/ui.ron", english),
            ("ru/lang.ron", info),
            ("ru/ui.ron", &ru),
            ("fr/lang.ron", info),
            ("fr/ui.ron", &fr),
        ]
        .map(|(path, source)| LangFile::new(path, Some(source)));
        let lang = from_files(&files, None, str::to_owned, &RULES).unwrap();
        assert_eq!(
            report(&lang, "ru", &Options::default()).unwrap(),
            "lang-status ru (Xx, machine-made): 0 missing, 0 stale, 0 orphaned\n\
             screen text: 0 missing, 0 stale, 0 too long\n\
             missing forms:\n\
             \x20 a.keys\n    lacks: few\n    \
             text: \"{n, plural, one {# ключ} many {# ключей} other {# ключа}}\"\n\
             data: 0 missing, 0 stale\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
        let said = report(&lang, "fr", &Options::default()).unwrap();
        assert!(!said.contains("missing forms"), "{said}");
        let only_data = Options {
            only: Some(Part::Data),
            ..Options::default()
        };
        let said = report(&lang, "ru", &only_data).unwrap();
        assert!(!said.contains("missing forms"), "{said}");
    }

    #[test]
    fn an_unknown_language_names_the_packs() {
        let lang = lang(r#"(name: "Xx", made_by: Machine)"#, "[]");
        assert_eq!(
            report(&lang, "zz", &Options::default()).unwrap_err(),
            "no language pack \"zz\"; the packs are: xx"
        );
        // English is the source, not a pack.
        assert!(report(&lang, "en", &Options::default()).is_err());
        assert_eq!(
            report(&lang, "Not A Code", &Options::default()).unwrap_err(),
            "no language \"Not A Code\"; the packs are: xx"
        );
    }

    /// A tag is read in any spelling: `pt-br` is the `pt-BR` pack.
    #[test]
    fn a_tag_in_another_spelling_names_its_pack() {
        let english = english_from_source("en/ui.ron", r#"{"a.one": "One"}"#).unwrap();
        let info = r#"(name: "Português do Brasil", made_by: Machine)"#;
        let pack = pack_from_sources(("l", info), ("u", "[]"), &english, &RULES).unwrap();
        let packs = BTreeMap::from([(LangCode::new("pt-BR").unwrap(), pack)]);
        let lang = Lang::new(english, packs);
        for spelling in ["pt-br", "pt_BR.UTF-8", "PT-BR"] {
            let said = report(&lang, spelling, &Options::default()).unwrap();
            assert!(
                said.starts_with("lang-status pt-BR (Português do Brasil, machine-made)"),
                "{said}"
            );
        }
    }

    /// The scenes of `files` (path and text), each knowing its file.
    fn table(files: &[(&str, &str)]) -> DialogueTable {
        let mut table = DialogueTable::default();
        for &(path, text) in files {
            let (parsed, errors) = parse_dlg(path, text);
            assert!(errors.is_empty(), "{errors:?}");
            for scene in parsed.into_iter().map(|p| p.scene) {
                table.files.insert(scene.id.clone(), path.to_owned());
                table.scenes.insert(scene.id.clone(), scene);
            }
        }
        table
    }

    /// The English of the lines of `dlg`, by line id.
    fn lines_of(dlg: &str) -> SourceText {
        let mut data = SourceText::default();
        data.add_dialogue(&table(&[("t.dlg", dlg)]));
        data
    }

    /// The id of the line of `data` that says `text`.
    fn id_of(data: &SourceText, text: &str) -> String {
        let line = data.lines.iter().find(|(_, line)| line.text == text);
        line.map(|(id, _)| id.clone()).unwrap()
    }

    /// Rewording an English line orphans its entry, which is paired with
    /// the new line; an orphan in a scene with nothing left to translate
    /// has no pair.
    #[test]
    fn a_reworded_line_is_an_orphan_paired_with_the_new_line() {
        let before = lines_of(
            "@scene gate\n> The gate is shut.\n> Nobody answers.\n@end\n\
             @scene road\n> Dust.\n@end\n",
        );
        // A pack that translates every line of that English.
        let entries: Vec<String> = before
            .lines
            .iter()
            .map(|(id, line)| {
                let (source, text) = (&line.text, line.text.to_uppercase());
                format!("(key: {id:?}, source: {source:?}, text: {text:?})")
            })
            .collect();
        let pack = format!("[{}]", entries.join(","));
        let lang = |data: SourceText| {
            let files = [
                ("en/ui.ron", "{}"),
                ("xx/lang.ron", r#"(name: "Xx", made_by: Machine)"#),
                ("xx/ui.ron", "[]"),
                ("xx/dialogue/t.ron", pack.as_str()),
            ]
            .map(|(path, source)| LangFile::new(path, Some(source)));
            from_files(&files, Some(data), str::to_owned, &RULES).unwrap()
        };
        assert_eq!(
            report(&lang(before.clone()), "xx", &Options::default()).unwrap(),
            "lang-status xx (Xx, machine-made): 0 missing, 0 stale, 0 orphaned\n\
             screen text: 0 missing, 0 stale, 0 too long\n\
             data: 0 missing, 0 stale\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
        // English rewords a line of `gate` and cuts the scene `road`.
        let after = lines_of("@scene gate\n> The gate is barred.\n> Nobody answers.\n@end\n");
        let new_id = id_of(&after, "The gate is barred.");
        assert_eq!(
            report(&lang(after.clone()), "xx", &Options::default()).unwrap(),
            format!(
                "lang-status xx (Xx, machine-made): 1 missing, 0 stale, 2 orphaned\n\
                 screen text: 0 missing, 0 stale, 0 too long\n\
                 data: 0 missing, 0 stale\n\
                 dialogue: 1 missing, 0 stale, 2 orphaned\n\
                 missing:\n  {new_id}\n    source: \"The gate is barred.\"\n\
                 orphaned:\n  {gate}\n    was: \"The gate is shut.\"\n    \
                 text: \"THE GATE IS SHUT.\"\n    \
                 nearest: {new_id}\n    now: \"The gate is barred.\"\n  \
                 {road}\n    was: \"Dust.\"\n    text: \"DUST.\"\n    \
                 nearest: no untranslated line in its scene\n",
                gate = id_of(&before, "The gate is shut."),
                road = id_of(&before, "Dust."),
            )
        );
        // `--file` keeps an orphan only if its paired line is in that file.
        let in_file = |stem: &str| Options {
            file: Some(stem.to_owned()),
            ..Options::default()
        };
        let report = |stem| report(&lang(after.clone()), "xx", &in_file(stem)).unwrap();
        assert!(report("t").starts_with(
            "lang-status xx (Xx, machine-made): 1 missing, 0 stale, 1 orphaned
"
        ));
        assert!(report("t").contains(&format!(
            "  {}
    was: \"The gate",
            id_of(&before, "The gate is shut.")
        )));
        assert!(report("other").contains(
            "0 missing, 0 stale, 0 orphaned
"
        ));
    }

    /// English with two `.dlg` files (a real one and a test one) and some
    /// data, and a pack that translates all of it but the test text.
    fn two_files(pack_ui: &str) -> Lang {
        let table = table(&[
            (
                "story/dialogue/ch01.dlg",
                "@scene gate\n> The gate is shut.\n@end\n",
            ),
            ("story/dialogue/test.dlg", "@scene t\n> Test line.\n@end\n"),
        ]);
        let mut data = SourceText::default();
        data.add_dialogue(&table);
        for (key, text) in [
            ("names.king", "the King"),
            ("names.test_guide", "Test Guide"),
        ] {
            data.data.insert(key.to_owned(), text.to_owned());
        }
        let gate = id_of(&data, "The gate is shut.");
        let dialogue =
            format!(r#"[(key: {gate:?}, source: "The gate is shut.", text: "LA PORTE")]"#);
        let files = [
            ("en/ui.ron", r#"{"a.one": "One"}"#),
            ("xx/lang.ron", r#"(name: "Xx", made_by: Machine)"#),
            ("xx/ui.ron", pack_ui),
            (
                "xx/data.ron",
                r#"[(key: "names.king", source: "the King", text: "le roi")]"#,
            ),
            ("xx/dialogue/ch01.ron", dialogue.as_str()),
        ]
        .map(|(path, source)| LangFile::new(path, Some(source)));
        from_files(&files, Some(data), str::to_owned, &RULES).unwrap()
    }

    const ONE: &str = r#"[(key: "a.one", source: "One", text: "Un")]"#;

    #[test]
    fn a_pack_that_translates_all_but_the_test_text_lacks_nothing() {
        let lang = two_files(ONE);
        assert_eq!(
            report(&lang, "xx", &Options::default()).unwrap(),
            "lang-status xx (Xx, machine-made): 0 missing, 0 stale, 0 orphaned; \
             2 test texts left out\n\
             screen text: 0 missing, 0 stale, 0 too long\n\
             data: 0 missing, 0 stale\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
    }

    #[test]
    fn only_narrows_the_report_to_a_part() {
        let lang = two_files("[]");
        let only = |part| Options {
            only: Some(part),
            file: None,
        };
        let ui = report(&lang, "xx", &only(Part::Screen)).unwrap();
        assert_eq!(
            ui,
            "lang-status xx (Xx, machine-made): 1 missing, 0 stale, 0 orphaned\n\
             screen text: 1 missing, 0 stale, 0 too long\nmissing:\n  a.one\n    source: \"One\"\n"
        );
        let data = report(&lang, "xx", &only(Part::Data)).unwrap();
        assert!(data.contains("\ndata: 0 missing, 0 stale\n"), "{data}");
        assert!(!data.contains("screen text"), "{data}");
        assert!(!data.contains("a.one"), "{data}");
        let dialogue = report(&lang, "xx", &only(Part::Dialogue)).unwrap();
        assert!(
            dialogue.ends_with("dialogue: 0 missing, 0 stale, 0 orphaned\n"),
            "{dialogue}"
        );
        assert!(!dialogue.contains("a.one"), "{dialogue}");
    }

    #[test]
    fn file_lists_only_that_dlg_files_lines() {
        let lang = two_files("[]");
        let file = |stem: &str| Options {
            file: Some(stem.to_owned()),
            ..Options::default()
        };
        // `ch01` is fully translated; `test` is left out for this pack.
        assert_eq!(
            report(&lang, "xx", &file("ch01")).unwrap(),
            "lang-status xx (Xx, machine-made): 0 missing, 0 stale, 0 orphaned\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
        assert_eq!(
            report(&lang, "xx", &file("test")).unwrap(),
            "lang-status xx (Xx, machine-made): 0 missing, 0 stale, 0 orphaned; \
             1 test texts left out\n\
             dialogue: 0 missing, 0 stale, 0 orphaned\n"
        );
    }

    /// The test pack's report keeps the test text, and lists a line's
    /// variants in the order given.
    #[test]
    fn the_test_pack_keeps_the_test_text_and_variants_are_listed_in_order() {
        let before = lines_of("@scene test_s\n> Old words.\n> Kept.\n@end\n");
        let after = lines_of("@scene test_s\n> New words.\n> Kept.\n@end\n");
        let old = id_of(&before, "Old words.");
        let entry = format!(r#"[(key: {old:?}, source: "Old words.", text_f: "F", text_m: "M")]"#);
        let rules = RULES.with_variants(&["m", "f"]);
        let files = [
            ("en/ui.ron", r#"{"names.test_guide": "Test"}"#),
            ("test/lang.ron", r#"(name: "TEST", made_by: Machine)"#),
            ("test/ui.ron", "[]"),
            ("test/dialogue/t.ron", entry.as_str()),
        ]
        .map(|(path, source)| LangFile::new(path, Some(source)));
        let lang = from_files(&files, Some(after.clone()), str::to_owned, &rules).unwrap();
        let said = super::report(
            &lang,
            &["m", "f"],
            &CellWidths::NARROW,
            TEST_PACK,
            &Options::default(),
        )
        .unwrap();
        assert!(!said.contains("left out"), "{said}");
        assert!(said.contains("  names.test_guide\n"), "{said}");
        assert!(
            said.contains(&format!(
                "orphaned:\n  {old}\n    was: \"Old words.\"\n    text_m: \"M\"\n    \
                 text_f: \"F\"\n    nearest: "
            )),
            "{said}"
        );
    }

    #[test]
    fn arguments_are_parsed() {
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let (code, options) = parse_args(&args(&["xx", "--only", "data"])).unwrap();
        assert_eq!((code.as_str(), options.only), ("xx", Some(Part::Data)));
        let (_, options) = parse_args(&args(&["--file", "ch01.dlg", "xx"])).unwrap();
        assert_eq!(options.file.as_deref(), Some("ch01"));
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["xx", "yy"])).is_err());
        assert!(parse_args(&args(&["xx", "--only", "nope"])).is_err());
        assert!(parse_args(&args(&["xx", "--only"])).is_err());
        assert!(parse_args(&args(&["xx", "--file"])).is_err());
        assert!(parse_args(&args(&["xx", "--bogus"])).is_err());
        assert_eq!(
            parse_args(&args(&["--bogus"])).unwrap_err(),
            "unknown option --bogus"
        );
        let (_, options) = parse_args(&args(&["xx", "--only", "ui"])).unwrap();
        assert_eq!(options.only, Some(Part::Screen));
        assert!(parse_args(&args(&["xx", "--only", "ui", "--file", "a"])).is_err());
        assert!(parse_args(&args(&["xx", "--only", "dialogue", "--file", "a"])).is_ok());
    }
}
