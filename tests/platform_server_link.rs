//! Server-relative navigation stays within a small, non-URL path grammar.
use ito_rs::{
    pages::{ManagementPage, Navigation},
    wire::{self, Envelope},
};
use serde::Deserialize;

fn page_with(navigation: Navigation) -> ManagementPage {
    let mut page: ManagementPage =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/management_page.json")).unwrap();
    page.sections[0].rows[0].navigation = Some(navigation);
    page
}

fn server_page(relative_path: &str) -> ManagementPage {
    page_with(Navigation::ServerLink {
        relative_path: relative_path.into(),
    })
}

#[test]
fn canonical_navigation_and_pages_roundtrip() {
    for bytes in [
        include_bytes!("../fixtures/ito19/enum_Navigation_server_link.json").as_slice(),
        include_bytes!("../fixtures/ito19/enum_Navigation_server_link_nested.json").as_slice(),
    ] {
        let navigation: Navigation = serde_json::from_slice(bytes).unwrap();
        assert_eq!(
            serde_json::to_value(&navigation).unwrap(),
            serde_json::from_slice::<serde_json::Value>(bytes).unwrap()
        );
        assert!(page_with(navigation).validate().is_ok());
    }
    for bytes in [
        include_bytes!("../fixtures/ito19/management_page_server_link_home.json").as_slice(),
        include_bytes!("../fixtures/ito19/management_page_server_link_nested.json").as_slice(),
    ] {
        let page: ManagementPage = wire::decode("get_page_v1", bytes, wire::MAX_BYTES).unwrap();
        let encoded = wire::encode("get_page_v1", &page, wire::MAX_BYTES).unwrap();
        assert_eq!(
            serde_json::from_slice::<ManagementPage>(&encoded).unwrap(),
            page
        );
    }
}

#[test]
fn accepted_paths_and_byte_boundary_preserve_the_exact_input() {
    for path in [
        "",
        "settings",
        "settings/accounts",
        "settings/accounts/",
        "a._~-09/AZaz",
        ".well-known/",
        "...",
        "a..b",
    ] {
        let page = server_page(path);
        assert!(page.validate().is_ok(), "valid path {path:?}");
        assert_eq!(
            page.sections[0].rows[0].navigation,
            Some(Navigation::ServerLink {
                relative_path: path.into()
            })
        );
    }
    assert!(server_page(&"a".repeat(2048)).validate().is_ok());
    assert!(
        server_page(&format!("{}/", "a".repeat(2047)))
            .validate()
            .is_ok()
    );
    assert_eq!(
        server_page(&"a".repeat(2049)).validate(),
        Err("server_link.invalid")
    );
    assert_eq!(
        server_page(&format!("{}/", "a".repeat(2048))).validate(),
        Err("server_link.invalid")
    );
}

#[test]
fn every_ascii_character_obeys_the_unreserved_segment_grammar() {
    for byte in 0_u8..=127 {
        let path = format!("a{}b", char::from(byte));
        let valid = byte.is_ascii_alphanumeric() || b"._~-/".contains(&byte);
        assert_eq!(
            server_page(&path).validate().is_ok(),
            valid,
            "byte {byte:02x}"
        );
    }
}

#[test]
fn rejects_every_forbidden_reference_and_segment_class_without_repair() {
    for path in [
        "/",
        "/settings",
        "//other.example/settings",
        "settings//accounts",
        "settings//",
        ".",
        "..",
        "./",
        "../",
        "a/./b",
        "a/../b",
        "a/.",
        "a/..",
        "%2e%2e/settings",
        "settings%2faccounts",
        "settings%2Faccounts",
        "settings%5caccounts",
        "a%00b",
        "a%20b",
        "a%b",
        "a\\b",
        "http:settings",
        "https://other.example/",
        "user@settings",
        "settings?account=1",
        "settings#account",
        "a b",
        "a\tb",
        "a\nb",
        "a\rb",
        "a\0b",
        "a\u{7f}b",
        "paramètres",
        "設定",
        "a\u{a0}b",
        "a\u{202e}b",
    ] {
        assert_eq!(
            server_page(path).validate(),
            Err("server_link.invalid"),
            "path {path:?}"
        );
    }
}

#[test]
fn reject_golden_pages_fail_as_whole_envelopes() {
    macro_rules! reject_fixture {
        ($name:literal) => {{
            let bytes = include_bytes!(concat!(
                "../fixtures/ito19/reject_server_link_",
                $name,
                ".json"
            ));
            let page: ManagementPage = serde_json::from_slice(bytes).unwrap();
            assert_eq!(page.validate(), Err("server_link.invalid"), $name);
            assert_eq!(
                wire::decode::<ManagementPage>("get_page_v1", bytes, wire::MAX_BYTES)
                    .unwrap_err()
                    .category(),
                ito_rs::error::ErrorCategory::ContractViolation,
                $name
            );
            assert_eq!(
                wire::encode("get_page_v1", &page, wire::MAX_BYTES)
                    .unwrap_err()
                    .message(),
                "server_link.invalid",
                $name
            );
        }};
    }
    reject_fixture!("leading_slash");
    reject_fixture!("network_path");
    reject_fixture!("empty_segment");
    reject_fixture!("double_trailing_slash");
    reject_fixture!("dot_segment");
    reject_fixture!("parent_segment");
    reject_fixture!("encoded_traversal");
    reject_fixture!("encoded_separator");
    reject_fixture!("backslash");
    reject_fixture!("colon");
    reject_fixture!("userinfo");
    reject_fixture!("query");
    reject_fixture!("fragment");
    reject_fixture!("space");
    reject_fixture!("control");
    reject_fixture!("non_ascii");
    reject_fixture!("length");
}

#[test]
fn legacy_navigation_and_https_only_external_links_are_unchanged() {
    for bytes in [
        include_bytes!("../fixtures/ito19/enum_Navigation_entry.json").as_slice(),
        include_bytes!("../fixtures/ito19/enum_Navigation_external_link.json").as_slice(),
    ] {
        let navigation: Navigation = serde_json::from_slice(bytes).unwrap();
        assert!(page_with(navigation.clone()).validate().is_ok());
        assert_eq!(
            serde_json::from_slice::<Navigation>(&serde_json::to_vec(&navigation).unwrap())
                .unwrap(),
            navigation
        );
    }
    for url in [
        "http://127.0.0.1:4567/base/",
        "http://localhost/base/",
        "http://example.test/base/",
    ] {
        assert_eq!(
            page_with(Navigation::ExternalLink { url: url.into() }).validate(),
            Err("url.invalid")
        );
    }
    assert_eq!(
        serde_json::from_slice::<Navigation>(include_bytes!(
            "../fixtures/ito19/unknown_Navigation.json"
        ))
        .unwrap(),
        Navigation::Unknown
    );
    let future_fields: Navigation =
        serde_json::from_str(r#"{"type":"server_link","relative_path":"settings/","future":true}"#)
            .unwrap();
    assert_eq!(
        future_fields,
        Navigation::ServerLink {
            relative_path: "settings/".into()
        }
    );
}

#[test]
fn a_pre_amendment_receiver_treats_server_links_as_unknown() {
    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum OldNavigation {
        ExternalLink {
            url: String,
        },
        #[serde(other)]
        Unknown,
    }
    for bytes in [
        include_bytes!("../fixtures/ito19/enum_Navigation_server_link.json").as_slice(),
        include_bytes!("../fixtures/ito19/enum_Navigation_server_link_nested.json").as_slice(),
    ] {
        assert_eq!(
            serde_json::from_slice::<OldNavigation>(bytes).unwrap(),
            OldNavigation::Unknown
        );
    }
    assert_eq!(
        serde_json::from_slice::<OldNavigation>(include_bytes!(
            "../fixtures/ito19/enum_Navigation_external_link.json"
        ))
        .unwrap(),
        OldNavigation::ExternalLink {
            url: "https://example.test/".into()
        }
    );
}
