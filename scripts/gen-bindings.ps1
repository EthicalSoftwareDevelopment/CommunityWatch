# Generates the UniFFI Kotlin bindings from the Rust cdylib into the Android
# source tree. Run from anywhere:  pwsh -File scripts/gen-bindings.ps1
#
# The Android app lives in ./android, so the bindings are written to
# android/app/src/main/java/uniffi/ (git-ignored).
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    Write-Host 'Building communitywatch-ffi cdylib...'
    cargo build -p communitywatch-ffi

    $dll = if ($env:OS -eq 'Windows_NT') {
        'target/debug/communitywatch_ffi.dll'
    } elseif ($IsMacOS) {
        'target/debug/libcommunitywatch_ffi.dylib'
    } else {
        'target/debug/libcommunitywatch_ffi.so'
    }

    Write-Host "Generating Kotlin bindings from $dll ..."
    cargo run -q -p communitywatch-ffi --bin uniffi-bindgen -- generate `
        --library $dll `
        --language kotlin `
        --out-dir android/app/src/main/java `
        --no-format

    Write-Host 'Done: android/app/src/main/java/uniffi/'
}
finally {
    Pop-Location
}
