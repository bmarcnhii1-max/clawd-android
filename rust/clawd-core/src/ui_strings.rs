//! Таблицы UI-строк RU/EN (сгенерировано из бывшего I18n.kt, не править руками).

pub const RU_STRINGS: &[(&str, &str)] = &[
    ("language", "Язык"),
    ("size", "Размер"),
    ("color", "Окрас"),
    ("language_ru", "Рус"),
    ("language_en", "Eng"),
    ("wander", "Гуляет сам"),
    ("phrases", "Разговаривает"),
    ("gravity", "Гравитация"),
    ("dance", "Танцует под музыку"),
    ("sounds", "Звуки"),
    ("react_plug", "Радуется зарядке"),
    ("react_headset", "Реагирует на наушники"),
    ("time_greet", "Приветствует по времени суток"),
    ("react_notif", "Подпрыгивает от уведомлений"),
    ("sec_look", "Внешность"),
    ("sec_behavior", "Поведение"),
    ("sec_system", "Система и подсказки"),
    ("tamagotchi", "Тамагочи"),
    ("tg_mood", "Настроение"),
    ("tg_hunger", "Сытость"),
    ("tg_energy", "Бодрость"),
    ("tg_health", "Здоровье"),
    ("tg_feed", "Кормить"),
    ("tg_play", "Играть"),
    ("tg_sleep", "Спать"),
    ("tg_wake", "Разбудить"),
    ("tg_alive", "жив"),
    ("tg_asleep", "спит"),
    ("tg_life", "жизнь"),
    ("tg_dead", "Питомец ушёл. Код второй жизни знает админ…"),
    ("tg_code", "Код второй жизни"),
    ("tg_revive", "Оживить"),
    ("tg_revived", "Оживлён Жизнь %d"),
    ("tg_wrong", "Не тот код"),
    ("tg_hint", "Загадка: хэши лежат в Rust-ядре clawd-core в исходниках на GitHub - или спроси у админа."),
    ("tg_fine", "доволен"),
    ("tg_hungry", "голоден"),
    ("tg_sad", "грустит"),
    ("tg_tired", "устал"),
    ("tg_sick", "болеет"),
    ("tg_treat", "Лечить"),
    ("tg_treat_win", "Поправляется Здоровье +4"),
    ("tg_sleep_note", "спит, восполняет силы…"),
    ("tg_game_catch", "Догонялки"),
    ("tg_game_cups", "Напёрстки"),
    ("tg_game_simon", "Повтори"),
    ("tg_catch_rule", "Тапни по нему 6 раз за 12 секунд"),
    ("tg_catch_win", "Поймал Настроение +3"),
    ("tg_catch_lose", "Улизнул… Бодрость −1"),
    ("tg_catch_score", "Поймано: %d"),
    ("tg_cups_rule", "Под каким стаканом он спрятался?"),
    ("tg_cups_win", "Нашёл Сытость +3"),
    ("tg_cups_lose", "Мимо Он хихикает. Настроение −1"),
    ("tg_simon_rule", "Запомни порядок и повтори"),
    ("tg_simon_watch", "Смотри…"),
    ("tg_simon_you", "Твой ход"),
    ("tg_simon_win", "Отличная память Настроение +2, Бодрость +1"),
    ("tg_simon_lose", "Ошибся… попробуй ещё"),
    ("tg_close", "Закрыть"),
    ("tg_round", "Раунд %d"),
    ("tg_game_hold", "Тихий час"),
    ("tg_game_aim", "Меткий"),
    ("tg_game_beat", "В такт"),
    ("tg_game_moment", "Момент"),
    ("tg_game_mirror", "Зеркало"),
    ("tg_game_jump", "Прыжок"),
    ("tg_jump_rule", "Тапай, чтобы прыгать Победа — 6 препятствий."),
    ("tg_jump_score", "Пройдено: %d"),
    ("tg_jump_win", "Победа Настроение +3"),
    ("tg_jump_lose", "Упс Попробуй ещё"),
    ("tg_game_pairs", "Пары"),
    ("tg_pairs_rule", "Открывай по две карты и найди все 6 пар"),
    ("tg_pairs_moves", "Ходы: %d"),
    ("tg_pairs_win", "Все пары найдены Настроение +3"),
    ("tg_hold_rule", "Удерживай его 3 секунды, не отпускай"),
    ("tg_hold_win", "Уснул… Бодрость +3"),
    ("tg_hold_progress", "Тихо… %d%%"),
    ("tg_aim_rule", "Попади по огоньку 5 раз за 12 секунд"),
    ("tg_aim_win", "Метко Настроение +2"),
    ("tg_aim_lose", "Мимо… попробуй ещё"),
    ("tg_aim_score", "Попадания: %d"),
    ("tg_beat_rule", "Тапни, когда он самый большой Нужно 4 раза."),
    ("tg_beat_win", "В ритме Настроение +2, Бодрость +1"),
    ("tg_beat_lose", "Мимо ритма…"),
    ("tg_beat_score", "В такт: %d"),
    ("tg_moment_rule", "Жми «Хватай», когда ползунок в зелёной зоне"),
    ("tg_moment_btn", "Хватай"),
    ("tg_moment_win", "Вовремя Сытость +3"),
    ("tg_moment_lose", "Мимо Осталось попыток: %d"),
    ("tg_moment_fail", "Не вышло… в другой раз"),
    ("tg_mirror_rule", "Куда он наклонился? Жми стрелку Нужно 5 подряд."),
    ("tg_mirror_win", "Внимательный Настроение +2"),
    ("tg_mirror_combo", "Подряд: %d"),
    ("start", "Запустить питомца"),
    ("stop", "Спрятать питомца"),
    ("hide", "Спрятать"),
    ("show", "Показать"),
    ("running", "Clawd живёт поверх экрана"),
    ("paused", "Питомец спрятан"),
    ("started", "Питомец на экране"),
    ("hint", "Тапай, перетаскивай, гладь долгим тапом. Швырни — полетит."),
    ("subtitle", "1.5.0 · без интернета"),
    ("sleep", "Засыпает"),
    ("sleep_1m", "1 мин"),
    ("sleep_3m", "3 мин"),
    ("sleep_10m", "10 мин"),
    ("sleep_never", "никогда"),
    ("status_running", "● работает"),
    ("status_stopped", "○ спрятан"),
    ("reset_pos", "Сбросить позицию"),
    ("reset_done", "Позиция сброшена"),
    ("tips", "Подсказки:\n• тап — отпрыгивает, второй тап подряд — двойной прыжок\n• долгий тап — гладишь (сердечки)\n• резкий свайп — швыряешь через весь экран\n• 4 тапа — обижается, 8 тапов — уходит и прячется\n• без дела засыпает и испаряется на пиксели"),
    ("overlay_needed", "Разрешить поверх других окон"),
    ("overlay_ok", "Поверх окон: разрешено"),
    ("battery_needed", "Отключить оптимизацию батареи"),
    ("battery_ok", "Батарея: без ограничений"),
    ("no_internet", "Приложение ничего не отправляет и не просит сеть"),
    ("settings", "Настройки"),
    ("share", "Поделиться настройками"),
    ("wallpaper", "Окрас под обои"),
    ("wallpaper_done", "Окрас подобран под обои"),
    ("wallpaper_fail", "Не удалось прочитать обои"),
];

pub const EN_STRINGS: &[(&str, &str)] = &[
    ("language", "Language"),
    ("size", "Size"),
    ("color", "Color"),
    ("language_ru", "Ru"),
    ("language_en", "En"),
    ("wander", "Wanders around"),
    ("phrases", "Talks"),
    ("gravity", "Gravity"),
    ("dance", "Dances to music"),
    ("sounds", "Sounds"),
    ("react_plug", "Gets excited about charging"),
    ("react_headset", "Reacts to headphones"),
    ("time_greet", "Greets by time of day"),
    ("react_notif", "Startles at notifications"),
    ("sec_look", "Look"),
    ("sec_behavior", "Behavior"),
    ("sec_system", "System & tips"),
    ("tamagotchi", "Tamagotchi"),
    ("tg_mood", "Mood"),
    ("tg_hunger", "Food"),
    ("tg_energy", "Energy"),
    ("tg_health", "Health"),
    ("tg_feed", "Feed"),
    ("tg_play", "Play"),
    ("tg_sleep", "Sleep"),
    ("tg_wake", "Wake"),
    ("tg_alive", "alive"),
    ("tg_asleep", "asleep"),
    ("tg_life", "life"),
    ("tg_dead", "The pet is gone. The admin knows the code for a second life…"),
    ("tg_code", "Second-life code"),
    ("tg_revive", "Revive"),
    ("tg_revived", "Revived Life %d"),
    ("tg_wrong", "Wrong code"),
    ("tg_hint", "The riddle: the hashes live in the Rust core (clawd-core) on GitHub - or ask the admin."),
    ("tg_fine", "feeling fine"),
    ("tg_hungry", "hungry"),
    ("tg_sad", "sad"),
    ("tg_tired", "tired"),
    ("tg_sick", "sick"),
    ("tg_treat", "Treat"),
    ("tg_treat_win", "Recovering Health +4"),
    ("tg_sleep_note", "sleeping, regaining energy…"),
    ("tg_game_catch", "Catch me"),
    ("tg_game_cups", "Cups"),
    ("tg_game_simon", "Repeat"),
    ("tg_catch_rule", "Tap him 6 times in 12 seconds"),
    ("tg_catch_win", "Caught Mood +3"),
    ("tg_catch_lose", "Slipped away… Energy −1"),
    ("tg_catch_score", "Caught: %d"),
    ("tg_cups_rule", "Which cup is he hiding under?"),
    ("tg_cups_win", "Found Food +3"),
    ("tg_cups_lose", "Miss He's giggling. Mood −1"),
    ("tg_simon_rule", "Watch the order, then repeat it"),
    ("tg_simon_watch", "Watch…"),
    ("tg_simon_you", "Your turn"),
    ("tg_simon_win", "Great memory Mood +2, Energy +1"),
    ("tg_simon_lose", "Wrong… try again"),
    ("tg_close", "Close"),
    ("tg_round", "Round %d"),
    ("tg_game_hold", "Quiet time"),
    ("tg_game_aim", "Sharp shot"),
    ("tg_game_beat", "On beat"),
    ("tg_game_moment", "Moment"),
    ("tg_game_mirror", "Mirror"),
    ("tg_game_jump", "Jump"),
    ("tg_jump_rule", "Tap to jump Win: clear 6 obstacles."),
    ("tg_jump_score", "Cleared: %d"),
    ("tg_jump_win", "You win Mood +3"),
    ("tg_jump_lose", "Oops Try again"),
    ("tg_game_pairs", "Pairs"),
    ("tg_pairs_rule", "Flip two cards and find all 6 pairs"),
    ("tg_pairs_moves", "Moves: %d"),
    ("tg_pairs_win", "All pairs found Mood +3"),
    ("tg_hold_rule", "Hold him for 3 seconds, don't let go"),
    ("tg_hold_win", "Asleep… Energy +3"),
    ("tg_hold_progress", "Shh… %d%%"),
    ("tg_aim_rule", "Hit the spark 5 times in 12 seconds"),
    ("tg_aim_win", "Sharp Mood +2"),
    ("tg_aim_lose", "Missed… try again"),
    ("tg_aim_score", "Hits: %d"),
    ("tg_beat_rule", "Tap when he's at his biggest 4 times."),
    ("tg_beat_win", "In rhythm Mood +2, Energy +1"),
    ("tg_beat_lose", "Off beat…"),
    ("tg_beat_score", "On beat: %d"),
    ("tg_moment_rule", "Hit «Catch» when the slider is in the green"),
    ("tg_moment_btn", "Catch"),
    ("tg_moment_win", "In time Food +3"),
    ("tg_moment_lose", "Miss Tries left: %d"),
    ("tg_moment_fail", "No luck… next time"),
    ("tg_mirror_rule", "Which way did he lean? Tap the arrow 5 in a row."),
    ("tg_mirror_win", "Attentive Mood +2"),
    ("tg_mirror_combo", "Streak: %d"),
    ("start", "Start pet"),
    ("stop", "Hide pet"),
    ("hide", "Hide"),
    ("show", "Show"),
    ("running", "Clawd lives on top of your screen"),
    ("paused", "Pet is hidden"),
    ("started", "Pet is on the screen"),
    ("hint", "Tap, drag, pet with a long press. Fling it and it flies."),
    ("subtitle", "1.5.0 · no internet"),
    ("sleep", "Falls asleep"),
    ("sleep_1m", "1 min"),
    ("sleep_3m", "3 min"),
    ("sleep_10m", "10 min"),
    ("sleep_never", "never"),
    ("status_running", "● running"),
    ("status_stopped", "○ hidden"),
    ("reset_pos", "Reset position"),
    ("reset_done", "Position reset"),
    ("tips", "Tips:\n• tap — it hops, a second tap in a row is a double jump\n• long press — pet it (hearts)\n• fast swipe — fling it across the screen\n• 4 taps — offended, 8 taps — it leaves and hides\n• idle too long and it falls asleep, evaporating into pixels"),
    ("overlay_needed", "Allow display over other apps"),
    ("overlay_ok", "Over apps: allowed"),
    ("battery_needed", "Disable battery optimization"),
    ("battery_ok", "Battery: unrestricted"),
    ("no_internet", "The app sends nothing and never asks for network"),
    ("settings", "Settings"),
    ("share", "Share settings"),
    ("wallpaper", "Match wallpaper"),
    ("wallpaper_done", "Color matched to wallpaper"),
    ("wallpaper_fail", "Could not read wallpaper"),
];

pub const RU_LISTS: &[(&str, &[&str])] = &[
    ("sizes", &["Кроха", "Мал", "Сред", "Бол"]),
    ("colors", &["Оранжевый", "Мятный", "Лавандовый", "Небесный", "Розовый", "Графит", "Терракот", "Морская волна", "Магма"]),
];

pub const EN_LISTS: &[(&str, &[&str])] = &[
    ("sizes", &["XS", "S", "M", "L"]),
    ("colors", &["Orange", "Mint", "Lavender", "Sky", "Pink", "Graphite", "Terracotta", "Teal", "Magma"]),
];

// Строки интерфейса RU/EN: единственная копия данных интерфейса.
// Kotlin-обёртка I18n читает отсюда через FFI (ui_entries).

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct UiEntry {
    pub key: String,
    /// Значение для строковых ключей; пусто у списочных.
    pub value: String,
    /// Элементы для списочных ключей (`sizes`, `colors`); пусто у строковых.
    pub items: Vec<String>,
}

fn table(lang: &str) -> (&'static [(&'static str, &'static str)], &'static [(&'static str, &'static [&'static str])]) {
    if lang == "en" {
        (EN_STRINGS, EN_LISTS)
    } else {
        (RU_STRINGS, RU_LISTS)
    }
}

/// Все записи локали: порядок как в таблицах, неизвестный язык -> RU.
pub fn entries(lang: &str) -> Vec<UiEntry> {
    let (strings, lists) = table(lang);
    let mut out: Vec<UiEntry> = strings
        .iter()
        .map(|(k, v)| UiEntry { key: (*k).to_string(), value: (*v).to_string(), items: Vec::new() })
        .collect();
    for (k, items) in lists {
        out.push(UiEntry {
            key: (*k).to_string(),
            value: String::new(),
            items: items.iter().map(|s| (*s).to_string()).collect(),
        });
    }
    out
}

pub fn text(lang: &str, key: &str) -> Option<&'static str> {
    let (strings, _) = table(lang);
    strings.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

pub fn list(lang: &str, key: &str) -> Option<&'static [&'static str]> {
    let (_, lists) = table(lang);
    lists.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ru_en_key_parity() {
        let mut ru: Vec<&str> = RU_STRINGS.iter().map(|(k, _)| *k).collect();
        let mut en: Vec<&str> = EN_STRINGS.iter().map(|(k, _)| *k).collect();
        ru.sort();
        en.sort();
        assert_eq!(ru, en, "RU/EN UI string keys must stay in parity");
        let mut rul: Vec<&str> = RU_LISTS.iter().map(|(k, _)| *k).collect();
        let mut enl: Vec<&str> = EN_LISTS.iter().map(|(k, _)| *k).collect();
        rul.sort();
        enl.sort();
        assert_eq!(rul, enl);
    }

    #[test]
    fn lists_have_expected_shapes() {
        assert_eq!(list("ru", "sizes").map(|v| v.len()), Some(4));
        assert_eq!(list("en", "sizes").map(|v| v.len()), Some(4));
        assert_eq!(list("ru", "colors").map(|v| v.len()), Some(9));
        assert_eq!(list("en", "colors").map(|v| v.len()), Some(9));
    }

    #[test]
    fn unknown_lang_falls_back_to_ru() {
        assert_eq!(text("xx", "subtitle"), text("ru", "subtitle"));
        assert!(text("ru", "subtitle").unwrap().starts_with("1.5.0"));
    }

    #[test]
    fn entries_carry_types() {
        let es = entries("en");
        let sizes = es.iter().find(|e| e.key == "sizes").expect("sizes entry");
        assert_eq!(sizes.items.len(), 4);
        assert!(sizes.value.is_empty());
        let sub = es.iter().find(|e| e.key == "subtitle").expect("subtitle entry");
        assert!(sub.items.is_empty());
        assert!(!sub.value.is_empty());
    }
}