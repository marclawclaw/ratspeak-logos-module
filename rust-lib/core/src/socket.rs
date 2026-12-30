//! Where a node listens. It says so nowhere, so this follows Ratspeak's rule: in the profile, or elsewhere if that path is too
//! long for a socket. `tests/live.rs` holds it against the real program.

use std::{
    ffi::OsString,
    os::unix::{ffi::OsStrExt as _, fs::MetadataExt as _},
    path::{Path, PathBuf},
};

const LONGEST: usize = 100;

/// `profile` is an absolute path that exists. `runtime_dir` is the node's XDG_RUNTIME_DIR. It has no TMPDIR.
pub fn of(profile: &Path, runtime_dir: Option<OsString>) -> PathBuf {
    let inside = profile.join(".ratspeak-host.sock");
    if inside.as_os_str().len() <= LONGEST {
        return inside;
    }
    let hash = profile
        .as_os_str()
        .as_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3));
    let name = format!("ratspeak-host-{hash:016x}.sock");
    let runtime = runtime_dir.map(PathBuf::from).filter(|dir| dir.is_absolute()).map(|dir| dir.join(&name));
    runtime.filter(|path| path.as_os_str().len() <= LONGEST).unwrap_or_else(|| {
        // The profile is ours, so its owner is who we are.
        let me = profile.metadata().map(|m| m.uid()).unwrap_or_default();
        PathBuf::from(format!("/tmp/ratspeak-{me}")).join(&name)
    })
}
