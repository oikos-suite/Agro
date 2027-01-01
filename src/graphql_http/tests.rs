//! Several documents in one request, and what an administrator who owes a second factor may ask.

use super::*;
use async_graphql::Request;

fn asked(queries: &[&str]) -> BatchRequest {
    BatchRequest::Batch(queries.iter().map(|query| Request::new(*query)).collect())
}

/// One document out of bounds is enough to refuse them all: none hides behind the others.
#[test]
fn enrolment_only_goes_for_every_document() {
    let allowed = |queries: &[&str]| asked(queries).iter().all(is_enrolment_only);
    assert!(allowed(&[
        "{ me { username } }",
        "{ totpStatus { enabled } }"
    ]));
    assert!(!allowed(&[
        "{ me { username } }",
        "{ securityEvents { id } }"
    ]));
    assert!(!allowed(&["{ me { username } ...More }"]));
    assert!(!allowed(&["{ securityEvents { id } # totpStatus\n }"]));
}

/// Each screen reads its own answer, so each is told.
#[test]
fn every_document_is_told_why_it_was_refused() {
    let BatchResponse::Batch(answers) = refuse_until_enrolled(&asked(&["{ a }", "{ b }"])) else {
        panic!("an array is answered by an array");
    };
    assert_eq!(answers.len(), 2);
    for answer in answers {
        let code = answer.errors[0].extensions.as_ref().unwrap().get("code");
        assert_eq!(code, Some(&"TOTP_ENROLMENT_REQUIRED".into()));
    }
}
