//! «Догонялки»: тапнуть по мечущемуся питомцу 6 раз за 12 секунд.
//!
//! Источник: TamagotchiActivity.kt gameCatch (строки 295–387).
//! Чистая логика: время приходит параметрами (мс), вьюха только ставит
//! питомца по side() * 90dp и отдаёт смещение тапа от центра питомца.

use crate::rng::Rng;

/// Полная длительность игры, мс (Kotlin: postDelayed(timeout, 12_000L), строка 384).
pub const DURATION_MS: i64 = 12_000;
/// Попаданий для победы (Kotlin: caught >= 6, строка 367).
pub const WIN_CAUGHT: u32 = 6;
/// Интервал прыжков по расписанию, мс (Kotlin: postDelayed(this, 380L), строка 377).
pub const HOP_INTERVAL_MS: i64 = 380;
/// Смещение питомца от центра, dp (Kotlin: side * dp(90), строка 348). В px переводит вьюха.
pub const HOP_OFFSET_DP: i32 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum CatchState {
    Running,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum CatchOutcome {
    Hit,
    Miss,
    Win,
    Over,
}

pub struct CatchGame {
    /// Знак стороны: +1 / -1. Вьюха: translationX = side * 90dp.
    side: i32,
    caught: u32,
    state: CatchState,
    /// None, пока tick/tap не передали первое время. Первый вызов и есть
    /// Kotlin handler.post(hopTick) (строка 383): старт + немедленный прыжок.
    start_ms: Option<i64>,
    /// Время последнего прыжка питомца (по расписанию или от промаха).
    last_hop_ms: i64,
}

impl CatchGame {
    pub fn new(seed: u64) -> Self {
        // Kotlin фиксирует side = 1f (строка 344) и первый hop его переворачивает.
        // Здесь начальная сторона тянется из seed (API требует new(seed)),
        // дальше расписание строго чередуется, как в Kotlin.
        let mut rng = Rng::new(seed);
        let side = if rng.below(2) == 0 { -1 } else { 1 };
        Self {
            side,
            caught: 0,
            state: CatchState::Running,
            start_ms: None,
            last_hop_ms: 0,
        }
    }

    pub fn state(&self) -> CatchState {
        self.state
    }

    pub fn caught(&self) -> u32 {
        self.caught
    }

    /// Текущий знак стороны (+1/-1) для вьюхи: translationX = side * 90dp.
    pub fn side(&self) -> i32 {
        self.side
    }

    /// Продвинуть расписание ко времени now_ms и вернуть состояние.
    /// Первый вызов запускает игру и делает немедленный прыжок (строка 383);
    /// дальше прыжок каждые HOP_INTERVAL_MS (строки 373–378), в конце — Lost.
    pub fn tick(&mut self, now_ms: i64) -> CatchState {
        self.advance(now_ms);
        self.state
    }

    /// Тап ACTION_DOWN в момент now_ms. dx_px/dy_px — смещение тапа от центра
    /// питомца (Kotlin: abs(e.x - centerX) <= hitHw, abs(e.y - height/2) <= hitHh,
    /// строки 360–363). Попадание — |dx| <= half_w_px и |dy| <= half_h_px.
    ///
    /// Hit: caught +1, питомец не прыгает (строки 364–367). Miss: питомец тут же
    /// прыгает в другую сторону (строка 369) и расписание прыжков идёт от now_ms
    /// (следующий плановый прыжок — через HOP_INTERVAL_MS от промаха).
    /// Тап после дедлайна или конца игры — Over, счёт и сторона не меняются.
    pub fn tap(
        &mut self,
        now_ms: i64,
        dx_px: i32,
        dy_px: i32,
        half_w_px: i32,
        half_h_px: i32,
    ) -> CatchOutcome {
        self.advance(now_ms);
        if self.state != CatchState::Running {
            return CatchOutcome::Over;
        }
        let hit =
            (dx_px as i64).abs() <= half_w_px as i64 && (dy_px as i64).abs() <= half_h_px as i64;
        if hit {
            self.caught += 1;
            if self.caught >= WIN_CAUGHT {
                self.state = CatchState::Won;
                CatchOutcome::Win
            } else {
                CatchOutcome::Hit
            }
        } else {
            self.side = -self.side;
            self.last_hop_ms = now_ms;
            CatchOutcome::Miss
        }
    }

    fn advance(&mut self, now_ms: i64) {
        if self.start_ms.is_none() {
            if self.state != CatchState::Running {
                return;
            }
            self.start_ms = Some(now_ms);
            self.side = -self.side;
            self.last_hop_ms = now_ms;
            return;
        }
        if self.state != CatchState::Running {
            return;
        }
        let Some(start) = self.start_ms else {
            return;
        };
        if now_ms - start >= DURATION_MS {
            self.state = CatchState::Lost;
            return;
        }
        if now_ms > self.last_hop_ms {
            let intervals = (now_ms - self.last_hop_ms) / HOP_INTERVAL_MS;
            if intervals > 0 {
                if intervals % 2 == 1 {
                    self.side = -self.side;
                }
                self.last_hop_ms += intervals * HOP_INTERVAL_MS;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(g: &mut CatchGame, now: i64) -> CatchOutcome {
        g.tap(now, 0, 0, 10, 10)
    }

    #[test]
    fn win_path_six_hits() {
        let mut g = CatchGame::new(1);
        assert_eq!(g.tick(0), CatchState::Running);
        for i in 1..WIN_CAUGHT {
            assert_eq!(hit(&mut g, i as i64 * 100), CatchOutcome::Hit);
            assert_eq!(g.caught(), i);
        }
        assert_eq!(hit(&mut g, 600), CatchOutcome::Win);
        assert_eq!(g.caught(), 6);
        assert_eq!(g.state(), CatchState::Won);
        // Тап после победы — Over, счёт не растёт.
        assert_eq!(hit(&mut g, 700), CatchOutcome::Over);
        assert_eq!(g.caught(), WIN_CAUGHT);
    }

    #[test]
    fn lose_path_deadline() {
        let mut g = CatchGame::new(1);
        assert_eq!(g.tick(1_000), CatchState::Running);
        assert_eq!(g.tick(1_000 + DURATION_MS - 1), CatchState::Running);
        assert_eq!(g.tick(1_000 + DURATION_MS), CatchState::Lost);
        assert_eq!(g.state(), CatchState::Lost);
    }

    #[test]
    fn tap_after_deadline_is_over() {
        let mut g = CatchGame::new(1);
        g.tick(0);
        assert_eq!(hit(&mut g, 100), CatchOutcome::Hit);
        // Ровно на дедлайне игра уже проиграна (12_000 от старта, строка 384).
        assert_eq!(hit(&mut g, DURATION_MS), CatchOutcome::Over);
        assert_eq!(g.caught(), 1);
        assert_eq!(g.state(), CatchState::Lost);
        assert_eq!(hit(&mut g, DURATION_MS + 1), CatchOutcome::Over);
    }

    #[test]
    fn first_tick_flips_and_hop_every_380ms() {
        let mut g = CatchGame::new(1);
        let initial = g.side();
        g.tick(0); // немедленный hop из handler.post (строка 383)
        let after_first = g.side();
        assert_eq!(after_first, -initial);
        assert_eq!(g.tick(HOP_INTERVAL_MS - 1), CatchState::Running);
        assert_eq!(g.side(), after_first);
        g.tick(HOP_INTERVAL_MS);
        assert_eq!(g.side(), -after_first);
        g.tick(2 * HOP_INTERVAL_MS - 1);
        assert_eq!(g.side(), -after_first);
        g.tick(2 * HOP_INTERVAL_MS);
        assert_eq!(g.side(), after_first);
    }

    #[test]
    fn miss_flips_immediately_and_resets_hop_timer() {
        let mut g = CatchGame::new(1);
        g.tick(0);
        let side_before = g.side();
        // Промах в момент 100: сразу другая сторона, следующий прыжок в 100+380.
        assert_eq!(g.tap(100, 11, 0, 10, 10), CatchOutcome::Miss);
        assert_eq!(g.side(), -side_before);
        assert_eq!(g.caught(), 0);
        g.tick(100 + HOP_INTERVAL_MS - 1);
        assert_eq!(g.side(), -side_before);
        g.tick(100 + HOP_INTERVAL_MS);
        assert_eq!(g.side(), side_before);
    }

    #[test]
    fn hit_on_boundary_counts_outside_misses() {
        let mut g = CatchGame::new(1);
        g.tick(0);
        // Граница включительно: abs <= hitHw/hitHh (строки 361–362).
        assert_eq!(g.tap(10, 10, -10, 10, 10), CatchOutcome::Hit);
        assert_eq!(g.tap(20, 0, 11, 10, 10), CatchOutcome::Miss);
        assert_eq!(g.tap(30, -11, 0, 10, 10), CatchOutcome::Miss);
        assert_eq!(g.caught(), 1);
    }

    #[test]
    fn tap_starts_game_when_no_tick_yet() {
        let mut g = CatchGame::new(1);
        assert_eq!(hit(&mut g, 5_000), CatchOutcome::Hit);
        assert_eq!(g.tick(5_000 + DURATION_MS - 1), CatchState::Running);
        assert_eq!(g.tick(5_000 + DURATION_MS), CatchState::Lost);
    }

    #[test]
    fn backwards_tick_is_noop() {
        let mut g = CatchGame::new(1);
        g.tick(1_000);
        let side = g.side();
        assert_eq!(g.tick(500), CatchState::Running);
        assert_eq!(g.side(), side);
        assert_eq!(g.state(), CatchState::Running);
    }

    #[test]
    fn same_seed_same_schedule_and_outcomes() {
        let mut a = CatchGame::new(42);
        let mut b = CatchGame::new(42);
        for now in [0_i64, 100, 379, 380, 500, 759, 760, 1_000] {
            assert_eq!(a.tick(now), b.tick(now));
            assert_eq!(a.side(), b.side());
        }
        for now in [1_100_i64, 1_200] {
            assert_eq!(hit(&mut a, now), hit(&mut b, now));
            assert_eq!(a.caught(), b.caught());
            assert_eq!(a.side(), b.side());
        }
    }
}
