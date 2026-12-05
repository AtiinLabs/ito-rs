//! Provider defaults, adapters and the confirmation fence.
use ito_rs::{
    Error, Result,
    actions::*,
    models::{FilterItem, Listing, MediaEntry, MediaKind, MediaPageResult},
    provider::SourceProvider,
};
use std::cell::Cell;
thread_local! { static CALLS: Cell<usize> = const { Cell::new(0) }; }
struct Provider;
impl SourceProvider for Provider {
    const KINDS: &'static [MediaKind] = &[MediaKind::Manga];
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
    fn get_actions(_: ActionsQuery) -> Result<Vec<ActionDescriptor>> {
        Ok(serde_json::from_slice::<ActionsResponse>(include_bytes!(
            "../fixtures/ito19/actions_response.json"
        ))
        .unwrap()
        .actions)
    }
    fn run_action(_: ActionRequest) -> Result<ActionResult> {
        CALLS.with(|calls| calls.set(calls.get() + 1));
        Ok(ActionResult {
            v: 1,
            outcome: ActionOutcome::Done,
            message: None,
            effects: vec![],
        })
    }
}
ito_rs::export_plugin!(Provider);
fn request() -> ActionRequest {
    serde_json::from_slice(include_bytes!("../fixtures/ito19/action_request.json")).unwrap()
}
fn run(request: &ActionRequest) -> Result<ActionResult> {
    ito_rs::export::__run_action::<Provider>(&serde_json::to_vec(request).unwrap())
}
#[test]
fn confirmation_blocks_mutation_but_not_declared_safe_actions() {
    CALLS.with(|calls| calls.set(0));
    let mut request = request();
    request.confirmed = false;
    for id in ["state_changing", "destructive", "not-declared"] {
        request.action_id = id.into();
        assert_eq!(
            run(&request).unwrap_err().category(),
            ito_rs::error::ErrorCategory::ContractViolation
        );
    }
    assert_eq!(CALLS.with(Cell::get), 0);
    request.action_id = "safe".into();
    run(&request).unwrap();
    request.action_id = "destructive".into();
    request.confirmed = true;
    run(&request).unwrap();
    assert_eq!(CALLS.with(Cell::get), 2);
    request.v = 2;
    assert!(run(&request).is_err());
    assert_eq!(CALLS.with(Cell::get), 2);
}
#[test]
fn optional_exports_have_typed_unsupported_defaults_and_zero_features() {
    assert_eq!(ito_features(), 0);
    assert!(matches!(
        Provider::get_site_declaration(),
        Err(Error::Unsupported)
    ));
    assert!(matches!(Provider::get_sync_info(), Err(Error::Unsupported)));
    assert!(matches!(
        Provider::sync_categories(),
        Err(Error::Unsupported)
    ));
    assert!(matches!(
        Provider::get_management(),
        Err(Error::Unsupported)
    ));
    assert_eq!(get_site_declaration_v1(), 0);
    let _: extern "C" fn() -> i32 = ito_features;
    for export in [
        get_site_declaration_v1,
        get_sync_info_v1,
        sync_categories_v1,
        get_management_v1,
    ] {
        let _: extern "C" fn() -> i64 = export;
    }
    for export in [
        sync_push_v1,
        sync_pull_v1,
        get_actions_v1,
        run_action_v1,
        get_page_v1,
    ] {
        let _: extern "C" fn(i32, i32) -> i64 = export;
    }
}

#[test]
fn declared_safe_page_actions_do_not_require_an_unrelated_page_fetch() {
    let mut request = request();
    request.confirmed = false;
    request.action_id = "safe".into();
    request.target = ActionTarget::Page {
        page_id: "downloads".into(),
        params: Default::default(),
    };
    // This provider intentionally does not implement get_page. The action declaration
    // already establishes risk, so an extra page call would wrongly block it.
    assert_eq!(run(&request).unwrap().outcome, ActionOutcome::Done);
}
