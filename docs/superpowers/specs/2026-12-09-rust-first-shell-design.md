# Rust-first каркас: дизайн (2026-12-09)

## Намерение
Проект на 100% в части логики живёт в Rust-ядре `clawd-core`. Kotlin остаётся
только там, где Android требует JVM-классы или Android API: окна оверлея,
активити-оболочки, сервисы, ресиверы, виджет, доступ к SharedPreferences,
bitmap обоев и воспроизведение звука. Никакой дублирующей логики в Kotlin.

## Ограничения платформы (проверено 2026-12-09)
- Android регистрирует компоненты по именам JVM-классов из манифеста:
  MainActivity, TamagotchiActivity, PetService, PetNotificationListener,
  BootReceiver, PetWidgetProvider. Чистый Rust без JVM-обвязки невозможен.
- UniFFI 0.29.5 генерирует биндинги только для kotlin/swift/python/ruby.
  Java-варианта нет, поэтому конвертация в Java потребовала бы ручных JNA-биндингов.

## Рассмотренные подходы
1. Rust-first каркас (выбран): остаток логики уезжает в Rust, Kotlin сжимается
   до Android-обвязки, билд и README обновляются. Быстро, без риска для UI.
2. Полный Rust UI на NativeActivity: экраны переписываются на canvas-рендер.
   Kotlin уходит, но Java-заглушки для сервисов всё равно нужны, теряются
   нативные виджеты и доступность. Отклонён по объёму и риску регрессий.
3. Ноль Kotlin через Java: блокер UniFFI (нет Java-генератора), ручные биндинги
   на весь FFI — самый рискованный объём без выигрыша. Отклонён.

## Что переезжает в Rust в этом проходе
- Строки интерфейса RU/EN (`I18n.kt`, 267 строк) → таблицы в Rust
  (`ui_strings`), FFI `ui_text` / `ui_list`. Kotlin `I18n` становится тонким
  лужапом через RustCore с фолбэком на ключ.
- Хэши секрета (`Secret.kt`) → `secret_hash_for(lives)` в Rust, файл удаляется.
- Дублирующий Kotlin-fallback decay в `Tg.kt` (~90 строк) удаляется: Rust —
  единственный источник правды. `worst()` и `TG_MAX` тоже уезжают в Rust.
- Награды/штрафы мини-игр (размазаны по `TamagotchiActivity`) → один FFI-вызов
  `game_result(snapshot, game, won)` в Rust.
- Остаётся в Kotlin как Android-bound: WindowManager и рендер, сервисы и
  ресиверы, SharedPreferences IO, сэмплинг bitmap обоев, ToneGenerator/AudioTrack.

## Билд
- Корневой `build.ps1`: cargo test → пересборка .so и биндингов → Gradle assemble.
- CI: добавлен шаг `cargo test` (fail-fast при поломке ядра), APK по-прежнему
  собирается из закоммиченного .so (артефакт релиза, пересобирается локально).
- `rust/build-android.ps1` остаётся рабочим путём пересборки ядра.

## Репозиторий и README
- `unslop-audit/` удаляется из git (+ .gitignore): в репозитории ей не место.
- README.md / README.ru.md переписываются: архитектура «Rust-ядро + тонкий
  Kotlin-каркас», честная роль Kotlin, команды сборки, актуальные цифры кода.
- Версия приложения остаётся 1.5.0 до отдельной команды на релиз.

## Проверка
- cargo test: существующие 235 + новые тесты (паритет ключей RU/EN, хэши,
  награды игр, worst).
- assembleDebug + lintDebug; на устройстве: главный экран RU и EN (строки из
  Rust), игра с наградой, секретный код жизни, FATAL/StackOverflow = 0.