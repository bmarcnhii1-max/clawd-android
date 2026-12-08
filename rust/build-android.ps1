# Собирает .so под Android (arm64-v8a, x86_64) и генерирует Kotlin-биндинги UniFFI.
# Требует: Android SDK + NDK, rustup targets aarch64/x86_64-linux-android, cargo-ndk.
$ErrorActionPreference = 'Stop'
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { 'C:\Users\User\AppData\Local\Android\Sdk' }
$env:ANDROID_HOME = $sdk
$ndk = Get-ChildItem "$sdk\ndk" -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
if (-not $ndk) { throw "NDK не найден в $sdk\ndk" }
$env:ANDROID_NDK_HOME = $ndk.FullName
Push-Location "$PSScriptRoot\clawd-core"
try {
    cargo ndk -t arm64-v8a -t x86_64 -o ../../app/src/main/jniLibs build --release
    cargo build
    cargo run --bin uniffi-bindgen -- generate --library target/debug/clawd_core.dll --language kotlin --out-dir ../../app/src/main/java --config uniffi.toml
} finally {
    Pop-Location
}
