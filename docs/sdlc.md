# Software Development Life Cycle (SDLC)

This document defines the end-to-end **Software Development Life Cycle (SDLC)** for **Cycle Vault (Anonymous Menstrual Tracker for Android)**.

---

## 1. Six-Phase SDLC Pipeline

```mermaid
flowchart LR
    P1["1. Incident Audit &\nRequirements"] --> P2["2. Threat Model &\nArchitecture"]
    P2 --> P3["3. Red-Green-Refactor\nTDD"]
    P3 --> P4["4. Fuzz & Mutation\nHardening"]
    P4 --> P5["5. CI/CD & Play\nPolicy Gates"]
    P5 --> P6["6. Release, Pages &\nRetrospective"]
```

| Phase | Entry Criteria | Activities & Deliverables | Exit Gate |
|---|---|---|---|
| **1. Audit & Requirements** | User story or policy mandate | Update `docs/missing-repo-audit-report.md` / `docs/agile-sprints.md` with `US-*` and `REQ-*` IDs | DoR satisfied |
| **2. Threat Model & Design** | Groomed `US-*` story | Maintain zero-network, `allowBackup="false"`, `FLAG_SECURE`, and `AMT1` AES-256-GCM invariants in `docs/architecture.md` | Design reviewed |
| **3. TDD Implementation** | Failing test (`Red`) | Write `tdd_suite.rs` / `play_store_policy_tdd.rs` test first, implement minimal Rust/Kotlin code (`Green`), refactor | `cargo test` green |
| **4. Fuzz & Mutation** | Core/crypto changes | Run `fuzz_proptest.rs`, `fuzz/` `libFuzzer` targets, and `cargo-mutants` (`mutation_killers.rs`) | Mutants killed, zero panics |
| **5. CI/CD & Play Policy** | PR or push to `main` | `Android CI` (`cargo test --workspace`, `cargo-ndk`, `readelf -lW` 16 KB check, `.apk` + `.aab`) + `Quality Gates` | Both workflows green |
| **6. Release & Retro** | All CI gates green | `Deploy GitHub Pages` (`site/`), update `docs/cocomo-2000-report.md` & `docs/agile-sprints.md` sprint run log | DoD satisfied |

---

## 2. Definition of Ready (DoR) & Definition of Done (DoD)

### Definition of Ready (DoR)
- Story has a unique `US-*` ID, story point estimate, and explicit acceptance criteria.
- Privacy & Google Play Console Health Apps impact is assessed (`REQ-PLAY-*`).

### Definition of Done (DoD)
- **Core, Fuzz, Mutation & Policy Tests**: `cargo test --workspace` passes with zero failures.
- **Google Play Console Compliance**: All `REQ-PLAY-01`..`REQ-PLAY-10` checks pass (`targetSdk = 36`, `readelf -lW` 16 KB ELF alignment, `.aab` bundle, adaptive icon, zero permissions, `allowBackup="false"`, `FLAG_SECURE`, ProGuard + `SYMBOL_TABLE`, non-medical disclaimer).
- **Zero Node 20 Warnings**: All GitHub Actions workflows use Node 24-compatible action versions (`checkout@v7`, `setup-java@v6`, `setup-gradle@v6`, `upload-artifact@v7`, `configure-pages@v6`, `deploy-pages@v5`).
- **Toolchain Pins**: `rust-toolchain.toml` (`stable`) and `.nvmrc` (`24`).

---

## 3. Branching, Commits & Security Checklist

- **Commits**: Follow Conventional Commits (`feat:`, `fix:`, `docs:`, `chore(ci):`, `test:`).
- **Security & Privacy Review**:
  - Verify `AndroidManifest.xml` contains zero `<uses-permission>` entries.
  - Verify `data_extraction_rules.xml` excludes `root`, `file`, `sharedpref`, and `database` from cloud backup and device transfer.
  - Verify `MainActivity.kt` sets `WindowManager.LayoutParams.FLAG_SECURE` before rendering any UI.
