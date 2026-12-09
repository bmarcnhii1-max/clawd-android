# One-command local build: Rust tests -> native libs + UniFFI bindings -> Gradle APK.
# Requires: JDK 17, Android SDK + NDK, rustup targets aarch64/x86_64-linux-android, cargo-ndk.
$ErrorActionPreference = 'Stop'

Write-Host '== cargo test =='
cargo test --manifest-path rust/clawd-core/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw 'cargo test failed' }

Write-Host '== native libs + bindings (rust/build-android.ps1) =='
& ./rust/build-android.ps1

Write-Host '== gradle assembleDebug =='
& ./gradlew.bat :app:assembleDebug --console=plain
if ($LASTEXITCODE -ne 0) { throw 'gradle assembleDebug failed' }

Write-Host 'Done: app/build/outputs/apk/debug/app-debug.apk'