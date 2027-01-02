//! `frame-png --gallery` on the game: three of its states, drawn again
//! until one of them changes.

use std::fs;
use std::path::Path;

use hello_grid::tools::HelloTools;
use shuyi_cli::frame_png::gallery;
use shuyi_cli::project::{Config, Project};

/// A project whose gallery is the title, the opening talk and the stage,
/// the stage drawn with `--seed` or tiles as `stage` says.
fn config(stage: &str) -> Config {
    let text = format!(
        r#"(gallery: {{
            "title": (args: ["--scale", "1"]),
            "talk": (args: ["--keys", "Enter", "--wait", "2", "--scale", "1"]),
            "stage": (args: ["--stage", "--wait", "1", "--scale", "1"{stage}]),
        }})"#
    );
    Config::parse(&text).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_gallery_says_which_state_changed_since_the_last_run() {
    let root = std::env::temp_dir().join(format!("hello-grid-gallery-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let out = Path::new("out");
    let draw = |stage: &str| {
        let project = Project::new(&root, config(stage));
        gallery::draw(&project, &HelloTools, &[], out).unwrap_or_else(|e| panic!("{e}"))
    };

    let first = draw("");
    assert_eq!(first.new, ["stage", "talk", "title"], "{:?}", first.failed);
    assert!(root.join("out/changed.png").exists());

    let second = draw("");
    assert_eq!(second.report(), "frame-png: same (3) → out");
    assert!(!root.join("out/changed.png").exists());

    let third = draw(r#", "--tiles""#);
    assert_eq!(third.changed, ["stage"]);
    assert_eq!(third.report(), "frame-png: → out\nchanged: stage\nsame (2)");
    fs::remove_dir_all(&root).unwrap();
}
