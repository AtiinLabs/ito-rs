//! Golden wire conformance for the platform JSON protocol.
use ito_rs::{
    actions::*,
    pages::*,
    site::*,
    sync::*,
    wire::{self, Envelope},
};
use serde::{Serialize, de::DeserializeOwned};
fn roundtrip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(bytes: &[u8]) {
    let a: T = serde_json::from_slice(bytes).expect("golden decodes");
    let b: T =
        serde_json::from_slice(&serde_json::to_vec(&a).expect("encode")).expect("encoded decodes");
    assert_eq!(a, b);
}
#[test]
fn every_golden_roundtrips() {
    roundtrip::<SiteDeclaration>(include_bytes!("../fixtures/ito19/site_declaration.json"));
    roundtrip::<SyncInfo>(include_bytes!("../fixtures/ito19/sync_info.json"));
    roundtrip::<SyncPushRequest>(include_bytes!("../fixtures/ito19/sync_push_request.json"));
    roundtrip::<SyncPushResponse>(include_bytes!("../fixtures/ito19/sync_push_response.json"));
    roundtrip::<SyncPullRequest>(include_bytes!("../fixtures/ito19/sync_pull_request.json"));
    roundtrip::<SyncPullResponse>(include_bytes!("../fixtures/ito19/sync_pull_response.json"));
    roundtrip::<SyncCategoriesResponse>(include_bytes!("../fixtures/ito19/sync_categories.json"));
    roundtrip::<ActionsQuery>(include_bytes!(
        "../fixtures/ito19/actions_query_source.json"
    ));
    roundtrip::<ActionsQuery>(include_bytes!("../fixtures/ito19/actions_query_entry.json"));
    roundtrip::<ActionsQuery>(include_bytes!(
        "../fixtures/ito19/actions_query_chapter.json"
    ));
    roundtrip::<ActionsQuery>(include_bytes!(
        "../fixtures/ito19/actions_query_chapters.json"
    ));
    roundtrip::<ActionsQuery>(include_bytes!("../fixtures/ito19/actions_query_page.json"));
    roundtrip::<ActionsQuery>(include_bytes!("../fixtures/ito19/actions_query_row.json"));
    roundtrip::<ActionsResponse>(include_bytes!("../fixtures/ito19/actions_response.json"));
    roundtrip::<ActionRequest>(include_bytes!("../fixtures/ito19/action_request.json"));
    roundtrip::<ActionResult>(include_bytes!("../fixtures/ito19/action_result_done.json"));
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_no_change.json"
    ));
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_started.json"
    ));
    roundtrip::<ActionResult>(include_bytes!(
        "../fixtures/ito19/action_result_partial.json"
    ));
    roundtrip::<ManagementIndex>(include_bytes!("../fixtures/ito19/management_index.json"));
    roundtrip::<PageRequest>(include_bytes!("../fixtures/ito19/page_request.json"));
    roundtrip::<ManagementPage>(include_bytes!("../fixtures/ito19/management_page.json"));
    roundtrip::<SiteDeclaration>(include_bytes!("../fixtures/ito19/unknown_field.json"));
    roundtrip::<ActionResult>(include_bytes!("../fixtures/ito19/unknown_variant.json"));
    roundtrip::<HttpPolicy>(include_bytes!(
        "../fixtures/ito19/enum_HttpPolicy_never.json"
    ));
    roundtrip::<HttpPolicy>(include_bytes!(
        "../fixtures/ito19/enum_HttpPolicy_private_network_only.json"
    ));
    roundtrip::<OriginUse>(include_bytes!("../fixtures/ito19/enum_OriginUse_sync.json"));
    roundtrip::<OriginUse>(include_bytes!(
        "../fixtures/ito19/enum_OriginUse_pages.json"
    ));
    roundtrip::<OriginUse>(include_bytes!(
        "../fixtures/ito19/enum_OriginUse_actions.json"
    ));
    roundtrip::<OriginUse>(include_bytes!(
        "../fixtures/ito19/enum_OriginUse_images.json"
    ));
    roundtrip::<OriginUse>(include_bytes!(
        "../fixtures/ito19/enum_OriginUse_link_handling.json"
    ));
    roundtrip::<OriginUse>(include_bytes!(
        "../fixtures/ito19/enum_OriginUse_sign_in.json"
    ));
    roundtrip::<MediaKindWire>(include_bytes!(
        "../fixtures/ito19/enum_MediaKindWire_manga.json"
    ));
    roundtrip::<MediaKindWire>(include_bytes!(
        "../fixtures/ito19/enum_MediaKindWire_anime.json"
    ));
    roundtrip::<MediaKindWire>(include_bytes!(
        "../fixtures/ito19/enum_MediaKindWire_novel.json"
    ));
    roundtrip::<SyncTopic>(include_bytes!(
        "../fixtures/ito19/enum_SyncTopic_library.json"
    ));
    roundtrip::<SyncTopic>(include_bytes!(
        "../fixtures/ito19/enum_SyncTopic_categories.json"
    ));
    roundtrip::<SyncTopic>(include_bytes!(
        "../fixtures/ito19/enum_SyncTopic_read_state.json"
    ));
    roundtrip::<SyncTopic>(include_bytes!(
        "../fixtures/ito19/enum_SyncTopic_page_progress.json"
    ));
    roundtrip::<SyncTopic>(include_bytes!(
        "../fixtures/ito19/enum_SyncTopic_bookmarks.json"
    ));
    roundtrip::<PullScope>(include_bytes!(
        "../fixtures/ito19/enum_PullScope_entry.json"
    ));
    roundtrip::<PullScope>(include_bytes!(
        "../fixtures/ito19/enum_PullScope_library.json"
    ));
    roundtrip::<CategoryModel>(include_bytes!(
        "../fixtures/ito19/enum_CategoryModel_none.json"
    ));
    roundtrip::<CategoryModel>(include_bytes!(
        "../fixtures/ito19/enum_CategoryModel_remote.json"
    ));
    roundtrip::<ReadOrigin>(include_bytes!(
        "../fixtures/ito19/enum_ReadOrigin_manual.json"
    ));
    roundtrip::<ReadOrigin>(include_bytes!(
        "../fixtures/ito19/enum_ReadOrigin_mark_previous.json"
    ));
    roundtrip::<EventOutcome>(include_bytes!(
        "../fixtures/ito19/enum_EventOutcome_ok.json"
    ));
    roundtrip::<EventOutcome>(include_bytes!(
        "../fixtures/ito19/enum_EventOutcome_already_applied.json"
    ));
    roundtrip::<EventOutcome>(include_bytes!(
        "../fixtures/ito19/enum_EventOutcome_unsupported.json"
    ));
    roundtrip::<EventOutcome>(include_bytes!(
        "../fixtures/ito19/enum_EventOutcome_error.json"
    ));
    roundtrip::<ErrorCategoryWire>(include_bytes!(
        "../fixtures/ito19/enum_ErrorCategoryWire_needs_setup.json"
    ));
    roundtrip::<ErrorCategoryWire>(include_bytes!(
        "../fixtures/ito19/enum_ErrorCategoryWire_unauthorized.json"
    ));
    roundtrip::<ErrorCategoryWire>(include_bytes!(
        "../fixtures/ito19/enum_ErrorCategoryWire_network.json"
    ));
    roundtrip::<ErrorCategoryWire>(include_bytes!(
        "../fixtures/ito19/enum_ErrorCategoryWire_server.json"
    ));
    roundtrip::<ErrorCategoryWire>(include_bytes!(
        "../fixtures/ito19/enum_ErrorCategoryWire_not_found.json"
    ));
    roundtrip::<ErrorCategoryWire>(include_bytes!(
        "../fixtures/ito19/enum_ErrorCategoryWire_other.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_download.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_trash.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_refresh.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_folder.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_tray.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_bookmark.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_stop.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_play.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_pause.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_arrow_up.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_arrow_down.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_link.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_gear.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_plus.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_minus.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_checkmark.json"
    ));
    roundtrip::<SystemIcon>(include_bytes!(
        "../fixtures/ito19/enum_SystemIcon_info.json"
    ));
    roundtrip::<RemoteStatus>(include_bytes!(
        "../fixtures/ito19/enum_RemoteStatus_unknown.json"
    ));
    roundtrip::<RemoteStatus>(include_bytes!(
        "../fixtures/ito19/enum_RemoteStatus_ongoing.json"
    ));
    roundtrip::<RemoteStatus>(include_bytes!(
        "../fixtures/ito19/enum_RemoteStatus_completed.json"
    ));
    roundtrip::<RemoteStatus>(include_bytes!(
        "../fixtures/ito19/enum_RemoteStatus_hiatus.json"
    ));
    roundtrip::<RemoteStatus>(include_bytes!(
        "../fixtures/ito19/enum_RemoteStatus_cancelled.json"
    ));
    roundtrip::<Tone>(include_bytes!("../fixtures/ito19/enum_Tone_neutral.json"));
    roundtrip::<Tone>(include_bytes!("../fixtures/ito19/enum_Tone_info.json"));
    roundtrip::<Tone>(include_bytes!("../fixtures/ito19/enum_Tone_success.json"));
    roundtrip::<Tone>(include_bytes!("../fixtures/ito19/enum_Tone_warning.json"));
    roundtrip::<Tone>(include_bytes!("../fixtures/ito19/enum_Tone_error.json"));
    roundtrip::<Tone>(include_bytes!("../fixtures/ito19/enum_Tone_accent.json"));
    roundtrip::<Layout>(include_bytes!("../fixtures/ito19/enum_Layout_list.json"));
    roundtrip::<Layout>(include_bytes!("../fixtures/ito19/enum_Layout_grid.json"));
    roundtrip::<RowStatus>(include_bytes!(
        "../fixtures/ito19/enum_RowStatus_normal.json"
    ));
    roundtrip::<RowStatus>(include_bytes!(
        "../fixtures/ito19/enum_RowStatus_success.json"
    ));
    roundtrip::<RowStatus>(include_bytes!(
        "../fixtures/ito19/enum_RowStatus_warning.json"
    ));
    roundtrip::<RowStatus>(include_bytes!(
        "../fixtures/ito19/enum_RowStatus_error.json"
    ));
    roundtrip::<RowStatus>(include_bytes!(
        "../fixtures/ito19/enum_RowStatus_disabled.json"
    ));
    roundtrip::<ImageRef>(include_bytes!(
        "../fixtures/ito19/enum_ImageRef_system_icon.json"
    ));
    roundtrip::<Accessory>(include_bytes!("../fixtures/ito19/enum_Accessory_none.json"));
    roundtrip::<Accessory>(include_bytes!(
        "../fixtures/ito19/enum_Accessory_checkmark.json"
    ));
    roundtrip::<Accessory>(include_bytes!(
        "../fixtures/ito19/enum_Accessory_toggle.json"
    ));
    roundtrip::<Navigation>(include_bytes!(
        "../fixtures/ito19/enum_Navigation_entry.json"
    ));
    roundtrip::<Navigation>(include_bytes!(
        "../fixtures/ito19/enum_Navigation_external_link.json"
    ));
    roundtrip::<RefreshPolicy>(include_bytes!(
        "../fixtures/ito19/enum_RefreshPolicy_manual.json"
    ));
    roundtrip::<RefreshPolicy>(include_bytes!(
        "../fixtures/ito19/enum_RefreshPolicy_on_appear.json"
    ));
}
#[test]
fn envelopes_validate() {
    wire::decode::<SiteDeclaration>(
        "fixture",
        include_bytes!("../fixtures/ito19/site_declaration.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SyncInfo>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_info.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SyncPushRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_push_request.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SyncPushResponse>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_push_response.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SyncPullRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_pull_request.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SyncPullResponse>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_pull_response.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SyncCategoriesResponse>(
        "fixture",
        include_bytes!("../fixtures/ito19/sync_categories.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsQuery>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_query_source.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsQuery>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_query_entry.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsQuery>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_query_chapter.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsQuery>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_query_chapters.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsQuery>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_query_page.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsQuery>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_query_row.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionsResponse>(
        "fixture",
        include_bytes!("../fixtures/ito19/actions_response.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_request.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_done.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_no_change.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_started.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/action_result_partial.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ManagementIndex>(
        "fixture",
        include_bytes!("../fixtures/ito19/management_index.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<PageRequest>(
        "fixture",
        include_bytes!("../fixtures/ito19/page_request.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ManagementPage>(
        "fixture",
        include_bytes!("../fixtures/ito19/management_page.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<SiteDeclaration>(
        "fixture",
        include_bytes!("../fixtures/ito19/unknown_field.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
    wire::decode::<ActionResult>(
        "fixture",
        include_bytes!("../fixtures/ito19/unknown_variant.json"),
        wire::MAX_PULL_BYTES,
    )
    .expect("valid envelope");
}

#[test]
fn tolerance_never_turns_future_values_into_success() {
    let result: ActionResult =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/unknown_variant.json")).unwrap();
    assert_eq!(result.outcome, ActionOutcome::Unknown);
    assert_eq!(result.effects, [ActionEffect::Unknown]);
    let value: wire::Tolerant<SiteDeclaration> =
        serde_json::from_str("{\"unreadable\":true}").unwrap();
    assert_eq!(value, wire::Tolerant::Unknown);
    let mut descriptor = serde_json::to_value(
        serde_json::from_slice::<ActionsResponse>(include_bytes!(
            "../fixtures/ito19/actions_response.json"
        ))
        .unwrap()
        .actions
        .remove(0),
    )
    .unwrap();
    descriptor.as_object_mut().unwrap().remove("risk");
    assert_eq!(
        serde_json::from_value::<ActionDescriptor>(descriptor)
            .unwrap()
            .risk,
        ActionRisk::StateChanging
    );
}
#[test]
fn rejects_versions_bytes_and_structural_limits() {
    let mut req: SyncPushRequest =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/sync_push_request.json")).unwrap();
    req.v = 2;
    assert_eq!(req.validate(), Err("version.unsupported"));
    req.v = 1;
    req.events = (0..65)
        .map(|id| SyncEventEnvelope {
            id,
            event: SyncEvent::LibraryAdded { at_ms: 0 },
        })
        .collect();
    assert!(req.validate().is_err());
    let mut page: ManagementPage =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/management_page.json")).unwrap();
    page.sections[0].rows[0].progress.as_mut().unwrap().value = Some(f32::NAN);
    assert_eq!(page.validate(), Err("progress.invalid"));
    page.sections[0].rows[0].progress = None;
    page.footer = Some("x".repeat(wire::MAX_BYTES));
    assert!(wire::encode("test", &page, wire::MAX_BYTES).is_err());
    assert!(
        wire::decode::<PageRequest>("test", &vec![b' '; wire::MAX_BYTES + 1], wire::MAX_BYTES)
            .is_err()
    );
    let mut response: SyncPushResponse =
        serde_json::from_slice(include_bytes!("../fixtures/ito19/sync_push_response.json"))
            .unwrap();
    response.results.push(response.results[0].clone());
    assert_eq!(response.validate(), Err("duplicate.id"));
}
