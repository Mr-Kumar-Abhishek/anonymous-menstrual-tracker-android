# Agile Product Backlog & Sprint Runs

## Product Backlog

| ID | User Story | Points | Status | Sprint |
|---|---|---|---|---|
| `US-01` | Audit all public/private repos for vanished `anonymous-menstrual-tracker` & publish Stolen Repo Case File | 3 | Done | Sprint 1 |
| `US-02` | Build offline-first `cycle-core` with AES-256-GCM + PBKDF2-HMAC-SHA256 & Panic Wipe | 8 | Done | Sprint 1 |
| `US-03` | Build Kotlin Android app with `FLAG_SECURE`, PIN unlock, SAF `.amt` backup, and zero permissions | 8 | Done | Sprint 1 |
| `US-04` | Enforce Google Play Console & Health Apps policy via executable TDD (`REQ-PLAY-01`..`10`) | 5 | Done | Sprint 1 |
| `US-05` | Publish GitHub Pages Stolen Repo Dispatch & COCOMO II.2000 Replacement Valuation Report | 5 | Done | Sprint 2 |
| `US-06` | Add `mutation_killers.rs`, `mutants.toml`, `cargo-fuzz` harness, SDLC/Sprint docs & `quality-gates.yml` | 5 | Done | Sprint 2 |
| `US-07` | Add visual calendar grid UI, biometric unlock, and cycle length trend charts | 8 | Backlog | Sprint 3 |

---

## Sprint 1 Run — Stolen Repo Audit, Encrypted Rebuild & Play Policy TDD
- **Goal**: Confirm disappearance across all public/private namespaces, build clean-room encrypted Android `.apk`/`.aab`, and pass Google Play Console Policy TDD.
- **Velocity**: 24 story points (`US-01`..`US-04`).
- **Outcomes**: Created `Mr-Kumar-Abhishek/anonymous-menstrual-tracker-android`, Issue #1 (`stolen-repo`), `Android CI` (`51196579706`) green with 16 KB `readelf -lW` + `.apk` + `.aab`.

## Sprint 2 Run — GitHub Pages Dispatch, COCOMO II.2000 & Quality Gates
- **Goal**: Publish live GitHub Pages dispatch, compute COCOMO II.2000 valuation (`1.243 KSLOC` = `2.34 PM`), and add `cargo-mutants` + `cargo-fuzz` + SDLC/Agile docs.
- **Velocity**: 10 story points (`US-05`..`US-06`).
- **Outcomes**: GitHub Pages live (`51197285486`), `docs/cocomo-2000-report.md` published, `mutation_killers.rs`, `fuzz/`, and `quality-gates.yml` active.
