//! Gets the program out of its archive. The package has an archive and not the program, because Logos' packager rewrites
//! every program it sees.

use flate2::read::GzDecoder;
use std::{
    fs,
    io::{self, Error},
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

/// The program of this version in `dir`, unpacked if it isn't there yet. Those of other versions go.
pub fn program(archive: &Path, dir: &Path, version: &str) -> io::Result<PathBuf> {
    let program = dir.join(version).join("ratspeakd");
    if program.is_file() {
        return Ok(program);
    }
    let file = fs::File::open(archive).map_err(|e| Error::new(e.kind(), format!("{}: {e}", archive.display())))?;
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir.join(version))?;
    // Under another name until it is whole, in case this is cut short.
    let part = dir.join("part");
    let mut archive = tar::Archive::new(GzDecoder::new(file));
    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.path()?.as_ref() == Path::new("ratspeakd") {
            io::copy(&mut entry, &mut fs::File::create(&part)?)?;
            fs::set_permissions(&part, fs::Permissions::from_mode(0o755))?;
            fs::rename(&part, &program)?;
            return Ok(program);
        }
    }
    Err(Error::other("the archive has no program in it"))
}
