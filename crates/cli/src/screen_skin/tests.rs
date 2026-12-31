use std::fs;
use std::path::Path;

use super::{Hit, run, scan};
use crate::project::ScreenSkin;

/// A screen whose `draw` has the body `body`, with `before` above it.
fn screen(before: &str, body: &str) -> String {
    format!(
        "{before}\n\
         impl<G: GameData> Screen<G> for Shop {{\n\
             fn draw(&self, ctx: &Ctx<G>, buf: &mut GlyphBuffer) {{\n\
                 {body}\n\
             }}\n\
         }}\n"
    )
}

fn found(source: &str) -> Vec<Hit> {
    scan(&ScreenSkin::default(), "shop.rs", source)
}

/// The lines of the findings.
fn lines(source: &str) -> Vec<usize> {
    found(source).iter().map(|hit| hit.line).collect()
}

#[test]
fn a_draw_that_is_one_call_with_its_view_passes() {
    for body in [
        "glyph::paint(ctx, &self.view(ctx), buf);",
        "glyph::paint(ctx, &self.view(ctx), buf)",
        "SKINS.paint(ctx, &self.view(ctx), buf);",
        "paint(ctx, &self.view(ctx), buf);",
        "(self.paint)(ctx, &self.view(ctx), buf);",
        "title_skin::paint(ctx, &Self::view(ctx), buf);",
        "self.stage.draw(ctx, buf);",
        "self.pages.shown.draw(ctx, buf)",
        "crate::skin::paint::<G>(\n    ctx,\n    &self.view(ctx),\n    buf,\n);",
    ] {
        assert_eq!(found(&screen("", body)), [], "{body}");
    }
}

#[test]
fn a_draw_that_does_more_is_found_at_its_line() {
    for body in [
        "glyph::paint(ctx, &self.view(ctx), buf);\n buf.print(0, 0, \"x\");",
        "buf.print(0, 0, \"x\"); glyph::paint(ctx, &self.view(ctx), buf);",
        "glyph::paint(ctx, &self.other(ctx), buf);",
        "glyph::paint(ctx, &self.view(ctx), other);",
        "glyph::paint(ctx, &self.view(ctx), buf, 2);",
        "self.prepare().paint(ctx, &self.view(ctx), buf);",
        "return paint(ctx, &self.view(ctx), buf);",
        "self.draw(ctx, buf);",
        "self.paint_all(ctx, buf);",
        "other.stage.draw(ctx, buf);",
        "self.stage().draw(ctx, buf);",
        "if true { paint(ctx, &self.view(ctx), buf) }",
        "let view = self.view(ctx);\n paint(ctx, &view, buf);",
        "",
    ] {
        let hits = found(&screen("", body));
        assert_eq!(hits.len(), 1, "{body}");
        assert_eq!(hits[0].line, 3, "{body}");
        assert!(hits[0].message.starts_with("`draw` does more"), "{hits:?}");
    }
}

#[test]
fn the_draw_is_judged_by_its_own_parameter_names() {
    let source = "impl Screen<Data> for About {\n\
        fn draw(&self, _cx: &Ctx<Data>, out: &mut Buf) {\n\
            paint(_cx, &self.view(_cx), out);\n\
        }\n\
    }\n";
    assert_eq!(found(source), []);
}

#[test]
fn every_screen_of_a_file_is_checked_however_its_impl_is_written() {
    let source = "impl Screen<Data> for One {\n\
        fn draw(&self, ctx: &C, buf: &mut B) { a(); }\n\
    }\n\
    impl<G>\n\
        shuyi_ui::Screen<G>\n\
        for Two<G>\n\
    where\n\
        G: for<'a> Data<'a>,\n\
    {\n\
        fn name(&self) -> &str { \"two\" }\n\
        fn draw(&self, ctx: &C, buf: &mut B) { a(); }\n\
    }\n";
    assert_eq!(lines(source), [2, 11]);
}

#[test]
fn only_an_impl_of_screen_is_a_screen() {
    for header in [
        "impl Painter<G> for Shop",
        "impl<T: Screen<G>> Painter for T",
        "impl ScreenLike for Shop",
        "impl Shop",
    ] {
        let source = format!("{header} {{ fn draw(&self, c: &C, b: &mut Rect) {{ a(); }} }}\n");
        assert_eq!(found(&source), [], "{header}");
    }
    // A screen with no `draw` of its own paints nothing to find.
    assert_eq!(found("impl Screen<G> for Shop {}\n"), []);
}

#[test]
fn a_logic_file_names_no_look() {
    let pass = "paint(ctx, &self.view(ctx), buf);";
    assert_eq!(lines(&screen("use f::{Rect, Rgb};", pass)), [1, 1]);
    assert_eq!(
        lines(&screen("fn at() -> Rect { Rect::new(0, 0, 1, 1) }", pass)),
        [1]
    );
    let right = "// A Rect, in a comment.\n\
        const S: &str = \"Rect\"; fn f(r: RectSomething, p: PxRect) {}\n\
        #[cfg(test)]\n\
        mod tests {\n\
            use f::Rect;\n\
        }";
    assert_eq!(found(&screen(right, pass)), []);
    let hits = found(&screen("use f::BoxStyle;", pass));
    assert_eq!(
        hits[0].message,
        "`BoxStyle` names how things look, in a screen's logic: what it paints belongs in the \
         screen's skin; its logic says what it shows"
    );
}

#[test]
fn the_standard_librarys_cell_is_no_frame_cell() {
    let pass = "paint(ctx, &self.view(ctx), buf);";
    for before in [
        "use core::cell::Cell;\nstruct S(Cell<bool>);",
        "use std::cell::{Cell, RefCell};\nstruct S(Cell<bool>);",
        "struct S(core::cell::Cell<bool>);",
    ] {
        assert_eq!(found(&screen(before, pass)), [], "{before}");
    }
    assert_eq!(
        lines(&screen("use core::cell::RefCell;\nstruct S(Cell);", pass)),
        [2]
    );
}

#[test]
fn the_rules_names_and_hint_replace_the_defaults() {
    let rules = ScreenSkin {
        names: vec!["Palette".to_owned()],
        hint: "move it to the skin".to_owned(),
        ..ScreenSkin::default()
    };
    let source = screen(
        "use f::Rect; use f::Palette;",
        "paint(ctx, &self.view(ctx), buf);",
    );
    let hits = scan(&rules, "shop.rs", &source);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].message,
        "`Palette` names how things look, in a screen's logic: move it to the skin"
    );
}

#[test]
fn a_listed_logic_file_with_no_screen_names_no_buffer_either() {
    let source = "fn f(b: &mut GlyphBuffer, r: Rect) {}\n";
    assert_eq!(found(source), []);
    let rules = ScreenSkin {
        logic: vec!["words.rs".to_owned()],
        ..ScreenSkin::default()
    };
    let names: Vec<String> = scan(&rules, "words.rs", source)
        .into_iter()
        .map(|hit| hit.message)
        .collect();
    assert_eq!(names.len(), 2);
    assert!(names[0].starts_with("`GlyphBuffer`"), "{names:?}");
    // A screen's own file takes its buffer in `draw`.
    let source = screen("", "paint(ctx, &self.view(ctx), buf);");
    assert_eq!(scan(&rules, "words.rs", &source), []);
}

/// Writes `files` in a new folder and runs the rules there.
fn run_on(name: &str, rules: &ScreenSkin, files: &[&str]) -> (Vec<String>, Vec<String>) {
    let root =
        std::env::temp_dir().join(format!("shuyi-screen-skin-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for file in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
        fs::write(path, screen("", "a();")).unwrap();
    }
    let (hits, errors) = run(rules, &root);
    fs::remove_dir_all(&root).unwrap();
    (hits.into_iter().map(|hit| hit.file).collect(), errors)
}

#[test]
fn run_reads_the_folder_and_the_logic_files_but_not_tests_or_skipped() {
    let rules = ScreenSkin {
        dir: "screens".to_owned(),
        skip: vec!["screens/debug/".to_owned(), "screens/host.rs".to_owned()],
        logic: vec!["other/words.rs".to_owned(), "screens/a.rs".to_owned()],
        ..ScreenSkin::default()
    };
    let (files, errors) = run_on(
        "run",
        &rules,
        &[
            "screens/a.rs",
            "screens/b/c.rs",
            "screens/notes.txt",
            "screens/tests.rs",
            "screens/a_tests.rs",
            "screens/tests/d.rs",
            "screens/debug/e.rs",
            "screens/host.rs",
            "other/words.rs",
        ],
    );
    assert_eq!(files, ["other/words.rs", "screens/a.rs", "screens/b/c.rs"]);
    assert_eq!(errors, [] as [String; 0]);
}

#[test]
fn what_cant_be_read_is_an_error() {
    let rules = ScreenSkin {
        dir: "screens".to_owned(),
        logic: vec!["gone.rs".to_owned()],
        ..ScreenSkin::default()
    };
    let (files, errors) = run_on("gone", &rules, &["screens/a.rs"]);
    assert_eq!(files, ["screens/a.rs"]);
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].starts_with("gone.rs: cannot read: "),
        "{errors:?}"
    );
}

/// This engine's own screens keep the split. `PageHost` is left out: it has
/// no view of its own, since what it draws is the other screens it holds.
#[test]
fn this_engines_screens_keep_the_split() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = ScreenSkin {
        dir: "crates/ui/src/screens".to_owned(),
        skip: vec!["crates/ui/src/screens/pages.rs".to_owned()],
        ..ScreenSkin::default()
    };
    // The skins are no logic, and the scan says which files have a screen.
    assert_eq!(run(&rules, &root), (Vec::new(), Vec::new()));
}
