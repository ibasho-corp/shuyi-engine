//! Which folder of the project the web build's `music` and `voice` are
//! copied from: the one `export.beside` ships under that name, else the
//! project's folder of that path (ticket 4811).

use std::fs;
use std::path::Path;

use super::{ExportError, beside_name};
use crate::project::{Beside, FILE, Web};
use crate::web::{Part, folder_files, package_path};

/// The folders, from the project's root, that `export.beside` gives the web
/// build's `music` and `voice`; none where the project's own folder is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Folders {
    music: Option<String>,
    voice: Option<String>,
}

impl Folders {
    /// The folders of the project at `root`, whose web build is `web` and
    /// which ships `beside` (an edition's list, where one is exported).
    ///
    /// Refused: two files that would ship under one name, a name that
    /// differs from the web folder's by case alone (one folder on Windows,
    /// two on Linux), and a missing folder that isn't `optional`.
    pub fn of(root: &Path, web: &Web, beside: &[Beside]) -> Result<Self, ExportError> {
        let of = |part| source(root, web, part, beside);
        Ok(Self {
            music: of(Part::Music)?,
            voice: of(Part::Voice)?,
        })
    }

    /// The folder of `beside` that `part` is copied from, if one is.
    pub fn given(&self, part: Part) -> Option<&str> {
        match part {
            Part::Music => self.music.as_deref(),
            Part::Voice => self.voice.as_deref(),
        }
    }

    /// The folder, from the project's root, that `part` of `web` is copied
    /// from; none when the web build has no such folder.
    pub fn from<'a>(&'a self, web: &'a Web, part: Part) -> Option<&'a str> {
        self.given(part).or_else(|| part.folder(web))
    }

    /// Whether the web build ships `item`, so that nothing else copies it:
    /// its `music` or `voice` folder, or the folder one of them comes from.
    pub fn feeds(&self, item: &Beside, web: &Web) -> bool {
        Part::ALL.into_iter().any(|part| {
            part.folder(web).map(package_path).is_some_and(|to| {
                package_path(&item.path) == to
                    || (self.given(part) == Some(item.path.as_str())
                        && beside_name(item).is_ok_and(|name| name == to))
            })
        })
    }
}

/// The folder of `beside` that ships under the path of `web`'s folder for
/// `part`, if one does and is there.
fn source(
    root: &Path,
    web: &Web,
    part: Part,
    beside: &[Beside],
) -> Result<Option<String>, ExportError> {
    let Some(folder) = part.folder(web) else {
        return Ok(None);
    };
    let to = package_path(folder);
    let key = part.key();
    let mut found: Option<&Beside> = None;
    for item in beside {
        // The web folder itself, however it is written, is the project's.
        if package_path(&item.path) == to {
            continue;
        }
        let name = beside_name(item)?;
        if !name.eq_ignore_ascii_case(&to) {
            continue;
        }
        let from = root.join(&item.path);
        if !from.exists() {
            if item.optional {
                continue;
            }
            return Err(ExportError::Setup(format!(
                "`export.beside` in {FILE} names `{}`, which `web.{key}` ships from and which \
                 isn't there",
                item.path
            )));
        }
        // A file is no folder of the web build's: it is refused as any other
        // name the package holds is.
        if !from.is_dir() {
            continue;
        }
        if name != to {
            return Err(ExportError::Setup(format!(
                "`export.beside` ships `{}` as `{name}` and `web.{key}` ships `{folder}`: one \
                 folder on some systems and two on others, so write the two names alike",
                item.path
            )));
        }
        if let Some(first) = found {
            return Err(ExportError::Setup(format!(
                "`export.beside` ships both `{}` and `{}` as `{to}`: keep one of them",
                first.path, item.path
            )));
        }
        found = Some(item);
    }
    let Some(item) = found else {
        return Ok(None);
    };
    nothing_lost(root, part, folder, &item.path)?;
    Ok(Some(item.path.clone()))
}

/// Refuses a project's folder `own` holding a file that `part` ships and
/// that `from`, which is shipped in its place, doesn't hold alike.
fn nothing_lost(root: &Path, part: Part, own: &str, from: &str) -> Result<(), ExportError> {
    let (own_dir, from_dir) = (root.join(own), root.join(from));
    if let (Ok(a), Ok(b)) = (fs::canonicalize(&own_dir), fs::canonicalize(&from_dir))
        && a == b
    {
        return Ok(());
    }
    let list = |dir: &Path| folder_files(part, dir).map_err(ExportError::Build);
    let there = list(&from_dir)?;
    let read = |path: &Path| {
        fs::read(path).map_err(|e| ExportError::Build(format!("read {}: {e}", path.display())))
    };
    for file in list(&own_dir)? {
        if !there.contains(&file) || read(&own_dir.join(&file))? != read(&from_dir.join(&file))? {
            let to = package_path(own);
            let other = if there.contains(&file) {
                format!("`{}/{file}`", package_path(from))
            } else {
                format!("`{from}`, which has no such file,")
            };
            return Err(ExportError::Setup(format!(
                "`{to}/{file}` of the project and {other} would both ship under `{to}`: \
                 `export.beside` ships `{from}` there, so move or remove `{to}/{file}`"
            )));
        }
    }
    Ok(())
}
