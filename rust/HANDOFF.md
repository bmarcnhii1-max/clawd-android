# Handoff: Rust-ядро (состояние после clawd-rust-50b)

## Готово
- `rust/clawd-core` (UniFFI, 233 теста): вся логика — decay и действия тамагочи, мозг
  оверлея (overlay_brain: состояния, физика, touch), геометрия тела (sprite_body),
  превью (preview), аниматор (anim), реакции (reactions), фразы RU/EN (phrases),
  палитра обоев (wallpaper), звуки (sounds), спрайт-данные (sprite_data), 10 мини-игр.
- Kotlin: окна/рендер оверлея, UI игр и настроек, Android-обвязка. Sprite.kt удалён,
  данные — в Rust. PetPreviewView и PetOverlay рисуют rect-ами из Rust.
- Новые поведения: зарядка, наушники, время суток, уведомления (NotificationListener).
- Unslop UI: sentence case, без восклицаний (в т.ч. реплики питомца), тёплый графит,
  радиусы 12dp, SVG-иконки Material в «Парах», кнопка «Закрыть» обычным регистром.
- Проверено на устройстве: превью, оверлей (тап — баббл без «!»), «Пары» с иконками,
  FATAL/StackOverflow — 0. R8 minifyReleaseWithR8 — SUCCESS; lintVitalRelease падает
  только на скачивании kotlin-compiler jar (сеть dl.google.com), не на коде.

## Соотношение (боевой код, без тестов)
Rust prod 5 153 : Kotlin hand 4 361 = 1:0.85 — Rust 54.2%, цель 50/50 перевыполнена.

## Осталось только по желанию
- Полный assembleRelease на здоровой сети (lintVital).
- Замер батареи против rust/research-baseline.md после всех изменений.
- release APK с подписью для установки поверх установленной версии.

## Пересборка ядра
```powershell
./rust/build-android.ps1
cargo test --manifest-path rust/clawd-core/Cargo.toml
```