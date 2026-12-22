# TDD Guide for Google Play Console Policy & Health Apps Policy

This repository treats **Google Play Console policy compliance** (excluding app signing) as **executable, test-driven requirements** in [`crates/cycle-core/tests/play_store_policy_tdd.rs`](../crates/cycle-core/tests/play_store_policy_tdd.rs). Every policy rule is verified automatically on every `cargo test` and CI run before an `.apk` or `.aab` is built.

---

## 1. Red-Green-Refactor Policy TDD Workflow

```mermaid
flowchart LR
    R["1. Red\nAdd req_play_NN test\nin play_store_policy_tdd.rs"] --> G["2. Green\nUpdate Gradle, Manifest,\nProGuard, or .cargo/config.toml"]
    G --> V["3. Verify\ncargo test + CI readelf -lW\n+ gradle bundleRelease"]
```

1. **Red**: When Google Play Console introduces or updates a policy (e.g., Target API 36, 16 KB page sizes, Health Apps non-medical disclaimer), write a failing assertion in `play_store_policy_tdd.rs`.
2. **Green**: Apply the minimal compliant configuration in `android/` or `.cargo/config.toml`.
3. **Verify**: Run `cargo test --workspace` locally and verify the CI workflow builds both `.apk` and `.aab` and passes `readelf -lW` 16 KB alignment checks.

---

## 2. Google Play Policy & Health Apps Traceability Matrix

| Req ID | Policy Area | Rule Enforced | Test Function |
|---|---|---|---|
| `REQ-PLAY-01` | Target API Level & 64-bit | `compileSdk = 36`, `targetSdk = 36`, `minSdk = 26`, `arm64-v8a` | `req_play_01_target_and_compile_sdk_36_and_64bit_abi` |
| `REQ-PLAY-02` | 16 KB Memory Page Size | `-Wl,-z,max-page-size=16384` in `.cargo/config.toml` + `useLegacyPackaging = false` | `req_play_02_16kb_page_size_alignment` |
| `REQ-PLAY-03` | App Bundle & Node 24 CI | CI runs `gradle bundleRelease` (`.aab`), `readelf -lW`, and Node 24 actions | `req_play_03_aab_and_readelf_and_node24_in_ci` |
| `REQ-PLAY-04` | Adaptive Launcher Icon | `android:icon`, `android:roundIcon`, and `mipmap-anydpi-v26` XMLs present | `req_play_04_adaptive_launcher_icon` |
| `REQ-PLAY-05` | Permissions & Privacy | Zero `<uses-permission>` (no `INTERNET`, storage, location, `AD_ID`, camera) | `req_play_05_zero_restricted_or_network_permissions` |
| `REQ-PLAY-06` | Health Data Backup Policy | `android:allowBackup="false"` + `data_extraction_rules.xml` excludes all app files from cloud backup & device transfer | `req_play_06_health_data_excluded_from_cloud_backup` |
| `REQ-PLAY-07` | Large-Screen & Security | `resizeableActivity="true"`, `enableOnBackInvokedCallback="true"`, `exported="true"`, and `FLAG_SECURE` | `req_play_07_large_screen_predictive_back_and_flag_secure` |
| `REQ-PLAY-08` | R8 / ProGuard & Symbols | `proguard-rules.pro` keeps `CycleCoreBridge` JNI methods, `isMinifyEnabled = true`, `isShrinkResources = true`, `SYMBOL_TABLE` | `req_play_08_proguard_jni_and_debug_symbols` |
| `REQ-PLAY-09` | Health Apps Disclaimer | Non-medical disclaimer present in `cycle-core` and `strings.xml` | `req_play_09_health_app_non_medical_disclaimer` |
| `REQ-PLAY-10` | Privacy & Policy Docs | `docs/privacy-policy.md`, `docs/google-play-policy-tdd.md`, and `docs/missing-repo-audit-report.md` exist | `req_play_10_privacy_policy_and_policy_tdd_docs` |

---

## 3. Running Policy TDD Checks

```bash
# Run only the Google Play Console policy TDD suite
cargo test -p cycle-core --test play_store_policy_tdd

# Run all core, fuzz, and policy tests
cargo test --workspace
```
