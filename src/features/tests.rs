//! Which features are on, and what a refusal says.

use super::*;

#[test]
fn every_feature_is_on_until_switched_off() {
    let db = Db::new_in_memory().unwrap();
    assert!(Feature::ALL.iter().all(|f| f.is_on(&db)));
    db.set_plugin_enabled("jams", false).unwrap();
    assert!(!Feature::Jams.is_on(&db));
    assert!(Feature::AudioRelay.is_on(&db));
}

#[test]
fn a_refusal_names_the_feature_and_carries_the_code() {
    let db = Db::new_in_memory().unwrap();
    db.set_plugin_enabled("audio-relay", false).unwrap();
    let err = Feature::AudioRelay.require(&db).unwrap_err();
    let ext = err.extensions.expect("extensions");
    assert_eq!(
        ext.get("code"),
        Some(&async_graphql::Value::from(DISABLED_CODE))
    );
    assert!(Feature::AudioRelay.refuse_http(&db).is_some());
    assert!(Feature::Jams.refuse_http(&db).is_none());
}

#[test]
fn ids_are_unique_and_round_trip() {
    for f in Feature::ALL {
        assert_eq!(Feature::from_id(f.id()), Some(f));
    }
    let mut ids: Vec<_> = Feature::ALL.iter().map(|f| f.id()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), Feature::ALL.len());
}
