use chrono::NaiveDate;
use cycle_core::{
    decrypt_log, encrypt_log, CryptoError, CycleEntry, CycleLog, FlowLevel, Mood, Symptom,
    NON_MEDICAL_DISCLAIMER,
};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn req_cycle_01_period_grouping_and_average_prediction() {
    let mut log = CycleLog::new();
    // Period 1: Jan 1..Jan 4 (4 days)
    for day in 1..=4 {
        log.log_entry(CycleEntry {
            date: d(2026, 1, day),
            flow: FlowLevel::Medium,
            symptoms: vec![Symptom::Cramps],
            mood: Some(Mood::Calm),
            notes: String::new(),
        });
    }
    // Period 2: Jan 31..Feb 3 (4 days, 30-day cycle)
    for (y, m, day) in [(2026, 1, 31), (2026, 2, 1), (2026, 2, 2), (2026, 2, 3)] {
        log.log_entry(CycleEntry {
            date: d(y, m, day),
            flow: FlowLevel::Heavy,
            symptoms: vec![],
            mood: None,
            notes: String::new(),
        });
    }

    let stats = log.compute_stats();
    assert_eq!(stats.recorded_periods, 2);
    assert_eq!(stats.average_cycle_days, 30);
    assert_eq!(stats.average_period_days, 4);

    let pred = log.predict_next().unwrap();
    assert_eq!(pred.next_period_start, d(2026, 3, 2));
    assert_eq!(pred.next_period_end, d(2026, 3, 5));
    assert_eq!(pred.disclaimer, NON_MEDICAL_DISCLAIMER);
}

#[test]
fn req_cycle_02_upsert_and_delete_entry() {
    let mut log = CycleLog::new();
    log.log_entry(CycleEntry {
        date: d(2026, 5, 10),
        flow: FlowLevel::Light,
        symptoms: vec![],
        mood: None,
        notes: "initial".into(),
    });
    log.log_entry(CycleEntry {
        date: d(2026, 5, 10),
        flow: FlowLevel::Heavy,
        symptoms: vec![Symptom::Fatigue],
        mood: Some(Mood::Low),
        notes: "updated".into(),
    });
    assert_eq!(log.entries.len(), 1);
    assert_eq!(log.entries[0].flow, FlowLevel::Heavy);
    assert!(log.delete_entry(d(2026, 5, 10)));
    assert!(log.entries.is_empty());
}

#[test]
fn req_sec_01_aes256_gcm_roundtrip_and_wrong_pin_rejected() {
    let mut log = CycleLog::new();
    log.log_entry(CycleEntry {
        date: d(2026, 6, 1),
        flow: FlowLevel::Medium,
        symptoms: vec![Symptom::Headache],
        mood: Some(Mood::Anxious),
        notes: "private note".into(),
    });

    let mut enc = encrypt_log(&log, "4321").unwrap();
    let dec = decrypt_log(&enc, "4321").unwrap();
    assert_eq!(dec, log);

    // Wrong PIN must fail authentication
    let err = decrypt_log(&enc, "0000").unwrap_err();
    assert!(matches!(err, CryptoError::WrongPinOrCorrupt));

    // Tampered ciphertext must fail authentication
    let last = enc.len() - 1;
    enc[last] ^= 0xFF;
    let err2 = decrypt_log(&enc, "4321").unwrap_err();
    assert!(matches!(err2, CryptoError::WrongPinOrCorrupt));
}

#[test]
fn req_sec_02_panic_wipe_clears_all_data() {
    let mut log = CycleLog::new();
    log.log_entry(CycleEntry {
        date: d(2026, 7, 1),
        flow: FlowLevel::Medium,
        symptoms: vec![Symptom::Cramps],
        mood: None,
        notes: "secret".into(),
    });
    log.wipe();
    assert!(log.entries.is_empty());
    assert!(log.predict_next().is_none());
}
