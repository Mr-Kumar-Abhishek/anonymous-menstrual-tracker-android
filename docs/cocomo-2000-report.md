# COCOMO II.2000 Software Cost, Effort & Replacement Valuation Report

- **Project**: Cycle Vault — Anonymous Menstrual Tracker for Android (`Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android`)
- **Model**: **COCOMO II.2000** (Post-Architecture Model, Boehm et al., 2000)
- **Calibrated Constants**: $A = 2.94$, $B = 0.91$, $C = 3.67$, $D = 0.28$
- **Report Date**: `2026-12-23`

---

## 1. Measured Codebase Size (`1.243 KSLOC`)

| Language / Artifact | Raw Lines | Logical SLOC |
|---|---:|---:|
| Rust (`crates/cycle-core` + TDD, `proptest` fuzz & Play policy tests) | 691 | 564 |
| Kotlin (`MainActivity.kt`, `CycleCoreBridge.kt`) | 244 | 223 |
| HTML & CSS (GitHub Pages Dispatch `site/`) | 239 | 217 |
| GitHub Actions YAML & ProGuard | 126 | 102 |
| Android XML (Manifest, adaptive icon, backup rules, strings) | 81 | 76 |
| Gradle Kotlin DSL (`settings.gradle.kts`, `build.gradle.kts`) | 67 | 61 |
| **Total Measured (v0.1.0)** | **1,448** | **1,243 (`1.243 KSLOC`)** |

---

## 2. Scale Factors ($SF_j$) & Exponent ($E$)

$$E = B + 0.01 \times \sum_{j=1}^{5} SF_j$$

| Scale Factor | Rating | Value | Rationale |
|---|---|---:|---|
| `PREC` (Precedentedness) | High | `2.48` | Offline-first Rust + Android JNI architecture |
| `FLEX` (Development Flexibility) | High | `2.03` | Clean-room rebuild with modern Rust/Kotlin stack |
| `RESL` (Architecture / Risk Resolution) | High | `2.83` | Threat-modeled encryption + Play Policy TDD gates |
| `TEAM` (Team Cohesion) | Very High | `1.10` | Unified single-author / tightly aligned workflow |
| `PMAT` (Process Maturity) | High | `3.12` | Automated TDD, `proptest` fuzzing, and CI/CD `.aab` |
| **Total $\sum SF_j$** | | **`11.56`** | **$E = 0.91 + 0.01 \times 11.56 = 1.0256$** |

Schedule exponent:
$$F = D + 0.2 \times (E - B) = 0.28 + 0.2 \times (1.0256 - 0.91) = 0.3031$$

---

## 3. Effort Multipliers ($EM_i$) & Effort Adjustment Factor ($EAF$)

| Driver | Rating | Multiplier | Rationale |
|---|---|---:|---|
| `RELY` (Required Reliability) | High | `1.10` | Sensitive health data; zero-loss encryption required |
| `DATA` (Database Size) | Low | `0.90` | Compact local encrypted JSON vault |
| `CPLX` (Product Complexity) | High | `1.17` | AES-256-GCM, PBKDF2, JNI bridge, 16 KB ELF, Play Policy TDD |
| `RUSE` (Developed for Reusability) | Nominal | `1.00` | Modular `cycle-core` crate |
| `DOCU` (Documentation Match) | High | `1.11` | Case File, Privacy Policy, Architecture, Play Policy TDD docs |
| `TIME` (Execution Time Constraint) | Nominal | `1.00` | Standard mobile latency |
| `STOR` (Main Storage Constraint) | Nominal | `1.00` | Lightweight Rust + SDK UI |
| `PVOL` (Platform Volatility) | Low | `0.87` | Stable Rust 2021 + Android API 36 SDK |
| `ACAP` (Analyst Capability) | High | `0.85` | Strong domain & security engineering |
| `PCAP` (Programmer Capability) | High | `0.88` | Memory-safe Rust + Kotlin proficiency |
| `PCON` (Personnel Continuity) | Nominal | `1.00` | Standard continuity |
| `APEX` (Applications Experience) | Nominal | `1.00` | Mobile health & crypto domain |
| `PLEX` (Platform Experience) | Nominal | `1.00` | Android NDK + Gradle experience |
| `LTEX` (Language & Tool Experience) | High | `0.91` | Rust/Cargo, `cargo-ndk`, `proptest`, GitHub Actions |
| `TOOL` (Use of Software Tools) | High | `0.90` | Automated TDD, fuzzing, CI `.apk`/`.aab` + Pages |
| `SITE` (Multisite Development) | High | `0.93` | Co-located / cloud-synced GitHub workflow |
| `SCED` (Required Schedule) | Nominal | `1.00` | Normal schedule |
| **$EAF = \prod EM_i$** | | **`0.6373`** | |

---

## 4. Effort, Schedule & Replacement Value Estimates

$$PM = 2.94 \times (\text{KSLOC})^{E} \times EAF \qquad TDEV = 3.67 \times (PM)^{F}$$

| Scope | Size (KSLOC) | Effort ($PM$) | Schedule ($TDEV$) | Avg Staffing ($PM/TDEV$) | Value @ `$5k/PM` | Value @ `$8.5k/PM` | Value @ `$12k/PM` |
|---|---:|---:|---:|---:|---:|---:|---:|
| **Current v0.1.0 Rebuild** | `1.243` | **2.34 PM** | **4.75 mo** | **0.49 FTE** | `$11,710` | `$19,906` | `$28,103` |
| **Projected Full v1.0** | `8.500` | **16.82 PM** | **8.63 mo** | **1.95 FTE** | `$84,113` | `$142,991` | `$201,870` |

> **Stolen Repository Replacement Summary**: Rebuilding the vanished `anonymous-menstrual-tracker` repository from scratch represents **2.34 Person-Months (`$11.7k–$28.1k`)** of engineering value already recovered in `v0.1.0`, and **16.82 Person-Months (`$84.1k–$201.9k`)** for the full `v1.0` production roadmap (calendar UI, biometric unlock, cycle charts, localization, and full UI test automation).

---

## 5. Upfront Cost of Compensation (Built Without LLMs — 100% Human Engineering)

Because the original `anonymous-menstrual-tracker` project was **built without LLMs / AI code generation**, its true **upfront compensation baseline** reflects 100% manual human architecture, cryptography, mobile UI, documentation, and testing effort (no `TOOL`/`ACAP`/`LTEX` AI acceleration discounts).

- **Nominal Human-Only Baseline (`EAF = 1.0000`)**: Pure manual engineering with standard COCOMO II.2000 nominal multipliers.
- **Health-Grade High-Security Human-Only Baseline (`EAF = 1.4286`)**: Applies `RELY = 1.10` (sensitive health vault), `CPLX = 1.17` (AES-256-GCM + PBKDF2 + JNI + Play Policy TDD), and `DOCU = 1.11` (full SDLC/audit/privacy docs) without AI acceleration.
- **Upfront Total (+20% Overhead)**: Includes upfront threat modeling, cryptographic design, Google Play Health Apps policy research, and QA setup.

| Baseline (Without LLMs) | Scope | Effort ($PM$) | Schedule ($TDEV$) | Direct Labor (`$5k/PM`) | Direct Labor (`$8.5k/PM`) | Direct Labor (`$12k/PM`) | Upfront Total (+20% @ `$8.5k/PM`) |
|---|---|---:|---:|---:|---:|---:|---:|
| **Nominal Human-Only (`EAF = 1.00`)** | `v0.1.0` (`1.243 KSLOC`) | **3.67 PM** | 5.44 mo | `$18,374` | **`$31,236`** | `$44,098` | **`$37,483`** |
| **Nominal Human-Only (`EAF = 1.00`)** | `v1.0` (`8.500 KSLOC`) | **26.40 PM** | 9.90 mo | `$131,986` | **`$224,377`** | `$316,768` | **`$269,252`** |
| **Health-Grade Human-Only (`EAF = 1.43`)** | `v0.1.0` (`1.243 KSLOC`) | **5.25 PM** | 6.07 mo | `$26,249` | **`$44,623`** | `$62,997` | **`$53,547`** |
| **Health-Grade Human-Only (`EAF = 1.43`)** | `v1.0` (`8.500 KSLOC`) | **37.71 PM** | 11.03 mo | `$188,552` | **`$320,538`** | `$452,525` | **`$384,646`** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **1** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android`](https://github.com/Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android) (Public, `46 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **1** |
| **Deduplicated Brain Data** | **0.77 MB** (`787.0 KB`) |
| **Raw Brain On-Disk Footprint** | 1.75 MB (`1,787.7 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **55,063** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.51 KB/SLOC` (`35.3 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `17.11x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$10,422** (`8,85,906 INR`, `0.93 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.90% share)** | **$3** (`271 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 406.2 KB | 0.40 MB | 51.6% |
| Steps, Tasks & Messages | 377.2 KB | 0.37 MB | 47.9% |
| Scratch Scripts (`scratch/`) | 0.0 KB | 0.00 MB | 0.0% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 3.5 KB | 0.00 MB | 0.4% |

<!-- END_BRAIN_DATA_ADDENDUM -->
