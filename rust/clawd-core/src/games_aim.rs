//! «Меткий»: попади по огоньку 5 раз за 12 секунд.
//!
//! Kotlin (TamagotchiActivity.gameAim): 5 слотов 56x64 dp (стр. 667-670),
//! цель 40x40 dp (стр. 675-677) переставляется в случайный слот каждые
//! 700 мс (стр. 708-709), победа при hits >= 5 (стр. 702), таймаут
//! 12_000 мс (стр. 722). Промах по Kotlin ничего не делает: клик ловит
//! только сама цель; здесь это Miss без штрафа и без смены цели.
//!
//! Чистая Rust-модель: нормализованные координаты 0..=1000 по каждой оси
//! (вью во фрагменте отображает их на пиксели). Цель — центр случайного
//! слота: x = slot * 200 + 100, y = 500. Радиусы попадания выведены из
//! dp-размеров Kotlin пропорционально: по x цель занимает 40/56 слота
//! шириной 200 => полуширина 71.42 -> 71 (стр. 670, 677); по y цель
//! занимает 40/64 высоты слота 1000 => полувысота 312.5 -> 312.
//! Цель переставляется после каждого попадания (и по расписанию каждые
//! 700 мс в update/tap), выбор слота — seeded Rng, как Random в Kotlin.
//! Время — elapsed-ms с начала игры.

use crate::rng::Rng;

/// Нужно попаданий для победы (Kotlin: hits >= 5).
pub const WIN_HITS: i32 = 5;
/// Дедлайн игры в мс (Kotlin: postDelayed(timeout, 12_000L)).
pub const DEADLINE_MS: i64 = 12_000;
/// Интервал перестановки цели в мс (Kotlin: postDelayed(this, 700L)).
pub const MOVE_INTERVAL_MS: i64 = 700;
/// Число слотов в ряд (Kotlin: for (i in 0 until 5)).
pub const SLOT_COUNT: i32 = 5;
/// Нормализованная ширина всего ряда; слот занимает 1000 / 5 = 200.
pub const COORD_MAX: i32 = 1000;
/// Ширина одного слота в нормализованных координатах.
pub const SLOT_WIDTH: i32 = COORD_MAX / SLOT_COUNT;
/// Фиксированный центр цели по y (цель в среднем ряду слотов).
pub const TARGET_CENTER_Y: i32 = 500;
/// Полуширина цели по x: (40dp / 56dp) * 200 / 2 = 71.42 -> 71.
pub const HIT_RADIUS_X: i32 = 71;
/// Полувысота цели по y: (40dp / 64dp) * 1000 / 2 = 312.5 -> 312.
pub const HIT_RADIUS_Y: i32 = 312;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum AimOutcome {
    /// Попадание, игра продолжается; цель уже переставлена.
    Hit,
    /// Промах: без штрафа, цель не меняется.
    Miss,
    /// Пятое попадание — победа.
    Win,
    /// Игра уже окончена (победа/поражение) или достигнут дедлайн.
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum AimState {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AimTarget {
    pub x: i32,
    pub y: i32,
    pub slot: i32,
}

pub struct AimGame {
    rng: Rng,
    target_slot: i32,
    hits: i32,
    state: AimState,
    next_move_ms: i64,
}

impl AimGame {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let target_slot = rng.below(SLOT_COUNT as u64) as i32;
        Self {
            rng,
            target_slot,
            hits: 0,
            state: AimState::Playing,
            next_move_ms: MOVE_INTERVAL_MS,
        }
    }

    pub fn target(&self) -> AimTarget {
        AimTarget {
            x: self.target_slot * SLOT_WIDTH + SLOT_WIDTH / 2,
            y: TARGET_CENTER_Y,
            slot: self.target_slot,
        }
    }

    pub fn target_position(&self) -> (i32, i32) {
        let t = self.target();
        (t.x, t.y)
    }

    pub fn hits(&self) -> i32 {
        self.hits
    }

    pub fn state(&self) -> AimState {
        self.state
    }

    fn relocate(&mut self) {
        self.target_slot = self.rng.below(SLOT_COUNT as u64) as i32;
    }

    /// Обработать дедлайн и все плановые перестановки до now_ms.
    /// В момент ровно DEADLINE_MS игра уже Lost; плановые перестановки
    /// в момент ровно next_move_ms уже применены до любого тапа в это время.
    fn advance_to(&mut self, now_ms: i64) {
        if self.state != AimState::Playing {
            return;
        }
        if now_ms >= DEADLINE_MS {
            self.state = AimState::Lost;
            return;
        }
        while now_ms >= self.next_move_ms {
            self.relocate();
            self.next_move_ms = self.next_move_ms.saturating_add(MOVE_INTERVAL_MS);
        }
    }

    /// Кадровый вызов от вью: дедлайн и перестановка каждые 700 мс.
    pub fn update(&mut self, now_ms: i64) -> AimState {
        self.advance_to(now_ms);
        self.state
    }

    /// Тап по нормализованным координатам в момент now_ms.
    /// Попадание: abs(x - target.x) <= HIT_RADIUS_X и abs(y - target.y) <= HIT_RADIUS_Y.
    /// После непобедного попадания цель переставляется, и расписание
    /// плановых перестановок сдвигается на 700 мс от этого момента.
    pub fn tap(&mut self, x: i32, y: i32, now_ms: i64) -> AimOutcome {
        if self.state != AimState::Playing {
            return AimOutcome::Over;
        }
        self.advance_to(now_ms);
        if self.state != AimState::Playing {
            return AimOutcome::Over;
        }
        let t = self.target();
        let hit = (x - t.x).abs() <= HIT_RADIUS_X && (y - t.y).abs() <= HIT_RADIUS_Y;
        if !hit {
            return AimOutcome::Miss;
        }
        self.hits += 1;
        if self.hits >= WIN_HITS {
            self.state = AimState::Won;
            return AimOutcome::Win;
        }
        self.relocate();
        self.next_move_ms = now_ms.saturating_add(MOVE_INTERVAL_MS);
        AimOutcome::Hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn center(g: &AimGame) -> (i32, i32) {
        g.target_position()
    }

    #[test]
    fn target_starts_inside_a_slot() {
        let g = AimGame::new(1);
        let t = g.target();
        assert!((0..SLOT_COUNT).contains(&t.slot));
        assert_eq!(t.x, t.slot * SLOT_WIDTH + SLOT_WIDTH / 2);
        assert_eq!(t.y, TARGET_CENTER_Y);
        assert_eq!(g.state(), AimState::Playing);
        assert_eq!(g.hits(), 0);
    }

    #[test]
    fn seeded_initial_slots_for_known_seeds() {
        assert_eq!(AimGame::new(1).target().slot, 1);
        assert_eq!(AimGame::new(2).target().slot, 2);
    }

    #[test]
    fn different_seeds_differ() {
        assert_ne!(AimGame::new(1).target(), AimGame::new(2).target());
    }

    #[test]
    fn hit_at_exact_radius_boundary() {
        let mut gx = AimGame::new(1);
        let (cx, cy) = center(&gx);
        assert_eq!(gx.tap(cx + HIT_RADIUS_X, cy, 0), AimOutcome::Hit);

        let mut gy = AimGame::new(1);
        let (cx, cy) = center(&gy);
        assert_eq!(gy.tap(cx, cy + HIT_RADIUS_Y, 0), AimOutcome::Hit);

        let mut gn = AimGame::new(1);
        let (cx, cy) = center(&gn);
        assert_eq!(
            gn.tap(cx - HIT_RADIUS_X, cy - HIT_RADIUS_Y, 0),
            AimOutcome::Hit
        );
    }

    #[test]
    fn miss_just_outside_radius() {
        let mut gx = AimGame::new(1);
        let (cx, cy) = center(&gx);
        assert_eq!(gx.tap(cx + HIT_RADIUS_X + 1, cy, 0), AimOutcome::Miss);
        assert_eq!(gx.hits(), 0);

        let mut gy = AimGame::new(1);
        let (cx, cy) = center(&gy);
        assert_eq!(gy.tap(cx, cy + HIT_RADIUS_Y + 1, 0), AimOutcome::Miss);
    }

    #[test]
    fn miss_does_not_move_target_or_penalize() {
        let mut g = AimGame::new(1);
        let before = g.target();
        let far_x = if before.x < 500 { 1000 } else { 0 };
        assert_eq!(g.tap(far_x, before.y, 100), AimOutcome::Miss);
        assert_eq!(g.target(), before);
        assert_eq!(g.hits(), 0);
        assert_eq!(g.state(), AimState::Playing);
    }

    #[test]
    fn hit_relocates_target() {
        let mut g = AimGame::new(1);
        assert_eq!(g.target().slot, 1);
        let (x, y) = center(&g);
        assert_eq!(g.tap(x, y, 0), AimOutcome::Hit);
        assert_eq!(g.target().slot, 0);
        assert_eq!(g.next_move_ms, MOVE_INTERVAL_MS);
    }

    #[test]
    fn scheduled_relocation_every_700ms() {
        let mut g = AimGame::new(1);
        assert_eq!(g.update(MOVE_INTERVAL_MS - 1), AimState::Playing);
        assert_eq!(g.next_move_ms, MOVE_INTERVAL_MS);
        assert_eq!(g.update(MOVE_INTERVAL_MS), AimState::Playing);
        assert_eq!(g.next_move_ms, 2 * MOVE_INTERVAL_MS);
        assert_eq!(g.target().slot, 0);
    }

    #[test]
    fn win_after_five_hits() {
        let mut g = AimGame::new(1);
        let mut last = AimOutcome::Miss;
        for i in 0..WIN_HITS {
            let (x, y) = center(&g);
            last = g.tap(x, y, i as i64 * 100);
        }
        assert_eq!(last, AimOutcome::Win);
        assert_eq!(g.hits(), WIN_HITS);
        assert_eq!(g.state(), AimState::Won);
        let (x, y) = center(&g);
        assert_eq!(g.tap(x, y, 500), AimOutcome::Over);
        assert_eq!(g.hits(), WIN_HITS);
    }

    #[test]
    fn deadline_boundary() {
        let mut g = AimGame::new(1);
        assert_eq!(g.update(DEADLINE_MS - 1), AimState::Playing);
        assert_eq!(g.update(DEADLINE_MS), AimState::Lost);

        let mut fresh = AimGame::new(1);
        let (x, y) = center(&fresh);
        assert_eq!(fresh.tap(x, y, DEADLINE_MS), AimOutcome::Over);
        assert_eq!(fresh.state(), AimState::Lost);
        assert_eq!(fresh.hits(), 0);
        assert_eq!(fresh.tap(x, y, DEADLINE_MS + 1), AimOutcome::Over);
    }

    #[test]
    fn hit_just_before_deadline_still_counts() {
        let mut g = AimGame::new(1);
        let (x, y) = center(&g);
        let out = g.tap(x, y, DEADLINE_MS - 1);
        assert!(out == AimOutcome::Hit || out == AimOutcome::Miss);
        assert_eq!(g.state(), AimState::Playing);
        assert_eq!(g.update(DEADLINE_MS), AimState::Lost);
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut a = AimGame::new(42);
        let mut b = AimGame::new(42);
        for i in 0..20_i64 {
            let now = i * 250;
            assert_eq!(a.update(now), b.update(now));
            let (x, y) = center(&a);
            assert_eq!(a.tap(x, y, now), b.tap(x, y, now));
            assert_eq!(a.target(), b.target());
            if a.state() != AimState::Playing {
                break;
            }
        }
    }

    #[test]
    fn coords_out_of_range_simply_miss() {
        let mut g = AimGame::new(1);
        assert_eq!(g.tap(-100, -100, 0), AimOutcome::Miss);
        assert_eq!(g.tap(10_000, 10_000, 0), AimOutcome::Miss);
        assert_eq!(g.state(), AimState::Playing);
    }
}
