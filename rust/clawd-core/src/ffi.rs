//! UniFFI-граница: Kotlin видит только эти типы и функции.

use crate::tg::{self, TgState};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TgSnapshot {
    pub hunger: i32,
    pub mood: i32,
    pub energy: i32,
    pub health: i32,
    pub sleeping: bool,
    pub alive: bool,
    pub updated_at: i64,
    pub last_care: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TgDecay {
    pub state: TgSnapshot,
    /// true, если decay что-то изменил: Kotlin решает, писать ли prefs.
    pub changed: bool,
}

fn to_state(s: &TgSnapshot) -> TgState {
    TgState {
        hunger: s.hunger,
        mood: s.mood,
        energy: s.energy,
        health: s.health,
        sleeping: s.sleeping,
        alive: s.alive,
        updated_at: s.updated_at,
        last_care: s.last_care,
    }
}

fn from_state(s: &TgState) -> TgSnapshot {
    TgSnapshot {
        hunger: s.hunger,
        mood: s.mood,
        energy: s.energy,
        health: s.health,
        sleeping: s.sleeping,
        alive: s.alive,
        updated_at: s.updated_at,
        last_care: s.last_care,
    }
}

#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[uniffi::export]
pub fn apply_decay(snapshot: TgSnapshot, now_ms: i64) -> TgDecay {
    let mut state = to_state(&snapshot);
    let before = state.clone();
    tg::apply_decay(&mut state, now_ms);
    TgDecay { state: from_state(&state), changed: state != before }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> TgSnapshot {
        TgSnapshot {
            hunger: 10, mood: 10, energy: 10, health: 10,
            sleeping: false, alive: true, updated_at: 1_000_000, last_care: 1_000_000,
        }
    }

    #[test]
    fn core_version_is_semver() {
        assert_eq!(core_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn decay_forwards_and_reports_change() {
        let r = apply_decay(snapshot(), 1_000_000 + crate::tg::DECAY_MS);
        assert!(r.changed);
        assert_eq!(r.state.hunger, 9);
    }

    #[test]
    fn dead_pet_is_not_reported_changed() {
        let mut s = snapshot();
        s.alive = false;
        let r = apply_decay(s, 9_999_999);
        assert!(!r.changed);
        assert_eq!(r.state.updated_at, 1_000_000);
    }
}
