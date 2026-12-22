package com.anon.menstrualtracker

object CycleCoreBridge {
    init {
        System.loadLibrary("cycle_core")
    }

    @JvmStatic
    external fun nativeEncryptLog(logJson: String, pin: String): ByteArray?

    @JvmStatic
    external fun nativeDecryptLog(data: ByteArray, pin: String): String?

    @JvmStatic
    external fun nativePredictSummary(logJson: String): String?
}
