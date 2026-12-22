# Agile Product Backlog & Sprint Runs

## 1. Product Backlog

| ID | User Story | Points | Priority | Traceability | Status | Sprint |
|---|---|---|---|---|---|---|
| `US-01` | Audit all public/private repos for vanished `anonymous-menstrual-tracker` & publish Stolen Repo Case File | 3 | P0 | Issue `#1` | Done | Sprint 1 |
| `US-02` | Build offline-first `cycle-core` with AES-256-GCM + PBKDF2-HMAC-SHA256 & Panic Wipe | 8 | P0 | `REQ-CYCLE-01..02`, `REQ-SEC-01..02` | Done | Sprint 1 |
| `US-03` | Build Kotlin Android app with `FLAG_SECURE`, PIN unlock, SAF `.amt` backup & zero permissions | 8 | P0 | `REQ-PLAY-05..07` | Done | Sprint 1 |
| `US-04` | Enforce Google Play Console & Health Apps policy via executable TDD (`REQ-PLAY-01`..`10`) | 5 | P0 | `REQ-PLAY-01..10` | Done | Sprint 1 |
| `US-05` | Publish GitHub Pages Stolen Repo Dispatch & COCOMO II.2000 Replacement Valuation Report | 5 | P1 | `site/`, `docs/cocomo-2000-report.md` | Done | Sprint 2 |
| `US-06` | Add `mutation_killers.rs`, `mutants.toml`, `cargo-fuzz` harness & `quality-gates.yml` | 5 | P1 | `REQ-MUT-*`, `fuzz/` | Done | Sprint 2 |
| `US-07` | Expand SDLC & Agile Sprint Runs docs and surface Sprint Runs on GitHub Pages | 5 | P1 | `docs/sdlc.md`, `docs/agile-sprints.md` | Done | Sprint 2 |
| `US-08` | Add visual calendar grid UI with cycle phase color indicators | 8 | P2 | — | Backlog | Sprint 3 |
| `US-09` | Add Android BiometricPrompt unlock backed by Android Keystore | 5 | P2 | — | Backlog | Sprint 3 |
| `US-10` | Add cycle length & symptom trend charts + localization | 3 | P3 | — | Backlog | Sprint 3 |

---

## 2. Sprint 1 Run Log — Stolen Repo Audit, Encrypted Rebuild & Play Policy TDD

- **Sprint Goal**: Confirm disappearance of the original repository across all public/private namespaces, build a clean-room AES-256-GCM Android `.apk`/`.aab`, and pass Google Play Console Policy TDD.
- **Committed Scope**: `US-01`, `US-02`, `US-03`, `US-04` (**24 story points**)
- **Delivered Velocity**: **24 / 24 points (100%)**
- **Execution & CI Evidence**:
  - Audited 118 public + 5 private repos (`@Mr-Kumar-Abhishek`), 100+ org repos (`@cybernetics-decentral`, `@cyberia-org`), stars, events, and global/web search; created Issue `#1` (`stolen-repo`) and [`docs/missing-repo-audit-report.md`](missing-repo-audit-report.md).
  - Implemented `crates/cycle-core` (`model.rs`, `crypto.rs`, `jni_bridge.rs`) and Android shell (`MainActivity.kt`, `CycleCoreBridge.kt`).
  - Verified `Android CI` run `51196579706`: `cargo test --workspace` passed, `readelf -lW` confirmed 16 KB (`0x4000`) ELF alignment, and uploaded both `.apk` (1,142,793 bytes) and unsigned `.aab` (343,516 bytes).
- **Retrospective**:
  - *What went well*: Executable Play Policy TDD (`play_store_policy_tdd.rs`) caught every manifest/Gradle/linker requirement before CI.
  - *Action item*: Tune PBKDF2 `proptest` case count to keep debug test runs fast and add `cargo-mutants` + `cargo-fuzz` in Sprint 2.

---

## 3. Sprint 2 Run Log — GitHub Pages Dispatch, COCOMO II.2000, Quality Gates & SDLC Docs

- **Sprint Goal**: Publish the live GitHub Pages Stolen Repo Dispatch, compute COCOMO II.2000 valuation, add `cargo-mutants` + `cargo-fuzz`, and complete SDLC/Agile documentation.
- **Committed Scope**: `US-05`, `US-06`, `US-07` (**15 story points**)
- **Delivered Velocity**: **15 / 15 points (100%)**
- **Execution & CI Evidence**:
  - Deployed GitHub Pages (`site/index.html`, `site/styles.css`) to `https://mr-kumar-abhishek.github.io/anonymous-menstrual-tracker-android/`.
  - Computed exact COCOMO II.2000 Post-Architecture metrics (`1.243 KSLOC` → **2.34 PM** / `$11.7k–$28.1k`; projected `8.500 KSLOC` → **16.82 PM** / `$84.1k–$201.9k`) in [`docs/cocomo-2000-report.md`](cocomo-2000-report.md).
  - Added `mutation_killers.rs`, `mutants.toml`, `fuzz/` (`fuzz_decrypt_vault`, `fuzz_cycle_predict`), and `.github/workflows/quality-gates.yml`.
  - Verified all three workflows on commit `14e74a2` with zero Node 20 warnings: `Deploy GitHub Pages` (`51198027014`), `Android CI` (`51198026908`), and `Quality Gates` (`51198026822`).
- **Retrospective**:
  - *What went well*: Node 24 actions (`checkout@v7`, `setup-java@v6`, `setup-gradle@v6`, `upload-artifact@v7`, `deploy-pages@v5`) eliminated all runner deprecation warnings.
  - *Next up (Sprint 3)*: Calendar grid UI, BiometricPrompt + Keystore integration, and cycle trend charts (**16 points** planned).
