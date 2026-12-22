#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JByteArray, JClass, JString};
    use jni::sys::jbyteArray;
    use jni::JNIEnv;

    use crate::crypto::{decrypt_log, encrypt_log};
    use crate::model::CycleLog;

    #[no_mangle]
    pub extern "system" fn Java_com_anon_menstrualtracker_CycleCoreBridge_nativeEncryptLog<
        'local,
    >(
        mut env: JNIEnv<'local>,
        _cls: JClass<'local>,
        log_json: JString<'local>,
        pin: JString<'local>,
    ) -> jbyteArray {
        let json_str: String = match env.get_string(&log_json) {
            Ok(s) => s.into(),
            Err(_) => return std::ptr::null_mut(),
        };
        let pin_str: String = match env.get_string(&pin) {
            Ok(s) => s.into(),
            Err(_) => return std::ptr::null_mut(),
        };
        let Ok(log) = serde_json::from_str::<CycleLog>(&json_str) else {
            return std::ptr::null_mut();
        };
        let Ok(encrypted) = encrypt_log(&log, &pin_str) else {
            return std::ptr::null_mut();
        };
        match env.byte_array_from_slice(&encrypted) {
            Ok(arr) => arr.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_anon_menstrualtracker_CycleCoreBridge_nativeDecryptLog<
        'local,
    >(
        mut env: JNIEnv<'local>,
        _cls: JClass<'local>,
        data: JByteArray<'local>,
        pin: JString<'local>,
    ) -> jni::sys::jstring {
        let Ok(bytes) = env.convert_byte_array(data) else {
            return std::ptr::null_mut();
        };
        let pin_str: String = match env.get_string(&pin) {
            Ok(s) => s.into(),
            Err(_) => return std::ptr::null_mut(),
        };
        let Ok(log) = decrypt_log(&bytes, &pin_str) else {
            return std::ptr::null_mut();
        };
        let Ok(json) = serde_json::to_string(&log) else {
            return std::ptr::null_mut();
        };
        match env.new_string(json) {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_anon_menstrualtracker_CycleCoreBridge_nativePredictSummary<
        'local,
    >(
        mut env: JNIEnv<'local>,
        _cls: JClass<'local>,
        log_json: JString<'local>,
    ) -> jni::sys::jstring {
        let json_str: String = match env.get_string(&log_json) {
            Ok(s) => s.into(),
            Err(_) => return std::ptr::null_mut(),
        };
        let Ok(log) = serde_json::from_str::<CycleLog>(&json_str) else {
            return std::ptr::null_mut();
        };
        let summary = match log.predict_next() {
            Some(p) => format!(
                "Next period: {} to {}\nEst. fertile window: {} to {}\nAvg cycle: {} days\n\n{}",
                p.next_period_start,
                p.next_period_end,
                p.fertile_window_start,
                p.fertile_window_end,
                p.average_cycle_days,
                p.disclaimer
            ),
            None => format!("Log at least one period day to see estimates.\n\n{}", crate::NON_MEDICAL_DISCLAIMER),
        };
        match env.new_string(summary) {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }
}
