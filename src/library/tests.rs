use super::*;

#[test]
pub(super) fn only_lowercase_hex_of_the_right_length_is_a_hash() {
    assert!(is_sha256_hex(&"a".repeat(64)));
    assert!(!is_sha256_hex(&"A".repeat(64)), "uppercase is rejected");
    assert!(!is_sha256_hex(&"a".repeat(63)));
    assert!(!is_sha256_hex(&"g".repeat(64)));
    assert!(!is_sha256_hex("../../etc/passwd"));
    assert!(!is_sha256_hex(""));
}

/// A filed track is for whoever the library is for: a music server in the library's group, or
/// everybody, but never more people than may open the library itself.
#[cfg(unix)]
#[tokio::test]
pub(super) async fn a_filed_track_is_as_open_as_the_library() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("agro-open-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let track = root.join("track.flac");
    std::fs::write(&track, b"sound").unwrap();

    for (folder, file) in [
        (0o755, 0o644),
        (0o2775, 0o644),
        (0o750, 0o640),
        (0o700, 0o600),
    ] {
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(folder)).unwrap();
        archive::open_like_library(&root, &track).await.unwrap();
        let mode = std::fs::metadata(&track).unwrap().permissions().mode() & 0o7777;
        assert_eq!(mode, file, "{mode:o} in a folder {folder:o}");
    }

    std::fs::remove_dir_all(&root).unwrap();
    assert!(archive::open_like_library(&root, &track).await.is_err());
}
