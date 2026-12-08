//! The editor's pieces on their own.

use super::super::files::{self, Claims};
use super::super::grants::{GrantStore, IDLE, LIFETIME};
use super::super::subsonic::{read_answer, token_for, VerifyError};
use super::super::target::EditTarget;
use super::super::{pictures, tags, TagPatch, TagValues};
use super::*;
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn a_patch_keeps_what_it_leaves_out_and_clears_what_it_empties() {
    let current = values("Artist", "Album", "Song", 3);
    let patch = TagPatch {
        title: Some("  New Song ".to_string()),
        album: Some(String::new()),
        track_no: Some(0),
        year: Some(1999),
        ..Default::default()
    };
    let after = patch.apply_to(&current);
    assert_eq!(after.title.as_deref(), Some("New Song"));
    assert_eq!(after.artist.as_deref(), Some("Artist"));
    assert_eq!(after.album, None);
    assert_eq!(after.track_no, None);
    assert_eq!(after.year, Some(1999));
}

#[test]
fn tags_written_are_the_tags_read_back() {
    let root = library("roundtrip");
    let written = TagValues {
        album_artist: Some("Various".to_string()),
        disc_no: Some(2),
        year: Some(2001),
        genre: Some("Jazz".to_string()),
        ..values("Artist", "Album", "Song", 7)
    };
    track(&root, "a.wav", &written);
    assert_eq!(tags::read(&root.join("a.wav")).unwrap().values, written);
    tags::write(&root.join("a.wav"), &TagValues::default()).unwrap();
    assert_eq!(
        tags::read(&root.join("a.wav")).unwrap().values,
        TagValues::default()
    );
}

#[test]
fn an_embedded_cover_is_replaced_and_removed() {
    let root = library("picture");
    track(&root, "a.wav", &values("A", "B", "C", 1));
    let path = root.join("a.wav");
    assert_eq!(pictures::front_cover(&path).unwrap(), None);
    pictures::set_front_cover(&path, Some(&jpeg(1))).unwrap();
    assert_eq!(pictures::front_cover(&path).unwrap(), Some(jpeg(1)));
    pictures::set_front_cover(&path, None).unwrap();
    assert_eq!(pictures::front_cover(&path).unwrap(), None);
    // The tags around it are untouched.
    assert_eq!(tags::read(&path).unwrap().values, values("A", "B", "C", 1));
}

#[test]
fn backups_are_named_by_content_and_only_by_content() {
    let root = library("stash");
    let name = pictures::stash(&root, &jpeg(9)).unwrap();
    assert!(name.ends_with(".jpg"));
    assert_eq!(pictures::stash(&root, &jpeg(9)).unwrap(), name);
    assert_eq!(pictures::load(&root, &name).unwrap(), jpeg(9));
    assert!(pictures::load(&root, "../../etc/passwd").is_err());
}

#[test]
fn the_subsonic_token_is_md5_of_password_and_salt() {
    // The worked example from the Subsonic API documentation.
    assert_eq!(
        token_for("sesame", "c19b2d"),
        "26719a1196d2a940705a59634eb18eab"
    );
}

#[test]
fn only_an_admin_answer_unlocks() {
    let answer = |body| read_answer(&body);
    let user = |admin: bool| json!({"subsonic-response": {"status": "ok", "user": {"username": "k", "adminRole": admin}}});
    assert_eq!(answer(user(true)), Ok(()));
    assert_eq!(answer(user(false)), Err(VerifyError::NotAdmin));
    let failed =
        |code: i64| json!({"subsonic-response": {"status": "failed", "error": {"code": code}}});
    assert_eq!(answer(failed(40)), Err(VerifyError::BadCredentials));
    assert_eq!(answer(failed(50)), Err(VerifyError::NotAdmin));
    assert!(matches!(
        answer(failed(0)),
        Err(VerifyError::Unreachable(_))
    ));
    assert!(matches!(
        answer(json!({"html": true})),
        Err(VerifyError::Unreachable(_))
    ));
    let silent = json!({"subsonic-response": {"status": "ok", "user": {"username": "k"}}});
    assert!(matches!(answer(silent), Err(VerifyError::Unreachable(_))));
}

#[test]
fn a_grant_works_only_for_its_account_and_only_while_fresh() {
    let store = GrantStore::default();
    let grant = store.issue("kim", "admin");
    assert_eq!(store.check(&grant, "kim").as_deref(), Some("admin"));
    assert_eq!(store.check(&grant, "someone-else"), None);
    assert_eq!(store.check("", "kim"), None);
    let now = Instant::now();
    assert_eq!(
        store.check_at(&grant, "kim", now + IDLE + Duration::from_secs(1)),
        None
    );

    // Used every quarter hour, a grant still lapses once its lifetime is up.
    let busy = store.issue("kim", "admin");
    let start = Instant::now();
    let mut at = start;
    loop {
        at += IDLE / 2;
        if at >= start + LIFETIME {
            assert_eq!(store.check_at(&busy, "kim", at), None);
            break;
        }
        assert!(store.check_at(&busy, "kim", at).is_some());
    }

    let revoked = store.issue("kim", "admin");
    store.revoke(&revoked);
    assert_eq!(store.check(&revoked, "kim"), None);
}

#[test]
fn the_server_address_is_checked_and_completed() {
    let target = EditTarget::parse("https://music.example/navidrome", None).unwrap();
    assert_eq!(target.name, "music.example");
    assert_eq!(
        target.endpoint("getUser").unwrap().as_str(),
        "https://music.example/navidrome/rest/getUser.view"
    );
    assert_eq!(
        EditTarget::parse("http://nd:4533", Some(" Home "))
            .unwrap()
            .name,
        "Home"
    );
    assert!(EditTarget::parse("ftp://nd", None).is_err());
    assert!(EditTarget::parse("not a url", None).is_err());
}

#[test]
fn request_paths_stay_inside_the_library_and_out_of_hidden_folders() {
    let root = library("paths");
    assert!(files::resolve(&root, "../outside.flac").is_err());
    assert!(files::resolve(&root, "/etc/passwd").is_ok_and(|(rel, _)| rel == "etc/passwd"));
    assert!(files::resolve(&root, ".agro-edits/x.jpg").is_err());
    assert!(files::resolve(&root, "a//b").is_err());
    assert_eq!(files::resolve(&root, "").unwrap().0, "");
}

#[test]
fn a_claimed_name_is_not_handed_out_twice() {
    let root = library("claims");
    track(&root, "A/x.wav", &values("A", "B", "C", 1));
    let mut claims = Claims::default();
    assert_eq!(claims.claim(&root, "A/x.wav").unwrap(), "A/x (2).wav");
    assert_eq!(claims.claim(&root, "A/x.wav").unwrap(), "A/x (3).wav");
    assert_eq!(claims.claim(&root, "A/y.wav").unwrap(), "A/y.wav");
}
