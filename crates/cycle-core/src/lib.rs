//! Offline-first, AES-256-GCM encrypted menstrual cycle tracking core.

pub mod crypto;
pub mod jni_bridge;
pub mod model;

pub use crypto::{decrypt_log, encrypt_log, CryptoError, AMT_MAGIC};
pub use model::{
    CycleEntry, CycleLog, CyclePrediction, CycleStats, FlowLevel, Mood, Symptom,
    NON_MEDICAL_DISCLAIMER,
};
