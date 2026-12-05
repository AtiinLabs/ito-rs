//! Structural boundaries reject whole envelopes instead of truncating opaque data.
use ito_rs::{
    actions::*,
    pages::*,
    sync::*,
    wire::{self, Envelope},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
fn load<T: DeserializeOwned>(bytes: &[u8]) -> T {
    serde_json::from_slice(bytes).unwrap()
}
fn invalid<T: DeserializeOwned + Envelope>(value: Value) {
    assert!(
        serde_json::from_value::<T>(value)
            .unwrap()
            .validate()
            .is_err()
    );
}
#[test]
fn sync_collection_boundaries() {
    let mut request: SyncPushRequest =
        load(include_bytes!("../fixtures/ito19/sync_push_request.json"));
    request.events = (0..64)
        .map(|id| SyncEventEnvelope {
            id,
            event: SyncEvent::LibraryAdded { at_ms: 0 },
        })
        .collect();
    assert!(request.validate().is_ok());
    request.events.push(SyncEventEnvelope {
        id: 65,
        event: SyncEvent::Unknown,
    });
    assert!(request.validate().is_err());
    let mut pull: SyncPullResponse =
        load(include_bytes!("../fixtures/ito19/sync_pull_response.json"));
    let entry = pull.entries[0].clone();
    pull.entries = vec![entry; 200];
    assert!(pull.validate().is_ok());
    pull.entries.push(pull.entries[0].clone());
    assert!(pull.validate().is_err());
    pull.entries.truncate(1);
    let chapter = pull.entries[0].chapters[0].clone();
    pull.entries[0].chapters = vec![chapter.clone(); 20_000];
    assert!(pull.validate().is_ok());
    pull.entries[0].chapters.push(chapter);
    assert!(pull.validate().is_err());
    let categories = SyncCategoriesResponse {
        v: 1,
        categories: (0..257)
            .map(|id| RemoteCategory {
                id: id.to_string(),
                name: "Category".into(),
            })
            .collect(),
    };
    assert!(categories.validate().is_err());
    request.events.clear();
    request.entry.key = "é".repeat(128);
    assert!(request.validate().is_ok());
    request.entry.key.push('x');
    assert!(request.validate().is_err());
}
#[test]
fn action_collection_and_numeric_boundaries() {
    let mut response: Value = load(include_bytes!("../fixtures/ito19/actions_response.json"));
    let action = response["actions"][0].clone();
    response["actions"] = Value::Array(
        (0..13)
            .map(|n| {
                let mut a = action.clone();
                a["id"] = json!(n.to_string());
                a
            })
            .collect(),
    );
    invalid::<ActionsResponse>(response);
    let mut response: Value = load(include_bytes!("../fixtures/ito19/actions_response.json"));
    response["actions"][0]["inputs"] = Value::Array(
        (0..9)
            .map(|n| json!({"type":"text","id":n.to_string(),"title":"Text","placeholder":null}))
            .collect(),
    );
    invalid::<ActionsResponse>(response);
    let mut response: Value = load(include_bytes!("../fixtures/ito19/actions_response.json"));
    response["actions"][0]["inputs"][2]["options"] = json!(
        (0..257)
            .map(|n| json!({"value":n.to_string(),"label":"Choice"}))
            .collect::<Vec<_>>()
    );
    invalid::<ActionsResponse>(response);
    let mut response: Value = load(include_bytes!("../fixtures/ito19/actions_response.json"));
    response["actions"][0]["inputs"][3]["step"] = json!(0);
    invalid::<ActionsResponse>(response);
}
#[test]
fn page_limits_and_bounded_serialization() {
    let mut page: ManagementPage = load(include_bytes!("../fixtures/ito19/management_page.json"));
    let original = page.clone();
    let row = page.sections[0].rows[0].clone();
    page.sections[0].rows = (0..200)
        .map(|n| {
            let mut r = row.clone();
            r.id = n.to_string();
            r
        })
        .collect();
    assert!(page.validate().is_ok());
    let mut extra = row;
    extra.id = "extra".into();
    page.sections[0].rows.push(extra);
    assert!(page.validate().is_err());
    page = original.clone();
    page.sections = (0..17)
        .map(|n| {
            let mut s = original.sections[0].clone();
            s.id = n.to_string();
            s.rows.clear();
            s
        })
        .collect();
    assert!(page.validate().is_err());
    page = original.clone();
    page.sections[0].rows[0].badges = vec![page.sections[0].rows[0].badges[0].clone(); 5];
    assert!(page.validate().is_err());
    let mut request: PageRequest = load(include_bytes!("../fixtures/ito19/page_request.json"));
    request.limit = 101;
    assert!(request.validate().is_err());
    request.limit = 100;
    request.params = (0..17).map(|n| (n.to_string(), "value".into())).collect();
    assert!(request.validate().is_err());
    let bytes = wire::encode("test", &original, wire::MAX_BYTES).unwrap();
    assert_eq!(wire::encode("test", &original, bytes.len()).unwrap(), bytes);
    assert_eq!(
        wire::encode("test", &original, bytes.len() - 1)
            .unwrap_err()
            .message(),
        "response.too_large"
    );
}
