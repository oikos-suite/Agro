//! What this server and the kolbxyz account agreed to say to each other, word for word.
//!
//! `contract.json` is written by the account's own tests, from its real answers, and copied here.
//! It is played twice: against the client, which has to ask in these words and understand every
//! answer, and against the stand-in, so that no other test here passes on an answer the real one
//! never gives. When the account changes an answer, its tests write the file anew.

use super::fake::Stands;
use super::*;
use crate::kolbxyz::account::{Account, No};
use reqwest::Method;
use serde::Deserialize;

mod client;
mod stand_in;

#[derive(Deserialize)]
struct Contract {
    examples: Vec<Example>,
}

#[derive(Clone, Deserialize)]
struct Example {
    name: String,
    ask: Ask,
    answer: Answer,
}

#[derive(Clone, Deserialize)]
struct Ask {
    method: String,
    path: String,
    /// The key or the token that goes with it.
    shows: String,
    body: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Answer {
    status: u16,
    body: Value,
}

fn examples() -> Vec<Example> {
    let contract: Contract = serde_json::from_str(include_str!("contract.json")).unwrap();
    assert!(contract.examples.len() > 20);
    contract.examples
}
