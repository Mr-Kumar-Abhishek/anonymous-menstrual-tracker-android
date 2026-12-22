# Architecture Guide

## Overview

```mermaid
flowchart TD
    UI["MainActivity.kt (Android SDK, FLAG_SECURE)\n• PIN Unlock & Dashboard\n• SAF Encrypted Backup (.amt)\n• Panic Wipe"]
    JNI["CycleCoreBridge.kt (JNI)"]
    Core["crates/cycle-core (Rust cdylib -> libcycle_core.so)\n• CycleLog & Prediction Engine\n• AES-256-GCM + PBKDF2-HMAC-SHA256 (AMT1)"]

    UI --> JNI --> Core
```

## Encrypted Container Format (`AMT1`)

| Offset | Size | Field |
|---|---|---|
| `0` | 4 bytes | Magic `AMT1` |
| `4` | 16 bytes | Random PBKDF2 salt |
| `20` | 12 bytes | Random AES-256-GCM nonce |
| `32` | `N + 16` bytes | AES-256-GCM ciphertext + authentication tag of UTF-8 `CycleLog` JSON |
