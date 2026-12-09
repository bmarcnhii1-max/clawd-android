# Handoff: Rust-ядро + 10 игр

Состояние на 2026-12-09 (worktree clawd-rust-live-pet, коммиты f3007e0..):

## Готово
- `rust/clawd-core` (UniFFI): decay статов, данные спрайтов, движок анимаций, реакции, логика «Прыжка» и «Пар». 63 теста: `cargo test` в `rust/clawd-core`.
- `.so` под arm64-v8a и x86_64 в `app/src/main/jniLibs/`, Kotlin-биндинги в `app/src/main/java/com/clawd/pet/rust/`.
- `Tg.applyDecay` идёт через Rust при `prefs.rustCore` (по умолчанию false), с откатом на Kotlin.
- 10 игр в тамагочи; «Прыжок» и «Пары» на Rust-ядре. Проверено на устройстве (com.clawd.pet.debug).

## Осталось
1. `PetOverlay` → Rust-`Animator`: экспортировать `Animator` как `uniffi::Object`, вооружать Choreographer только по `NextAt`.
2. `PetService` → `ReactionEvent`: экспортировать `ReactionState`, адаптеры волны 1 (заряд, наушники, разблокировка, утро/ночь), `PetOverlay.play(clip)`.
3. Замер батареи после изменений и release-сборка.

## Пересборка ядра
```powershell
./rust/build-android.ps1   # .so + биндинги
```