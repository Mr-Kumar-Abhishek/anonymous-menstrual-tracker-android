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
