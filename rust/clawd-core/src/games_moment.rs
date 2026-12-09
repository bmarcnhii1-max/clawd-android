//! «Момент»: жми, когда ползунок в зелёной зоне. Победа — одно попадание, попыток 3.

/// Границы зелёной зоны в промилле: Kotlin-позиция 70..=90 из 100.
pub const ZONE_MIN: i32 = 700;
pub const ZONE_MAX: i32 = 900;
/// Сколько промахов до поражения (Kotlin: tries = 3).
pub const MAX_ATTEMPTS: i32 = 3;
/// Шаг ползунка в Kotlin: тик каждые 20 мс.
pub const TICK_MS: i64 = 20;
/// Время подъёма 0 -> 1000: шаг 4/3 из диапазона 100 за тик — это 75 тиков по 20 мс.
pub const MS_TO_MAX: i64 = 1500;
/// Полный период туда-обратно: подъём и спуск по 1500 мс.
pub const PERIOD_MS: i64 = 3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MomentState {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MomentOutcome {
    Win,
    Miss { attempts_left: i32 },
    Over,
}

pub struct MomentGame {
    attempts_left: i32,
    state: MomentState,
}

impl MomentGame {
    pub fn new() -> Self {
        Self {
            attempts_left: MAX_ATTEMPTS,
            state: MomentState::Playing,
        }
    }

    pub fn state(&self) -> MomentState {
        self.state
    }

    pub fn attempts_left(&self) -> i32 {
        self.attempts_left
    }

    /// Позиция ползунка в промилле 0..=1000 как чистая функция прошедших мс.
    ///
    /// В Kotlin ползунок идёт шагом 4/3 по шкале 0..100 каждые 20 мс,
    /// на концах разворачивается (clamp + смена знака шага): до верха 75 тиков,
    /// то есть 1500 мс, и ещё столько же назад. Тот же темп и период здесь —
    /// треугольная волна с периодом 3000 мс, без состояния и дёрганности handler.
    /// Отрицательное время (до старта) даёт 0.
    pub fn position_at(&self, elapsed_ms: i64) -> i32 {
        if elapsed_ms <= 0 {
            return 0;
        }
        let phase = elapsed_ms.rem_euclid(PERIOD_MS);
        let dist = if phase <= MS_TO_MAX {
            phase
        } else {
            PERIOD_MS - phase
        };
        // 1000 промилле за 1500 мс — это 2/3 в мс; округление до ближайшего
        // целого для дроби с знаменателем 3 делается точно, в целых числах.
        ((dist * 2 + 1) / 3) as i32
    }

    /// Нажатие в момент elapsed_ms от старта игры.
    ///
    /// Попадание в зону 700..=900 включительно — победа. Промах отнимает попытку:
    /// пока попытки остаются, возвращается Miss с их остатком, последняя —
    /// Over. После победы или поражения Tap идемпотентен и исход не меняет.
    pub fn tap(&mut self, elapsed_ms: i64) -> MomentOutcome {
        match self.state {
            MomentState::Won => return MomentOutcome::Win,
            MomentState::Lost => return MomentOutcome::Over,
            MomentState::Playing => {}
        }
        let pos = self.position_at(elapsed_ms);
        if (ZONE_MIN..=ZONE_MAX).contains(&pos) {
            self.state = MomentState::Won;
            MomentOutcome::Win
        } else {
            self.attempts_left -= 1;
            if self.attempts_left <= 0 {
                self.state = MomentState::Lost;
                MomentOutcome::Over
            } else {
                MomentOutcome::Miss {
                    attempts_left: self.attempts_left,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_zero_and_rises() {
        let g = MomentGame::new();
        assert_eq!(g.position_at(0), 0);
        assert_eq!(g.position_at(750), 500);
        assert_eq!(g.position_at(1_500), 1_000);
    }

    #[test]
    fn sweep_turns_at_both_ends() {
        let g = MomentGame::new();
        assert_eq!(g.position_at(1_499), 999);
        assert_eq!(g.position_at(1_500), 1_000);
        assert_eq!(g.position_at(1_501), 999);
        assert_eq!(g.position_at(2_250), 500);
        assert_eq!(g.position_at(2_999), 1);
        assert_eq!(g.position_at(3_000), 0);
        assert_eq!(g.position_at(3_001), 1);
    }

    #[test]
    fn sweep_repeats_every_period() {
        let g = MomentGame::new();
        for t in [0, 700, 1_050, 1_500, 2_200, 3_000] {
            assert_eq!(g.position_at(t), g.position_at(t + PERIOD_MS));
            assert_eq!(g.position_at(t), g.position_at(t + 7 * PERIOD_MS));
        }
    }

    #[test]
    fn negative_elapsed_is_start() {
        let g = MomentGame::new();
        assert_eq!(g.position_at(-1), 0);
        assert_eq!(g.position_at(-60_000), 0);
    }

    #[test]
    fn position_is_pure_and_stays_in_range() {
        let mut g = MomentGame::new();
        for t in (0..=6_000).step_by(7) {
            let p = g.position_at(t);
            assert!((0..=1_000).contains(&p), "t={t} p={p}");
            assert_eq!(p, g.position_at(t));
        }
        // Попытки ползунок не двигают: позиция зависит только от времени.
        assert_eq!(g.tap(0), MomentOutcome::Miss { attempts_left: 2 });
        assert_eq!(g.position_at(750), 500);
    }

    #[test]
    fn zone_bounds_are_per_mille_of_kotlin_70_to_90() {
        assert_eq!(ZONE_MIN, 700);
        assert_eq!(ZONE_MAX, 900);
        let g = MomentGame::new();
        assert_eq!(g.position_at(1_050), ZONE_MIN);
        assert_eq!(g.position_at(1_350), ZONE_MAX);
        assert_eq!(g.position_at(1_650), ZONE_MAX);
        assert_eq!(g.position_at(1_950), ZONE_MIN);
    }

    #[test]
    fn tap_inside_zone_wins() {
        let mut g = MomentGame::new();
        assert_eq!(g.tap(1_200), MomentOutcome::Win);
        assert_eq!(g.state(), MomentState::Won);
        assert_eq!(g.attempts_left(), MAX_ATTEMPTS);
    }

    #[test]
    fn tap_exactly_at_zone_edges_wins_both_ways() {
        for t in [1_050, 1_350, 1_650, 1_950] {
            let mut g = MomentGame::new();
            assert_eq!(g.tap(t), MomentOutcome::Win, "t={t}");
            assert_eq!(g.state(), MomentState::Won);
        }
    }

    #[test]
    fn tap_just_outside_zone_misses() {
        let mut below = MomentGame::new();
        assert_eq!(below.position_at(1_049), ZONE_MIN - 1);
        assert_eq!(
            below.tap(1_049),
            MomentOutcome::Miss { attempts_left: 2 }
        );
        let mut above = MomentGame::new();
        assert_eq!(above.position_at(1_351), ZONE_MAX + 1);
        assert_eq!(
            above.tap(1_351),
            MomentOutcome::Miss { attempts_left: 2 }
        );
        assert_eq!(above.state(), MomentState::Playing);
        assert_eq!(above.attempts_left(), 2);
    }

    #[test]
    fn three_misses_lose_the_game() {
        let mut g = MomentGame::new();
        assert_eq!(g.tap(0), MomentOutcome::Miss { attempts_left: 2 });
        assert_eq!(g.tap(0), MomentOutcome::Miss { attempts_left: 1 });
        assert_eq!(g.tap(0), MomentOutcome::Over);
        assert_eq!(g.state(), MomentState::Lost);
        assert_eq!(g.attempts_left(), 0);
    }

    #[test]
    fn taps_after_terminal_outcome_change_nothing() {
        let mut won = MomentGame::new();
        assert_eq!(won.tap(1_200), MomentOutcome::Win);
        assert_eq!(won.tap(0), MomentOutcome::Win);
        assert_eq!(won.state(), MomentState::Won);
        assert_eq!(won.attempts_left(), MAX_ATTEMPTS);

        let mut lost = MomentGame::new();
        for _ in 0..MAX_ATTEMPTS {
            lost.tap(0);
        }
        // Попадание во времени уже не воскрешает проигранную игру.
        assert_eq!(lost.tap(1_200), MomentOutcome::Over);
        assert_eq!(lost.state(), MomentState::Lost);
        assert_eq!(lost.attempts_left(), 0);
    }

    #[test]
    fn same_seed_same_run() {
        // У «Момента» нет случайности: одинаковые нажатия — одинаковые исходы.
        let mut a = MomentGame::new();
        let mut b = MomentGame::new();
        for t in [0, 100, 1_049, 1_200, 5_000] {
            assert_eq!(a.tap(t), b.tap(t), "t={t}");
        }
        assert_eq!(a.state(), b.state());
        assert_eq!(a.attempts_left(), b.attempts_left());
    }
}
