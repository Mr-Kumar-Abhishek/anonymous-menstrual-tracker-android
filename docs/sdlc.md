# Software Development Life Cycle (SDLC)

## Lifecycle Flow

```mermaid
flowchart LR
    Audit["1. Incident Audit\n(Stolen Repo Case File)"] --> Req["2. Policy & Feature TDD\n(play_store_policy_tdd + tdd_suite)"]
    Req --> Impl["3. Implementation\n(cycle-core + Kotlin SAF/FLAG_SECURE)"]
    Impl --> Hard["4. Fuzz & Mutation\n(proptest + cargo-fuzz + cargo-mutants)"]
    Hard --> CI["5. CI Gates\n(API 36, 16KB readelf, .apk & .aab)"]
```

## Quality Gates & Definition of Done (DoD)

- **Core & Policy Tests**: `cargo test --workspace` passes (unit, TDD, `proptest` fuzz, `mutation_killers`, and `play_store_policy_tdd`).
- **Google Play Console Compliance**: All `REQ-PLAY-01`..`REQ-PLAY-10` checks pass, including `readelf -lW` 16 KB ELF alignment and `.aab` generation.
- **Zero Node 20 Warnings**: All GitHub Actions workflows use Node 24-compatible action versions (`checkout@v7`, `setup-java@v6`, `setup-gradle@v6`, `upload-artifact@v7`, `configure-pages@v6`, `deploy-pages@v5`).
- **Toolchain Pins**: `rust-toolchain.toml` (`stable`) and `.nvmrc` (`24`).
