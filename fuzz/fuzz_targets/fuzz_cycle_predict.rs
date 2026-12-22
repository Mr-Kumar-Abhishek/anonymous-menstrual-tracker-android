#![no_main]

use chrono::{Duration, NaiveDate};
use cycle_core::{CycleEntry, CycleLog, FlowLevel};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let base = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let mut log = CycleLog::new();
    for chunk in data.chunks_exact(2).take(32) {
        let days = i64::from(u16::from_le_bytes([chunk[0], chunk[1]]) % 730);
        log.log_entry(CycleEntry {
            date: base + Duration::days(days),
            flow: FlowLevel::Medium,
            symptoms: vec![],
            mood: None,
            notes: String::new(),
        });
    }
    if let Some(pred) = log.predict_next() {
        assert!(pred.next_period_start <= pred.next_period_end);
        assert!(pred.fertile_window_start <= pred.fertile_window_end);
    }
});
