//! «Напёрстки»: угадать, под каким стаканом питомец.
//!
//! Источник: TamagotchiActivity.kt gameCups (строки 390–439).
//! В Kotlin перетасовки НЕТ: hide = Random.nextInt(3) (строка 411), три кнопки
//! сразу активны (строки 413–437), один выбор — конец (done, строки 412, 422).
//! Поэтому swaps всегда пуст: список шагов есть в API для вьюхи, но шагов нет.

use crate::rng::Rng;

/// Число стаканов (Kotlin: nextInt(3) и цикл 0 until 3, строки 411, 413).
pub const CUP_COUNT: u8 = 3;

/// Один шаг перетасовки (from -> to). В текущем Kotlin таких шагов нет,
/// swaps пуст; тип оставлен как данные шага для будущей анимации вьюхи.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct CupSwap {
    pub from: u8,
    pub to: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum CupsState {
    Waiting,
    Won,
    Lost,
}

pub struct CupsGame {
    swaps: Vec<CupSwap>,
    pet_cup: u8,
    picked: Option<u8>,
    state: CupsState,
}

impl CupsGame {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        // Та же форма случайности, что Random.nextInt(3) (строка 411): ниже(3).
        let pet_cup = rng.below(CUP_COUNT as u64) as u8;
        Self {
            swaps: Vec::new(),
            pet_cup,
            picked: None,
            state: CupsState::Waiting,
        }
    }

    /// Шаги перетасовки для вьюхи. В Kotlin их нет — всегда пустой список.
    pub fn swaps(&self) -> &[CupSwap] {
        &self.swaps
    }

    /// Стакан, под которым питомец. Вьюха показывает его только после выбора
    /// (Kotlin показывает hide + 1 в тексте поражения, строка 430).
    pub fn pet_cup(&self) -> u8 {
        self.pet_cup
    }

    pub fn state(&self) -> CupsState {
        self.state
    }

    pub fn picked_cup(&self) -> Option<u8> {
        self.picked
    }

    pub fn is_won(&self) -> bool {
        self.state == CupsState::Won
    }

    /// Выбор стакана 0..CUP_COUNT. Первый выбор решает (Kotlin done, строка 422):
    /// совпал с pet_cup — true/Won (строки 424–427), иначе false/Lost (строки 428–430).
    /// Номер вне 0..CUP_COUNT — false, выбор не засчитывается (в UI таких кнопок нет).
    /// Повторный выбор ничего не меняет и возвращает исход первого.
    pub fn pick(&mut self, cup: u8) -> bool {
        if self.picked.is_some() {
            return self.state == CupsState::Won;
        }
        if cup >= CUP_COUNT {
            return false;
        }
        self.picked = Some(cup);
        if cup == self.pet_cup {
            self.state = CupsState::Won;
            true
        } else {
            self.state = CupsState::Lost;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_cup_always_in_range() {
        for seed in 0..100_u64 {
            assert!(CupsGame::new(seed).pet_cup() < CUP_COUNT);
        }
    }

    #[test]
    fn no_swaps_as_in_kotlin() {
        // gameCups только прячет и сразу даёт кнопки (строки 411–437): шагов нет.
        for seed in 0..10_u64 {
            assert!(CupsGame::new(seed).swaps().is_empty());
        }
    }

    #[test]
    fn applying_swaps_lands_on_pet_cup() {
        let g = CupsGame::new(7);
        // Пустой swaps: позиция питомца не меняется и уже финальная.
        let mut pos = g.pet_cup();
        for s in g.swaps() {
            if pos == s.from {
                pos = s.to;
            } else if pos == s.to {
                pos = s.from;
            }
        }
        assert_eq!(pos, g.pet_cup());
    }

    #[test]
    fn same_seed_same_pet_cup() {
        assert_eq!(CupsGame::new(42).pet_cup(), CupsGame::new(42).pet_cup());
        assert_eq!(CupsGame::new(0).pet_cup(), CupsGame::new(0).pet_cup());
    }

    #[test]
    fn different_seeds_differ_somewhere() {
        let first = CupsGame::new(0).pet_cup();
        assert!((0..50_u64).any(|s| CupsGame::new(s).pet_cup() != first));
    }

    #[test]
    fn win_path() {
        let mut g = CupsGame::new(3);
        assert_eq!(g.state(), CupsState::Waiting);
        assert!(g.pick(g.pet_cup()));
        assert_eq!(g.state(), CupsState::Won);
        assert!(g.is_won());
        assert_eq!(g.picked_cup(), Some(g.pet_cup()));
    }

    #[test]
    fn lose_path() {
        let mut g = CupsGame::new(3);
        let wrong = (g.pet_cup() + 1) % CUP_COUNT;
        assert!(!g.pick(wrong));
        assert_eq!(g.state(), CupsState::Lost);
        assert!(!g.is_won());
    }

    #[test]
    fn second_pick_does_not_change_outcome() {
        let mut g = CupsGame::new(5);
        let win = g.pick(g.pet_cup());
        let other = (g.pet_cup() + 1) % CUP_COUNT;
        assert_eq!(g.pick(other), win);
        assert_eq!(g.picked_cup(), Some(g.pet_cup()));
        if win {
            assert_eq!(g.state(), CupsState::Won);
        }
    }

    #[test]
    fn invalid_cup_does_not_consume_pick() {
        let mut g = CupsGame::new(9);
        assert!(!g.pick(CUP_COUNT));
        assert!(!g.pick(u8::MAX));
        assert_eq!(g.state(), CupsState::Waiting);
        assert_eq!(g.picked_cup(), None);
        // После неверных номеров настоящий выбор ещё работает.
        assert!(g.pick(g.pet_cup()));
        assert_eq!(g.state(), CupsState::Won);
    }
}
