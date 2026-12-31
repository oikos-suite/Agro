//! Which module may know about which: the rules in `docs/dev/architecture/overview.md`, kept true.
#![cfg(test)]

use std::path::{Path, PathBuf};

/// The modules that hold rows and rules, and answer to the API rather than calling it.
const BELOW_THE_API: [&str; 4] = ["db", "jam", "blend", "playlists"];

fn sources(module: &str) -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = vec![root.join(format!("{module}.rs"))];
    let mut folders = vec![root.join(module)];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a module's folder is readable") {
            let path = entry.expect("a folder's entry is readable").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                found.push(path);
            }
        }
    }
    found
}

#[test]
fn rows_and_rules_never_call_the_api() {
    for module in BELOW_THE_API {
        for path in sources(module) {
            let source = std::fs::read_to_string(&path).expect("a source file is readable");
            assert!(
                !source.contains("crate::schema"),
                "{} reaches up into the API; what both need belongs in `db` or in a rules module",
                path.display()
            );
        }
    }
}

#[test]
fn a_layer_is_a_folder_and_not_a_prefix() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(root).expect("src is readable") {
        let name = entry.expect("an entry of src is readable").file_name();
        let name = name.to_string_lossy();
        assert!(
            !name.starts_with("db_") && !name.starts_with("schema_"),
            "src/{name} belongs in src/db/ or src/schema/, under its own name"
        );
    }
}
