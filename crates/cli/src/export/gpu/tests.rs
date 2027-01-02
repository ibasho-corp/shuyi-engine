//! `export.gpu`: the setting, the object's assembly, the Linux entry and what
//! the export says it asked.

use std::fs;
use std::path::Path;

use super::super::desktop::{self, System, assembler};
use super::super::tests::cx;
use super::super::{ExportReport, Signing};
use super::{assembly, entry_line, windows_object};
use crate::project::{AppPart, Config, GpuChoice};

#[test]
fn export_gpu_is_any_until_shuyi_ron_says_fast() {
    let gpu = |text: &str| Config::parse(text).unwrap().export.unwrap_or_default().gpu;
    assert_eq!(gpu("()"), GpuChoice::Any);
    assert_eq!(gpu("(export: (features: []))"), GpuChoice::Any);
    assert_eq!(gpu("(export: (gpu: any))"), GpuChoice::Any);
    assert_eq!(gpu("(export: (gpu: fast))"), GpuChoice::Fast);
}

#[test]
fn an_unknown_gpu_is_refused_at_its_place() {
    let refused = Config::parse("(\n    export: (gpu: faster),\n)").unwrap_err();
    assert!(refused.starts_with("2:"), "{refused}");
    assert!(refused.contains("faster"), "{refused}");
}

#[test]
fn the_object_exports_both_names_as_a_32_bit_1() {
    assert_eq!(
        assembly(),
        "\t.data\n\
         \t.p2align 2\n\
         \t.globl NvOptimusEnablement\n\
         NvOptimusEnablement:\n\
         \t.long 1\n\
         \t.globl AmdPowerXpressRequestHighPerformance\n\
         AmdPowerXpressRequestHighPerformance:\n\
         \t.long 1\n\
         \t.section .drectve\n\
         \t.ascii \" -export:NvOptimusEnablement,data \
         -export:AmdPowerXpressRequestHighPerformance,data\"\n"
    );
}

#[test]
fn the_linux_entry_gains_a_line_only_with_fast() {
    assert_eq!(entry_line(GpuChoice::Any), "");
    assert_eq!(entry_line(GpuChoice::Fast), "PrefersNonDefaultGPU=true\n");
}

#[test]
fn the_assembler_is_the_mingw_one_by_its_prefixed_name_first() {
    assert_eq!(assembler(&|_| true), "x86_64-w64-mingw32-as");
    assert_eq!(assembler(&|_| false), "as");
}

#[test]
fn any_assembles_nothing() {
    let cx = cx("gpu-any", "windows");
    assert_eq!(windows_object(&cx), Ok(None));
    let _ = fs::remove_dir_all(&cx.out);
}

/// macOS' `as` writes Mach-O and takes no such section.
#[cfg(not(target_os = "macos"))]
#[test]
fn fast_assembles_the_object_in_the_work_folder() {
    let mut cx = cx("gpu-fast", "windows");
    cx.target_dir = cx.out.join("target");
    cx.gpu = GpuChoice::Fast;
    let object = windows_object(&cx).unwrap().unwrap();
    assert_eq!(object, cx.work().join("gpu.o"));
    assert!(fs::metadata(&object).unwrap().len() > 0);
    assert_eq!(
        fs::read_to_string(cx.work().join("gpu.s")).unwrap(),
        assembly()
    );
    let _ = fs::remove_dir_all(&cx.out);
}

#[test]
fn the_report_says_fast_where_the_package_asks() {
    let mut cx = cx("gpu-report", "windows");
    let asked = |cx: &super::super::ExportCx, system| {
        let mut report: ExportReport = cx.report("p", Vec::new(), Signing::None, None);
        desktop::asked_gpu(cx, system, &mut report);
        (report.gpu, report.warnings.len())
    };
    assert_eq!(asked(&cx, System::Windows), (None, 0));
    cx.gpu = GpuChoice::Fast;
    assert_eq!(asked(&cx, System::Windows), (Some(GpuChoice::Fast), 0));
    assert_eq!(asked(&cx, System::MacOs), (None, 0));
    // Without an `app` part a Linux package has no desktop entry.
    assert_eq!(asked(&cx, System::Linux), (None, 1));
    cx.app = Some(AppPart::new("Game", "io.example.game"));
    assert_eq!(asked(&cx, System::Linux), (Some(GpuChoice::Fast), 0));
    let _ = fs::remove_dir_all(&cx.out);
}

#[test]
fn the_linux_package_s_entry_is_todays_with_any_and_asks_with_fast() {
    let mut cx = cx("gpu-entry", "linux");
    cx.app = Some(AppPart::new("Game", "io.example.game"));
    let built = cx.out.with_extension("built");
    fs::create_dir_all(&built).unwrap();
    fs::write(built.join("hello-grid"), "a program").unwrap();
    let mut entry = |choice| {
        cx.gpu = choice;
        let report = desktop::pack(
            &cx,
            System::Linux,
            "x86_64-unknown-linux-gnu",
            &built.join("hello-grid"),
        )
        .unwrap();
        let folder = cx.out.join(&report.folder);
        fs::read_to_string(folder.join(Path::new("share/applications/io.example.game.desktop")))
            .unwrap()
    };
    let any = entry(GpuChoice::Any);
    assert!(!any.contains("GPU"), "{any}");
    assert_eq!(
        entry(GpuChoice::Fast),
        format!("{any}PrefersNonDefaultGPU=true\n")
    );
    let _ = fs::remove_dir_all(&built);
    let _ = fs::remove_dir_all(&cx.out);
}

#[test]
fn the_build_links_each_object_and_none_is_a_plain_build() {
    let cx = cx("gpu-args", "windows");
    let triple = "x86_64-pc-windows-gnu";
    assert_eq!(cx.linking_args(triple, &[]), cx.cargo_args(triple));
    let args = cx.linking_args(triple, &[Path::new("app.o"), Path::new("gpu.o")]);
    let after = args.iter().position(|a| a == "--").unwrap();
    assert_eq!(
        args[after..],
        ["--", "-C", "link-arg=app.o", "-C", "link-arg=gpu.o"]
    );
    let _ = fs::remove_dir_all(&cx.out);
}
