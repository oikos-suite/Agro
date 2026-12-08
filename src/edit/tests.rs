//! The editor's tests: the pieces on their own, then whole batches against a real folder.

mod flow;
mod pieces;

use std::path::{Path, PathBuf};

/// A fresh, empty library root under the system temp folder.
fn library(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "agro-edit-{name}-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// A tenth of a second of silent mono WAV: the smallest file lofty will read and tag.
fn wav() -> Vec<u8> {
    let samples = 800u32;
    let data_len = samples * 2;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&8000u32.to_le_bytes());
    bytes.extend_from_slice(&16000u32.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.resize(bytes.len() + data_len as usize, 0);
    bytes
}

/// Writes a tagged track at `relative` under `root`.
fn track(root: &Path, relative: &str, values: &super::TagValues) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, wav()).unwrap();
    super::tags::write(&path, values).unwrap();
}

fn values(artist: &str, album: &str, title: &str, track_no: u32) -> super::TagValues {
    super::TagValues {
        title: Some(title.to_string()),
        artist: Some(artist.to_string()),
        album: Some(album.to_string()),
        track_no: Some(track_no),
        ..Default::default()
    }
}

/// The smallest valid-looking JPEG header lofty accepts as a picture.
fn jpeg(fill: u8) -> Vec<u8> {
    let mut bytes = vec![
        0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00,
    ];
    bytes.resize(64, fill);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}
