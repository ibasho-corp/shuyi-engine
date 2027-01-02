//! `check [--baked]`: the game loads all its content through every
//! validator it has, and the answer lists every error found, each with its
//! file, line and message. With `--baked`, the game's sources are baked
//! into a pack too, and every asset read from the pack must equal the one
//! read from its source ([`bake::check_baked`]). Once the content loads
//! without errors, the game's text is checked against its font atlas
//! ([`GameTools::font_atlas`], `shuyi_assets::font::undrawn`): a character
//! the atlas can't draw is an error. It passes when there are no errors.
//! A file the engine refused while the game loaded is an error too when the
//! game's `check` doesn't list it ([`refused::recording`]), and so is a key
//! written twice in any `.ron` file of the game ([`GameTools::bake`]'s
//! bundle), read or not: `check` plays nothing, so a file that only a
//! screen reads is never read here.
//! A problem the game's `check` marks as a warning
//! ([`ContentError::as_warning`]) is listed apart, in `warnings`, and
//! doesn't fail it: the atlas check still runs when the list holds
//! warnings alone.
//!
//! `check --target <id>` checks instead that the game fits target `id`,
//! or every target its `shuyi.ron` lists with `--target all`
//! ([`super::target`]). The display and who the game is (`shuyi.ron`'s
//! `app`) need only the project file; the
//! controls, the scale the game draws ([`GameTools::scale`]) and a
//! one-bit target's patterns need the game's tools too,
//! and without them the answer says they weren't checked. It passes when
//! no target has an error; warnings don't fail it.

mod screens;

use std::fmt::Write as _;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use shuyi_assets::ContentError;
use shuyi_assets::font;
use shuyi_assets::refused;
use shuyi_assets::ron::repeated_key_errors;
use shuyi_assets::target::Color;
use shuyi_ui::input::fit::{Controls, FitRule};

use super::codes::Code;
use super::target::{self, Level, TargetReport};
use super::{Answer, Op, Problem, bake, codes};
use crate::app_info;
use crate::game::{GameTools, code_of, is_unsupported};
use crate::project::{Config, FILE, Project};

/// What `check` checks: everything the game loads (with `baked`, its pack
/// too), or with `target`, how the game fits a target.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// What `check` reads besides the game's tools is here too (`project`), so
// what a later check reads is a field, not an argument.
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct CheckInput {
    /// The target to check the game against, by its profile's id, or
    /// `all` for every target in the game's `shuyi.ron`. Without it, the
    /// game's content is checked.
    #[serde(default)]
    pub target: Option<String>,
    /// Whether to bake the game's pack too, and check every asset read
    /// from it against the one read from its source.
    #[serde(default)]
    pub baked: bool,
    /// The game's project: its root and its `shuyi.ron`. The CLI and the
    /// MCP server set it; a game's own test may leave it out, and then
    /// `check` with a `target` fails, as it reads the targets there. Not
    /// part of the contract's JSON: a caller of `shuyi` names the project
    /// by the folder it runs in.
    #[serde(skip)]
    pub project: Option<Project>,
}

/// What `check` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 3): an answer gains fields, so a
// game reads its fields and never builds it by literal or matches it
// without `..`.
#[non_exhaustive]
pub struct CheckOutput {
    /// Every error of the game's content, in the order the game's
    /// validators found them (none with a target).
    pub errors: Vec<Problem>,
    /// Every warning of the game's content, in the order its `check`
    /// found them: a problem it marked as one, which doesn't fail the
    /// check (none with a target).
    #[serde(default)]
    pub warnings: Vec<Problem>,
    /// Each target checked, with its problems (none without a target).
    #[serde(default)]
    pub targets: Vec<TargetReport>,
}

/// `check`: every error of `game`'s content, and with `baked`, every way
/// its pack differs from its sources. With a `target`, how the game of
/// `input.project` fits it ([`targets`]).
pub fn check(game: &dyn GameTools, input: &CheckInput) -> Answer<CheckOutput> {
    if input.target.is_some() {
        return match &input.project {
            Some(project) => targets(&project.config, &project.root, input, Some(game)),
            None => Answer::failed(
                Op::Check,
                codes::WRONG_ARGUMENTS,
                "check --target reads the project file: set the input's project, or call                  check::targets",
            ),
        };
    }
    let mut limits = Vec::new();
    let (checked, refused) = refused::recording(|| game.check());
    let found = checked.and_then(|mut found| {
        let loaded = found.iter().all(|problem| problem.warning);
        add_unlisted(&mut found, refused);
        match repeated_keys(game) {
            Ok(repeats) => add_unlisted(&mut found, repeats),
            Err(limit) => limits.push(limit),
        }
        let (warnings, mut errors): (Vec<_>, Vec<_>) =
            found.into_iter().partition(|problem| problem.warning);
        if let Some(project) = &input.project {
            errors.extend(super::verify::problems(&project.root));
        }
        if input.baked {
            errors.extend(bake::check_baked(game)?);
        }
        Ok((errors, warnings, loaded))
    });
    match found {
        Ok((mut errors, warnings, loaded)) => {
            let mut atlas_limit = None;
            let mut warnings = warnings;
            let drawn = if loaded {
                match screens::check(game) {
                    Ok(drawn) => Some(drawn),
                    Err((code, e)) => return Answer::failed(Op::Check, code, e),
                }
            } else {
                None
            };
            let screen_limit = match drawn {
                Some(drawn) => {
                    errors.extend(drawn.errors);
                    warnings.extend(drawn.warnings);
                    drawn.limit
                }
                None => Some(SCREENS_AFTER_ERRORS),
            };
            if loaded {
                match undrawn(game) {
                    Ok(Some(found)) => errors.extend(found),
                    Ok(None) => atlas_limit = Some(ATLAS_NOT_OFFERED),
                    Err((code, e)) => return Answer::failed(Op::Check, code, e),
                }
            } else {
                atlas_limit = Some(ATLAS_AFTER_ERRORS);
            }
            let errors: Vec<Problem> = errors.iter().map(Problem::from).collect();
            if errors.iter().any(|e| e.line.is_none()) {
                limits.push(
                    "some errors are about a whole file: their validator gives no line".to_owned(),
                );
            }
            limits.extend(atlas_limit.map(str::to_owned));
            limits.extend(screen_limit.map(str::to_owned));
            let output = CheckOutput {
                errors,
                warnings: warnings.iter().map(Problem::from).collect(),
                targets: Vec::new(),
            };
            Answer::new(Op::Check, output.errors.is_empty(), output, limits)
        }
        Err(e) => Answer::failed(Op::Check, code_of(&e), e),
    }
}

/// Adds each of `more` to `found`, unless `found` lists it: the same place
/// of the same file, with the same words or the same code (a names table
/// says in its own words that an id is written twice). One the game marked
/// as a warning is listed, and stays a warning.
fn add_unlisted(found: &mut Vec<ContentError>, more: Vec<ContentError>) {
    for error in more {
        let listed = found.iter().any(|known| {
            (&known.file, known.line, known.column) == (&error.file, error.line, error.column)
                && (known.message == error.message
                    || (error.line.is_some() && error.code.is_some() && known.code == error.code))
        });
        if !listed {
            found.push(error);
        }
    }
}

/// Every key written twice in one map of a `.ron` file of `game`, whether
/// the game reads the file or not, each file the copy its top layer gives;
/// or the limit that says why they weren't looked for.
fn repeated_keys(game: &dyn GameTools) -> Result<Vec<ContentError>, String> {
    let bundle = game
        .bake(None)
        .map_err(|e| {
            let why = if is_unsupported(&e) {
                "the game's tools don't offer its files (GameTools::bake)"
            } else {
                &e
            };
            format!("the game's .ron files aren't searched for a key written twice: {why}")
        })?
        .bundle;
    let files = bundle.files_under("").into_iter();
    Ok(files
        .filter(|path| {
            Path::new(path)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("ron"))
        })
        .filter_map(|path| Some((path, bundle.file(path)?)))
        .flat_map(|(path, text)| repeated_key_errors(&bundle.display_path(path), &text))
        .collect())
}

/// `check`'s limit when the game's tools don't offer its font atlas.
const ATLAS_NOT_OFFERED: &str = "the text isn't checked against the font atlas: the game's tools \
                                 don't offer it (GameTools::font_atlas)";

/// `check`'s limit when its screens aren't drawn for the content's errors.
const SCREENS_AFTER_ERRORS: &str = "the screens are drawn once the content loads without errors";

/// `check`'s limit when the content has errors.
const ATLAS_AFTER_ERRORS: &str =
    "the text is checked against the font atlas once the content loads without errors";

/// Every character of `game`'s text its font atlas can't draw
/// ([`font::undrawn`]); `None` if its tools don't offer the atlas, and the
/// code and message to fail with if the atlas or the text doesn't load.
fn undrawn(game: &dyn GameTools) -> Result<Option<Vec<ContentError>>, (Code, String)> {
    let atlas = match game.font_atlas() {
        None => return Ok(None),
        Some(Ok(atlas)) => atlas,
        Some(Err(e)) => {
            return Err((
                code_of(&e),
                format!("the game's font atlas doesn't load: {e}"),
            ));
        }
    };
    let lang = game
        .lang()
        .map_err(|e| (code_of(&e), format!("the game's text doesn't load: {e}")))?;
    Ok(Some(font::undrawn(&atlas, &lang.lang)))
}

/// The controls `game`'s tools give, for the check of each target's
/// inputs; none, with a line in `limits`, when there are no tools or they
/// offer none. Controls that don't load refuse the whole check, with
/// their code and why.
fn controls_of(
    game: Option<&dyn GameTools>,
    limits: &mut Vec<String>,
) -> Result<Option<Box<dyn Controls>>, (Code, String)> {
    match game.map(GameTools::controls) {
        Some(Some(Ok(controls))) => Ok(Some(controls)),
        Some(Some(Err(e))) => {
            let error = format!("the game's controls don't load: {e}");
            Err((code_of(&e), error))
        }
        Some(None) => {
            limits.push(
                "the controls aren't checked: the game's tools don't offer them \
                 (GameTools::controls)"
                    .to_owned(),
            );
            Ok(None)
        }
        None => {
            limits.push(format!(
                "the controls aren't checked: they need the game's tools, and {FILE} names no \
                 game tool program (`game`)"
            ));
            Ok(None)
        }
    }
}

/// `check --target`'s limit when no target's scale was compared with the
/// game's: its tools, `game`, don't offer it, or there are none.
fn scale_limit(game: Option<&dyn GameTools>) -> Option<String> {
    const LEFT: &str = "the scale isn't compared with the game's:";
    match game {
        Some(game) if game.scale().is_some() => None,
        Some(_) => Some(format!(
            "{LEFT} the game's tools don't offer it (GameTools::scale)"
        )),
        None => Some(format!(
            "{LEFT} it needs the game's tools, and {FILE} names no game tool program (`game`)"
        )),
    }
}

/// `check --target`: how the game of `config` (the project at `root`)
/// fits the targets `input` asks for; its controls, its scale and a one-bit
/// target's patterns too with its tools, `game`.
pub fn targets(
    config: &Config,
    root: &Path,
    input: &CheckInput,
    game: Option<&dyn GameTools>,
) -> Answer<CheckOutput> {
    let Some(asked) = &input.target else {
        return Answer::failed(Op::Check, codes::WRONG_ARGUMENTS, "no target asked for");
    };
    let settings = match target::asked(config, asked) {
        Ok(settings) => settings,
        Err(e) => return Answer::failed(Op::Check, codes::TARGET, e),
    };
    let mut reports = Vec::new();
    let mut limits = Vec::new();
    // Whether a target was refused for having no keyboard, in a game that
    // takes no controller: the answer then carries that problem's code.
    let mut no_keyboard = false;
    let controls = match controls_of(game, &mut limits) {
        Ok(controls) => controls,
        Err((code, why)) => return Answer::failed(Op::Check, code, why),
    };
    let app = config
        .app
        .as_ref()
        .map(|part| app_info::problems(part, root, config.command()));
    let by_cell: Vec<&str> = settings
        .iter()
        .filter(|(_, setting)| setting.capital_px.is_none())
        .map(|&(id, _)| id)
        .collect();
    for (id, setting) in settings {
        let profile = match target::profile(config, root, id) {
            Ok(profile) => profile,
            Err((code, why)) => return Answer::failed(Op::Check, code, why),
        };
        if profile.profile.display.sizes.is_empty() {
            limits.push(format!(
                "{id}'s display takes any size: its frame fits, and its text is checked at scale 1"
            ));
        }
        let mut problems = target::check_target(id, setting, &profile.profile);
        if let Some(drawn) = game.and_then(GameTools::scale) {
            problems.extend(target::game_scale(id, setting, drawn, &profile.profile));
        }
        if let Some(controls) = &controls {
            let found = controls.fit(&profile.profile);
            no_keyboard |= found.iter().any(|p| p.rule == FitRule::NoKeyboard);
            problems.extend(target::controls(id, found));
        }
        if profile.profile.display.color == Color::OneBit {
            match game.map(|game| game.one_bit(id)) {
                Some(Some(Ok(skin))) => problems.extend(target::one_bit(&skin)),
                Some(Some(Err(e))) => {
                    return Answer::failed(
                        Op::Check,
                        code_of(&e),
                        format!("the game's one-bit skin for {id} doesn't load: {e}"),
                    );
                }
                Some(None) => limits.push(format!(
                    "{id}'s one-bit patterns aren't checked: the game's tools don't offer them \
                     (GameTools::one_bit)"
                )),
                None => limits.push(format!(
                    "{id}'s one-bit patterns aren't checked: they need the game's tools, and \
                     {FILE} names no game tool program (`game`)"
                )),
            }
        }
        if let Some(app) = &app {
            problems.extend(target::app(app.clone()));
        }
        reports.push(TargetReport {
            target: id.to_owned(),
            profile: profile.file.clone(),
            problems,
        });
    }
    if !by_cell.is_empty() {
        let atlas = game.and_then(GameTools::font_atlas).and_then(Result::ok);
        limits.push(target::cell_limit(&by_cell, atlas.as_ref()));
    }
    limits.extend(scale_limit(game));
    if app.is_none() {
        limits.push(format!("the identity isn't checked: {FILE} has no `app`"));
    }
    limits.push(
        "only the frame's fit, the text's size, the controls, the scale, one-bit patterns and \
         the identity are checked yet"
            .to_owned(),
    );
    let ok = !reports.iter().any(TargetReport::failed);
    let output = CheckOutput {
        errors: Vec::new(),
        warnings: Vec::new(),
        targets: reports,
    };
    let answer = Answer::new(Op::Check, ok, output, limits);
    if no_keyboard {
        answer.with_code(codes::NO_KEYBOARD)
    } else {
        answer
    }
}

/// `check`'s arguments (`--json` taken out): none, `--baked`, or
/// `--target <id>`.
pub fn parse_args(args: &[String]) -> Result<CheckInput, String> {
    match args {
        [] => Ok(CheckInput::default()),
        [flag] if flag == "--baked" => Ok(CheckInput {
            baked: true,
            ..CheckInput::default()
        }),
        [flag, target] if flag == "--target" => Ok(CheckInput {
            target: Some(target.clone()),
            ..CheckInput::default()
        }),
        _ => Err("no arguments, --baked, or --target <id | all>".to_owned()),
    }
}

/// `check`'s usage, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!("usage: {command} check [--baked | --target <id | all>] [--json]")
}

/// What `check --target` found, for people: a line a target, then its
/// problems.
fn targets_text(reports: &[TargetReport]) -> String {
    let mut out = String::new();
    for report in reports {
        let count = |level| report.problems.iter().filter(|p| p.level == level).count();
        let (errors, warnings) = (count(Level::Error), count(Level::Warning));
        // Writing to a `String` can't fail.
        let _ = if errors + warnings == 0 {
            writeln!(
                out,
                "check --target {}: OK ({})",
                report.target, report.profile
            )
        } else {
            writeln!(
                out,
                "check --target {}: {errors} error(s), {warnings} warning(s) ({})",
                report.target, report.profile
            )
        };
        for problem in &report.problems {
            let level = match problem.level {
                Level::Error => "error",
                Level::Warning => "warning",
            };
            let _ = writeln!(
                out,
                "  {level}: {}: {}: {}",
                report.target, problem.setting, problem.message
            );
        }
    }
    out
}

/// What `check` found, for people: the verdict, read from the errors
/// alone, each error, then each warning.
pub fn text(output: &CheckOutput) -> String {
    if !output.targets.is_empty() {
        return targets_text(&output.targets);
    }
    let warnings = output.warnings.len();
    let mut out = match (output.errors.len(), warnings) {
        (0, 0) => "check: OK\n".to_owned(),
        (0, _) => format!("check: OK, {warnings} warning(s)\n"),
        (errors, 0) => format!("check: {errors} error(s)\n"),
        (errors, _) => format!("check: {errors} error(s), {warnings} warning(s)\n"),
    };
    for error in &output.errors {
        // Writing to a `String` can't fail.
        let _ = writeln!(out, "  {error}");
    }
    for warning in &output.warnings {
        let _ = writeln!(out, "  warning: {warning}");
    }
    out.push_str(&codes::help_lines(&output.errors));
    out
}

#[cfg(test)]
mod tests {
    use shuyi_assets::font::{FontAtlasDef, FontInk, InkBox};
    use shuyi_assets::lang::Lang;
    use shuyi_assets::onebit::{Pattern, PatternMapDef};
    use shuyi_assets::palette::PaletteDef;

    use super::*;
    use crate::contract::fake::Fake;
    use crate::contract::target::TargetCheck;
    use crate::game::OneBitSkin;
    use crate::project::Scale;

    #[test]
    fn check_passes_with_no_error_and_lists_each_with_where() {
        let answer = check(&Fake::default(), &CheckInput::default());
        assert!(answer.ok);
        assert_eq!(answer.op, Op::Check);
        assert!(answer.limits.is_empty(), "{:?}", answer.limits);
        assert_eq!(text(answer.result.as_ref().unwrap()), "check: OK\n");
        let game = Fake {
            check: Ok(vec![
                ContentError::new("a.ron", "bad").at(2, Some(5)),
                ContentError::new("b.map", "missing"),
            ]),
            ..Fake::default()
        };
        let answer = check(&game, &CheckInput::default());
        assert!(!answer.ok);
        assert_eq!(answer.exit_code(), 1);
        let out = answer.result.as_ref().unwrap();
        assert_eq!(out.errors[0].line, Some(2));
        assert_eq!(
            answer.limits,
            [
                "some errors are about a whole file: their validator gives no line",
                ATLAS_AFTER_ERRORS,
                SCREENS_AFTER_ERRORS
            ]
        );
        assert_eq!(
            text(out),
            "check: 2 error(s)\n  a.ron:2:5: bad\n  b.map: missing\n"
        );
        // Errors that all have a line need no limit of their own.
        let lined = Fake {
            check: Ok(vec![ContentError::new("a.ron", "bad").at(1, None)]),
            ..Fake::default()
        };
        let got = check(&lined, &CheckInput::default()).limits;
        assert_eq!(got, [ATLAS_AFTER_ERRORS, SCREENS_AFTER_ERRORS]);
    }

    #[test]
    fn a_warning_passes_and_is_listed_apart_and_an_error_beside_it_fails() {
        let warning = ContentError::new("files/stage.map", "not proved").as_warning();
        let game = Fake {
            check: Ok(vec![warning.clone()]),
            lang: Ok(russian("Жa")),
            font_atlas: Some(Ok(ascii_and(""))),
            ..Fake::default()
        };
        // The atlas check still runs: the list holds a warning alone.
        let answer = check(&game, &CheckInput::default());
        assert!(!answer.ok, "the atlas lacks Ж");
        let out = answer.result.as_ref().unwrap();
        assert_eq!(out.errors.len(), 1, "{:?}", out.errors);
        assert_eq!(out.errors[0].file, "ru/ui.ron");
        assert_eq!(out.warnings.len(), 1);
        let drawn = Fake {
            font_atlas: Some(Ok(ascii_and("Ж"))),
            ..game
        };
        let answer = check(&drawn, &CheckInput::default());
        assert!(answer.ok, "{:?}", answer.result);
        assert_eq!(answer.exit_code(), 0);
        let out = answer.result.as_ref().unwrap();
        assert_eq!(out.errors, Vec::<Problem>::new());
        assert_eq!(out.warnings[0].file, "files/stage.map");
        assert_eq!(out.warnings[0].message, "not proved");
        assert!(answer.limits.is_empty(), "{:?}", answer.limits);
        assert_eq!(
            text(out),
            "check: OK, 1 warning(s)\n  warning: files/stage.map: not proved\n"
        );
        // An error beside the warning fails, and both are listed.
        let both = Fake {
            check: Ok(vec![warning, ContentError::new("a.ron", "bad").at(2, None)]),
            ..Fake::default()
        };
        let answer = check(&both, &CheckInput::default());
        assert!(!answer.ok);
        let out = answer.result.as_ref().unwrap();
        assert_eq!(
            text(out),
            "check: 1 error(s), 1 warning(s)\n  a.ron:2: bad\n  warning: files/stage.map: not \
             proved\n"
        );
    }

    #[test]
    fn every_ron_file_is_searched_for_a_key_written_twice() {
        static FILES: &[(&str, &[u8])] = &[
            ("a/deep.RON", b"[{1: 2, 1: 2, 1: 2}]"),
            ("names.ron", b"{\"hero\": \"Ana\", \"hero\": \"Eva\"}"),
            ("not.txt", b"{1: 2, 1: 2}"),
            ("odd.ron", b"{1: 2, 1: "),
        ];
        // The names table's own words for the same key, marked a warning.
        let listed = ContentError::new("base/names.ron", "name id \"hero\" is listed twice")
            .at(1, Some(17))
            .with_code(shuyi_assets::error::codes::DUPLICATE)
            .as_warning();
        let game = Fake {
            check: Ok(vec![listed]),
            sources: Some(FILES),
            ..Fake::default()
        };
        let answer = check(&game, &CheckInput::default());
        assert!(!answer.ok);
        let out = answer.result.unwrap();
        let places: Vec<_> = (out.errors.iter())
            .map(|e| (e.file.as_str(), e.line, e.column))
            .collect();
        assert_eq!(
            places,
            [
                ("base/a/deep.RON", Some(1), Some(9)),
                ("base/a/deep.RON", Some(1), Some(15)),
            ]
        );
        assert_eq!(out.warnings.len(), 1);
    }

    #[test]
    fn a_game_that_offers_no_bake_has_a_limit() {
        let none = Fake {
            sources: None,
            ..Fake::default()
        };
        let answer = check(&none, &CheckInput::default());
        assert!(answer.ok);
        assert_eq!(
            answer.limits,
            ["the game's .ron files aren't searched for a key written twice: no bake"]
        );
    }

    #[test]
    fn checks_json_always_has_warnings_and_reads_an_answer_without_them() {
        let answer = check(&Fake::default(), &CheckInput::default());
        let json = serde_json::to_value(answer.result.as_ref().unwrap()).unwrap();
        assert_eq!(json["warnings"], serde_json::json!([]));
        let old: CheckOutput = serde_json::from_str(r#"{"errors": []}"#).unwrap();
        assert_eq!(old.warnings, Vec::<Problem>::new());
    }

    /// English's `menu.title`, and the pack `ru`, whose `menu.title` is
    /// written `title`.
    fn russian(title: &str) -> Lang {
        one_pack("ru", r#"(name: "Russkij", made_by: Machine)"#, title)
    }

    /// English's `menu.title`, and the pack `code` described by `info` (its
    /// `lang.ron`), whose `menu.title` is written `title`.
    fn one_pack(code: &str, info: &str, title: &str) -> Lang {
        use shuyi_assets::lang::{LangFile, PackRules, from_files};
        let ui = format!(r#"[(key: "menu.title", source: "Start", text: "{title}")]"#);
        let (info_path, ui_path) = (format!("{code}/lang.ron"), format!("{code}/ui.ron"));
        let files = [
            ("en/ui.ron", r#"{"menu.title": "Start"}"#),
            (info_path.as_str(), info),
            (ui_path.as_str(), ui.as_str()),
        ]
        .map(|(path, source)| LangFile::new(path, Some(source)));
        let rules = PackRules::new(
            |_, _| None,
            &shuyi_assets::dialogue::NoTokens,
            shuyi_assets::dialogue::DialogueLimits::new(40, 3).with_max_text(200),
            &shuyi_assets::font::CellWidths::NARROW,
        );
        from_files(&files, None, str::to_owned, &rules).unwrap()
    }

    /// An atlas of ASCII's printable characters, and `extra`.
    fn ascii_and(extra: &str) -> FontAtlasDef {
        let glyphs = (' '..='~').chain(extra.chars()).zip(0..).collect();
        FontAtlasDef::new(8, 16, glyphs, 16)
    }

    #[test]
    fn check_counts_a_wide_glyph_as_drawn_and_fails_on_one_the_atlas_lacks() {
        let game = Fake {
            lang: Ok(russian("日a")),
            font_atlas: Some(Ok(ascii_and(""))),
            ..Fake::default()
        };
        let answer = check(&game, &CheckInput::default());
        assert!(!answer.ok);
        let errors = &answer.result.as_ref().unwrap().errors;
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0]
                .message
                .starts_with("'日' (U+65E5) isn't in the font atlas")
        );
        let mut atlas = ascii_and("");
        atlas.wide.insert('日', 96);
        let drawn = Fake {
            font_atlas: Some(Ok(atlas)),
            ..game
        };
        let answer = check(&drawn, &CheckInput::default());
        assert!(answer.ok, "{:?}", answer.result);
    }

    #[test]
    fn check_fails_on_a_wide_character_the_set_a_pack_names_lacks() {
        // 简 is in the atlas, in the Chinese set, but not in the Japanese
        // set the pack draws from.
        let mut atlas = ascii_and("");
        atlas.wide_sets = [
            ("ja".to_owned(), [('直', 96)].into()),
            ("zh-Hans".to_owned(), [('直', 98), ('简', 100)].into()),
        ]
        .into();
        let info =
            |set: &str| format!(r#"(name: "Pack", made_by: Machine, wide_font: Some("{set}"))"#);
        let game = |set: &str| Fake {
            lang: Ok(one_pack("ja", &info(set), "直简")),
            font_atlas: Some(Ok(atlas.clone())),
            ..Fake::default()
        };
        let answer = check(&game("ja"), &CheckInput::default());
        assert!(!answer.ok);
        let errors = &answer.result.as_ref().unwrap().errors;
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].file, "ja/ui.ron");
        assert!(
            errors[0]
                .message
                .starts_with("'简' (U+7B80) isn't in the font atlas's wide set \"ja\""),
            "{errors:?}"
        );
        // Drawn from the set that has both, it passes.
        let answer = check(&game("zh-Hans"), &CheckInput::default());
        assert!(answer.ok, "{:?}", answer.result);
    }

    /// The errors of a game's tips, `title` the one tip's title, whose
    /// loader measures them with `atlas`'s widths, as a game's does when
    /// its atlas loads before its text.
    fn tip_errors(title: &str, atlas: &FontAtlasDef) -> Vec<ContentError> {
        use shuyi_assets::font::CellWidths;
        use shuyi_assets::tip::{TipLimits, TipRules, from_source};
        let source =
            format!(r#"(tips: [(id: "a", trigger: "jumped", title: {title:?}, text: "x")])"#);
        let widths = CellWidths::of(atlas);
        let rules = TipRules::new(
            TipLimits::new(10, 1).with_title_chars(6),
            &widths,
            &|_| true,
            &|_| None,
            "calm",
        );
        from_source::<String>("tips.ron", &source, &rules)
            .err()
            .unwrap_or_default()
    }

    #[test]
    fn check_measures_the_text_with_the_font_atlass_wide_glyphs() {
        // Four characters, under the title's 6; but 8 cells drawn wide.
        let title = "日本語だ";
        let narrow = ascii_and(title);
        let mut wide = ascii_and("");
        wide.wide = title.chars().zip(96..).collect();
        for (atlas, ok) in [(narrow, true), (wide, false)] {
            let game = Fake {
                check: Ok(tip_errors(title, &atlas)),
                lang: Ok(russian(title)),
                font_atlas: Some(Ok(atlas)),
                ..Fake::default()
            };
            let answer = check(&game, &CheckInput::default());
            assert_eq!(answer.ok, ok, "{:?}", answer.result);
            let errors = &answer.result.as_ref().unwrap().errors;
            let messages: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
            let over = ["tip \"a\": the title must be 1 to 6 cells"];
            assert_eq!(messages, if ok { &[][..] } else { &over[..] });
        }
    }

    #[test]
    fn check_fails_on_a_character_the_font_atlas_cant_draw() {
        let game = Fake {
            lang: Ok(russian("Жa")),
            font_atlas: Some(Ok(ascii_and(""))),
            ..Fake::default()
        };
        let answer = check(&game, &CheckInput::default());
        assert!(!answer.ok);
        let errors = &answer.result.as_ref().unwrap().errors;
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].file, "ru/ui.ron");
        assert_eq!(errors[0].line, None);
        assert!(
            errors[0]
                .message
                .starts_with("'Ж' (U+0416) isn't in the font atlas (menu.title)"),
            "{}",
            errors[0].message
        );
        assert_eq!(
            answer.limits,
            ["some errors are about a whole file: their validator gives no line"]
        );
        // With the glyph, it passes.
        let drawn = Fake {
            font_atlas: Some(Ok(ascii_and("Ж"))),
            ..game
        };
        let answer = check(&drawn, &CheckInput::default());
        assert!(answer.ok, "{:?}", answer.result);
        assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    }

    #[test]
    fn a_game_that_doesnt_offer_its_atlas_passes_and_says_so() {
        let game = Fake {
            lang: Ok(russian("Жa")),
            font_atlas: None,
            ..Fake::default()
        };
        let answer = check(&game, &CheckInput::default());
        assert!(answer.ok);
        assert_eq!(
            answer.limits,
            [
                "the text isn't checked against the font atlas: the game's tools don't offer it \
                 (GameTools::font_atlas)"
            ]
        );
    }

    #[test]
    fn an_atlas_or_a_text_that_doesnt_load_fails_the_check() {
        let atlas = Fake {
            font_atlas: Some(Err("font/atlas.ron: bad".to_owned())),
            ..Fake::default()
        };
        let answer = check(&atlas, &CheckInput::default());
        assert_eq!(
            answer.error.as_deref(),
            Some("the game's font atlas doesn't load: font/atlas.ron: bad")
        );
        let text = Fake {
            lang: Err("lang/en/ui.ron: bad".to_owned()),
            ..Fake::default()
        };
        let answer = check(&text, &CheckInput::default());
        assert_eq!(
            answer.error.as_deref(),
            Some("the game's text doesn't load: lang/en/ui.ron: bad")
        );
        // With errors in the content, neither is asked for.
        let both = Fake {
            check: Ok(vec![ContentError::new("a.ron", "bad").at(1, None)]),
            ..atlas
        };
        assert_eq!(check(&both, &CheckInput::default()).error, None);
    }

    #[test]
    fn a_game_that_cant_check_says_why() {
        let game = Fake {
            check: Err("no data".to_owned()),
            ..Fake::default()
        };
        let answer = check(&game, &CheckInput::default());
        assert_eq!(answer.error.as_deref(), Some("no data"));
    }

    fn on(target: &str) -> CheckInput {
        CheckInput {
            target: Some(target.to_owned()),
            ..CheckInput::default()
        }
    }

    #[test]
    fn check_takes_no_argument_baked_or_a_target() {
        let args =
            |items: &[&str]| -> Vec<String> { items.iter().map(|s| (*s).to_owned()).collect() };
        assert_eq!(parse_args(&[]), Ok(CheckInput::default()));
        assert_eq!(parse_args(&args(&["--target", "web"])), Ok(on("web")));
        let baked = CheckInput {
            baked: true,
            ..CheckInput::default()
        };
        assert_eq!(parse_args(&args(&["--baked"])), Ok(baked));
        assert!(parse_args(&args(&["--target"])).is_err());
        assert!(parse_args(&args(&["web"])).is_err());
        assert!(parse_args(&args(&["--targets", "web"])).is_err());
        assert!(parse_args(&args(&["--baked", "--target", "web"])).is_err());
        assert_eq!(
            usage("shuyi"),
            "usage: shuyi check [--baked | --target <id | all>] [--json]"
        );
        // Targets are `targets`'s.
        let answer = check(&Fake::default(), &on("web"));
        assert!(answer.error.unwrap().contains("check::targets"));
    }

    /// The text of `check --target` and its limit about the text's height,
    /// with `capital_px` and without it, and with the atlas's capitals.
    #[test]
    fn the_cells_height_is_measured_and_said_to_be_without_capitals() {
        let config = crate::project::Config::parse(
            r#"(targets: {"steam-deck": (frame: (800, 512), scale: integer, text_px: 16)})"#,
        )
        .unwrap();
        let said = crate::project::Config::parse(
            r#"(targets: {"steam-deck": (frame: (800, 512), scale: integer, text_px: 16,
                capital_px: 10)})"#,
        )
        .unwrap();
        let about_cells = |limits: &[String]| -> Vec<String> {
            let found = limits.iter().filter(|line| line.contains("capital_px"));
            found.cloned().collect()
        };
        let root = Path::new(".");
        let cell = "steam-deck: the smallest text is measured by its cell's height (`text_px`), \
                    not its letters': give its capitals' height as `capital_px` in shuyi.ron's \
                    `targets`";

        let answer = targets(&config, root, &on("steam-deck"), None);
        assert_eq!(
            text(answer.result.as_ref().unwrap()),
            "check --target steam-deck: OK (targets/steam-deck.ron)\n"
        );
        assert_eq!(about_cells(&answer.limits), [cell]);

        let answer = targets(&said, root, &on("steam-deck"), None);
        assert!(answer.ok, "a warning passes");
        assert_eq!(
            text(answer.result.as_ref().unwrap()),
            "check --target steam-deck: 0 error(s), 1 warning(s) (targets/steam-deck.ron)\n  \
             warning: steam-deck: targets.\"steam-deck\".capital_px: capitals of 10 px at scale \
             1 are 10 px on 1280 × 800, below the 12 px the target recommends\n"
        );
        assert_eq!(about_cells(&answer.limits), Vec::<String>::new());

        // The tools' atlas says how high its capitals are, if it records it.
        let mut atlas = ascii_and("");
        atlas.ink = Some(FontInk::new(InkBox::new(1, 2, 6, 11)));
        let game = Fake {
            font_atlas: Some(Ok(atlas)),
            ..Fake::default()
        };
        let answer = targets(&config, root, &on("steam-deck"), Some(&game));
        assert_eq!(
            about_cells(&answer.limits),
            [format!(
                "{cell} (the H of the game's font atlas is 10 px high in a cell of 16)"
            )]
        );
        for atlas in [Some(Ok(ascii_and(""))), Some(Err("bad".to_owned())), None] {
            let game = Fake {
                font_atlas: atlas,
                ..Fake::default()
            };
            let answer = targets(&config, root, &on("steam-deck"), Some(&game));
            assert_eq!(about_cells(&answer.limits), [cell]);
        }
    }

    #[test]
    fn targets_are_checked_one_or_all_and_warnings_dont_fail() {
        let config = crate::project::Config::parse(
            r#"(targets: {
    "playdate": (frame: (800, 512), scale: integer, text_px: 16),
    "steam-deck": (frame: (800, 512), scale: integer, text_px: 10),
    "desktop": (frame: (800, 512), scale: integer, text_px: 16),
})"#,
        )
        .unwrap();
        let root = Path::new(".");
        let deck = targets(&config, root, &on("steam-deck"), None);
        assert!(deck.ok, "a warning passes");
        let out = deck.result.as_ref().unwrap();
        assert_eq!(out.targets.len(), 1);
        assert_eq!(out.targets[0].profile, "targets/steam-deck.ron");
        assert_eq!(
            text(out),
            "check --target steam-deck: 0 error(s), 1 warning(s) (targets/steam-deck.ron)\n  \
             warning: steam-deck: targets.\"steam-deck\".text_px: text 10 px at scale 1 is 10 px \
             on 1280 × 800, below the 12 px the target recommends\n"
        );
        assert_eq!(
            deck.limits,
            [
                "the controls aren't checked: they need the game's tools, and shuyi.ron names no \
                 game tool program (`game`)",
                "steam-deck: the smallest text is measured by its cell's height (`text_px`), \
                 not its letters': give its capitals' height as `capital_px` in shuyi.ron's \
                 `targets`",
                "the scale isn't compared with the game's: it needs the game's tools, and \
                 shuyi.ron names no game tool program (`game`)",
                "the identity isn't checked: shuyi.ron has no `app`",
                "only the frame's fit, the text's size, the controls, the scale, one-bit \
                 patterns and the identity are checked yet"
            ]
        );
        let all = targets(&config, root, &on("all"), None);
        assert!(!all.ok, "the Playdate fails");
        let out = all.result.as_ref().unwrap();
        let ids: Vec<&str> = out.targets.iter().map(|r| r.target.as_str()).collect();
        assert_eq!(ids, ["desktop", "playdate", "steam-deck"]);
        assert!(
            text(out).starts_with(
                "check --target desktop: OK (targets/desktop.ron)\ncheck --target playdate: 1 \
                 error(s), 0 warning(s)"
            ),
            "{}",
            text(out)
        );
        assert_eq!(all.limits.len(), 7, "desktop takes any size");
        assert_eq!(
            all.limits[2],
            "playdate's one-bit patterns aren't checked: they need the game's tools, and \
             shuyi.ron names no game tool program (`game`)"
        );
        // A target not listed, or listed with no profile.
        assert!(targets(&config, root, &on("web"), None).error.is_some());
        assert!(
            targets(&config, root, &CheckInput::default(), None)
                .error
                .is_some()
        );
        let unknown = crate::project::Config::parse(
            r#"(targets: {"moon": (frame: (1, 1), scale: fit, text_px: 9)})"#,
        )
        .unwrap();
        let answer = targets(&unknown, root, &on("moon"), None);
        assert!(
            answer
                .error
                .unwrap()
                .starts_with("no target profile \"moon\"; the profiles are android, desktop")
        );
        let broken = crate::project::Config {
            target_profiles: Some("no-such-folder".to_owned()),
            ..config
        };
        let answer = targets(&broken, root, &on("all"), None);
        assert!(
            answer
                .error
                .unwrap()
                .starts_with("the target profiles don't load: no-such-folder: ")
        );
    }

    #[test]
    fn the_app_part_is_checked_on_every_target() {
        let with = |app: &str| {
            crate::project::Config::parse(&format!(
                r#"(app: {app}, targets: {{
    "desktop": (frame: (400, 240), scale: integer, text_px: 16),
    "web": (frame: (400, 240), scale: integer, text_px: 16),
}})"#
            ))
            .unwrap()
        };
        let root = Path::new(".");
        let bad = with(r#"(name: "Moon Garden", id: "moon")"#);
        let answer = targets(&bad, root, &on("all"), None);
        assert!(!answer.ok, "a bad id fails");
        for report in &answer.result.as_ref().unwrap().targets {
            let found: Vec<(Level, TargetCheck, &str)> = report
                .problems
                .iter()
                .map(|p| (p.level, p.check, p.setting.as_str()))
                .collect();
            assert_eq!(found, [(Level::Error, TargetCheck::App, "app.id")]);
        }
        assert!(!answer.limits.iter().any(|l| l.contains("identity isn't")));
        let placeholder = with(r#"(name: "Moon Garden", id: "com.example.moon-garden")"#);
        let answer = targets(&placeholder, root, &on("web"), None);
        assert!(answer.ok, "the placeholder is a warning");
        let out = answer.result.as_ref().unwrap();
        assert_eq!(out.targets[0].problems[0].level, Level::Warning);
        assert!(
            text(out)
                .contains("  warning: web: app.id: \"com.example.moon-garden\" is a placeholder"),
            "{}",
            text(out)
        );
    }

    #[test]
    fn with_the_games_tools_its_controls_are_checked_on_each_target() {
        let config = crate::project::Config::parse(
            r#"(targets: {
    "playdate": (frame: (400, 240), scale: integer, text_px: 16),
    "desktop": (frame: (400, 240), scale: integer, text_px: 16),
})"#,
        )
        .unwrap();
        let root = Path::new(".");
        let game = Fake {
            controls: Some(Ok(())),
            ..Fake::default()
        };
        let all = targets(&config, root, &on("all"), Some(&game));
        assert!(!all.ok, "the Playdate has no table");
        let out = all.result.as_ref().unwrap();
        let desktop = &out.targets[0];
        assert!(!desktop.failed(), "a keyboard reaches everything");
        assert_eq!(desktop.problems.len(), 1);
        let warning = &desktop.problems[0];
        assert_eq!(
            (warning.level, warning.check, warning.setting.as_str()),
            (Level::Warning, TargetCheck::Controls, "screen \"title\"")
        );
        assert_eq!(warning.screen.as_deref(), Some("title"));
        let playdate = &out.targets[1];
        assert_eq!(playdate.problems.len(), 2);
        let error = &playdate.problems[1];
        assert_eq!(
            (error.level, error.setting.as_str()),
            (Level::Error, "keymap targets.\"playdate\"")
        );
        assert!(
            text(out).contains(
                "  error: playdate: keymap targets.\"playdate\": the keymap file has no buttons \
                 for playdate, which has no keyboard"
            ),
            "{}",
            text(out)
        );
        assert!(!all.limits.iter().any(|l| l.contains("controls aren't")));
        // A game whose tools don't offer them: said, and the display alone.
        let answer = targets(&config, root, &on("playdate"), Some(&Fake::default()));
        assert!(answer.ok);
        assert_eq!(
            answer.limits[0],
            "the controls aren't checked: the game's tools don't offer them (GameTools::controls)"
        );
        // A game whose controls don't load fails.
        let broken = Fake {
            controls: Some(Err("keymap.ron: bad".to_owned())),
            ..Fake::default()
        };
        let answer = targets(&config, root, &on("playdate"), Some(&broken));
        assert!(!answer.ok);
        assert_eq!(
            answer.error.as_deref(),
            Some("the game's controls don't load: keymap.ron: bad")
        );
    }

    /// The targets of `ron` checked with the tools of a game that draws
    /// `scale`.
    fn drawn_at(ron: &str, scale: Scale) -> Answer<CheckOutput> {
        let config = crate::project::Config::parse(ron).unwrap();
        let game = Fake {
            scale: Some(scale),
            ..Fake::default()
        };
        targets(&config, Path::new("."), &on("all"), Some(&game))
    }

    #[test]
    fn a_targets_scale_is_the_one_the_game_draws() {
        let web = |scale: &str| {
            format!(r#"(targets: {{"web": (frame: (400, 240), scale: {scale}, text_px: 16)}})"#)
        };
        for (scale, drawn) in [("fit", Scale::Fit), ("integer", Scale::Integer)] {
            let same = drawn_at(&web(scale), drawn);
            assert!(same.ok, "{:?}", same.result);
            let found = &same.result.unwrap().targets[0].problems;
            assert_eq!(found, &[] as &[target::TargetProblem; 0]);
            assert!(!same.limits.iter().any(|l| l.contains("isn't compared")));
        }
        for (here, draws, drawn) in [
            ("fit", "integer", Scale::Integer),
            ("integer", "fit", Scale::Fit),
        ] {
            let differs = drawn_at(&web(here), drawn);
            assert!(!differs.ok);
            let out = differs.result.unwrap();
            let [problem] = out.targets[0].problems.as_slice() else {
                panic!("{:?}", out.targets[0].problems);
            };
            assert_eq!(
                (problem.level, problem.check, problem.setting.as_str()),
                (Level::Error, TargetCheck::Fits, "targets.\"web\".scale")
            );
            assert_eq!(
                problem.message,
                format!(
                    "`{here}` here, but the game draws `{draws}` by default \
                     (`GameSettings::DEFAULT_SCALE`, or `BasicGame::scale`): write `{draws}` \
                     here in shuyi.ron, or make the game's `{here}`"
                )
            );
        }
    }

    /// One target of several differs: it alone fails. A game that fills a
    /// window keeps `integer` for a Playdate, whose whole display its frame
    /// is, and is refused it for a Steam Deck its frame would fill.
    #[test]
    fn a_scale_that_differs_passes_where_the_frame_is_placed_the_same() {
        let targets_of = |frame: &str| {
            format!(
                r#"(targets: {{
    "playdate": (frame: (400, 240), scale: integer, text_px: 16),
    "steam-deck": (frame: {frame}, scale: integer, text_px: 16),
    "web": (frame: (800, 512), scale: fit, text_px: 16),
}})"#
            )
        };
        let failed = |answer: Answer<CheckOutput>| -> Vec<String> {
            let out = answer.result.unwrap();
            (out.targets.iter())
                .filter(|t| t.failed())
                .map(|t| t.target.clone())
                .collect()
        };
        // 800 × 512 is 1× by a whole scale on 1280 × 800, and 1.56× filled.
        assert_eq!(
            failed(drawn_at(&targets_of("(800, 512)"), Scale::Fit)),
            ["steam-deck"]
        );
        // 640 × 400 is 2× either way.
        assert_eq!(
            failed(drawn_at(&targets_of("(640, 400)"), Scale::Fit)),
            [""; 0]
        );
    }

    #[test]
    fn a_scale_the_tools_dont_offer_is_a_limit() {
        let config = crate::project::Config::parse(
            r#"(targets: {"web": (frame: (400, 240), scale: fit, text_px: 16)})"#,
        )
        .unwrap();
        let limit = |game: Option<&dyn GameTools>| {
            let answer = targets(&config, Path::new("."), &on("web"), game);
            assert!(answer.ok);
            answer
                .limits
                .into_iter()
                .find(|l| l.contains("the scale isn't"))
        };
        assert_eq!(
            limit(Some(&Fake::default())).as_deref(),
            Some(
                "the scale isn't compared with the game's: the game's tools don't offer it \
                 (GameTools::scale)"
            )
        );
        assert_eq!(
            limit(None).as_deref(),
            Some(
                "the scale isn't compared with the game's: it needs the game's tools, and \
                 shuyi.ron names no game tool program (`game`)"
            )
        );
    }

    /// A game that lists no target is told so, whatever its scale.
    #[test]
    fn a_game_with_no_target_is_told_so_whatever_its_scale() {
        let answer = drawn_at("(targets: {})", Scale::Fit);
        assert_eq!(
            answer.error.as_deref(),
            Some("shuyi.ron lists no targets (`targets`)")
        );
    }

    /// ADR-0288: a game that takes no pointer is refused a touch screen
    /// with no keyboard and no table of buttons, about the keymap's table;
    /// a desktop passes.
    #[test]
    fn a_game_that_takes_no_pointer_is_refused_a_touch_screen() {
        let config = crate::project::Config::parse(
            r#"(targets: {
    "android": (frame: (400, 240), scale: integer, text_px: 16),
    "desktop": (frame: (400, 240), scale: integer, text_px: 16),
})"#,
        )
        .unwrap();
        let root = Path::new(".");
        let game = Fake {
            controls: Some(Ok(())),
            no_pointer: true,
            ..Fake::default()
        };
        let refused = targets(&config, root, &on("android"), Some(&game));
        assert!(!refused.ok);
        let out = refused.result.as_ref().unwrap();
        assert!(
            text(out).contains(
                "  error: android: keymap targets.\"android\": the game takes no pointer, and \
                 android is a touch screen with no keyboard: nothing there plays it"
            ),
            "{}",
            text(out)
        );
        let desktop = targets(&config, root, &on("desktop"), Some(&game));
        assert!(desktop.ok, "{:?}", desktop.result);
        // The same game taking a pointer is refused for its missing table.
        let taking = Fake {
            controls: Some(Ok(())),
            ..Fake::default()
        };
        let answer = targets(&config, root, &on("android"), Some(&taking));
        let out = answer.result.as_ref().unwrap();
        assert!(!text(out).contains("takes no pointer"), "{}", text(out));
    }

    /// ADR-0332: a game played with the pointer alone passes a touch screen
    /// and a desktop, and is refused a target with neither a pointer nor a
    /// touch screen, about the target itself.
    #[test]
    fn a_pointer_only_game_is_refused_a_target_with_no_pointer() {
        let config = crate::project::Config::parse(
            r#"(targets: {
    "playdate": (frame: (400, 240), scale: integer, text_px: 16),
    "android": (frame: (400, 240), scale: integer, text_px: 16),
    "desktop": (frame: (400, 240), scale: integer, text_px: 16),
})"#,
        )
        .unwrap();
        let root = Path::new(".");
        let game = Fake {
            controls: Some(Ok(())),
            pointer_only: true,
            ..Fake::default()
        };
        for target in ["android", "desktop"] {
            let passed = targets(&config, root, &on(target), Some(&game));
            assert!(passed.ok, "{:?}", passed.result);
        }
        let refused = targets(&config, root, &on("playdate"), Some(&game));
        assert!(!refused.ok);
        assert_eq!(refused.code, None, "not SH3027: it needs no keyboard");
        let out = refused.result.as_ref().unwrap();
        let error = out.targets[0].problems.last().unwrap();
        assert_eq!(
            (error.level, error.check, error.setting.as_str()),
            (Level::Error, TargetCheck::Controls, "targets.\"playdate\"")
        );
        assert!(
            text(out).contains("playdate has neither a pointer nor a touch screen"),
            "{}",
            text(out)
        );
    }

    /// ADR-0246: a game that takes no controller is refused a target with
    /// no keyboard, by a code of its own; a target with one passes.
    #[test]
    fn a_game_that_takes_no_controller_is_refused_a_target_with_no_keyboard() {
        let config = crate::project::Config::parse(
            r#"(targets: {
    "playdate": (frame: (400, 240), scale: integer, text_px: 16),
    "desktop": (frame: (400, 240), scale: integer, text_px: 16),
})"#,
        )
        .unwrap();
        let root = Path::new(".");
        let game = Fake {
            controls: Some(Ok(())),
            no_controller: true,
            ..Fake::default()
        };
        let refused = targets(&config, root, &on("playdate"), Some(&game));
        assert!(!refused.ok);
        assert_eq!(refused.code.as_deref(), Some("SH3027"));
        assert_eq!(refused.code.as_deref(), Some(codes::NO_KEYBOARD.0));
        assert_eq!(
            refused.help.as_deref(),
            codes::help_of("SH3027"),
            "the code's own help"
        );
        // The problem is in the target's report, about the target itself.
        let out = refused.result.as_ref().unwrap();
        let error = out.targets[0].problems.last().unwrap();
        assert_eq!(
            (error.level, error.check, error.setting.as_str()),
            (Level::Error, TargetCheck::Controls, "targets.\"playdate\"")
        );
        assert!(
            text(out).contains(
                "  error: playdate: targets.\"playdate\": the game takes no controller, and \
                 playdate has no keyboard: nothing there plays it"
            ),
            "{}",
            text(out)
        );
        // For people: the report, then the code with its title and help.
        let said = refused.to_text(text);
        assert!(
            said.contains(
                "check: error[SH3027]: The game takes no controller, and the target has no \
                 keyboard"
            ),
            "{said}"
        );
        // A target with a keyboard passes, with no code.
        let desktop = targets(&config, root, &on("desktop"), Some(&game));
        assert!(desktop.ok, "{:?}", desktop.result);
        assert_eq!(desktop.code, None);
        // Asked about both, the answer fails by the code, and each target
        // has its own report.
        let all = targets(&config, root, &on("all"), Some(&game));
        assert!(!all.ok);
        assert_eq!(all.code.as_deref(), Some("SH3027"));
        let out = all.result.as_ref().unwrap();
        assert!(!out.targets[0].failed(), "desktop");
        assert!(out.targets[1].failed(), "playdate");
        // The same game taking a controller fails as before, with no code:
        // its keymap has no table for the Playdate.
        let taking = Fake {
            controls: Some(Ok(())),
            ..Fake::default()
        };
        let answer = targets(&config, root, &on("playdate"), Some(&taking));
        assert!(!answer.ok);
        assert_eq!(answer.code, None);
    }

    /// A skin of three teams, two of them on one pattern, and text in a
    /// dither.
    fn teams() -> OneBitSkin {
        let palette = PaletteDef::from_source(
            "files/palette.ron",
            r##"{"text": "#ffffff", "team.player": "#0000ff", "team.enemy": "#ff0000"}"##,
            &[],
        )
        .unwrap();
        let map = PatternMapDef::from_source(
            "files/palette@onebit.ron",
            r#"(
                roles: {
                    "text": (fg: Dither75, bg: Black),
                    "team.player": (fg: Dither50),
                    "team.enemy": (fg: Dither50),
                },
                distinct: [["team.player", "team.enemy"]],
                text: ["text"],
            )"#,
        )
        .unwrap();
        OneBitSkin {
            palette_file: "files/palette.ron".to_owned(),
            palette,
            map_file: "files/palette@onebit.ron".to_owned(),
            map,
        }
    }

    #[test]
    fn on_a_one_bit_target_the_roles_that_tell_things_apart_must_stay_distinct() {
        let config = crate::project::Config::parse(
            r#"(targets: {
    "playdate": (frame: (400, 240), scale: integer, text_px: 16),
    "desktop": (frame: (400, 240), scale: integer, text_px: 16),
})"#,
        )
        .unwrap();
        let root = Path::new(".");
        let game = Fake {
            one_bit: Some(Ok(teams())),
            ..Fake::default()
        };
        let all = targets(&config, root, &on("all"), Some(&game));
        assert!(!all.ok, "two teams look alike on the Playdate");
        let out = all.result.as_ref().unwrap();
        assert!(out.targets[0].problems.is_empty(), "the desktop has colour");
        let playdate = &out.targets[1].problems;
        assert_eq!(playdate.len(), 2, "{playdate:?}");
        let distinct = &playdate[0];
        assert_eq!(
            (distinct.level, distinct.check, distinct.setting.as_str()),
            (
                Level::Error,
                TargetCheck::OneBit,
                "files/palette@onebit.ron"
            )
        );
        assert_eq!(distinct.roles, ["team.player", "team.enemy"]);
        assert_eq!(
            (playdate[1].level, playdate[1].roles.as_slice()),
            (Level::Warning, ["text".to_owned()].as_slice())
        );
        assert!(
            text(out).contains(
                "  error: playdate: files/palette@onebit.ron: roles \"team.player\" and \
                 \"team.enemy\" must stay distinct, but their foregrounds look the same in one \
                 bit (both Dither50)"
            ),
            "{}",
            text(out)
        );
        assert!(
            !all.limits
                .iter()
                .any(|l| l.contains("one-bit patterns aren't"))
        );
        // Kept apart, it passes; the text's warning doesn't fail it.
        let mut apart = teams();
        apart.map.roles.get_mut("team.player").unwrap().fg = Pattern::WHITE;
        let game = Fake {
            one_bit: Some(Ok(apart)),
            ..Fake::default()
        };
        assert!(targets(&config, root, &on("playdate"), Some(&game)).ok);
        // A game whose tools don't offer them: said.
        let answer = targets(&config, root, &on("playdate"), Some(&Fake::default()));
        assert!(answer.ok);
        assert_eq!(
            answer.limits[1],
            "playdate's one-bit patterns aren't checked: the game's tools don't offer them \
             (GameTools::one_bit)"
        );
        // A skin that doesn't load fails.
        let broken = Fake {
            one_bit: Some(Err("palette@onebit.ron: bad".to_owned())),
            ..Fake::default()
        };
        let answer = targets(&config, root, &on("playdate"), Some(&broken));
        assert_eq!(
            answer.error.as_deref(),
            Some("the game's one-bit skin for playdate doesn't load: palette@onebit.ron: bad")
        );
        // The desktop never asks.
        assert!(targets(&config, root, &on("desktop"), Some(&broken)).ok);
    }
}
