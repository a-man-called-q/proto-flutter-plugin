use super::*;

#[test]
fn registers_metadata() {
    let metadata = register_tool(Json(RegisterToolInput {
        id: Id::new("flutter-test").unwrap(),
    }))
    .unwrap()
    .0;

    assert_eq!(metadata.name, "Flutter");
    assert_eq!(metadata.minimum_proto_version, Some(Version::new(0, 60, 0)));
    assert_eq!(metadata.self_upgrade_commands, vec!["upgrade", "downgrade"]);
    assert_eq!(
        metadata.default_install_strategy,
        InstallStrategy::DownloadPrebuilt
    );
    assert_eq!(
        metadata.plugin_version.unwrap().to_string(),
        env!("CARGO_PKG_VERSION")
    );
}
