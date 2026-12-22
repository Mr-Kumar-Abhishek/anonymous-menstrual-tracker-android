# Privacy Policy & Google Play Data Safety Disclosure

**Cycle Vault (Anonymous Menstrual Tracker for Android)** (`com.anon.menstrualtracker`) is a 100% offline, zero-network menstrual cycle tracking application.

## Privacy Guarantees
- **Encrypted at Rest (AES-256-GCM)**: All cycle entries, symptoms, moods, and notes are encrypted locally using **AES-256-GCM** with a key derived from your PIN via **PBKDF2-HMAC-SHA256** (100,000 iterations).
- **Zero Network Access**: The app does not declare `android.permission.INTERNET` and cannot transmit any data off your device.
- **No Cloud Backup**: `android:allowBackup="false"` and `data_extraction_rules.xml` explicitly exclude all app files and preferences from Google Cloud Backup and device-to-device transfers.
- **Screen Privacy**: `FLAG_SECURE` prevents screenshots and hides app contents from the Android recents switcher.
- **User-Controlled Backups (SAF)**: Optional `.amt` encrypted backups are exported/imported only when you choose a location via the Android Storage Access Framework (SAF).

## Google Play Data Safety Summary

| Data Category | Collected | Shared | Ephemeral / On-Device Only |
|---|---|---|---|
| Health & Fitness (Menstrual cycle logs) | No (never leaves device) | No | Encrypted locally with AES-256-GCM |
| Personal Info / Location / Contacts / Identifiers | No | No | N/A |
| Diagnostics / Analytics / Crash Logs | No | No | N/A |

## Medical Disclaimer
Informational estimates only. Not a medical device, diagnosis, or contraceptive method. Consult a healthcare professional for medical advice.
