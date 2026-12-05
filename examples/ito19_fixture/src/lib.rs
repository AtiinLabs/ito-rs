//! Deterministic platform fixture; performs no network requests.
use ito_rs::{
    Error, Result,
    actions::*,
    features::Features,
    models::{FilterItem, Listing, MediaEntry, MediaKind, MediaPageResult},
    pages::*,
    provider::SourceProvider,
    site::*,
    sync::*,
};
fn fixture<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|_| Error::Contract {
        export: "fixture".into(),
        code: "fixture.invalid",
    })
}
struct Fixture;
impl SourceProvider for Fixture {
    const KINDS: &'static [MediaKind] = &[MediaKind::Manga];
    const FEATURES: Features = Features::SYNC_PUSH
        .union(Features::SYNC_PULL)
        .union(Features::ACTIONS)
        .union(Features::PAGES)
        .union(Features::USER_ORIGIN)
        .union(Features::ACTION_INPUTS)
        .union(Features::ACTION_HOST_STEPS)
        .union(Features::SYNC_CATEGORIES_SCOPED);
    fn get_listing(_: Listing, _: i32) -> Result<MediaPageResult> {
        Err(Error::Unsupported)
    }
    fn search(
        _: &str,
        _: i32,
        _: Option<MediaKind>,
        _: Vec<FilterItem>,
    ) -> Result<MediaPageResult> {
        Err(Error::Unsupported)
    }
    fn get_media_update(entry: MediaEntry, _: bool, _: bool) -> Result<MediaEntry> {
        Ok(entry)
    }
    fn get_site_declaration() -> Result<SiteDeclaration> {
        fixture(include_bytes!(
            "../../../fixtures/ito19/site_declaration.json"
        ))
    }
    fn get_sync_info() -> Result<SyncInfo> {
        fixture(include_bytes!("../../../fixtures/ito19/sync_info.json"))
    }
    fn sync_categories() -> Result<Vec<RemoteCategory>> {
        Ok(fixture::<SyncCategoriesResponse>(include_bytes!(
            "../../../fixtures/ito19/sync_categories.json"
        ))?
        .categories)
    }
    fn sync_push(request: SyncPushRequest) -> Result<SyncPushResponse> {
        Ok(SyncPushResponse {
            v: 1,
            results: request
                .events
                .into_iter()
                .map(|event| SyncEventResult {
                    id: event.id,
                    outcome: EventOutcome::Ok,
                    category: None,
                    code: None,
                })
                .collect(),
        })
    }
    fn sync_pull(_: SyncPullRequest) -> Result<SyncPullResponse> {
        fixture(include_bytes!(
            "../../../fixtures/ito19/sync_pull_response.json"
        ))
    }
    fn get_actions(_: ActionsQuery) -> Result<Vec<ActionDescriptor>> {
        Ok(fixture::<ActionsResponse>(include_bytes!(
            "../../../fixtures/ito19/actions_response.json"
        ))?
        .actions)
    }
    fn run_action(request: ActionRequest) -> Result<ActionResult> {
        let _ = ito_rs::clock::now_ms();
        if let Some(continuation) = request.continuation {
            return match continuation.result {
                HostStepResult::Failed { .. } => Err(Error::Server("Host step failed".into())),
                _ => fixture(include_bytes!(
                    "../../../fixtures/ito19/action_result_open_page.json"
                )),
            };
        }
        match request.action_id.as_str() {
            "host_step_pick_file" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_pick_file.json"
            )),
            "host_step_download" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_download.json"
            )),
            "host_step_multipart_upload" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_multipart_upload.json"
            )),
            "host_step_share_file" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_share_file.json"
            )),
            "host_step_oauth" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_oauth.json"
            )),
            "host_step_oauth_custom_scheme" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_oauth_custom_scheme.json"
            )),
            "host_step_confirm" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_needs_host_step_confirm.json"
            )),
            "no_change" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_no_change.json"
            )),
            "partial" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_partial.json"
            )),
            "started" => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_started.json"
            )),
            _ => fixture(include_bytes!(
                "../../../fixtures/ito19/action_result_done.json"
            )),
        }
    }
    fn get_management() -> Result<ManagementIndex> {
        fixture(include_bytes!(
            "../../../fixtures/ito19/management_index.json"
        ))
    }
    fn get_page(_: PageRequest) -> Result<ManagementPage> {
        fixture(include_bytes!(
            "../../../fixtures/ito19/management_page.json"
        ))
    }
}
ito_rs::export_plugin!(Fixture);
