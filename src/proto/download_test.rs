use super::*;

#[cfg(feature = "live-tests")]
fn check_download(os: HostOS, arch: HostArch, version: &str, archive: &str, sha256: &str) {
    let env = HostEnvironment {
        os,
        arch,
        ..Default::default()
    };
    let version = VersionSpec::parse(version).unwrap();
    let output = download_for(&env, &live_dist(&env), &version, DEFAULT_BASE_URL).unwrap();
    assert_eq!(output.download_url, format!("{DEFAULT_BASE_URL}/{archive}"));
    assert_eq!(output.checksum, Some(Checksum::sha256(sha256.into())));
}

#[cfg(feature = "live-tests")]
#[test]
fn supports_macos_arm64() {
    check_download(
        HostOS::MacOS,
        HostArch::Arm64,
        "3.29.0",
        "stable/macos/flutter_macos_arm64_3.29.0-stable.zip",
        "8c3196363c7e79ead5bd2bd657cad6915afdf5b315ca51bfa7e569f490ec3de4",
    );
}

#[cfg(feature = "live-tests")]
#[test]
fn supports_linux_x64() {
    check_download(
        HostOS::Linux,
        HostArch::X64,
        "3.29.0",
        "stable/linux/flutter_linux_3.29.0-stable.tar.xz",
        "1f98f3de2931e1d097970e56df691b035f6840aa05be632c4fa2a2298c7cfdd8",
    );
}

#[cfg(feature = "live-tests")]
#[test]
fn supports_windows_x64() {
    check_download(
        HostOS::Windows,
        HostArch::X64,
        "3.29.0",
        "stable/windows/flutter_windows_3.29.0-stable.zip",
        "0b0080912f856b66843a2061bc73e73ab1ea20b68f068100956da69783b4ca70",
    );
}

#[cfg(feature = "live-tests")]
#[test]
fn supports_versions_with_v_prefix_stable() {
    check_download(
        HostOS::MacOS,
        HostArch::X64,
        "1.2.1",
        "stable/macos/flutter_macos_v1.2.1-stable.zip",
        "74ac8397ea29720f116980ea00cf60c34430be1f64489b407f7cf95553babbef",
    );
}

#[cfg(feature = "live-tests")]
#[test]
fn supports_versions_with_v_prefix_beta() {
    check_download(
        HostOS::MacOS,
        HostArch::X64,
        "1.12.13+hotfix.6",
        "beta/macos/flutter_macos_v1.12.13+hotfix.6-beta.zip",
        "05c7064de1f793ed1660422bc8f3fc8cdcaed38618bddbee785413b92d80c364",
    );
}

#[test]
fn locates_unix_bin() {
    let env = HostEnvironment {
        os: HostOS::Linux,
        arch: HostArch::Arm64,
        ..Default::default()
    };

    assert_eq!(
        executables_for(&env).exes.get("flutter").unwrap().exe_path,
        Some("flutter/bin/flutter".into())
    );
}

#[test]
fn locates_windows_bin() {
    let env = HostEnvironment {
        os: HostOS::Windows,
        arch: HostArch::X64,
        ..Default::default()
    };

    assert_eq!(
        executables_for(&env).exes.get("flutter").unwrap().exe_path,
        Some("flutter/bin/flutter.bat".into())
    );
}
