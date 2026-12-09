# Прогресс: Rust + unslop UI

База: Rust prod ~800, Kotlin hand 5 144 (1:6,5). Цель: Rust >= Kotlin.

- [x] Шаг 1: логика 8 старых игр -> Rust + UI переподключён (все 10 игр на ядре)
- [x] Шаг 2: геометрия тела и превью -> Rust (sprite_body, preview). Мозг оверлея (step*/touch) остался в Kotlin — см. HANDOFF
- [x] Шаг 3: TG actions, фразы, WallpaperPalette, PetSounds -> Rust
- [x] Шаг 4: Animator/Reactions экспортированы и подключены в PetOverlay/PetService
- [x] Шаг 5: unslop UI-проход (копирайтинг, регистр заголовков, тёплый графит, радиусы, сетка)
- [x] Шаг 6: cargo test (215), assembleDebug, R8 minify, устройство (превью/оверлей/Пары)

Итог и остаток до 50/50: rust/HANDOFF.md