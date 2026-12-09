# Handoff: Rust-ядро (состояние после Rust-first прохода)

## Готово
- `rust/clawd-core` (UniFFI, 243 теста): вся логика и данные — мозг оверлея
  (overlay_brain), аниматор и превью, реакции, фразы RU/EN, строки интерфейса
  RU/EN (ui_strings), спрайт-данные и геометрия тела, палитра обоев, спеки
  звуков, decay и действия тамагочи, награды мини-игр (game_result), все
  10 мини-игр, хэши кодов оживления (secret).
- Kotlin — тонкая Android-обвязка (4065 строк, 14 файлов): активити, окна
  оверлея и отрисовка кадров Rust, сервисы/ресиверы/виджет, SharedPreferences
  IO, сэмплинг bitmap обоев, воспроизведение звука. Дублирующей логики в
  Kotlin больше нет: удалены Kotlin-fallback decay (Tg.kt), Secret.kt и
  размазанные по активити дельты наград игр.
- Полностью без Kotlin/JVM нельзя: Android создаёт компоненты манифеста как
  JVM-классы по именам, а UniFFI-биндинги под Android — Kotlin/JNA.
- Билд: корневой `build.ps1` (cargo test → .so и биндинги → gradle),
  CI дополнительно гоняет `cargo test`. .so в jniLibs закоммичены и являются
  релизными артефактами CI.
- `unslop-audit/` удалён из репозитория и добавлен в .gitignore.
- README.md / README.ru.md переписаны под Rust-first архитектуру.
- Проверено ранее на устройстве (v1.5.0): превью, оверлей, «Пары» с SVG,
  FATAL/StackOverflow — 0.

## Соотношение (боевой код, без тестов)
Rust prod 5 543 : Kotlin shell 4 065 = 1:0.73 — Rust 57.7%.

## Версия
- app 1.5.0 (versionCode 16), clawd-core 1.5.0. Новый релиз не выпускался.

## Осталось только по желанию
- Релиз 1.5.1 или 1.6.0 по команде пользователя.
- Замер батареи против rust/research-baseline.md после всех изменений.
- CI-изменение (cargo test step) не прогонялось на GitHub Actions.

## Пересборка
```powershell
./build.ps1
./rust/build-android.ps1
cargo test --manifest-path rust/clawd-core/Cargo.toml
```