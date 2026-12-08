//! Порт Tg.kt: затухание статов тамагочи по реальному времени.

pub const MAX: i32 = 10;
pub const DECAY_MS: i64 = 20 * 60_000;
pub const SLEEP_REGEN_MS: i64 = 12 * 60_000;
/// Сутки без ухода — всё в ноль, даже во сне.
pub const NEGLECT_MS: i64 = 24 * 60_000 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TgState {
    pub hunger: i32,
    pub mood: i32,
    pub energy: i32,
    pub health: i32,
    pub sleeping: bool,
    pub alive: bool,
    pub updated_at: i64,
    pub last_care: i64,
}

impl TgState {
    /// Худший показатель — им определяется «настроение» питомца в оверлее.
    pub fn worst(&self) -> i32 {
        self.hunger.min(self.mood).min(self.energy).min(self.health)
    }
}

/// Порт `Tg.applyDecay` со всеми исходными ветками и округлениями.
pub fn apply_decay(state: &mut TgState, now: i64) {
    let stored = state.updated_at;
    if stored == 0 {
        state.updated_at = now;
        return;
    }
    if !state.alive {
        return;
    }
    let mut last_care = state.last_care;
    if last_care == 0 {
        // Миграция старых сохранений: отсчёт с этого момента, без казни.
        last_care = now;
    }
    let mut hunger = state.hunger;
    let mut mood = state.mood;
    let mut energy = state.energy;
    let mut health = state.health;
    let mut sleeping = state.sleeping;
    let alive = true;
    let mut updated_at = stored;

    if now - last_care > NEGLECT_MS {
        hunger = 0;
        mood = 0;
        energy = 0;
        sleeping = false;
        updated_at = now;
    }
    let mut elapsed = now - stored;
    if elapsed < 0 {
        // Часы перевели назад — начинаем отсчёт заново.
        updated_at = now;
        elapsed = 0;
    }
    if sleeping {
        if energy >= MAX {
            // Спит с полной бодростью: не восполняем и не будим.
            updated_at = now;
        } else {
            let regen = (elapsed / SLEEP_REGEN_MS) as i32;
            if regen > 0 {
                energy = (energy + regen).min(MAX);
                // Сон лечит вдвое медленнее, округление вверх.
                health = (health + (regen + 1) / 2).min(MAX);
                if energy >= MAX {
                    sleeping = false;
                }
                // Списываем только потраченное, остаток не сгорает.
                updated_at = stored + regen as i64 * SLEEP_REGEN_MS;
            }
        }
    } else {
        let lost = (elapsed / DECAY_MS) as i32;
        if lost > 0 {
            hunger -= lost;
            // Пока болеет — настроение тает вдвое быстрее.
            mood -= if health <= 3 { lost * 2 } else { lost };
            energy -= lost;
            // Голод бьёт по здоровью, сытая жизнь лечит.
            if hunger <= 0 {
                health -= lost;
            } else if hunger >= 7 && energy >= 7 {
                health += lost;
            }
            updated_at = stored + lost as i64 * DECAY_MS;
        }
    }
    hunger = hunger.clamp(0, MAX);
    mood = mood.clamp(0, MAX);
    energy = energy.clamp(0, MAX);
    health = health.clamp(0, MAX);
    // Смерть — от полного запустения или голодной смерти при нулевом здоровье.
    let mut alive = alive;
    if alive && ((hunger <= 0 && mood <= 0 && energy <= 0) || (hunger <= 0 && health <= 0)) {
        alive = false;
        sleeping = false;
        updated_at = now;
    }
    state.hunger = hunger;
    state.mood = mood;
    state.energy = energy;
    state.health = health;
    state.sleeping = sleeping;
    state.alive = alive;
    state.updated_at = updated_at;
    state.last_care = last_care;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pet() -> TgState {
        TgState {
            hunger: 10, mood: 10, energy: 10, health: 10,
            sleeping: false, alive: true, updated_at: 1_000_000, last_care: 1_000_000,
        }
    }

    #[test]
    fn awake_decays_hunger_mood_energy_after_20_minutes() {
        let mut s = pet();
        apply_decay(&mut s, 1_000_000 + DECAY_MS);
        assert_eq!((s.hunger, s.mood, s.energy), (9, 9, 9));
        assert_eq!(s.updated_at, 1_000_000 + DECAY_MS);
    }

    #[test]
    fn zero_updated_at_is_initialized_without_decay() {
        let mut s = pet();
        s.updated_at = 0;
        apply_decay(&mut s, 555_000);
        assert_eq!(s.updated_at, 555_000);
        assert_eq!((s.hunger, s.mood, s.energy, s.health), (10, 10, 10, 10));
    }

    #[test]
    fn dead_pet_is_not_decayed() {
        let mut s = pet();
        s.alive = false;
        let before = s.clone();
        apply_decay(&mut s, 9_999_999);
        assert_eq!(s, before);
    }

    #[test]
    fn missing_last_care_migrates_to_now_and_is_persisted() {
        let mut s = pet();
        s.last_care = 0;
        apply_decay(&mut s, 1_300_000);
        assert_eq!(s.last_care, 1_300_000);
        assert_eq!(s.hunger, 10);
    }

    #[test]
    fn neglect_24h_kills_even_with_health() {
        let mut s = pet();
        s.sleeping = true;
        s.last_care = 1_000_000;
        apply_decay(&mut s, 1_000_000 + NEGLECT_MS + 1);
        assert_eq!((s.hunger, s.mood, s.energy), (0, 0, 0));
        assert!(!s.sleeping);
        assert!(!s.alive);
    }

    #[test]
    fn clock_going_back_resets_countdown_without_decay() {
        let mut s = pet();
        s.updated_at = 2_000_000;
        apply_decay(&mut s, 1_500_000);
        assert_eq!(s.updated_at, 1_500_000);
        assert_eq!((s.hunger, s.mood, s.energy, s.health), (10, 10, 10, 10));
    }

    #[test]
    fn sleep_regenerates_energy_and_half_health() {
        let mut s = pet();
        s.sleeping = true;
        s.energy = 2;
        s.health = 0;
        apply_decay(&mut s, 1_000_000 + SLEEP_REGEN_MS);
        assert_eq!((s.energy, s.health), (3, 1));
        assert!(s.sleeping);
        assert_eq!(s.updated_at, 1_000_000 + SLEEP_REGEN_MS);
    }

    #[test]
    fn sleep_remainder_minutes_are_not_lost() {
        let mut s = pet();
        s.sleeping = true;
        s.energy = 2;
        s.health = 0;
        apply_decay(&mut s, 1_000_000 + SLEEP_REGEN_MS * 2 + 5_000);
        assert_eq!((s.energy, s.health), (4, 1));
        assert_eq!(s.updated_at, 1_000_000 + SLEEP_REGEN_MS * 2);
    }

    #[test]
    fn sleep_with_full_energy_only_refreshes_timestamp() {
        let mut s = pet();
        s.sleeping = true;
        apply_decay(&mut s, 1_060_000);
        assert_eq!(s.energy, 10);
        assert!(s.sleeping);
        assert_eq!(s.updated_at, 1_060_000);
    }

    #[test]
    fn waking_when_energy_reaches_max() {
        let mut s = pet();
        s.sleeping = true;
        s.energy = 9;
        apply_decay(&mut s, 1_000_000 + SLEEP_REGEN_MS);
        assert_eq!(s.energy, 10);
        assert!(!s.sleeping);
    }

    #[test]
    fn sickness_doubles_mood_loss() {
        let mut s = pet();
        s.health = 2;
        apply_decay(&mut s, 1_000_000 + DECAY_MS);
        assert_eq!(s.mood, 8);
    }

    #[test]
    fn starvation_damages_health() {
        let mut s = pet();
        s.hunger = 0;
        s.mood = 5;
        s.energy = 5;
        s.health = 5;
        apply_decay(&mut s, 1_000_000 + DECAY_MS);
        assert_eq!(s.hunger, 0);
        assert_eq!(s.health, 4);
    }

    #[test]
    fn well_fed_pet_recovers_health() {
        let mut s = pet();
        s.health = 5;
        apply_decay(&mut s, 1_000_000 + DECAY_MS);
        assert_eq!(s.health, 6);
    }

    #[test]
    fn death_when_hunger_mood_energy_all_zero() {
        let mut s = pet();
        s.hunger = 0; s.mood = 0; s.energy = 0;
        apply_decay(&mut s, 1_000_000 + DECAY_MS);
        assert!(!s.alive);
    }

    #[test]
    fn death_when_hunger_and_health_zero() {
        let mut s = pet();
        s.hunger = 0; s.health = 0; s.mood = 5; s.energy = 5;
        apply_decay(&mut s, 1_000_000 + DECAY_MS);
        assert!(!s.alive);
    }

    #[test]
    fn values_are_clamped_to_0_10() {
        let mut s = pet();
        s.hunger = 1; s.mood = 1; s.energy = 1; s.health = 9;
        apply_decay(&mut s, 1_000_000 + DECAY_MS * 5);
        assert_eq!((s.hunger, s.mood, s.energy), (0, 0, 0));
        assert!(s.health <= MAX);
    }
}
