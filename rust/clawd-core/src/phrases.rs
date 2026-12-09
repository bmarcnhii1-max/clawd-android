//! Реплики питомца: все фразы Phrases.kt и выбор реплики как в оверлее.
//!
//! Данные перенесены дословно из Phrases.kt (RU:3-45, EN:47-85),
//! включая запасной язык: get в Phrases.kt:86-89 отдаёт EN только для
//! lang == "en", все остальные значения получают RU.
//!
//! Выбор реплики: Phrases.kt хранит только данные, а выбирает
//! PetOverlay.say (PetOverlay.kt:967-973) — случайный элемент списка
//! категории, None для неизвестной категории и пустого списка.
//! Здесь случайность заменена переданным seed (crate::rng::Rng),
//! чтобы выбор был чистой функцией.
//!
//! Жалоба по худшему стату: PetService.kt:91-96 раз в минуту, при живом
//! питомце и худшем стате не выше 2, с шансом 35% говорит "care".
//! Напоминания "remind" (PetService.kt:101-107) идут по таймеру раз в
//! полчаса без проверки статов, поэтому таймер остаётся у вызывающего
//! кода, а здесь есть только выбор фразы remind_phrase.
//! Условий по часу суток в Kotlin нет, поэтому входа hour здесь нет.
//! Гейты показа пузыря (настройка фраз, скрытость, экран) также остаются
//! у вызывающего кода, как в PetOverlay.kt:968 и PetService.kt:93,103.

use crate::rng::Rng;

pub const RU_HELLO: &[&str] = &["Привет!", "Я Clawd!", "О, это ты!"];
pub const RU_IDLE: &[&str] = &[
    "Чем помочь?",
    "Хм…",
    "Думаю…",
    "Можно я тут посижу?",
    "Ты молодец!",
    "Не забудь попить воды",
    "Пип-пип!",
    "*оглядывается*",
    "Пишу код… шучу",
];
pub const RU_TAP: &[&str] = &["Ой!", "Эй!", "Чего?", "Я тут!", "Хи!"];
pub const RU_ANNOYED: &[&str] = &["Хватит тыкать!", "Щекотно же!", "Ну всё, обиделся", "Эй, полегче!"];
pub const RU_PET: &[&str] = &["Мрр…", "Ещё!", "Приятно ♥", "Хи-хи", "Лучший день!", "♥♥♥"];
pub const RU_DRAG: &[&str] = &["Ааа!", "Куда мы?", "Поставь меня!"];
pub const RU_THROW: &[&str] = &["Уиии!", "Я лечу!", "Ваааа!"];
pub const RU_DIZZY: &[&str] = &["Голова кружится…", "@_@", "Где я?"];
pub const RU_WAKE: &[&str] = &["А? Что?", "Я не спал!", "*зевает*"];
pub const RU_DREAM: &[&str] = &[
    "Мне снится море из пикселей…",
    "А во сне я умею летать.",
    "Снится, будто я — большой кот.",
    "Вижу во сне бесконечный понедельник…",
    "Кто-то гладит меня по голове…",
    "Вижу гору вкусных пикселей.",
    "Снится тёплый коврик и много места.",
    "А если я — просто сон?..",
];
pub const RU_JUMP: &[&str] = &["Хоп!", "Йе!", "Ура!"];
pub const RU_DANCE: &[&str] = &["Найс бит!", "Оооо, вайб!", "Погнали!", "Ну-ка, потанцуем!", "Это мой трек!"];
pub const RU_FLEE: &[&str] = &["Всё, ухожу!", "Хватит меня тыкать!", "Пока-пока!", "Я больше не хочу!"];
pub const RU_SLEEP: &[&str] = &["Ухожу в сон…", "Спокойной ночи!", "*испаряюсь*"];
pub const RU_BACK: &[&str] = &["Я вернулся!", "Скучал…", "Снова тут!"];
pub const RU_WAVE: &[&str] = &["Привет-привет!", "Помахал!", "Эй, смотри!"];
pub const RU_CARE: &[&str] = &["Я голодный…", "Покорми меня!", "Поиграй со мной…", "Мне одиноко…"];
pub const RU_REMIND: &[&str] = &["Попей воды!", "Разомнись немного", "Отдых для глаз!", "Сядь ровно!", "Не забудь поесть"];
pub const RU_SHAKE: &[&str] = &["Ой-ой-ой!", "Землетрясение!", "Ааа, держусь!", "Что это было?!"];

pub const EN_HELLO: &[&str] = &["Hi!", "I'm Clawd!", "Oh, it's you!"];
pub const EN_IDLE: &[&str] = &[
    "Need help?",
    "Hmm…",
    "Thinking…",
    "Mind if I sit here?",
    "You're doing great!",
    "Don't forget to drink water",
    "Beep-boop!",
    "*looks around*",
    "Writing code… just kidding",
];
pub const EN_TAP: &[&str] = &["Ow!", "Hey!", "What?", "I'm here!", "Hehe!"];
pub const EN_ANNOYED: &[&str] = &["Stop poking me!", "That tickles!", "Fine, I'm offended", "Hey, easy!"];
pub const EN_PET: &[&str] = &["Purr…", "More!", "That feels nice ♥", "Hehe", "Best day ever!", "♥♥♥"];
pub const EN_DRAG: &[&str] = &["Whoa!", "Where are we going?", "Put me down!"];
pub const EN_THROW: &[&str] = &["Wheee!", "I'm flying!", "Ahhh!"];
pub const EN_DIZZY: &[&str] = &["My head is spinning…", "@_@", "Where am I?"];
pub const EN_WAKE: &[&str] = &["Huh? What?", "I wasn't sleeping!", "*yawns*"];
pub const EN_DREAM: &[&str] = &[
    "I dream of a sea of pixels…",
    "In my dream, I can fly.",
    "I dream I'm a big cat.",
    "Dreaming of an endless Monday…",
    "Someone is petting my head…",
    "I see a mountain of tasty pixels.",
    "Dreaming of a warm rug and lots of space.",
    "What if I'm just a dream?..",
];
pub const EN_JUMP: &[&str] = &["Hop!", "Yay!", "Woohoo!"];
pub const EN_DANCE: &[&str] = &["Nice beat!", "This is my jam!", "Let's go!", "Dance time!", "Love this track!"];
pub const EN_FLEE: &[&str] = &["OK, I'm leaving!", "Enough poking me!", "Bye-bye!", "I don't want this!"];
pub const EN_SLEEP: &[&str] = &["Falling asleep…", "Good night!", "*evaporates*"];
pub const EN_BACK: &[&str] = &["I'm back!", "Miss me?", "Here again!"];
pub const EN_WAVE: &[&str] = &["Hi-hi!", "Waved!", "Hey, look!"];
pub const EN_CARE: &[&str] = &["I'm hungry…", "Feed me!", "Play with me…", "I'm lonely…"];
pub const EN_REMIND: &[&str] = &["Drink some water!", "Stretch a bit", "Rest your eyes", "Sit up straight!", "Don't skip lunch"];
pub const EN_SHAKE: &[&str] = &["Whoa-whoa-whoa!", "Earthquake!", "Ahh, holding on!", "What was that?!"];

/// Все ключи категорий из карт RU и EN в Phrases.kt (одинаковый набор).
pub const CATEGORIES: &[&str] = &[
    "hello", "idle", "tap", "annoyed", "pet", "drag", "throw", "dizzy",
    "wake", "dream", "jump", "dance", "flee", "sleep", "back", "wave",
    "care", "remind", "shake",
];

/// Худший стат не выше этого значения — повод пожаловаться (PetService.kt:94).
pub const CARE_WORST_MAX: i32 = 2;
/// Шанс жалобы в процентах: Random.nextFloat() < 0.35f (PetService.kt:94).
pub const CARE_CHANCE_PERCENT: u64 = 35;

/// Список фраз категории для языка. Порт Phrases.get (Phrases.kt:86-89):
/// "en" даёт EN, любое другое значение — RU. Неизвестная категория — None,
/// как ветка ?: return в PetOverlay.kt:969.
pub fn phrases_for(lang: &str, category: &str) -> Option<&'static [&'static str]> {
    let phrases: &'static [&'static str] = match category {
        "hello" => if lang == "en" { EN_HELLO } else { RU_HELLO },
        "idle" => if lang == "en" { EN_IDLE } else { RU_IDLE },
        "tap" => if lang == "en" { EN_TAP } else { RU_TAP },
        "annoyed" => if lang == "en" { EN_ANNOYED } else { RU_ANNOYED },
        "pet" => if lang == "en" { EN_PET } else { RU_PET },
        "drag" => if lang == "en" { EN_DRAG } else { RU_DRAG },
        "throw" => if lang == "en" { EN_THROW } else { RU_THROW },
        "dizzy" => if lang == "en" { EN_DIZZY } else { RU_DIZZY },
        "wake" => if lang == "en" { EN_WAKE } else { RU_WAKE },
        "dream" => if lang == "en" { EN_DREAM } else { RU_DREAM },
        "jump" => if lang == "en" { EN_JUMP } else { RU_JUMP },
        "dance" => if lang == "en" { EN_DANCE } else { RU_DANCE },
        "flee" => if lang == "en" { EN_FLEE } else { RU_FLEE },
        "sleep" => if lang == "en" { EN_SLEEP } else { RU_SLEEP },
        "back" => if lang == "en" { EN_BACK } else { RU_BACK },
        "wave" => if lang == "en" { EN_WAVE } else { RU_WAVE },
        "care" => if lang == "en" { EN_CARE } else { RU_CARE },
        "remind" => if lang == "en" { EN_REMIND } else { RU_REMIND },
        "shake" => if lang == "en" { EN_SHAKE } else { RU_SHAKE },
        _ => return None,
    };
    if phrases.is_empty() {
        None
    } else {
        Some(phrases)
    }
}

/// Один элемент списка по seed: аналог options[random.nextInt(size)]
/// из PetOverlay.kt:971, но детерминированно через Rng. Пустой список — None.
pub fn pick<'a>(options: &[&'a str], seed: u64) -> Option<&'a str> {
    if options.is_empty() {
        return None;
    }
    let index = Rng::new(seed).below(options.len() as u64) as usize;
    options.get(index).copied()
}

/// Реплика категории для языка по seed. Неизвестная категория — None.
pub fn pick_phrase(lang: &str, category: &str, seed: u64) -> Option<&'static str> {
    pick(phrases_for(lang, category)?, seed)
}

/// Реплика категории для языка по явному индексу без приведения по модулю:
/// индекс за пределами списка — None. Неизвестная категория — None.
pub fn phrase_at(lang: &str, category: &str, index: usize) -> Option<&'static str> {
    phrases_for(lang, category)?.get(index).copied()
}

/// Гейт жалобы "care" из PetService.kt:93-94 без гейтов показа пузыря
/// (hidden/phrases проверяет вызывающий код): живой питомец, худший
/// стат не выше CARE_WORST_MAX и бросок ниже CARE_CHANCE_PERCENT.
pub fn should_say_care(worst: i32, alive: bool, seed: u64) -> bool {
    alive
        && worst <= CARE_WORST_MAX
        && Rng::new(seed).below(100) < CARE_CHANCE_PERCENT
}

/// Реплика "care", если сработал гейт should_say_care, иначе None.
/// Один поток Rng: первый бросок — гейт шанса, второй — выбор фразы,
/// как последовательные обращения к одному Random в Kotlin.
pub fn care_phrase(lang: &str, worst: i32, alive: bool, seed: u64) -> Option<&'static str> {
    if !alive || worst > CARE_WORST_MAX {
        return None;
    }
    let options = phrases_for(lang, "care")?;
    let mut rng = Rng::new(seed);
    if rng.below(100) >= CARE_CHANCE_PERCENT {
        return None;
    }
    let index = rng.below(options.len() as u64) as usize;
    options.get(index).copied()
}

/// Реплика "remind" по seed. Таймер раз в полчаса и гейты показа
/// остаются у вызывающего кода (PetService.kt:101-107).
pub fn remind_phrase(lang: &str, seed: u64) -> Option<&'static str> {
    pick_phrase(lang, "remind", seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Размеры списков в Phrases.kt: hello 3, idle 9, tap 5, annoyed 4,
    /// pet 6, drag 3, throw 3, dizzy 3, wake 3, dream 8, jump 3, dance 5,
    /// flee 4, sleep 3, back 3, wave 3, care 4, remind 5, shake 4.
    const EXPECTED_LENS: &[usize] = &[
        3, 9, 5, 4, 6, 3, 3, 3, 3, 8, 3, 5, 4, 3, 3, 3, 4, 5, 4,
    ];

    #[test]
    fn every_category_is_non_empty_in_both_locales_with_kotlin_sizes() {
        assert_eq!(CATEGORIES.len(), EXPECTED_LENS.len());
        for (category, expected) in CATEGORIES.iter().zip(EXPECTED_LENS) {
            for lang in ["ru", "en"] {
                let options = phrases_for(lang, category)
                    .unwrap_or_else(|| panic!("no {category} for {lang}"));
                assert_eq!(options.len(), *expected, "{lang}/{category}");
                assert!(!options.is_empty());
            }
        }
    }

    #[test]
    fn locale_fallback_matches_get_in_phrases_kt() {
        assert_eq!(phrases_for("en", "hello"), Some(EN_HELLO));
        assert_eq!(phrases_for("ru", "hello"), Some(RU_HELLO));
        assert_eq!(phrases_for("de", "hello"), Some(RU_HELLO));
        assert_eq!(phrases_for("", "hello"), Some(RU_HELLO));
    }

    #[test]
    fn unknown_category_returns_none() {
        assert_eq!(phrases_for("ru", "nope"), None);
        assert_eq!(pick_phrase("en", "nope", 1), None);
        assert_eq!(phrase_at("ru", "nope", 0), None);
    }

    #[test]
    fn selection_is_deterministic_for_a_seed() {
        let first = pick_phrase("ru", "idle", 42);
        let second = pick_phrase("ru", "idle", 42);
        assert_eq!(first, second);
        assert!(RU_IDLE.contains(&first.unwrap()));
        assert_eq!(pick_phrase("en", "dream", 7), pick_phrase("en", "dream", 7));
    }

    #[test]
    fn pick_always_lands_inside_the_list() {
        for seed in 0..200u64 {
            for lang in ["ru", "en"] {
                for category in CATEGORIES {
                    let chosen = pick_phrase(lang, category, seed)
                        .unwrap_or_else(|| panic!("no phrase {lang}/{category}"));
                    assert!(phrases_for(lang, category).unwrap().contains(&chosen));
                }
            }
        }
        assert_eq!(pick(&[], 1), None);
    }

    #[test]
    fn phrase_at_respects_bounds() {
        assert_eq!(phrase_at("ru", "hello", 0), Some("Привет!"));
        assert_eq!(phrase_at("ru", "hello", 2), Some("О, это ты!"));
        assert_eq!(phrase_at("ru", "hello", 3), None);
        assert_eq!(phrase_at("en", "hello", usize::MAX), None);
    }

    #[test]
    fn care_phrase_needs_low_worst_stat_and_living_pet() {
        for seed in 0..200u64 {
            assert_eq!(care_phrase("ru", 3, true, seed), None);
            assert_eq!(care_phrase("ru", 0, false, seed), None);
        }
        // Детерминированно ищем seed, на котором гейт шанса PetService.kt:94 открыт.
        let seed = (0..1000u64).find(|s| should_say_care(CARE_WORST_MAX, true, *s)).unwrap();
        let phrase = care_phrase("ru", CARE_WORST_MAX, true, seed).unwrap();
        assert!(RU_CARE.contains(&phrase));
        let phrase_en = care_phrase("en", 0, true, seed).unwrap();
        assert!(EN_CARE.contains(&phrase_en));
    }

    #[test]
    fn care_gate_and_phrase_agree_on_the_same_seed() {
        for seed in 0..200u64 {
            for worst in [0, 2, 3, 10] {
                assert_eq!(
                    care_phrase("ru", worst, true, seed).is_some(),
                    should_say_care(worst, true, seed),
                    "seed {seed} worst {worst}"
                );
            }
        }
    }

    #[test]
    fn remind_phrase_comes_from_the_remind_list() {
        for seed in [0u64, 1, 42, 999] {
            assert!(RU_REMIND.contains(&remind_phrase("ru", seed).unwrap()));
            assert!(EN_REMIND.contains(&remind_phrase("en", seed).unwrap()));
        }
    }
}