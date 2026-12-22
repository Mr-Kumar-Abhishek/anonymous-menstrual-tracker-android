//! Boundary, sign, and operator tests designed to kill surviving mutants under `cargo-mutants`.

use chrono::NaiveDate;
use cycle_core::{
    decrypt_log, encrypt_log, CryptoError, CycleEntry, CycleLog, FlowLevel, Mood, Symptom,
    AMT_MAGIC,
};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn kill_period_runs_gap_boundary_mutants() {
    let mut log = CycleLog::new();
    // Gap == 2 days (Jan 1 and Jan 3) must merge into ONE period of length 3
    log.log_entry(CycleEntry {
        date: d(2026, 1, 1),
        flow: FlowLevel::Light,
        symptoms: vec![],
        mood: None,
        notes: String::new(),
    });
    log.log_entry(CycleEntry {
        date: d(2026, 1, 3),
        flow: FlowLevel::Medium,
        symptoms: vec![],
        mood: None,
        notes: String::new(),
    });
    // Gap == 3 days (Jan 3 to Jan 6) must start a SECOND period
    log.log_entry(CycleEntry {
        date: d(2026, 1, 6),
        flow: FlowLevel::Heavy,
        symptoms: vec![],
        mood: None,
        notes: String::new(),
    });

    let runs = log.period_runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0], (d(2026, 1, 1), 3));
    assert_eq!(runs[1], (d(2026, 1, 6), 1));
}

#[test]
fn kill_compute_stats_empty_and_out_of_range_mutants() {
    let empty = CycleLog::new();
    let st0 = empty.compute_stats();
    assert_eq!(st0.total_entries, 0);
    assert_eq!(st0.recorded_periods, 0);
    assert_eq!(st0.average_cycle_days, 28);
    assert_eq!(st0.average_period_days, 5);
    assert!(empty.predict_next().is_none());

    // Two periods 100 days apart (> 90) -> falls back to default 28-day cycle
    let mut wide = CycleLog::new();
    wide.log_entry(CycleEntry {
        date: d(2026, 1, 1),
        flow: FlowLevel::Medium,
        symptoms: vec![],
        mood: None,
        notes: String::new(),
    });
    wide.log_entry(CycleEntry {
        date: d(2026, 4, 11),
        flow: FlowLevel::Medium,
        symptoms: vec![],
        mood: None,
        notes: String::new(),
    });
    let st_wide = wide.compute_stats();
    assert_eq!(st_wide.recorded_periods, 2);
    assert_eq!(st_wide.average_cycle_days, 28);
    assert_eq!(st_wide.average_period_days, 1);
}

#[test]
fn kill_predict_next_ovulation_and_fertile_window_mutants() {
    let mut log = CycleLog::new();
    log.log_entry(CycleEntry {
        date: d(2026, 3, 1),
        flow: FlowLevel::Medium,
        symptoms: vec![],
        mood: None,
        notes: String::new(),
    });
    // Single 1-day period -> avg_cycle = 28, avg_period = 1
    let pred = log.predict_next().unwrap();
    assert_eq!(pred.next_period_start, d(2026, 3, 29));
    assert_eq!(pred.next_period_end, d(2026, 3, 29));
    // Ovulation = 2026-03-29 - 14d = 2026-03-15
    assert_eq!(pred.estimated_ovulation, d(2026, 3, 15));
    // Fertile window = [ovulation - 4d, ovulation + 1d] = [2026-03-11, 2026-03-16]
    assert_eq!(pred.fertile_window_start, d(2026, 3, 11));
    assert_eq!(pred.fertile_window_end, d(2026, 3, 16));
}

#[test]
fn kill_delete_entry_return_bool_and_wipe_mutants() {
    let mut log = CycleLog::new();
    assert!(!log.delete_entry(d(2026, 1, 1)));
    log.log_entry(CycleEntry {
        date: d(2026, 1, 1),
        flow: FlowLevel::Spotting,
        symptoms: vec![Symptom::Nausea],
        mood: Some(Mood::Happy),
        notes: "note".into(),
    });
    assert!(!log.delete_entry(d(2026, 1, 2)));
    assert!(log.delete_entry(d(2026, 1, 1)));
    assert!(log.entries.is_empty());
}

#[test]
fn kill_crypto_header_and_magic_mutants() {
    // 47 bytes (< 4 + 16 + 12 + 16 = 48) must return Truncated
    let mut short = AMT_MAGIC.to_vec();
    short.resize(47, 0);
    assert!(matches!(decrypt_log(&short, "1234"), Err(CryptoError::Truncated)));

    // 48 bytes with wrong magic must return InvalidMagic
    let bad_magic = vec![b'X'; 48];
    assert!(matches!(
        decrypt_log(&bad_magic, "1234"),
        Err(CryptoError::InvalidMagic)
    ));

    let log = CycleLog::new();
    let enc = encrypt_log(&log, "pin1").unwrap();
    assert_eq!(&enc[..4], AMT_MAGIC);
    assert_eq!(decrypt_log(&enc, "pin1").unwrap(), log);
}
