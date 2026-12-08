//! Static manifest-origin metadata: valid declarations round-trip, malformed ones fail whole.
use ito_rs::{
    site::{HttpPolicy, ManifestOrigin, OriginUse, SiteDeclaration},
    wire::Envelope,
};
use serde_json::Value;

fn declaration(bytes: &[u8]) -> SiteDeclaration {
    serde_json::from_slice(bytes).expect("fixture decodes")
}

#[test]
fn valid_declarations_validate_and_reencode_to_the_same_json() {
    for bytes in [
        include_bytes!("../fixtures/ito19/site_declaration_manifest.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_manifest_actions.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_manifest_pages.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_manifest_private_http.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_manifest_sync_pull.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_manifest_sync_push.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_dynamic.json").as_slice(),
        include_bytes!("../fixtures/ito19/site_declaration_no_origins.json").as_slice(),
    ] {
        let decoded = declaration(bytes);
        assert_eq!(decoded.validate(), Ok(()), "{decoded:?}");
        let original: Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(serde_json::to_value(&decoded).unwrap(), original);
    }
}

#[test]
fn omitted_account_fields_default_to_none() {
    let decoded = declaration(include_bytes!(
        "../fixtures/ito19/site_declaration_manifest_defaults.json"
    ));
    assert_eq!(decoded.validate(), Ok(()));
    let origin = decoded.manifest_origin.expect("manifest origin");
    assert!(origin.account_setting_ids.is_empty());
    assert_eq!(origin.account_label_setting_id, None);
    assert_eq!(origin.uses, [OriginUse::Sync, OriginUse::Pages]);
}

#[test]
fn a_pre_amendment_declaration_has_no_manifest_origin() {
    let decoded = declaration(include_bytes!("../fixtures/ito19/site_declaration.json"));
    assert_eq!(decoded.validate(), Ok(()));
    assert!(decoded.user_origin.is_some());
    assert_eq!(decoded.manifest_origin, None);
}

#[test]
fn manifest_metadata_carries_no_url_and_tolerates_unknown_fields() {
    let origin: ManifestOrigin =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/manifest_origin.json")).unwrap();
    let tolerant: ManifestOrigin = serde_json::from_slice(include_bytes!(
        "../fixtures/ito19/manifest_origin_unknown_field.json"
    ))
    .unwrap();
    assert_eq!(origin, tolerant);
    assert_eq!(origin.http, HttpPolicy::Never);
    let encoded = serde_json::to_value(&origin).unwrap();
    let keys: Vec<&str> = encoded
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert!(
        !keys
            .iter()
            .any(|key| key.contains("url") || *key == "setting_id"),
        "{keys:?}"
    );
}

#[test]
fn malformed_and_ambiguous_declarations_fail_validation() {
    for (name, bytes) in [
        (
            "duplicate",
            include_bytes!("../fixtures/ito19/reject_manifest_account_settings_duplicate.json")
                .as_slice(),
        ),
        (
            "empty",
            include_bytes!("../fixtures/ito19/reject_manifest_account_settings_empty.json")
                .as_slice(),
        ),
        (
            "id_too_long",
            include_bytes!("../fixtures/ito19/reject_manifest_account_settings_id_too_long.json")
                .as_slice(),
        ),
        (
            "label_empty",
            include_bytes!("../fixtures/ito19/reject_manifest_account_settings_label_empty.json")
                .as_slice(),
        ),
        (
            "label_too_long",
            include_bytes!(
                "../fixtures/ito19/reject_manifest_account_settings_label_too_long.json"
            )
            .as_slice(),
        ),
        (
            "too_many",
            include_bytes!("../fixtures/ito19/reject_manifest_account_settings_too_many.json")
                .as_slice(),
        ),
        (
            "ambiguous",
            include_bytes!("../fixtures/ito19/reject_site_origins_ambiguous.json").as_slice(),
        ),
    ] {
        let decoded = declaration(bytes);
        assert!(decoded.validate().is_err(), "{name} must be rejected");
    }
    let ambiguous = declaration(include_bytes!(
        "../fixtures/ito19/reject_site_origins_ambiguous.json"
    ));
    assert_eq!(ambiguous.validate(), Err("origin.ambiguous"));
}
