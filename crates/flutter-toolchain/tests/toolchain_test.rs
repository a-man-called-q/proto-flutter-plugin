use extism_pdk::Json;
use flutter_toolchain::{extend_project_graph, register_toolchain};
use moon_common::Id;
use moon_config::{DependencyScope, LanguageType};
use moon_pdk_api::*;
use serde_json::json;

#[test]
fn registers_flutter_toolchain_metadata() {
    let output = register_toolchain(Json(RegisterToolchainInput {
        id: Id::raw("flutter"),
    }))
    .unwrap()
    .0;

    assert_eq!(output.name, "Flutter");
    assert_eq!(output.language, Some(LanguageType::other("dart").unwrap()));
    assert_eq!(output.vendor_dir_name.as_deref(), Some(".dart_tool"));
    assert_eq!(output.exe_names, ["flutter", "dart"]);
    assert_eq!(output.manifest_file_names, ["pubspec.yaml"]);
}

#[test]
fn infers_pub_workspace_graph_and_tasks() {
    let workspace_root = VirtualPath::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/__fixtures__/workspace"
    ));
    let mut input = ExtendProjectGraphInput {
        context: MoonContext {
            working_dir: workspace_root.clone(),
            workspace_root,
        },
        toolchain_config: json!({
            "inferTasks": true,
            "version": "3.44.8"
        }),
        ..Default::default()
    };
    input
        .project_sources
        .insert(Id::raw("app"), "apps/app".into());
    input
        .project_sources
        .insert(Id::raw("core"), "packages/core".into());

    let context = input.context.clone();
    let output = extend_project_graph(Json(input)).unwrap().0;
    let app = output.extended_projects.get(&Id::raw("app")).unwrap();
    let core = output.extended_projects.get(&Id::raw("core")).unwrap();

    assert_eq!(app.alias.as_deref(), Some("example_app"));
    assert_eq!(core.alias.as_deref(), Some("example_core"));
    assert_eq!(app.dependencies.len(), 1);
    assert_eq!(app.dependencies[0].id, Id::raw("core"));
    assert_eq!(app.dependencies[0].scope, DependencyScope::Production);
    assert!(app.tasks.contains_key(&Id::raw("analyze")));
    assert!(app.tasks.contains_key(&Id::raw("test")));
    assert!(app.tasks.contains_key(&Id::raw("run")));
    assert!(core.tasks.contains_key(&Id::raw("analyze")));
    assert!(!core.tasks.contains_key(&Id::raw("test")));
    assert!(!core.tasks.contains_key(&Id::raw("run")));

    let mut disabled_input = ExtendProjectGraphInput {
        context,
        toolchain_config: json!({
            "inferTasks": false,
            "version": "3.44.8"
        }),
        ..Default::default()
    };
    disabled_input
        .project_sources
        .insert(Id::raw("app"), "apps/app".into());
    let disabled = extend_project_graph(Json(disabled_input)).unwrap().0;
    assert!(disabled.extended_projects[&Id::raw("app")].tasks.is_empty());
}
