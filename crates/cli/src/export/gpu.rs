//! Which graphics chip a laptop with two runs the game on: `export.gpu`
//! ([`GpuChoice`]). With `fast`, the Windows program exports the two names
//! NVIDIA's and AMD's drivers read, and the Linux desktop entry asks the
//! same. With `any`, the default, neither is written.
//!
//! Each name is a 32-bit 1 in the program's export table: NVIDIA's
//! `NvOptimusEnablement`
//! (<https://archive.docs.nvidia.com/gameworks/content/technologies/desktop/optimus.htm>)
//! and AMD's `AmdPowerXpressRequestHighPerformance`
//! (<https://gpuopen.com/learn/amdpowerxpressrequesthighperformance/>).

use std::path::PathBuf;

use super::desktop::{System, assembler, runs};
use super::{ExportCx, ExportError, tool_in, write};
use crate::project::GpuChoice;

/// The names a driver reads from a Windows program's export table.
const NAMES: [&str; 2] = [
    "NvOptimusEnablement",
    "AmdPowerXpressRequestHighPerformance",
];

/// The assembly of the object that exports [`NAMES`]: each a 32-bit 1 in
/// `.data`, and a `.drectve` section, which GNU ld and lld both read, that
/// exports them from the program.
fn assembly() -> String {
    let data: String = NAMES
        .iter()
        .map(|name| format!("\t.globl {name}\n{name}:\n\t.long 1\n"))
        .collect();
    let exports: String = NAMES
        .iter()
        .map(|name| format!(" -export:{name},data"))
        .collect();
    format!("\t.data\n\t.p2align 2\n{data}\t.section .drectve\n\t.ascii \"{exports}\"\n")
}

/// The object the Windows program's build links in so that it asks for the
/// fast chip: `gpu.s` written in the export's work folder and assembled
/// there by binutils' `as`. `None` with `any`.
pub(super) fn windows_object(cx: &ExportCx) -> Result<Option<PathBuf>, ExportError> {
    if cx.gpu != GpuChoice::Fast {
        return Ok(None);
    }
    let work = cx.work();
    std::fs::create_dir_all(&work)
        .map_err(|e| ExportError::Build(format!("create {}: {e}", work.display())))?;
    write(&work.join("gpu.s"), &assembly())?;
    let args = ["-o", "gpu.o", "gpu.s"].map(std::path::Path::new);
    tool_in(
        Some(&work),
        assembler(&runs),
        &args,
        System::Windows.objcopy_help(),
    )?;
    Ok(Some(work.join("gpu.o")))
}

/// The line `choice` adds to the Linux package's desktop entry: empty with
/// `any`.
pub(super) fn entry_line(choice: GpuChoice) -> &'static str {
    match choice {
        GpuChoice::Any => "",
        GpuChoice::Fast => "PrefersNonDefaultGPU=true\n",
    }
}

#[cfg(test)]
mod tests;
