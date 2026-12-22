//! TDD compliance suite for Google Play Console Policy & Health Apps Policy
//! (excluding app signing).

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn req_play_01_target_and_compile_sdk_36_and_64bit_abi() {
    let gradle = fs::read_to_string(repo_root().join("android/app/build.gradle.kts"))
        .expect("read app/build.gradle.kts");
    assert!(gradle.contains("compileSdk = 36"));
    assert!(gradle.contains("targetSdk = 36"));
    assert!(gradle.contains("minSdk = 26"));
    assert!(gradle.contains("arm64-v8a"));
}

#[test]
fn req_play_02_16kb_page_size_alignment() {
    let cargo_cfg = fs::read_to_string(repo_root().join(".cargo/config.toml"))
        .expect("read .cargo/config.toml");
    assert!(cargo_cfg.contains("aarch64-linux-android"));
    assert!(cargo_cfg.contains("max-page-size=16384"));

    let gradle = fs::read_to_string(repo_root().join("android/app/build.gradle.kts"))
        .expect("read app/build.gradle.kts");
    assert!(gradle.contains("useLegacyPackaging = false"));
}

#[test]
fn req_play_03_aab_and_readelf_and_node24_in_ci() {
    let ci = fs::read_to_string(repo_root().join(".github/workflows/android-ci.yml"))
        .expect("read android-ci.yml");
    assert!(ci.contains("bundleRelease"));
    assert!(ci.contains("readelf -lW"));
    assert!(ci.contains(".aab"));
    assert!(ci.contains("actions/checkout@v7"));
    assert!(ci.contains("actions/setup-java@v6"));
    assert!(ci.contains("gradle/actions/setup-gradle@v6"));
    assert!(ci.contains("actions/upload-artifact@v7"));
}

#[test]
fn req_play_04_adaptive_launcher_icon() {
    let root = repo_root();
    let manifest = fs::read_to_string(root.join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(manifest.contains(r#"android:icon="@mipmap/ic_launcher""#));
    assert!(manifest.contains(r#"android:roundIcon="@mipmap/ic_launcher_round""#));
    assert!(root
        .join("android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml")
        .exists());
    assert!(root
        .join("android/app/src/main/res/mipmap-anydpi-v26/ic_launcher_round.xml")
        .exists());
}

#[test]
fn req_play_05_zero_restricted_or_network_permissions() {
    let manifest = fs::read_to_string(repo_root().join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    for forbidden in [
        "uses-permission",
        "INTERNET",
        "READ_EXTERNAL_STORAGE",
        "WRITE_EXTERNAL_STORAGE",
        "MANAGE_EXTERNAL_STORAGE",
        "ACCESS_FINE_LOCATION",
        "AD_ID",
        "CAMERA",
    ] {
        assert!(
            !manifest.contains(forbidden),
            "forbidden permission or tag `{forbidden}` found in AndroidManifest.xml"
        );
    }
}

#[test]
fn req_play_06_health_data_excluded_from_cloud_backup() {
    let root = repo_root();
    let manifest = fs::read_to_string(root.join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(manifest.contains(r#"android:allowBackup="false""#));
    assert!(manifest.contains(r#"android:dataExtractionRules="@xml/data_extraction_rules""#));

    let rules = fs::read_to_string(root.join("android/app/src/main/res/xml/data_extraction_rules.xml"))
        .expect("read data_extraction_rules.xml");
    assert!(rules.contains("<exclude"));
}

#[test]
fn req_play_07_large_screen_predictive_back_and_flag_secure() {
    let root = repo_root();
    let manifest = fs::read_to_string(root.join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(manifest.contains(r#"android:resizeableActivity="true""#));
    assert!(manifest.contains(r#"android:enableOnBackInvokedCallback="true""#));
    assert!(manifest.contains(r#"android:exported="true""#));

    let activity = fs::read_to_string(
        root.join("android/app/src/main/java/com/anon/menstrualtracker/MainActivity.kt"),
    )
    .expect("read MainActivity.kt");
    assert!(activity.contains("FLAG_SECURE"));
}

#[test]
fn req_play_08_proguard_jni_and_debug_symbols() {
    let root = repo_root();
    let proguard = fs::read_to_string(root.join("android/app/proguard-rules.pro"))
        .expect("read proguard-rules.pro");
    assert!(proguard.contains("com.anon.menstrualtracker.CycleCoreBridge"));
    assert!(proguard.contains("nativeEncryptLog"));

    let gradle = fs::read_to_string(root.join("android/app/build.gradle.kts"))
        .expect("read app/build.gradle.kts");
    assert!(gradle.contains("isMinifyEnabled = true"));
    assert!(gradle.contains("isShrinkResources = true"));
    assert!(gradle.contains("debugSymbolLevel"));
}

#[test]
fn req_play_09_health_app_non_medical_disclaimer() {
    assert!(cycle_core::NON_MEDICAL_DISCLAIMER.contains("Not a medical device"));
    let strings = fs::read_to_string(
        repo_root().join("android/app/src/main/res/values/strings.xml"),
    )
    .expect("read strings.xml");
    assert!(strings.contains("non_medical_disclaimer"));
    assert!(strings.contains("Not a medical device"));
}

#[test]
fn req_play_10_privacy_policy_and_policy_tdd_docs() {
    let root = repo_root();
    let policy = fs::read_to_string(root.join("docs/privacy-policy.md"))
        .expect("read docs/privacy-policy.md");
    assert!(policy.contains("Data Safety"));
    assert!(policy.contains("AES-256-GCM"));

    let tdd_doc = fs::read_to_string(root.join("docs/google-play-policy-tdd.md"))
        .expect("read docs/google-play-policy-tdd.md");
    assert!(tdd_doc.contains("REQ-PLAY-01"));
    assert!(tdd_doc.contains("REQ-PLAY-10"));

    assert!(root.join("docs/missing-repo-audit-report.md").exists());
    assert!(root.join("docs/sdlc.md").exists());
    assert!(root.join("docs/agile-sprints.md").exists());
}
