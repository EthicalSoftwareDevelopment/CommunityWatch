//! UniFFI binding generator entry point.
//!
//! Usage (library mode):
//!   cargo run -p communitywatch-ffi --bin uniffi-bindgen -- \
//!     generate --library target/debug/libcommunitywatch_ffi.dll \
//!     --language kotlin --out-dir android/app/src/main/java

fn main() {
    uniffi::uniffi_bindgen_main()
}
