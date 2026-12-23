# Cycle Vault — Anonymous Menstrual Tracker for Android

> [!CAUTION]
> **STOLEN REPOSITORY ALERT (`2026-12-23`)**: The original **`anonymous-menstrual-tracker`** repository vanished from all public and private repositories across `@Mr-Kumar-Abhishek`, `@cybernetics-decentral`, and `@cyberia-org` and is officially **reported STOLEN**.
>
> - **Live Public Dispatch (GitHub Pages)**: [https://mr-kumar-abhishek.github.io/anonymous-menstrual-tracker-android/](https://mr-kumar-abhishek.github.io/anonymous-menstrual-tracker-android/)
> - **Full Forensic Case File**: [`docs/missing-repo-audit-report.md`](docs/missing-repo-audit-report.md)
> - **Incident Status**: Tracking in [Issue #1](https://github.com/Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android/issues/1) (`stolen-repo`)

## Upfront Cost of Compensation (Built Without LLMs)

Because the original `anonymous-menstrual-tracker` repository was **built without LLMs** (100% manual human engineering, cryptography, Android UI, and compliance verification), its **COCOMO II.2000 upfront compensation baseline** is significantly higher than AI-assisted rebuilds (see [`docs/cocomo-2000-report.md`](docs/cocomo-2000-report.md#5-upfront-cost-of-compensation-built-without-llms--100-human-engineering)):

| Pre-LLM Human-Only Baseline | Scope | Effort | Direct Labor (`$8.5k/PM`) | Upfront Total (+20% Overhead) |
|---|---|---:|---:|---:|
| **Nominal Human-Only (`EAF = 1.00`)** | `v0.1.0` (`1.243 KSLOC`) | **3.67 PM** | `$31,236` | **`$37,483`** (`$18.4k–$44.1k` labor band) |
| **Health-Grade Human-Only (`EAF = 1.43`)** | `v0.1.0` (`1.243 KSLOC`) | **5.25 PM** | `$44,623` | **`$53,547`** (`$26.2k–$63.0k` labor band) |
| **Nominal Human-Only (`EAF = 1.00`)** | `v1.0` (`8.500 KSLOC`) | **26.40 PM** | `$224,377` | **`$269,252`** (`$132.0k–$316.8k` labor band) |
| **Health-Grade Human-Only (`EAF = 1.43`)** | `v1.0` (`8.500 KSLOC`) | **37.71 PM** | `$320,538` | **`$384,646`** (`$188.6k–$452.5k` labor band) |

---

## Rebuilt From Scratch — Stronger, Encrypted, Unbreakable

**Cycle Vault** is the clean-room, **100% offline-first**, **AES-256-GCM encrypted** Android (`arm64-v8a`) successor built with **Rust (`cycle-core`) + Kotlin** and hardened with **Test-Driven Development (TDD) for Google Play Console Policy & Health Apps Policy**.

| Audit Scope Checked (`2026-12-23`) | Result |
|---|---|
| `@Mr-Kumar-Abhishek` Public & Private Repos | **Not Found (Missing / Stolen)** |
| `@cybernetics-decentral` Public & Private Repos | **Not Found (Missing / Stolen)** |
| `@cyberia-org` Public & Private Repos | **Not Found (Missing / Stolen)** |
| GitHub Stars, Recent Events, Global & Web Search | **Zero Matches Found** |

## Key Features
- **Zero-Knowledge Local Privacy**: Zero `<uses-permission>` entries (no `INTERNET`, no storage/location/camera/AD_ID), `android:allowBackup="false"`, restrictive `dataExtractionRules`, and `FLAG_SECURE` screenshot/recents protection.
- **AES-256-GCM + PBKDF2-HMAC-SHA256**: Cycle logs are encrypted at rest with your PIN/passphrase (`AMT1` container format, 100,000 PBKDF2 iterations).
- **Cycle Predictions & Non-Medical Disclaimer**: Computes average cycle/period length, next period window, and estimated fertile window with an explicit non-medical disclaimer.
- **Encrypted SAF Backup & Panic Wipe**: Export/import `.amt` encrypted backups via Android Storage Access Framework (SAF) and wipe all local data in one tap.

## Developer Documentation
See [`docs/README.md`](docs/README.md):
- [CASE FILE: Stolen Repository Report](docs/missing-repo-audit-report.md)
- [COCOMO II.2000 Effort & Replacement Valuation Report](docs/cocomo-2000-report.md) (**2.34 PM** / `$19.9k` for v0.1.0 `1.243 KSLOC`; **16.82 PM** / `$143.0k` projected v1.0)
- [Google Play Console Policy & Health Apps TDD Guide](docs/google-play-policy-tdd.md)
- [SDLC Process](docs/sdlc.md) & [Agile Sprint Runs](docs/agile-sprints.md)
- [Privacy Policy & Data Safety Disclosure](docs/privacy-policy.md)
- [Architecture Guide](docs/architecture.md)

## Quick Commands
```bash
# Run unit, TDD, proptest fuzz, and Google Play policy TDD tests
cargo test --workspace

# Build Android arm64-v8a shared library & APK/AAB (requires Android NDK + Gradle)
cargo ndk -t arm64-v8a --platform 26 -o android/app/src/main/jniLibs build --release -p cycle-core
cd android && gradle assembleDebug bundleRelease
```
