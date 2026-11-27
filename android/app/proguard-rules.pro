# Keep JNI entry points for the Rust core.
-keepclasseswithmembernames class * {
    native <methods>;
}

# Keep generated UniFFI bindings (package is produced by uniffi-bindgen).
-keep class uniffi.** { *; }
