//! Each kind of problem, what is suggested for it, and what is left to a person.

use super::*;
use crate::edit::{Example, TagPatch};
use FindingKind::*;

async fn found_in(root: &Path, kind: FindingKind) -> Vec<Finding> {
    let editor = editor(root);
    check(&editor).await;
    listed(&editor, kind).await
}

#[tokio::test]
async fn an_album_split_by_a_guest_goes_back_together() {
    let root = library("tidy-split");
    album(&root, "Tidewater", 4, |n, tags| {
        tags.album_artist = None;
        if n == 3 {
            tags.artist = Some("Lumen Drift feat. Ana Sol".into());
        }
    });
    let editor = editor(&root);
    // The missing album artists are part of the split, not a problem beside it.
    assert_eq!(counts(&check(&editor).await), vec![(SplitAlbum, 1)]);
    let split = &listed(&editor, SplitAlbum).await[0];
    let named: Vec<(&str, usize)> = split
        .spellings
        .iter()
        .map(|s| (s.album_artist.as_str(), s.songs))
        .collect();
    assert_eq!(
        named,
        vec![("Lumen Drift", 3), ("Lumen Drift feat. Ana Sol", 1)]
    );
    let fix = split.fix.as_ref().unwrap();
    assert_eq!(fix.album_artist.as_deref(), Some("Lumen Drift"));
    assert_eq!(fix.artist, None, "the guest stays on the song");
}

#[tokio::test]
async fn one_album_in_two_folders_takes_the_commoner_spelling() {
    let root = library("tidy-folders");
    album(&root, "Beyoncé/Lemonade", 3, |_, tags| {
        tags.album_artist = Some("Beyoncé".into());
        tags.album = Some("Lemonade".into());
    });
    album(&root, "Beyonce/LEMONADE", 1, |_, tags| {
        tags.album_artist = Some("Beyonce".into());
        tags.album = Some("LEMONADE".into());
        tags.title = Some("Extra".into());
    });
    let found = found_in(&root, SplitAlbum).await;
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].files, found[0].songs), (1, 4));
    let fix = found[0].fix.as_ref().unwrap();
    assert_eq!(fix.album_artist.as_deref(), Some("Beyoncé"));
    assert_eq!(fix.album.as_deref(), Some("Lemonade"));
}

#[tokio::test]
async fn albums_that_only_look_alike_are_left_alone() {
    let root = library("tidy-alike");
    let named = |by: &'static str, name: &'static str, year: u32| {
        move |n: u32, tags: &mut TagValues| {
            *tags = complete(by, name, &format!("{name} {by} {year} {n}"), n);
            tags.year = Some(year);
        }
    };
    // Two artists' best of, two albums with no letter in their names, an edition of its own, and
    // two records that share a name years apart.
    album(&root, "1", 2, named("Queen", "Greatest Hits", 1981));
    album(&root, "2", 2, named("ABBA", "Greatest Hits", 1976));
    album(&root, "3", 2, named("Ed", "+", 2011));
    album(&root, "4", 2, named("Ed", "÷", 2017));
    album(
        &root,
        "5",
        2,
        named("Lumen Drift", "Tidewater (Deluxe)", 2020),
    );
    album(&root, "6", 2, named("Lumen Drift", "Tidewater", 2019));
    album(&root, "7", 2, named("Weezer", "Weezer", 1994));
    album(&root, "8", 2, named("Weezer", "WEEZER", 2001));
    assert_eq!(found_in(&root, SplitAlbum).await, vec![]);
}

#[tokio::test]
async fn a_split_the_files_do_not_settle_is_shown_without_a_fix() {
    let root = library("tidy-unsettled");
    album(&root, "tie", 2, |n, tags| {
        tags.album_artist = Some(["Beyonce", "Beyoncé"][n as usize - 1].into());
    });
    album(&root, "various", 3, |n, tags| {
        *tags = complete("x", "Compilation", &format!("Track by {n}"), n);
        tags.album_artist = None;
        tags.artist = Some(format!("Artist {n}"));
    });
    let found = found_in(&root, SplitAlbum).await;
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|f| f.fix.is_none()));
}

#[tokio::test]
async fn different_album_artists_join_only_in_a_folder_that_is_one_record() {
    let root = library("tidy-record");
    let guest = |n: u32, tags: &mut TagValues| {
        if n == 4 {
            tags.album_artist = Some("Ana Sol".into());
        }
    };
    album(&root, "record", 4, guest);
    let settled = found_in(&root, SplitAlbum).await;
    let fix = settled[0].fix.as_ref().unwrap();
    assert_eq!(fix.album_artist.as_deref(), Some("Lumen Drift"));

    // The same four files where a number repeats could be two records dropped in one folder.
    let root = library("tidy-dump");
    album(&root, "dump", 4, |n, tags| {
        guest(n, tags);
        tags.track_no = Some(n.min(3));
    });
    let unsettled = found_in(&root, SplitAlbum).await;
    assert!(unsettled[0].fix.is_none());
}

#[tokio::test]
async fn copies_are_shown_side_by_side_and_never_fixed() {
    let root = library("tidy-copies");
    album(&root, "Tidewater", 2, |n, tags| {
        tags.title = Some(["Harbour Lights", "Low Tide"][n as usize - 1].into());
    });
    let loose = |title: &str| TagValues {
        album: None,
        ..complete("Lumen Drift", "", title, 1)
    };
    track(
        &root,
        "Harbour Lights.wav",
        &loose("Harbour lights (Remastered)"),
    );
    // Another performance, and the same song on a compilation: not copies.
    track(&root, "Low Tide.wav", &loose("Low Tide (Live)"));
    let best_of = complete("Lumen Drift", "Best Of", "Low Tide", 1);
    track(&root, "Best Of/01.wav", &best_of);

    let found = found_in(&root, Duplicate).await;
    assert_eq!(found.len(), 1);
    let copies: Vec<&str> = found[0].copies.iter().map(|c| c.path.as_str()).collect();
    assert_eq!(
        copies,
        vec!["Harbour Lights.wav", "Tidewater/01 - Song.wav"]
    );
    let copy = &found[0].copies[0];
    assert_eq!((copy.bitrate, copy.duration_ms), (Some(128), 100));
    assert!(copy.size > 1600);
    assert!(found[0].fix.is_none());
}

#[tokio::test]
async fn two_songs_of_one_name_on_an_album_are_not_copies() {
    let root = library("tidy-interludes");
    album(&root, "a", 2, |_, tags| {
        tags.title = Some("Interlude".into())
    });
    assert_eq!(found_in(&root, Duplicate).await, vec![]);
}

#[tokio::test]
async fn covers_missing_and_small() {
    let root = library("tidy-covers");
    let cover = |folder: &str, name: &str, bytes: &[u8]| {
        std::fs::write(root.join(folder).join(name), bytes).unwrap();
    };
    for folder in ["bare", "small", "good", "inside", "set/CD1", "unknown"] {
        let named = |_, tags: &mut TagValues| tags.album = Some(folder.into());
        album(&root, folder, 2, named);
        std::fs::remove_file(root.join(folder).join("cover.png")).unwrap();
    }
    cover("small", "folder.png", &png(300, 1200));
    cover("good", "cover.png", &png(500, 500));
    cover("set", "cover.png", &png(1000, 1000));
    cover("unknown", "cover.webp", b"RIFF....WEBP");
    let inside = root.join("inside/02 - Song.wav");
    crate::edit::pictures::set_front_cover(&inside, Some(&png(499, 499))).unwrap();

    let editor = editor(&root);
    check(&editor).await;
    let folders = |found: Vec<Finding>| -> Vec<(String, Option<u32>)> {
        found.into_iter().map(|f| (f.folder, f.cover_px)).collect()
    };
    let missing = folders(listed(&editor, MissingCover).await);
    assert_eq!(missing, vec![("bare".to_string(), None)]);
    let small = folders(listed(&editor, SmallCover).await);
    assert_eq!(
        small,
        vec![
            ("inside".to_string(), Some(499)),
            ("small".to_string(), Some(300))
        ]
    );
}

#[tokio::test]
async fn a_gap_is_filled_with_what_the_rest_of_the_album_agrees_on() {
    let root = library("tidy-gaps");
    album(&root, "agrees", 4, |n, tags| {
        tags.album = Some("Agrees".into());
        if n > 2 {
            (tags.year, tags.album_artist) = (None, None);
        }
    });
    album(&root, "disagrees", 3, |n, tags| {
        tags.album = Some("Disagrees".into());
        tags.year = [Some(2018), Some(2019), None][n as usize - 1];
    });
    album(&root, "mostly missing", 3, |n, tags| {
        tags.album = Some("Mostly".into());
        tags.genre = (n == 1).then(|| "Folk".to_string());
    });
    let editor = editor(&root);
    check(&editor).await;
    let years = listed(&editor, MissingYear).await;
    let told: Vec<(&str, usize, Option<u32>)> = years
        .iter()
        .map(|f| {
            (
                f.folder.as_str(),
                f.files,
                f.fix.as_ref().and_then(|p| p.year),
            )
        })
        .collect();
    assert_eq!(
        told,
        vec![("agrees", 2, Some(2019)), ("disagrees", 1, None)]
    );
    let artists = listed(&editor, MissingAlbumArtist).await;
    let by = artists[0].fix.as_ref().unwrap().album_artist.as_deref();
    assert_eq!((artists.len(), by), (1, Some("Lumen Drift")));
    let genres = listed(&editor, MissingGenre).await;
    assert_eq!((genres[0].files, &genres[0].fix), (2, &None));
}

/// What is suggested for an album without track numbers whose files have these names.
async fn numbers_for(names: &[&str], titled: impl Fn(&str) -> String) -> Option<Vec<Example>> {
    let root = library("tidy-numbers");
    for name in names {
        let mut tags = complete("Lumen Drift", "Tidewater", &titled(name), 1);
        tags.track_no = None;
        track(&root, &format!("a/{name}.wav"), &tags);
    }
    let found = found_in(&root, MissingTrackNumber).await.remove(0);
    assert_eq!(found.fix.is_some(), found.examples[0].track_no.is_some());
    found.fix.map(|_: TagPatch| found.examples)
}

#[tokio::test]
async fn track_numbers_come_from_names_that_clearly_carry_them() {
    let numbers = |found: Option<Vec<Example>>| -> Option<Vec<u32>> {
        found.map(|all| all.iter().filter_map(|e| e.track_no).collect())
    };
    let plain = |name: &str| {
        name.trim_start_matches(|c: char| !c.is_alphabetic())
            .to_string()
    };
    let clear = numbers_for(&["01 - Low Tide", "02. Salt", "3_Glass"], plain).await;
    assert_eq!(numbers(clear), Some(vec![1, 2, 3]));
    let discs = numbers_for(&["1-01 Low Tide", "2-01 Salt"], plain).await;
    assert_eq!(numbers(discs), Some(vec![1, 1]));
    for unclear in [
        &["01 Low Tide", "Salt"][..],
        &["01 Low Tide", "01 Salt"],
        &["1979", "1980 Again"],
        &["99 Luftballons"],
    ] {
        assert_eq!(numbers_for(unclear, plain).await, None, "{unclear:?}");
    }
    // The number is the song's own name.
    let whole = numbers_for(&["7 Rings", "99 Problems"], str::to_string).await;
    assert_eq!(whole, None);
}
