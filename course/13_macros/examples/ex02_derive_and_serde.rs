//! Worked example 02: derive macros, and serde as the main use case.
//!
//! Run it:   cargo run -p step13_macros --example ex02_derive_and_serde
//!
//! `#[derive(Trait)]` runs a *procedural macro*: a function, compiled in a
//! separate crate, that receives your type's tokens and returns new code
//! (usually an `impl Trait for YourType`). That's how serde generates
//! (de)serializers with zero runtime reflection, like circe's
//! `deriveCodec` / Magnolia, but resolved entirely at compile time.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Role {
    Admin,
    ReadOnly,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")] // first_name <-> "firstName"
struct User {
    id: u64,
    first_name: String,
    #[serde(default)] // missing in input -> Default::default()
    roles: Vec<Role>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(rename = "meta")]
    metadata: BTreeMap<String, String>,
    #[serde(skip)] // never read or written
    session_cache: Option<String>,
}

// Enum representations: externally tagged (default), internally tagged,
// adjacently tagged, or untagged. Pick the one matching your wire format.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Event {
    Login { user: u64 },
    Logout { user: u64, reason: String },
}

fn main() -> Result<(), serde_json::Error> {
    let json = r#"{
        "id": 7,
        "firstName": "Ada",
        "roles": ["admin", "read_only"],
        "meta": {"team": "core"}
    }"#;
    let user: User = serde_json::from_str(json)?;
    println!("{user:#?}");

    let back = serde_json::to_string_pretty(&user)?;
    println!("{back}");

    let minimal: User = serde_json::from_str(r#"{"id": 1, "firstName": "Bo", "meta": {}}"#)?;
    println!("roles defaulted to {:?}", minimal.roles);
    assert!(minimal.session_cache.is_none());

    let events = vec![Event::Login { user: 1 }, Event::Logout { user: 1, reason: "timeout".into() }];
    println!("{}", serde_json::to_string(&events)?);

    // Errors are precise (line/column), like circe's DecodingFailure:
    let err = serde_json::from_str::<User>(r#"{"id": "seven"}"#).unwrap_err();
    println!("error: {err}");

    // serde_json::Value for dynamic JSON, and the json! macro to build it.
    let v = serde_json::json!({ "ok": true, "items": [1, 2, 3], "user": user.first_name });
    println!("{v} -> items[1] = {}", v["items"][1]);
    let _ = Role::Admin == Role::ReadOnly;
    Ok(())
}
