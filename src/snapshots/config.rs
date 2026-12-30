//! Where the copies go and how many are kept.

use std::path::{Path, PathBuf};

const DEFAULT_KEEP: usize = 7;

#[derive(Clone, Debug)]
pub struct Config {
    pub dir: PathBuf,
    /// How many daily copies to keep, and for how many days. `0` keeps none and makes none.
    pub keep: usize,
    /// Update the schema without a copy first.
    pub skip_before_update: bool,
}

impl Config {
    pub fn from_env(database: &Path, library_root: Option<&Path>) -> Result<Self, String> {
        Self::read(|name| std::env::var(name).ok(), database, library_root)
    }

    pub(super) fn read(
        variable: impl Fn(&str) -> Option<String>,
        database: &Path,
        library_root: Option<&Path>,
    ) -> Result<Self, String> {
        let said = |name: &str| {
            variable(name)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let dir = match said("AGRO_SNAPSHOT_DIR").map(PathBuf::from) {
            Some(dir) => {
                if library_root.is_some_and(|library| is_inside(&dir, library)) {
                    return Err(format!(
                        "AGRO_SNAPSHOT_DIR ({}) is inside the music library, which other programs \
                         read. Choose a folder outside it.",
                        dir.display()
                    ));
                }
                dir
            }
            None => database.with_file_name("snapshots"),
        };
        Ok(Config {
            dir,
            keep: said("AGRO_SNAPSHOT_KEEP")
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_KEEP),
            skip_before_update: said("AGRO_SKIP_UPDATE_COPY").is_some_and(|value| value == "1"),
        })
    }
}

fn is_inside(dir: &Path, library: &Path) -> bool {
    match (resolved(dir), resolved(library)) {
        (Ok(dir), Ok(library)) => dir.starts_with(library),
        _ => false,
    }
}

/// The path with its links followed as far as it exists. The rest has yet to be created.
fn resolved(path: &Path) -> std::io::Result<PathBuf> {
    let path = std::path::absolute(path)?;
    for ancestor in path.ancestors() {
        if let (Ok(real), Ok(rest)) = (ancestor.canonicalize(), path.strip_prefix(ancestor)) {
            return Ok(real.join(rest));
        }
    }
    Ok(path)
}
