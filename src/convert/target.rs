use std::io::ErrorKind;
use std::path::Path;

use tempfile::{TempDir, TempPath};

use super::source::{SIDECARS, sidecar};
use crate::error::{Error, Result};

pub fn workspace(to: &Path) -> Result<TempDir> {
    for suffix in SIDECARS {
        let path = sidecar(to, suffix);
        if path.symlink_metadata().is_ok() {
            return Err(taken(&path));
        }
    }
    let folder = to
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !folder.is_dir() {
        return Err(Error::failed(format!(
            "The folder for {} doesn't exist.",
            to.display()
        )));
    }
    Ok(tempfile::Builder::new()
        .prefix(".beka-convert-")
        .tempdir_in(folder)?)
}

pub fn place(built: &Path, to: &Path) -> Result<()> {
    TempPath::try_from_path(built)?
        .persist_noclobber(to)
        .map_err(|failure| match failure.error.kind() {
            ErrorKind::AlreadyExists => taken(to),
            _ => Error::from(failure.error),
        })
}

fn taken(path: &Path) -> Error {
    Error::failed(format!(
        "{} already exists, and beka convert never overwrites. Choose a new path for --to.",
        path.display()
    ))
}
