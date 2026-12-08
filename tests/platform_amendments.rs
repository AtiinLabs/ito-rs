//! Amended action, site and category contracts: canonical fixtures, rejection codes and redaction.
use ito_rs::{
    actions::*,
    site::*,
    sync::*,
    wire::{self, Envelope},
};
use serde::{Serialize, de::DeserializeOwned};
const MARKER: &str = "zz-secret-zz";
fn roundtrip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(bytes: &[u8]) -> T {
    let value: T = serde_json::from_slice(bytes).expect("fixture decodes");
    let again: T =
        serde_json::from_slice(&serde_json::to_vec(&value).expect("encode")).expect("decode");
    assert_eq!(value, again);
    assert!(
        !format!("{value:?}").contains(MARKER),
        "Debug leaks sensitive material: {value:?}"
    );
    value
}
fn reject<T: DeserializeOwned + Envelope>(bytes: &[u8], code: &str) {
    let value: T = serde_json::from_slice(bytes).expect("reject fixture still decodes");
    assert_eq!(value.validate(), Err(code));
}
#[test]
fn amended_fixtures_roundtrip_validate_and_redact() {
    roundtrip::<SiteDeclaration>(include_bytes!(
        "../fixtures/ito19/site_declaration_account.json"
    ));
    wire::decode::<SiteDeclaration>(
        "fixture",
        include_bytes!("../fixtures/ito19/site_declaration_account.json"),
        wire::MAX_BYTES,
    )
    .expect("site_declaration_account");
    roundtrip::<SyncPushRequest>(include_bytes!(
        "../fixtures/ito19/sync_push_request_scoped.json"
    ));
    wire::decode::<SyncPushRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_push_request_scoped.json"),
        wire::MAX_BYTES,
    )
    .expect("sync_push_request_scoped");
    roundtrip::<ActionsResponse>(include_bytes!(
        "../fixtures/ito19/actions_response_inputs.json"
    ));
    wire::decode::<ActionsResponse>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_response_inputs.json"),
        wire::MAX_BYTES,
    )
    .expect("actions_response_inputs");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_inputs.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_inputs.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_inputs");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_file_picked.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_file_picked.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_file_picked");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_downloaded.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_downloaded.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_downloaded");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_uploaded.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_uploaded.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_uploaded");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_shared.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_shared.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_shared");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_oauth_callback.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_oauth_callback.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_oauth_callback");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_confirmed.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_confirmed.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_confirmed");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_failed.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_failed.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_failed");
    roundtrip::<ActionRequest>(include_bytes!(
        "../fixtures/ito19/action_request_continuation_failed_unknown.json"
    ));
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request_continuation_failed_unknown.json"),
        wire::MAX_BYTES,
    )
    .expect("action_request_continuation_failed_unknown");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_pick_file.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_pick_file.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_pick_file");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_download.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_download.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_download");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_multipart_upload.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_multipart_upload.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_multipart_upload");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_share_file.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_share_file.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_share_file");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_oauth.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_oauth.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_oauth");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_oauth_custom_scheme.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_oauth_custom_scheme.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_oauth_custom_scheme");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_needs_host_step_confirm.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_needs_host_step_confirm.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_needs_host_step_confirm");
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_open_page.json"
    ));
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_open_page.json"),
        wire::MAX_BYTES,
    )
    .expect("action_result_open_page");
    roundtrip::<CredentialKind>(include_bytes!(
        "../fixtures/ito19/enum_CredentialKind_username.json"
    ));
    roundtrip::<CredentialKind>(include_bytes!(
        "../fixtures/ito19/enum_CredentialKind_password.json"
    ));
    roundtrip::<CredentialKind>(include_bytes!(
        "../fixtures/ito19/enum_CredentialKind_token.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_cancelled.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_expired.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_scope_changed.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_policy_denied.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_size_limit.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_timeout.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_transport.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_invalid_response.json"
    ));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/enum_HostFailureCode_unknown.json"
    ));
    roundtrip::<RemoteDisposition>(include_bytes!(
        "../fixtures/ito19/enum_RemoteDisposition_not_sent.json"
    ));
    roundtrip::<RemoteDisposition>(include_bytes!(
        "../fixtures/ito19/enum_RemoteDisposition_unknown.json"
    ));
    roundtrip::<CallbackTarget>(include_bytes!(
        "../fixtures/ito19/enum_CallbackTarget_https.json"
    ));
    roundtrip::<CallbackTarget>(include_bytes!(
        "../fixtures/ito19/enum_CallbackTarget_custom_scheme.json"
    ));
    roundtrip::<CredentialKind>(include_bytes!(
        "../fixtures/ito19/unknown_CredentialKind.json"
    ));
    roundtrip::<CallbackTarget>(include_bytes!(
        "../fixtures/ito19/unknown_CallbackTarget.json"
    ));
    roundtrip::<HostStep>(include_bytes!("../fixtures/ito19/unknown_HostStep.json"));
    roundtrip::<HostFailureCode>(include_bytes!(
        "../fixtures/ito19/unknown_HostFailureCode.json"
    ));
    roundtrip::<RemoteDisposition>(include_bytes!(
        "../fixtures/ito19/unknown_RemoteDisposition.json"
    ));
    roundtrip::<HostStepResult>(include_bytes!(
        "../fixtures/ito19/unknown_HostStepResult.json"
    ));
}
#[test]
fn amended_reject_fixtures_fail_with_fixed_codes() {
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_unknown_host_step.json"),
        "step.unknown",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_unknown_step_result.json"),
        "step_result.unknown",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_continuation_with_inputs.json"),
        "continuation.invalid",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_continuation_without_invocation.json"),
        "continuation.invalid",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_continuation_step_zero.json"),
        "step.invalid",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_continuation_step_nine.json"),
        "step.invalid",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_unknown_input_value.json"),
        "input.unknown",
    );
    reject::<ActionsResponse>(
        include_bytes!("../fixtures/ito19/reject_unknown_credential_kind.json"),
        "input.unknown",
    );
    reject::<ActionsResponse>(
        include_bytes!("../fixtures/ito19/reject_unknown_action_input.json"),
        "input.unknown",
    );
    reject::<ActionsResponse>(
        include_bytes!("../fixtures/ito19/reject_multi_select_default_not_option.json"),
        "option.unknown",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_multi_select_duplicate_value.json"),
        "duplicate.option",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_forbidden_header.json"),
        "header.invalid",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_header_injection.json"),
        "header.invalid",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_url_userinfo.json"),
        "url.invalid",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_url_fragment.json"),
        "url.invalid",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_oauth_http_authorization.json"),
        "url.invalid",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_unknown_callback.json"),
        "callback.unknown",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_path_filename.json"),
        "filename.invalid",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_needs_host_step_with_effects.json"),
        "effects.unexpected",
    );
    reject::<ActionResult>(
        include_bytes!("../fixtures/ito19/reject_confirm_unknown_risk.json"),
        "risk.unknown",
    );
    reject::<ActionRequest>(
        include_bytes!("../fixtures/ito19/reject_receipt_too_large.json"),
        "receipt.too_large",
    );
    reject::<SyncPushRequest>(
        include_bytes!("../fixtures/ito19/reject_category_outside_managed.json"),
        "category.unmanaged",
    );
    reject::<SiteDeclaration>(
        include_bytes!("../fixtures/ito19/reject_account_settings_duplicate.json"),
        "duplicate.id",
    );
    reject::<SiteDeclaration>(
        include_bytes!("../fixtures/ito19/reject_account_settings_too_many.json"),
        "limit.count",
    );
}
#[test]
fn new_enums_tolerate_future_variants() {
    assert_eq!(
        serde_json::from_slice::<CredentialKind>(include_bytes!(
            "../fixtures/ito19/unknown_CredentialKind.json"
        ))
        .unwrap(),
        CredentialKind::Unknown
    );
    assert_eq!(
        serde_json::from_slice::<CallbackTarget>(include_bytes!(
            "../fixtures/ito19/unknown_CallbackTarget.json"
        ))
        .unwrap(),
        CallbackTarget::Unknown
    );
    assert_eq!(
        serde_json::from_slice::<HostStep>(include_bytes!(
            "../fixtures/ito19/unknown_HostStep.json"
        ))
        .unwrap(),
        HostStep::Unknown
    );
    assert_eq!(
        serde_json::from_slice::<HostFailureCode>(include_bytes!(
            "../fixtures/ito19/unknown_HostFailureCode.json"
        ))
        .unwrap(),
        HostFailureCode::Unknown
    );
    assert_eq!(
        serde_json::from_slice::<RemoteDisposition>(include_bytes!(
            "../fixtures/ito19/unknown_RemoteDisposition.json"
        ))
        .unwrap(),
        RemoteDisposition::Unknown
    );
    assert_eq!(
        serde_json::from_slice::<HostStepResult>(include_bytes!(
            "../fixtures/ito19/unknown_HostStepResult.json"
        ))
        .unwrap(),
        HostStepResult::Unknown
    );
}
#[test]
fn missing_new_fields_take_their_defaults() {
    let request: ActionRequest =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/action_request.json")).unwrap();
    assert_eq!((request.invocation_id, request.continuation), (None, None));
    let site: SiteDeclaration =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/site_declaration.json")).unwrap();
    let origin = site.user_origin.unwrap();
    assert!(origin.account_setting_ids.is_empty());
    assert_eq!(origin.account_label_setting_id, None);
    let push: SyncPushRequest =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/sync_push_request.json")).unwrap();
    assert!(push.events.iter().any(|e| matches!(
        &e.event,
        SyncEvent::CategoriesChanged {
            managed_remote_ids: None,
            ..
        }
    )));
}
#[test]
fn required_new_fields_are_not_defaulted() {
    for input in [
        r#"{"type":"secret","id":"p","title":"P","kind":{"type":"password"}}"#,
        r#"{"type":"multi_select","id":"m","title":"M","options":[]}"#,
    ] {
        assert!(
            serde_json::from_str::<ActionInput>(input).is_err(),
            "{input}"
        );
    }
}
#[test]
fn secrets_encode_as_plain_strings_and_never_debug() {
    let secret = SecretValue::new(format!("pw-{MARKER}"));
    assert_eq!(
        serde_json::to_string(&secret).unwrap(),
        format!("\"pw-{MARKER}\"")
    );
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    assert_eq!(secret.expose_secret(), format!("pw-{MARKER}"));
    let text = InputValue::Text {
        value: MARKER.into(),
    };
    assert!(!format!("{text:?}").contains(MARKER));
}
#[test]
fn needs_host_step_constructor_is_a_valid_suspension() {
    let result = ActionResult::needs_host_step(
        HostStep::ShareFile {
            file_handle: "h".into(),
        },
        SecretValue::new("tok".into()),
    );
    assert!(result.effects.is_empty() && result.message.is_none());
    assert!(matches!(
        result.outcome,
        ActionOutcome::NeedsHostStep { .. }
    ));
    wire::encode("run_action_v1", &result, wire::MAX_BYTES).unwrap();
}
#[test]
fn action_choice_lists_allow_256_options() {
    let options = |n: usize| {
        (0..n)
            .map(|i| ChoiceOption {
                value: i.to_string(),
                label: "L".into(),
            })
            .collect::<Vec<_>>()
    };
    let response = |n| ActionsResponse {
        v: 1,
        actions: vec![ActionDescriptor {
            id: "a".into(),
            title: "A".into(),
            subtitle: None,
            icon: None,
            risk: ActionRisk::Safe,
            confirm: None,
            inputs: vec![ActionInput::MultiSelect {
                id: "m".into(),
                title: "M".into(),
                options: options(n),
                default: vec![],
            }],
            enabled: true,
            disabled_reason: None,
        }],
    };
    assert!(response(256).validate().is_ok());
    assert_eq!(response(257).validate(), Err("limit.count"));
}
#[test]
fn feature_names_are_in_bit_order() {
    use ito_rs::features::Features;
    for (bit, (_, feature)) in Features::NAMED.iter().enumerate() {
        assert_eq!(feature.bits(), 1 << bit);
    }
    assert_eq!(
        Features::NAMED.map(|(name, _)| name),
        [
            "sync_push",
            "sync_pull",
            "actions",
            "pages",
            "user_origin",
            "action_inputs",
            "action_host_steps",
            "sync_categories_scoped"
        ]
    );
}
