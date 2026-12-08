//! Builds the fixture and inspects the exact interface consumed by hosts.
use std::{collections::BTreeMap, path::PathBuf, process::Command};
use wasmparser::{ExternalKind, Operator, Parser, Payload, TypeRef};

#[test]
fn fixture_exports_are_present_and_features_are_statically_readable() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    check_module(
        &root.join("examples/ito19_fixture/Cargo.toml"),
        "ito19_fixture",
        255,
        true,
    );

    // Compile the minimal provider already used by the ABI signature test. This also
    // proves that merely updating the SDK does not introduce the clock import.
    let minimal = root.join("target/ito19-minimal-fixture");
    std::fs::create_dir_all(&minimal).expect("minimal fixture directory");
    let manifest = minimal.join("Cargo.toml");
    let dependency = serde_json::to_string(&root).expect("SDK path");
    let source = serde_json::to_string(&root.join("tests/abi_exports.rs")).expect("provider path");
    std::fs::write(&manifest, format!(
        "[package]\nname=\"ito19-minimal\"\nversion=\"1.0.0\"\nedition=\"2024\"\n[lib]\ncrate-type=[\"cdylib\"]\npath={source}\n[dependencies]\nito-rs={{path={dependency}}}\n"
    )).expect("minimal fixture manifest");
    check_module(&manifest, "ito19_minimal", 0, false);
}

fn check_module(
    manifest: &std::path::Path,
    stem: &str,
    expected_features: i32,
    expected_clock: bool,
) {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/ito19-fixture-test");
    let output = Command::new(env!("CARGO"))
        .args([
            "build",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--manifest-path",
        ])
        .arg(manifest)
        .arg("--target-dir")
        .arg(&target)
        .output()
        .expect("run wasm fixture build");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = std::fs::read(target.join(format!("wasm32-unknown-unknown/release/{stem}.wasm")))
        .expect("fixture wasm");
    let mut exports = BTreeMap::new();
    let mut imported = 0;
    let mut defined = 0;
    let mut features = None;
    let mut clock = false;
    for payload in Parser::new(0).parse_all(&bytes) {
        match payload.expect("valid wasm") {
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    let import = import.expect("import");
                    if matches!(import.ty, TypeRef::Func(_) | TypeRef::FuncExact(_)) {
                        imported += 1;
                    }
                    clock |= import.module == "ito:core/clock" && import.name == "now_v1";
                }
            }
            Payload::ExportSection(reader) => {
                for export in reader {
                    let export = export.expect("export");
                    if export.kind == ExternalKind::Func {
                        exports.insert(export.name.to_owned(), export.index);
                    }
                }
            }
            Payload::CodeSectionEntry(body) => {
                if exports.get("ito_features") == Some(&(imported + defined)) {
                    assert_eq!(body.get_locals_reader().expect("locals").get_count(), 0);
                    let mut ops = body.get_operators_reader().expect("operators");
                    let Operator::I32Const { value } = ops.read().expect("constant") else {
                        panic!("features must be i32.const");
                    };
                    features = Some(value);
                    assert!(matches!(ops.read().expect("end"), Operator::End));
                    assert!(ops.eof());
                }
                defined += 1;
            }
            _ => {}
        }
    }
    for name in [
        "ito_features",
        "get_site_declaration_v1",
        "get_sync_info_v1",
        "sync_push_v1",
        "sync_pull_v1",
        "sync_categories_v1",
        "get_actions_v1",
        "run_action_v1",
        "get_management_v1",
        "get_page_v1",
    ] {
        assert!(exports.contains_key(name), "missing {name}");
    }
    assert_eq!(features, Some(expected_features));
    assert_eq!(clock, expected_clock, "clock import must be opt-in");
}
