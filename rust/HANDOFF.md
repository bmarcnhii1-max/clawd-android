# Handoff: Rust-ядро (состояние на v1.5.0)

## Готово
- `rust/clawd-core` (UniFFI, 235 тестов): вся логика — decay и действия тамагочи, мозг
  оверлея (overlay_brain: состояния, физика, touch), геометрия тела (sprite_body),
  превью (preview), аниматор (anim), реакции (reactions), фразы RU/EN (phrases),
  палитра обоев (wallpaper), звуки (sounds), спрайт-данные (sprite_data), 10 мини-игр.
- Kotlin: окна/рендер оверлея, UI игр и настроек, Android-обвязка. Sprite.kt удалён,
  данные — в Rust. PetPreviewView и PetOverlay рисуют rect-ами из Rust.
- v1.5.0: аудит багов — убраны панические риски на границе FFI (unwrap в «Поймай»,
  `% 0` в RNG, индексация в «Саймоне» и реакциях), deprecated Notification.addAction
  заменён на Notification.Action.Builder, кэш drawable в «Парах», I18n без `!!`.
- Новые поведения: зарядка, наушники, время суток, уведомления (NotificationListener).
- Unslop UI: sentence case, без восклицаний (в т.ч. реплики питомца), тёплый графит,
  радиусы 12dp, SVG-иконки Material в «Парах», кнопка «Закрыть» обычным регистром.
- Проверено на устройстве: превью, оверлей (тап — баббл без восклицания), «Пары»
  с иконками, FATAL/StackOverflow — 0.

## Соотношение (боевой код, без тестов)
Rust prod 5 163 : Kotlin hand 4 381 = 1:0.85 — Rust 54.1%, цель 50/50 перевыполнена.

## Версия
- app 1.5.0 (versionCode 16), clawd-core 1.5.0.

## Осталось только по желанию
- Замер батареи против rust/research-baseline.md после всех изменений.

## Пересборка ядра
```powershell
./rust/build-android.ps1
cargo test --manifest-path rust/clawd-core/Cargo.toml
```