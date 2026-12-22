use chrono::NaiveDate;
use cycle_core::{decrypt_log, CycleEntry, CycleLog, FlowLevel, AMT_MAGIC};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn fuzz_decrypt_arbitrary_bytes(
        data in proptest::collection::vec(any::<u8>(), 0..512),
        pin in "\\PC{0,16}"
    ) {
        let _ = decrypt_log(&data, &pin);
    }

    #[test]
    fn fuzz_cycle_prediction_arbitrary_dates(
        days_offsets in proptest::collection::vec(0i64..400, 1..20)
    ) {
        let base = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        let mut log = CycleLog::new();
        for off in days_offsets {
            log.log_entry(CycleEntry {
                date: base + chrono::Duration::days(off),
                flow: FlowLevel::Medium,
                symptoms: vec![],
                mood: None,
                notes: String::new(),
            });
        }
        if let Some(pred) = log.predict_next() {
            prop_assert!(pred.next_period_start <= pred.next_period_end);
            prop_assert!(pred.fertile_window_start <= pred.fertile_window_end);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn fuzz_decrypt_valid_magic_corrupt_payload(
        payload in proptest::collection::vec(any::<u8>(), 0..512),
    ) {
        let mut buf = AMT_MAGIC.to_vec();
        buf.extend_from_slice(&payload);
        let _ = decrypt_log(&buf, "1234");
    }
}
