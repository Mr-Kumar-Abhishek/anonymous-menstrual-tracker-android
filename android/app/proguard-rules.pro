-keep class com.anon.menstrualtracker.CycleCoreBridge {
    public static native byte[] nativeEncryptLog(java.lang.String, java.lang.String);
    public static native java.lang.String nativeDecryptLog(byte[], java.lang.String);
    public static native java.lang.String nativePredictSummary(java.lang.String);
}

-keepclasseswithmembernames class * {
    native <methods>;
}
