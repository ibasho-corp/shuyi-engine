//! Tests of `voice make`, with a fake voice program: this test binary run
//! again on [`fake_voice_program`], which writes each clip's words as its
//! file and logs each call. The game is a script of two scenes, a cast and
//! a plan, as a game's tools would give them.

use std::collections::BTreeSet;
use std::io::Read as _;

use serde::Deserialize;
use shuyi_assets::dialogue::{DialogueTable, NoDirective, Present, REPLY_SPEAKER, parse_dlg};
use shuyi_assets::voice::plan::plan;
use shuyi_assets::voice::{self, cast_from_source};

use super::*;

/// Who a line is said of: the hero's lines have a clip for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Deserialize)]
enum Who {
    #[default]
    Any,
    M,
    F,
}

impl ClipVariant for Who {
    fn suffix(self) -> &'static str {
        match self {
            Who::Any => "",
            Who::M => ".m",
            Who::F => ".f",
        }
    }

    fn split() -> &'static [Self] {
        &[Who::M, Who::F]
    }
}

const SCRIPT: &str = "\
@scene a
@left guide neutral
> The gate opens.
guide (warm): Hello.
guide: {They} came back.
@choice
* earnest: Hi.
  guide: Good.
@endchoice
@end
@scene b
@left guide neutral
guide: Not voiced.
@end
";

const CAST: &str = r#"(voices: {
    ">": (voice: "narrator", settings: (sample: "samples/narrator.wav", sample_text: "I tell it.")),
    "guide": (voice: "guide", settings: (sample: "samples/guide.wav", sample_text: "I guide.", language: Some("English"))),
})"#;

/// A fresh folder for game `name`, with its samples.
fn game_root(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-voice-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("samples")).unwrap();
    fs::write(dir.join("samples/narrator.wav"), b"narrator").unwrap();
    fs::write(dir.join("samples/guide.wav"), b"guide").unwrap();
    dir
}

fn table(script: &str) -> DialogueTable {
    let (parsed, errors) = parse_dlg::<NoDirective>("t.dlg", script);
    assert_eq!(errors, []);
    DialogueTable::new(
        parsed
            .into_iter()
            .map(|p| (p.scene.id.clone(), p.scene.resolved(&Present::Everyone)))
            .collect(),
    )
}

/// No clip for a reply, one per hero for a line with `{They}`.
fn variants(speaker: &str, text: &str) -> &'static [Who] {
    if speaker == REPLY_SPEAKER {
        &[]
    } else if text.contains("{They}") {
        Who::split()
    } else {
        &[Who::Any]
    }
}

/// What the game's tools give for `script`, `{They}` said as `they` of
/// the hero `M`.
fn voices_of(script: &str, he: &str) -> GameVoices {
    let dialogue = table(script);
    let cast: Cast<VoiceSettings> =
        cast_from_source::<VoiceSettings, Who>("cast.ron", CAST, |s| s == "guide").unwrap();
    let spoken = |text: &str, who: Who| {
        let they = match who {
            Who::M => he,
            Who::F => "She",
            Who::Any => "They",
        };
        Some(text.replace("{They}", they))
    };
    let voiced = BTreeSet::from(["a".to_owned()]);
    let plan = plan(&dialogue, &voiced, &cast, &[], variants, spoken, |_, _| {
        None
    });
    GameVoices::from_plan("voice/en", "voice.ron", &cast, &plan)
}

fn voices(script: &str) -> GameVoices {
    voices_of(script, "He")
}

/// The fake voice program, logging each call in `root`'s `calls.log`.
fn fake(root: &Path) -> VoiceProgram {
    let exe = std::env::current_exe().unwrap();
    let args = [
        "contract::voice::tests::fake_voice_program",
        "--exact",
        "--nocapture",
        "--test-threads",
        "1",
    ];
    VoiceProgram::new(
        exe,
        args.iter().map(|&a| a.to_owned()).collect(),
        "fake/model@1",
    )
    .with_env(
        "SHUYI_FAKE_VOICE",
        &root.join("calls.log").to_string_lossy(),
    )
}

/// The fake voice program, when [`fake`] runs it (else nothing): writes
/// the request's text as the clip, or fails on a text with `FAIL`.
#[test]
fn fake_voice_program() {
    let Some(log) = std::env::var_os("SHUYI_FAKE_VOICE") else {
        return;
    };
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let request: serde_json::Value = serde_json::from_str(&text).unwrap();
    let words = request["text"].as_str().unwrap();
    let mut calls = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .unwrap();
    writeln!(calls, "{words}").unwrap();
    if words.contains("FAIL") {
        eprintln!("the fake voice failed on purpose");
        std::process::exit(1);
    }
    if words.contains("SILENT") {
        std::process::exit(0);
    }
    let said = format!("{words} | {}", request["direction"]);
    let bytes = if words.contains("ELEVEN") {
        ogg_at(11_025)
    } else {
        said.into_bytes()
    };
    fs::write(request["out"].as_str().unwrap(), bytes).unwrap();
    std::process::exit(0);
}

/// The header of a mono OGG Vorbis file at `rate`, which is all the check reads.
fn ogg_at(rate: u32) -> Vec<u8> {
    let mut page = b"OggS".to_vec();
    page.extend_from_slice(&[0; 22]);
    page.extend_from_slice(&[1, 30]);
    page.extend_from_slice(b"\x01vorbis\0\0\0\0\x01");
    page.extend_from_slice(&rate.to_le_bytes());
    page
}

/// How many times the fake ran in `root`.
fn calls(root: &Path) -> usize {
    fs::read_to_string(root.join("calls.log"))
        .unwrap_or_default()
        .lines()
        .count()
}

fn run(voices: &GameVoices, root: &Path, only: Option<&str>) -> Answer<VoiceOutput> {
    let input = VoiceInput {
        only: only.map(str::to_owned),
    };
    make(voices, root, &input, &fake(root), "2026-12-15")
}

fn made(answer: &Answer<VoiceOutput>) -> Vec<(String, String)> {
    let output = answer.result.as_ref().unwrap();
    output
        .made
        .iter()
        .map(|clip| (clip.file.clone(), clip.why.clone()))
        .collect()
}

#[test]
fn make_writes_exactly_the_clips_the_plan_names_and_a_second_run_makes_none() {
    let root = game_root("twice");
    let voices = voices(SCRIPT);
    let files: Vec<&str> = voices.clips.iter().map(|job| job.file.as_str()).collect();
    // The narration, "Hello.", a clip per hero for "{They} came back." and
    // "Good.": no reply, nothing of the unvoiced scene.
    assert_eq!(files.len(), 5, "{files:?}");
    let first = run(&voices, &root, None);
    assert!(first.ok, "{first:?}");
    assert!(made(&first).iter().all(|(_, why)| why == "new"));
    assert_eq!(made(&first).len(), 5);
    for job in &voices.clips {
        let clip = fs::read_to_string(root.join("voice/en").join(&job.file)).unwrap();
        assert!(clip.starts_with(&job.spoken), "{clip}");
    }
    let mut on_disk: Vec<String> = Vec::new();
    for scene in fs::read_dir(root.join("voice/en")).unwrap() {
        let scene = scene.unwrap().path();
        if scene.is_dir() {
            on_disk.extend(fs::read_dir(scene).unwrap().map(|f| {
                let f = f.unwrap().path();
                format!(
                    "a/{}",
                    f.file_name().unwrap().to_string_lossy().into_owned()
                )
            }));
        }
    }
    on_disk.sort();
    let mut wanted: Vec<String> = files.iter().map(|&f| f.to_owned()).collect();
    wanted.sort();
    assert_eq!(on_disk, wanted);

    let second = run(&voices, &root, None);
    assert!(second.ok, "{second:?}");
    assert_eq!(made(&second), []);
    assert_eq!(second.result.as_ref().unwrap().kept, 5);
    assert_eq!(calls(&root), 5);
}

#[test]
fn the_manifest_written_reads_as_the_games_with_every_clip() {
    let root = game_root("manifest");
    let voices = voices(SCRIPT);
    let answer = run(&voices, &root, None);
    assert_eq!(
        answer.result.unwrap().written,
        ["voice/en/made.ron", "voice/en/voice.ron"]
    );
    let text = fs::read_to_string(root.join("voice/en/voice.ron")).unwrap();
    let manifest = voice::from_source::<Who, _>("voice.ron", &text, &table(SCRIPT)).unwrap();
    assert_eq!(manifest.clips.len(), 5);
    let hero: Vec<Who> = manifest
        .clips
        .iter()
        .filter(|clip| clip.spoken.ends_with("came back."))
        .map(|clip| clip.variant)
        .collect();
    assert_eq!(hero, [Who::M, Who::F]);
    let warm = manifest
        .clips
        .iter()
        .find(|clip| clip.spoken == "Hello.")
        .unwrap();
    assert_eq!(warm.direction.as_deref(), Some("warm"));
    assert_eq!(warm.voice, "guide");
    assert_eq!(
        warm.made_by,
        voice::MadeBy::Generated {
            tool: "Qwen3-TTS".to_owned(),
            model: "fake/model@1".to_owned(),
            date: "2026-12-15".to_owned(),
        }
    );
}

#[test]
fn a_new_direction_or_new_words_make_only_that_clip_again() {
    let root = game_root("again");
    assert!(run(&voices(SCRIPT), &root, None).ok);

    // Only the direction: the same line, said another way.
    let cold = SCRIPT.replace("guide (warm): Hello.", "guide (cold): Hello.");
    let answer = run(&voices(&cold), &root, None);
    let hello = voices(SCRIPT)
        .clips
        .into_iter()
        .find(|job| job.spoken == "Hello.")
        .unwrap();
    assert_eq!(made(&answer), [(hello.file.clone(), "words".to_owned())]);
    let clip = fs::read_to_string(root.join("voice/en").join(&hello.file)).unwrap();
    assert_eq!(clip, "Hello. | \"cold\"");

    // Only the words one variant says (a name the hero is called changed):
    // that variant's clip, not the other's.
    let answer = run(&voices_of(&cold, "Theo"), &root, None);
    let made = made(&answer);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(made[0].0.ends_with(".m.ogg"), "{made:?}");
    assert_eq!(made[0].1, "words");

    // The words as written: a new line id, so a new clip, and the old one
    // removed.
    let goodbye = cold.replace("guide: Good.", "guide: Fine.");
    let answer = run(&voices_of(&goodbye, "Theo"), &root, None);
    let output = answer.result.unwrap();
    assert_eq!(output.made.len(), 1);
    assert_eq!(output.made[0].why, "new");
    assert_eq!(output.removed.len(), 1);
    assert!(!root.join("voice/en").join(&output.removed[0]).exists());
    assert_eq!(calls(&root), 5 + 3);
}

#[test]
fn a_new_sample_makes_its_voices_clips_again_and_no_others() {
    let root = game_root("sample");
    let voices = voices(SCRIPT);
    assert!(run(&voices, &root, None).ok);
    fs::write(root.join("samples/narrator.wav"), b"narrator, again").unwrap();
    let answer = run(&voices, &root, None);
    let made = made(&answer);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0].1, "voice");
}

#[test]
fn a_clip_whose_file_is_gone_is_made_again() {
    let root = game_root("gone");
    let voices = voices(SCRIPT);
    assert!(run(&voices, &root, None).ok);
    fs::remove_file(root.join("voice/en").join(&voices.clips[0].file)).unwrap();
    let answer = run(&voices, &root, None);
    assert_eq!(
        made(&answer),
        [(voices.clips[0].file.clone(), "gone".to_owned())]
    );
}

#[test]
fn only_makes_one_clip_or_a_lines_clips_again_and_removes_nothing() {
    let root = game_root("only");
    let voices = voices(SCRIPT);
    assert!(run(&voices, &root, None).ok);
    let one = &voices.clips[0].file;
    assert_eq!(
        made(&run(&voices, &root, Some(one))),
        [(one.clone(), "asked".to_owned())]
    );
    let hero = voices
        .clips
        .iter()
        .find(|job| job.variant.is_some())
        .unwrap();
    assert_eq!(made(&run(&voices, &root, Some(&hero.line))).len(), 2);

    let unknown = run(&voices, &root, Some("a/nope.ogg"));
    assert_eq!(unknown.code.as_deref(), Some("SH0001"));
    assert!(unknown.result.is_none());
}

#[test]
fn a_failed_clip_stops_the_run_keeps_what_it_made_and_says_why() {
    let root = game_root("fails");
    let failing = SCRIPT.replace("guide: Good.", "guide: FAIL here.");
    let answer = run(&voices(&failing), &root, None);
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some("SH1003"));
    let error = answer.error.clone().unwrap();
    assert!(error.contains("failed on purpose"), "{error}");
    // The clips before it were made and recorded: a run once it is fixed
    // makes only the rest.
    let before = made(&answer).len();
    assert_eq!(before, 4);
    let fixed = run(&voices(SCRIPT), &root, None);
    assert_eq!(made(&fixed).len(), 1);
}

#[test]
fn a_missing_sample_is_a_file_error() {
    let root = game_root("sampleless");
    fs::remove_file(root.join("samples/guide.wav")).unwrap();
    let answer = run(&voices(SCRIPT), &root, None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert!(answer.error.unwrap().contains("samples/guide.wav"));
}

#[test]
fn a_record_changes_with_the_words_the_direction_the_voice_and_its_settings() {
    let job = voices(SCRIPT).clips[1].clone();
    let base = Record::of(&job, "s", "m@1", "2026-12-15");
    let later = Record::of(&job, "s", "m@1", "2027-01-01");
    assert_eq!((&later.text, &later.voice), (&base.text, &base.voice));
    let changed = |change: fn(&mut VoiceJob)| {
        let mut job = job.clone();
        change(&mut job);
        Record::of(&job, "s", "m@1", "2026-12-15")
    };
    assert_ne!(changed(|j| j.spoken.push('!')).text, base.text);
    assert_ne!(changed(|j| j.direction = None).text, base.text);
    assert_ne!(changed(|j| j.voice.push('2')).voice, base.voice);
    assert_ne!(
        changed(|j| j.settings.sample_text.push('!')).voice,
        base.voice
    );
    assert_ne!(Record::of(&job, "t", "m@1", "x").voice, base.voice);
    assert_eq!(changed(|j| j.spoken.push('!')).voice, base.voice);
}

#[test]
fn the_record_reads_back_as_written_and_none_is_empty() {
    let root = game_root("record");
    let path = root.join("voice/made.ron");
    assert_eq!(Made::read(&path).unwrap(), Made::default());
    let mut record = Made::default();
    let job = voices(SCRIPT).clips[0].clone();
    record
        .clips
        .insert(job.file.clone(), Record::of(&job, "s", "m@1", "2026-12-15"));
    record.write(&path).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains('\r'));
    assert_eq!(Made::read(&path).unwrap(), record);
    fs::write(&path, "(clips: 3)").unwrap();
    assert!(Made::read(&path).unwrap_err().contains("made.ron"));
}

/// A game whose tools give `voices`, or (`None`) leave it at its default.
struct Game(Option<GameVoices>);

impl GameTools for Game {
    fn frame_options(&self) -> &[crate::game::GameOption] {
        &[]
    }
    fn frame(
        &self,
        _: &[crate::game::GameArg],
        _: &crate::frame_png::Script,
        _: Option<u32>,
    ) -> Result<crate::frame_png::Shot, String> {
        Err("no frames".to_owned())
    }
    fn lang(&self) -> Result<crate::game::GameLang, String> {
        Err("no text".to_owned())
    }
    fn voices(&self) -> Result<GameVoices, String> {
        match &self.0 {
            Some(voices) => Ok(voices.clone()),
            None => Err(crate::game::unsupported("voice make", "voices")),
        }
    }
}

#[test]
fn the_op_needs_the_games_voices_then_the_installed_program() {
    let root = game_root("op");
    let input = VoiceInput::default();
    let none = voice_with(&Game(None), &root, &input, Ok(fake(&root)), "d");
    assert_eq!(none.code.as_deref(), Some("SH3001"));
    assert!(none.error.unwrap().contains("GameTools::voices"));

    let game = Game(Some(voices(SCRIPT)));
    let missing = voice_with(&game, &root, &input, Err("not installed".to_owned()), "d");
    assert_eq!(missing.code.as_deref(), Some("SH1003"));
    assert!(missing.help.unwrap().contains("shuyi voice setup"));
    assert_eq!(calls(&root), 0);

    let made = voice_with(&game, &root, &input, Ok(fake(&root)), "2026-12-15");
    assert!(made.ok, "{made:?}");
    assert_eq!(made.result.unwrap().made.len(), 5);
}

#[test]
fn a_program_that_doesnt_start_or_writes_nothing_fails_the_clip() {
    let root = game_root("broken");
    let voices = voices(SCRIPT);
    let nowhere = VoiceProgram::new(root.join("no-such-program"), Vec::new(), "m@1");
    let answer = make(&voices, &root, &VoiceInput::default(), &nowhere, "d");
    assert_eq!(answer.code.as_deref(), Some("SH1003"));
    assert!(answer.error.unwrap().contains("no-such-program"));

    let silent = SCRIPT.replace("guide: Good.", "guide: SILENT here.");
    let answer = run(&voices_of(&silent, "He"), &root, None);
    assert_eq!(answer.code.as_deref(), Some("SH1003"));
    assert!(answer.error.unwrap().contains("wrote no file"));
    // The record and the manifest are written even so, with what was made.
    assert!(root.join("voice/en/made.ron").is_file());
}

#[test]
fn a_record_that_doesnt_read_stops_before_any_clip() {
    let root = game_root("badrecord");
    fs::create_dir_all(root.join("voice/en")).unwrap();
    fs::write(root.join("voice/en/made.ron"), "(clips: 3)").unwrap();
    let answer = run(&voices(SCRIPT), &root, None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert_eq!(calls(&root), 0);
}

#[test]
fn the_home_is_the_override_else_the_systems_cache_folder() {
    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |name: &str| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| std::ffi::OsString::from(value))
        }
    };
    let tail = Path::new("shuyi").join("voice").join("qwen3-tts");
    let set = env(&[("SHUYI_VOICE_HOME", "/big/disk"), ("HOME", "/h")]);
    assert_eq!(
        qwen::home_in("linux", &set),
        Some(PathBuf::from("/big/disk"))
    );
    let windows = env(&[("LOCALAPPDATA", "C:/Users/a/AppData/Local")]);
    assert_eq!(
        qwen::home_in("windows", &windows),
        Some(Path::new("C:/Users/a/AppData/Local").join(&tail))
    );
    let home = env(&[("HOME", "/h"), ("SHUYI_VOICE_HOME", "")]);
    assert_eq!(
        qwen::home_in("macos", &home),
        Some(Path::new("/h/Library/Caches").join(&tail))
    );
    assert_eq!(
        qwen::home_in("linux", &home),
        Some(Path::new("/h/.cache").join(&tail))
    );
    let xdg = env(&[("XDG_CACHE_HOME", "/x"), ("HOME", "/h")]);
    assert_eq!(
        qwen::home_in("linux", &xdg),
        Some(Path::new("/x").join(&tail))
    );
    assert_eq!(qwen::home_in("windows", &env(&[])), None);
}

/// `voice setup` with `args` into `home` on a machine that answers
/// `yes` at a terminal (if `interactive`), has a Python if `python`, and
/// passes every step but those containing `fails`; the exit code and the
/// steps run.
fn setup_on(
    args: &[&str],
    home: Option<&Path>,
    interactive: bool,
    yes: bool,
    python: bool,
    fails: &str,
) -> (u8, Vec<String>) {
    let ran = std::cell::RefCell::new(Vec::new());
    let ask = || yes;
    let find = || python.then_some("python3");
    let run = |step: &[String]| {
        let step = step.join(" ");
        let passed = fails.is_empty() || !step.contains(fails);
        ran.borrow_mut().push(step);
        passed
    };
    let machine = qwen::Machine {
        interactive,
        ask: &ask,
        python: &find,
        run: &run,
    };
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    let code = qwen::setup(&args, "shuyi", home.map(Path::to_path_buf), &machine);
    (code, ran.into_inner())
}

#[test]
fn setup_installs_only_once_a_person_says_yes() {
    let home = game_root("setup").join("cache");
    // No terminal and no --yes: nothing runs.
    assert_eq!(
        setup_on(&[], Some(&home), false, true, true, ""),
        (2, Vec::new())
    );
    // A person who says no.
    assert_eq!(
        setup_on(&[], Some(&home), true, false, true, ""),
        (0, Vec::new())
    );
    // Wrong flags, no folder, no Python.
    assert_eq!(
        setup_on(&["--bogus"], Some(&home), true, true, true, "").0,
        2
    );
    assert_eq!(setup_on(&["--yes"], None, true, true, true, "").0, 3);
    assert_eq!(
        setup_on(&["--yes"], Some(&home), true, true, false, ""),
        (3, Vec::new())
    );
    // A step that fails stops the rest, and nothing is marked installed.
    let (code, ran) = setup_on(&["--yes"], Some(&home), false, false, true, "pip");
    assert_eq!((code, ran.len()), (3, 2));
    assert!(qwen::installed_in(&home).is_err());
    // A yes at the terminal installs, CUDA's PyTorch first with --cuda.
    let (code, ran) = setup_on(&["--cuda"], Some(&home), true, true, true, "");
    assert_eq!((code, ran.len()), (0, 4));
    assert!(ran[1].contains("cu128"), "{ran:?}");
    assert!(home.join("speak.py").is_file());
    assert_eq!(qwen::installed_in(&home).unwrap().model, qwen::model());
}

#[test]
fn the_arguments_are_make_then_only() {
    let args = |items: &[&str]| -> Vec<String> { items.iter().map(|&s| s.to_owned()).collect() };
    assert_eq!(parse_args(&args(&["make"])).unwrap(), VoiceInput::default());
    assert_eq!(
        parse_args(&args(&["make", "--only", "a/x.ogg"]))
            .unwrap()
            .only
            .as_deref(),
        Some("a/x.ogg")
    );
    for wrong in [
        &[][..],
        &["build"],
        &["make", "--only"],
        &["make", "--only", "a", "--only", "b"],
        &["make", "--bogus"],
    ] {
        assert!(parse_args(&args(wrong)).is_err(), "{wrong:?}");
    }
}

#[test]
fn the_installed_program_is_the_pinned_revisions_and_runs_offline() {
    let home = game_root("home");
    assert!(qwen::installed_in(&home).unwrap_err().contains("nothing"));
    fs::write(home.join("revision"), "0123\n").unwrap();
    assert!(qwen::installed_in(&home).unwrap_err().contains("0123"));
    fs::write(home.join("revision"), format!("{}\n", qwen::MODEL_REVISION)).unwrap();
    let program = qwen::installed_in(&home).unwrap();
    assert_eq!(program.model, qwen::model());
    assert!(program.args.iter().any(|a| a.ends_with("speak.py")));
    assert!(
        program
            .env
            .contains(&("HF_HUB_OFFLINE".to_owned(), "1".to_owned()))
    );
}

#[test]
fn setup_names_the_download_and_installs_the_pinned_revision() {
    let home = Path::new("cache");
    let said = qwen::plan_text(home, false);
    assert!(said.contains(qwen::MODEL_REVISION), "{said}");
    assert!(said.contains("4.5 GB"), "{said}");
    assert!(said.contains(qwen::PACKAGE), "{said}");
    let steps = qwen::steps("python3", home, false);
    assert_eq!(steps.len(), 3);
    assert_eq!(steps[0][..3], ["python3", "-m", "venv"]);
    assert!(steps[1].iter().any(|a| a == qwen::PACKAGE));
    assert!(steps[2][2].contains(qwen::MODEL_REVISION));
    let cuda = qwen::steps("python3", home, true);
    assert_eq!(cuda.len(), 4);
    assert!(cuda[1].iter().any(|a| a.contains("cu128")));
}

#[test]
fn the_text_says_what_was_made_and_written() {
    let output = VoiceOutput {
        model: "m@1".to_owned(),
        folder: "voice/en".to_owned(),
        made: vec![MadeClip {
            file: "a/x.ogg".to_owned(),
            why: "new".to_owned(),
        }],
        kept: 2,
        removed: vec!["a/y.ogg".to_owned()],
        written: vec!["voice/en/made.ron".to_owned()],
    };
    assert_eq!(
        text(&output),
        "made voice/en/a/x.ogg (new)\nremoved voice/en/a/y.ogg\n1 made, 2 up to date, 1 \
         removed, with m@1\nwrote voice/en/made.ron\n"
    );
}

#[test]
fn a_clip_the_engine_cannot_play_is_a_limit_naming_it_and_is_kept() {
    let root = game_root("rate");
    let voices = voices("@scene a\n@left guide neutral\nguide: ELEVEN\n@end\n");
    let answer = run(&voices, &root, None);
    assert!(answer.ok, "{:?}", answer.error);
    let file = &voices.clips[0].file;
    assert_eq!(
        answer.limits,
        [format!(
            "{file}: 11025 Hz; must be 22050, 24000, 32000, 44100 or 48000 Hz"
        )]
    );
    assert!(root.join("voice/en").join(file).is_file());
    let _ = fs::remove_dir_all(&root);
}
