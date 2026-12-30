//! What the copies need of the file system: files nobody else reads, room, and names that last.

use std::io;
use std::path::Path;

/// What a copy is called until it is known to be good. One name, so that whatever an interrupted
/// run left is found by the next.
pub const PARTIAL: &str = "agro-copy.partial";

/// Removes what a run that was interrupted left behind.
pub fn discard_partial(dir: &Path) -> io::Result<()> {
    // SQLite keeps a journal beside it while it writes.
    for name in [PARTIAL.to_string(), format!("{PARTIAL}-journal")] {
        match std::fs::remove_file(dir.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(unix)]
pub fn free_space(dir: &Path) -> io::Result<Option<u64>> {
    let disk = rustix::fs::statvfs(dir)?;
    Ok(Some(disk.f_bavail.saturating_mul(disk.f_frsize)))
}

#[cfg(not(unix))]
pub fn free_space(_dir: &Path) -> io::Result<Option<u64>> {
    Ok(None)
}

pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

pub fn create_private_file(path: &Path) -> io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Makes the new name last through a power cut.
#[cfg(unix)]
pub fn sync_dir(dir: &Path) -> io::Result<()> {
    std::fs::File::open(dir)?.sync_all()
}

#[cfg(not(unix))]
pub fn sync_dir(_dir: &Path) -> io::Result<()> {
    Ok(())
}
