//! The tool types a game builds, moved under ADR-0039 before the first
//! release (ticket 3903), built from outside the crate as a game builds
//! them: through their constructors, or from `default()` with fields
//! assigned, with a `_` arm on each enum.

use std::path::{Path, PathBuf};

use shuyi_cli::catalog::{SkillCopy, copy_skill};
use shuyi_cli::font_atlas::{BitmapFont, WideFont};
use shuyi_cli::lang_status::{Options, Part};
use shuyi_cli::project::CheckKeys;
use shuyi_cli::skills::{Pack, Skill};

use crate::scratch;

#[test]
fn the_fonts_are_built_through_their_constructors() {
    let mut ink = BitmapFont::new(8, 16);
    ink.glyphs.insert('a', vec![false; 8 * 16]);
    assert_eq!((ink.cell_w, ink.cell_h, ink.glyphs.len()), (8, 16, 1));

    let wide = WideFont::new(Some("ja".to_owned()), PathBuf::from("wide.bdf"));
    assert_eq!(
        (wide.set.as_deref(), wide.path.as_path()),
        (Some("ja"), Path::new("wide.bdf"))
    );
}

#[test]
fn the_inputs_start_from_default_and_are_assigned() {
    let mut options = Options::default();
    options.only = Some(Part::Dialogue);
    assert_eq!((options.only, options.file), (Some(Part::Dialogue), None));

    let mut keys = CheckKeys::default();
    keys.assets = vec!["assets".to_owned()];
    let mut rules = keys.clone();
    rules.rust = Vec::new();
    assert_eq!(rules.assets, ["assets"]);
}

#[test]
fn a_pack_is_built_with_new_and_a_skill_by_literal() {
    let skill = Skill {
        name: "shuyi-gates".to_owned(),
        files: [("SKILL.md".to_owned(), b"gates\n".to_vec())].into(),
    };
    let pack = Pack::new(vec![skill.clone()]);
    assert_eq!(pack.skills, [skill]);
    assert_eq!(pack.not_skills, Vec::<String>::new());
}

#[test]
fn a_skill_copy_is_matched_with_a_wildcard_arm() {
    let game = scratch("growing-types-skill-copy");
    let copied = copy_skill(&game.join("skill"), &game, "shuyi-gates").unwrap();
    let said = match copied {
        SkillCopy::NoSkills => "no skills",
        SkillCopy::Copied(_) | SkillCopy::AlreadyThere(_) => "kept",
        _ => "newer",
    };
    assert_eq!(said, "no skills");
}
