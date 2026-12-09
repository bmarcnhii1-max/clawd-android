# Прогресс: Rust 50/50 + unslop UI

База (боевой код, без тестов): Rust ~800 строк, рукописный Kotlin 5 144 строки (1:6,5).
Цель: перенести ~2 000 строк логики из Kotlin в Rust → Rust >= Kotlin.

- [ ] Шаг 1: логика 8 старых игр -> Rust (catch, cups, simon, hold, aim, beat, moment, mirror) + переподключение UI
- [ ] Шаг 2: геометрия спрайта/частицы PetOverlay + PetPreviewView -> Rust (команды рисования), Kotlin только Canvas
- [ ] Шаг 3: TG actions, фразы, WallpaperPalette, PetSounds -> Rust
- [ ] Шаг 4: экспортировать Animator/Reactions в FFI, подключить в PetOverlay/PetService (HANDOFF)
- [ ] Шаг 5: unslop UI-проход по audit.md (spacing/color/type/copy/details)
- [ ] Шаг 6: cargo test, assembleDebug, проверка на устройстве, замер соотношения, вливание в main

Аудит и направление: unslop-audit/audit.md