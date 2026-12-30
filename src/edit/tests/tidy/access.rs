//! The list names every file of the library: only a live grant of one's own opens it.

use super::*;
use axum::http::StatusCode;
use axum::response::Response;

/// Each route asked in turn, as `user` with `headers`.
async fn every_route(editor: &Editor) -> Vec<Response> {
    let (state, user, headers) = editor;
    let (state, user, headers) = (State(state.clone()), user.clone(), headers.clone());
    let query = Query(crate::edit::tidy::FindingsQuery {
        kind: FindingKind::MissingYear,
        offset: 0,
    });
    let everything = Json(Accepted {
        ids: Vec::new(),
        kinds: FindingKind::ALL.to_vec(),
        except: Vec::new(),
    });
    vec![
        crate::edit::tidy_status(state.clone(), user.clone(), headers.clone())
            .await
            .into_response(),
        crate::edit::start_tidy(state.clone(), user.clone(), headers.clone())
            .await
            .into_response(),
        crate::edit::cancel_tidy(state.clone(), user.clone(), headers.clone())
            .await
            .into_response(),
        crate::edit::tidy_findings(state.clone(), user.clone(), headers.clone(), query)
            .await
            .into_response(),
        crate::edit::tidy_fixes(state, user, headers, everything)
            .await
            .into_response(),
    ]
}

#[tokio::test]
async fn nobody_gets_anything_without_a_grant_or_with_somebody_elses() {
    let root = library("tidy-access");
    album(&root, "Secret Folder", 2, |_, tags| tags.year = None);
    let kim = editor(&root);
    check(&kim).await;
    let (state, _, headers) = &kim;

    let account = state
        .db
        .create_account("eve", "eve-pass", Role::Admin, AccountState::Active)
        .unwrap();
    let eve = Extension(AuthedUser {
        account,
        device_label: String::new(),
        token_hash: String::new(),
    });
    let revoked = {
        let grant = state.edit.grants.issue("kim", "admin");
        state.edit.grants.revoke(&grant);
        HeaderMap::from_iter([(GRANT_HEADER.parse().unwrap(), grant.parse().unwrap())])
    };
    for intruder in [
        (state.clone(), kim.1.clone(), HeaderMap::new()),
        (state.clone(), kim.1.clone(), revoked),
        (state.clone(), eve.clone(), HeaderMap::new()),
        (state.clone(), eve, headers.clone()),
    ] {
        for refused in every_route(&intruder).await {
            assert_eq!(refused.status(), StatusCode::FORBIDDEN);
            let said = body(refused).await;
            assert_eq!(said["code"], "EDIT_LOCKED");
            assert!(!said.to_string().contains("Secret"), "{said}");
        }
    }
    assert!(!state.edit.tidy.is_running(), "a refused check never runs");
}

#[tokio::test]
async fn without_a_library_folder_there_is_nothing_to_check() {
    let root = library("tidy-off");
    let (mut state, user, headers) = editor(&root);
    state.storage.library_root = None;
    for refused in every_route(&(state, user, headers)).await {
        assert_eq!(refused.status(), StatusCode::NOT_FOUND);
        assert_eq!(body(refused).await["code"], "EDITOR_OFF");
    }
}
