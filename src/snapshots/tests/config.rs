//! Where the copies go, and what is refused.

use std::path::Path;

use super::*;

fn read(home: &Home, set: &[(&str, &str)], library: Option<&Path>) -> Result<Config, String> {
    let value = |name: &str| {
        let found = set.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| value.to_string())
    };
    Config::read(value, &home.database(), library)
}

#[test]
fn the_copies_lie_beside_the_database() {
    let home = Home::new();
    let config = read(&home, &[], None).unwrap();
    assert_eq!(config.dir, home.0.join("snapshots"));
    assert_eq!(config.keep, 7);
    assert!(!config.skip_before_update);

    let relative = Config::read(|_| None, Path::new("agro_data.db"), None).unwrap();
    assert_eq!(relative.dir, Path::new("snapshots"));
}

#[test]
fn everything_can_be_set() {
    let home = Home::new();
    let set = [
        ("AGRO_SNAPSHOT_DIR", "/elsewhere"),
        ("AGRO_SNAPSHOT_KEEP", "3"),
        ("AGRO_SKIP_UPDATE_COPY", "1"),
    ];
    let config = read(&home, &set, None).unwrap();
    assert_eq!(config.dir, Path::new("/elsewhere"));
    assert_eq!(config.keep, 3);
    assert!(config.skip_before_update);
}

#[test]
fn never_inside_the_music_library() {
    let home = Home::new();
    let library = home.0.join("music");
    std::fs::create_dir(&library).unwrap();
    let choose = |dir: &Path| {
        let set = [("AGRO_SNAPSHOT_DIR", dir.to_str().unwrap())];
        read(&home, &set, Some(&library))
    };

    assert!(choose(&library).is_err());
    let said = choose(&library.join("not/yet/there")).unwrap_err();
    assert!(said.contains("music library"), "{said}");
    assert!(choose(&home.0.join("music-copies")).is_ok());

    #[cfg(unix)]
    {
        let link = home.0.join("link");
        std::os::unix::fs::symlink(&library, &link).unwrap();
        assert!(choose(&link.join("copies")).is_err());
    }
}
