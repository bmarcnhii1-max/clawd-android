//! Действия ухода за тамагочи: кормление, игра, лечение, сон.
//!
//! Порт act(kind) из TamagotchiActivity.kt:179-216. Статусные эффекты
//! и правила меток времени повторяют Kotlin один в один; разбиение
//! всплесков частиц, звуков и тостов остаётся на стороне Kotlin.
//! Затухание перед действием (applyDecay в TamagotchiActivity.kt:181)
//! здесь не вызывается: вызывающий код сначала применяет tg::apply_decay.

use crate::tg::{TgState, MAX};

/// Действие кнопки ухода. Соответствует строковым kind в Kotlin:
/// "feed", "play", "treat", "sleep" (TamagotchiActivity.kt:192-214).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TgAction {
    Feed,
    Play,
    Treat,
    SleepToggle,
}

/// Применяет действие ухода к состоянию питомца.
///
/// Метки времени (TamagotchiActivity.kt:186-191): каждое действие ставит
/// updated_at = now_ms; кормление, игра и лечение дополнительно ставят
/// last_care = now_ms, а переключение сна last_care не трогает, чтобы
/// сон сам по себе не откладывал смерть от 24ч neglect-таймера.
/// Мёртвый питомец не меняется (TamagotchiActivity.kt:180).
pub fn apply_action(state: &mut TgState, action: TgAction, now_ms: i64) {
    if !state.alive {
        return;
    }
    state.updated_at = now_ms;
    match action {
        TgAction::Feed => {
            state.sleeping = false;
            state.hunger = (state.hunger + 3).min(MAX);
            state.energy = (state.energy - 1).max(0);
            state.last_care = now_ms;
        }
        TgAction::Play => {
            state.sleeping = false;
            state.mood = (state.mood + 3).min(MAX);
            state.energy = (state.energy - 1).max(0);
            state.hunger = (state.hunger - 1).max(0);
            state.last_care = now_ms;
        }
        TgAction::Treat => {
            state.sleeping = false;
            state.health = (state.health + 4).min(MAX);
            state.hunger = (state.hunger - 2).max(0);
            state.last_care = now_ms;
        }
        TgAction::SleepToggle => {
            state.sleeping = !state.sleeping;
        }
    }
}

/// Stat deltas for mini-game outcomes (ported from TamagotchiActivity finish/win/lose).
/// updated_at is intentionally untouched: Kotlin sites set tgUpdatedAt per game
/// (aim/beat/moment lose paths do not). Unknown game names are a no-op.
pub fn game_result(state: &mut TgState, game: &str, won: bool) {
    match (game, won) {
        ("catch", true) | ("jump", true) | ("pairs", true) => {
            state.energy = (state.energy - 1).max(0);
            state.mood = (state.mood + 3).min(MAX);
        }
        ("catch", false) | ("jump", false) => {
            state.energy = (state.energy - 1).max(0);
        }
        ("cups", true) => state.hunger = (state.hunger + 3).min(MAX),
        ("cups", false) => state.mood = (state.mood - 1).max(0),
        ("simon", true) | ("beat", true) => {
            state.mood = (state.mood + 2).min(MAX);
            state.energy = (state.energy + 1).min(MAX);
        }
        ("hold", true) => state.energy = (state.energy + 3).min(MAX),
        ("aim", true) | ("mirror", true) => state.mood = (state.mood + 2).min(MAX),
        ("moment", true) => state.hunger = (state.hunger + 3).min(MAX),
        _ => {}
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn pet() -> TgState {
        TgState {
            hunger: 5, mood: 5, energy: 5, health: 5,
            sleeping: true, alive: true, updated_at: 100, last_care: 100,
        }
    }

    const NOW: i64 = 999;

    #[test]
    fn feed_wakes_raises_hunger_costs_energy_and_updates_care() {
        let mut s = pet();
        apply_action(&mut s, TgAction::Feed, NOW);
        assert!(!s.sleeping);
        assert_eq!((s.hunger, s.energy), (8, 4));
        assert_eq!((s.mood, s.health), (5, 5));
        assert_eq!(s.updated_at, NOW);
        assert_eq!(s.last_care, NOW);
    }

    #[test]
    fn feed_caps_hunger_at_max_and_floors_energy_at_zero() {
        let mut s = pet();
        s.hunger = 9;
        s.energy = 0;
        apply_action(&mut s, TgAction::Feed, NOW);
        assert_eq!((s.hunger, s.energy), (MAX, 0));
    }

    #[test]
    fn play_wakes_raises_mood_costs_energy_and_hunger() {
        let mut s = pet();
        apply_action(&mut s, TgAction::Play, NOW);
        assert!(!s.sleeping);
        assert_eq!((s.mood, s.energy, s.hunger), (8, 4, 4));
        assert_eq!(s.health, 5);
        assert_eq!(s.updated_at, NOW);
        assert_eq!(s.last_care, NOW);
    }

    #[test]
    fn play_clamps_mood_energy_and_hunger() {
        let mut s = pet();
        s.mood = 9;
        s.energy = 0;
        s.hunger = 0;
        apply_action(&mut s, TgAction::Play, NOW);
        assert_eq!((s.mood, s.energy, s.hunger), (MAX, 0, 0));
    }

    #[test]
    fn treat_wakes_raises_health_costs_hunger() {
        let mut s = pet();
        apply_action(&mut s, TgAction::Treat, NOW);
        assert!(!s.sleeping);
        assert_eq!((s.health, s.hunger), (9, 3));
        assert_eq!((s.mood, s.energy), (5, 5));
        assert_eq!(s.updated_at, NOW);
        assert_eq!(s.last_care, NOW);
    }

    #[test]
    fn treat_caps_health_at_max_and_floors_hunger_at_zero() {
        let mut s = pet();
        s.health = 9;
        s.hunger = 1;
        apply_action(&mut s, TgAction::Treat, NOW);
        assert_eq!((s.health, s.hunger), (MAX, 0));
    }

    #[test]
    fn sleep_toggle_flips_sleeping_without_touching_stats_or_last_care() {
        let mut s = pet();
        s.sleeping = false;
        apply_action(&mut s, TgAction::SleepToggle, NOW);
        assert!(s.sleeping);
        assert_eq!((s.hunger, s.mood, s.energy, s.health), (5, 5, 5, 5));
        assert_eq!(s.updated_at, NOW);
        assert_eq!(s.last_care, 100);
    }

    #[test]
    fn sleep_toggle_twice_returns_to_awake_and_never_touches_last_care() {
        let mut s = pet();
        apply_action(&mut s, TgAction::SleepToggle, 200);
        assert!(!s.sleeping);
        apply_action(&mut s, TgAction::SleepToggle, 300);
        assert!(s.sleeping);
        assert_eq!(s.updated_at, 300);
        assert_eq!(s.last_care, 100);
    }

    #[test]
    fn dead_pet_ignores_every_action() {
        for action in [TgAction::Feed, TgAction::Play, TgAction::Treat, TgAction::SleepToggle] {
            let mut s = pet();
            s.alive = false;
            let before = s.clone();
            apply_action(&mut s, action, NOW);
            assert_eq!(s, before);
        }
    }
}