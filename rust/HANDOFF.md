# Handoff: Rust-ядро (состояние после clawd-rust-50)

## Готово
- `rust/clawd-core` (UniFFI, 215 тестов): decay статов, действия тамагочи, данные спрайтов,
  геометрия тела (sprite_body), превью-анимация (preview), движок анимаций (anim),
  реакции (reactions), фразы RU/EN (phrases), палитра обоев (wallpaper), звуки (sounds),
  логика всех 10 мини-игр. FFI-обёртки на все игры, AnimatorHandle, ReactionHandle, PreviewHandle.
- Kotlin: тонкие UI-обёртки игр в TamagotchiActivity, PetPreviewView на Rust preview,
  PetOverlay рисует тело через sprite_body, кадры покоя решает Animator,
  PetService шлёт события в reactions, фразы выбирает Rust (Phrases.kt удалён).
- Unslop UI: sentence case заголовков, без восклицаний в текстах RU/EN, тёплый графит,
  радиусы кнопок 12dp, числа статов приглушены, шрифт кнопок игр 12sp, сетка отступов 8dp.
- Проверено на устройстве (com.clawd.pet.debug): превью, оверлей с бабблом, «Пары».
  R8 minifyReleaseWithR8 — SUCCESS. lintVital падает только на скачивании jar (сеть).

## Осталось до 50/50 (Rust prod 3 568 vs Kotlin 5 030; нужно ~730 строк чистого сдвига)
1. Мозг оверлея в Rust: stepGround/stepFly/stepFlee/stepHop/stepDissolve/stepTilt,
   tap-классификация и drag-физика из PetOverlay -> модуль overlay_brain с тестами;
   Kotlin остаётся окнами/рендером. Это самый большой оставшийся кусок (~600 строк Kotlin).
2. Sprite.kt (данные палитр/паттернов) можно удалить, оставив только Rust sprite_data;
   вызовы Sprite.* в MainActivity/TamagotchiActivity/Prefs/PetWidgetProvider
   заменить на RustCore-обёртки (~90 строк Kotlin минус).
3. Диалоговая кнопка «ЗАКРЫТЬ» всё ещё uppercase (стиль Material-диалога) — мелочь,
   правится стилем темы. Карточки «Пар» пока текстовые глифы, не пиксель-паттерны.

## Пересборка ядра
```powershell
./rust/build-android.ps1
cargo test --manifest-path rust/clawd-core/Cargo.toml
```