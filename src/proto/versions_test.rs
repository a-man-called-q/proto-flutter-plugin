use super::*;

#[cfg(feature = "live-tests")]
#[test]
fn loads_versions_from_dist_url() {
    let env = HostEnvironment {
        os: HostOS::MacOS,
        arch: HostArch::Arm64,
        ..Default::default()
    };

    let output = build_versions_output(&env, &live_dist(&env)).unwrap();

    assert!(!output.versions.is_empty());
}

#[cfg(feature = "live-tests")]
#[test]
fn check_versions_range() {
    let env = HostEnvironment {
        os: HostOS::MacOS,
        arch: HostArch::X64,
        ..Default::default()
    };

    let output = build_versions_output(&env, &live_dist(&env)).unwrap();

    assert!(output
        .versions
        .contains(VersionSpec::parse("3.29.0").unwrap().as_ref()));
    assert!(output
        .versions
        .contains(VersionSpec::parse("1.17.0").unwrap().as_ref()));
    assert!(!output
        .versions
        .contains(VersionSpec::parse("1.12.13").unwrap().as_ref()));
    assert!(output
        .versions
        .contains(VersionSpec::parse("3.30.0-0.1.pre").unwrap().as_ref()));
    assert!(output
        .versions
        .contains(VersionSpec::parse("1.17.0-dev.3.1").unwrap().as_ref()));
    assert!(output
        .versions
        .contains(VersionSpec::parse("1.12.13+hotfix.6").unwrap().as_ref()));
    assert!(!output
        .versions
        .contains(VersionSpec::parse("0.11.13").unwrap().as_ref()));
    // The manifest lists v1.1.8 under both beta and dev. Only beta qualifies.
    assert!(output
        .versions
        .contains(VersionSpec::parse("1.1.8").unwrap().as_ref()));
    assert!(output.versions.len() >= 245);
}

#[cfg(feature = "live-tests")]
#[test]
fn sets_latest_stable_beta_alias() {
    let env = HostEnvironment {
        os: HostOS::MacOS,
        arch: HostArch::Arm64,
        ..Default::default()
    };

    let output = build_versions_output(&env, &live_dist(&env)).unwrap();

    assert!(output.latest.is_some());
    assert!(output.aliases.contains_key("latest"));
    assert_eq!(output.aliases.get("latest"), output.latest.as_ref());

    assert!(output.aliases.contains_key("stable"));
    assert_eq!(output.aliases.get("stable"), output.latest.as_ref());

    assert!(output.aliases.contains_key("beta"));
}

#[test]
fn parses_pubspec() {
    assert_eq!(
        parse_version_file(Json(ParseVersionFileInput {
            content: r#"
name: "My name"
environment:
  flutter: ">=3.29.0"
                    "#
            .into(),
            file: "pubspec.yaml".into(),
            ..Default::default()
        }))
        .unwrap()
        .0,
        ParseVersionFileOutput {
            version: Some(UnresolvedVersionSpec::parse(">=3.29.0").unwrap()),
        }
    );
}

#[test]
fn detects_supported_version_files() {
    assert_eq!(
        detect_version_files(Json(DetectVersionInput::default()))
            .unwrap()
            .0
            .files,
        vec![".fvmrc", "pubspec.yml", "pubspec.yaml"]
    );
}

#[test]
fn accepts_pubspec_without_name_and_unparseable_constraint() {
    assert_eq!(
        parse_version_file(Json(ParseVersionFileInput {
            content: "environment:\n  flutter: invalid constraint\n".into(),
            file: "pubspec.yaml".into(),
            ..Default::default()
        }))
        .unwrap()
        .0,
        ParseVersionFileOutput::default()
    );
}

#[test]
fn parses_fvmrc() {
    assert_eq!(
        parse_version_file(Json(ParseVersionFileInput {
            content: r#"{ "flutter": "3.29.0" }"#.into(),
            file: ".fvmrc".into(),
            ..Default::default()
        }))
        .unwrap()
        .0,
        ParseVersionFileOutput {
            version: Some(UnresolvedVersionSpec::parse("3.29.0").unwrap()),
        }
    );
}
