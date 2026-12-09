//! «В такт»: тапни, когда питомец самый большой. Нужно 4 раза.
//!
//! Kotlin (TamagotchiActivity.gameBeat): пульс каждые 16 мс (стр. 775),
//! scale = 1 + 0.4 * abs(sin(t / 1200 * pi)), где t = (now - born) % 1200
//! (стр. 769-772). Тап засчитывается при scale >= 1.32 (стр. 787),
//! победа при hits >= 4 (стр. 791). Промах НЕ заканчивает игру и не
//! ограничен числом попыток: он только сбрасывает hits в 0 (стр. 792-794).
//! Единственный проигрыш — таймаут 15_000 мс (стр. 800).
//! Время здесь — elapsed-ms с начала игры; дебаунса у Kotlin нет, поэтому
//! несколько тапов в одном пике каждый засчитывается отдельно.

/// Период пульса в мс (Kotlin: % 1_200L и / 1_200f).
pub const PERIOD_MS: i64 = 1_200;
/// Базовый масштаб (Kotlin: 1f + ...).
pub const BASE_SCALE: f32 = 1.0;
/// Амплитуда пульса (Kotlin: 0.4f * abs(sin(...))); максимум scale = 1.4.
pub const AMPLITUDE: f32 = 0.4;
/// Порог успешного тапа (Kotlin: scale >= 1.32f).
pub const HIT_THRESHOLD: f32 = 1.32;
/// Успешных тапов подряд для победы (Kotlin: hits >= 4); промах сбрасывает счёт.
pub const WIN_HITS: i32 = 4;
/// Дедлайн игры в мс (Kotlin: postDelayed(timeout, 15_000L)).
pub const DEADLINE_MS: i64 = 15_000;

/// Чистая функция пульса: масштаб питомца на elapsed-мс elapsed_ms.
/// Совпадает с формулой Kotlin на строках 769-772; отрицательное время
/// заворачивается в период через rem_euclid.
pub fn scale_at(elapsed_ms: i64) -> f32 {
    let t = elapsed_ms.rem_euclid(PERIOD_MS) as f32;
    BASE_SCALE + AMPLITUDE * (t / PERIOD_MS as f32 * core::f32::consts::PI).sin().abs()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BeatOutcome {
    /// Тап при scale >= порога, счёт вырос, игра продолжается.
    Hit,
    /// Тап при scale < порога: hits сброшен в 0, игра продолжается.
    Miss,
    /// Четвёртый успешный тап подряд — победа.
    Win,
    /// Игра уже окончена или достигнут дедлайн 15_000 мс.
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BeatState {
    Playing,
    Won,
    Lost,
}

pub struct BeatGame {
    hits: i32,
    state: BeatState,
}

impl BeatGame {
    pub fn new() -> Self {
        Self {
            hits: 0,
            state: BeatState::Playing,
        }
    }

    /// Масштаб на elapsed-мс (делегирует свободной функции scale_at).
    pub fn scale_at(&self, elapsed_ms: i64) -> f32 {
        scale_at(elapsed_ms)
    }

    pub fn hits(&self) -> i32 {
        self.hits
    }

    pub fn state(&self) -> BeatState {
        self.state
    }

    /// Кадровый вызов от вью: в момент ровно DEADLINE_MS игра уже Lost.
    pub fn update(&mut self, now_ms: i64) -> BeatState {
        if self.state == BeatState::Playing && now_ms >= DEADLINE_MS {
            self.state = BeatState::Lost;
        }
        self.state
    }

    /// Тап в момент now_ms: успех при scale_at(now_ms) >= HIT_THRESHOLD.
    /// Промах сбрасывает hits в 0 (Kotlin стр. 793) и не завершает игру —
    /// лимита попыток в Kotlin нет, только дедлайн.
    pub fn tap(&mut self, now_ms: i64) -> BeatOutcome {
        if self.state != BeatState::Playing {
            return BeatOutcome::Over;
        }
        if now_ms >= DEADLINE_MS {
            self.state = BeatState::Lost;
            return BeatOutcome::Over;
        }
        if scale_at(now_ms) >= HIT_THRESHOLD {
            self.hits += 1;
            if self.hits >= WIN_HITS {
                self.state = BeatState::Won;
                BeatOutcome::Win
            } else {
                BeatOutcome::Hit
            }
        } else {
            self.hits = 0;
            BeatOutcome::Miss
        }
    }
}

impl Default for BeatGame {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_scale(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-4,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn scale_matches_kotlin_pulse_shape() {
        assert_scale(scale_at(0), 1.0);
        assert_scale(scale_at(300), 1.0 + 0.4 * core::f32::consts::FRAC_1_SQRT_2);
        assert_scale(scale_at(600), 1.4);
        assert_scale(scale_at(900), 1.0 + 0.4 * core::f32::consts::FRAC_1_SQRT_2);
        assert_scale(scale_at(1_200), 1.0);
        assert_scale(scale_at(1_800), 1.4);
        assert_scale(scale_at(2_400), 1.0);
    }

    #[test]
    fn scale_at_method_matches_free_function() {
        let g = BeatGame::new();
        for t in [0, 123, 355, 600, 1_199, 15_000, -1] {
            assert_eq!(g.scale_at(t), scale_at(t));
        }
    }

    #[test]
    fn threshold_boundary_is_first_ms_at_threshold() {
        let first = (0..PERIOD_MS)
            .find(|&t| scale_at(t) >= HIT_THRESHOLD)
            .expect("пик выше порога");
        assert!(first > 0);
        assert!(scale_at(first - 1) < HIT_THRESHOLD);

        let mut miss = BeatGame::new();
        assert_eq!(miss.tap(first - 1), BeatOutcome::Miss);

        let mut hit = BeatGame::new();
        assert_eq!(hit.tap(first), BeatOutcome::Hit);

        let last = (0..PERIOD_MS)
            .rev()
            .find(|&t| scale_at(t) >= HIT_THRESHOLD)
            .unwrap();
        let mut g = BeatGame::new();
        assert_eq!(g.tap(last), BeatOutcome::Hit);
        let mut g2 = BeatGame::new();
        assert_eq!(g2.tap(last + 1), BeatOutcome::Miss);
    }

    #[test]
    fn win_after_four_successful_taps_at_peaks() {
        let mut g = BeatGame::new();
        assert_eq!(g.tap(600), BeatOutcome::Hit);
        assert_eq!(g.tap(1_800), BeatOutcome::Hit);
        assert_eq!(g.tap(3_000), BeatOutcome::Hit);
        assert_eq!(g.tap(4_200), BeatOutcome::Win);
        assert_eq!(g.hits(), WIN_HITS);
        assert_eq!(g.state(), BeatState::Won);
        assert_eq!(g.tap(5_400), BeatOutcome::Over);
        assert_eq!(g.hits(), WIN_HITS);
    }

    #[test]
    fn rapid_taps_in_one_peak_each_count_like_kotlin() {
        let mut g = BeatGame::new();
        let mut last = BeatOutcome::Miss;
        for dt in 0..WIN_HITS {
            last = g.tap(600 + dt as i64);
        }
        assert_eq!(last, BeatOutcome::Win);
    }

    #[test]
    fn miss_resets_hits_but_not_game() {
        let mut g = BeatGame::new();
        assert_eq!(g.tap(600), BeatOutcome::Hit);
        assert_eq!(g.tap(601), BeatOutcome::Hit);
        assert_eq!(g.hits(), 2);
        assert_eq!(g.tap(1_200), BeatOutcome::Miss);
        assert_eq!(g.hits(), 0);
        assert_eq!(g.state(), BeatState::Playing);
        assert_eq!(g.tap(1_800), BeatOutcome::Hit);
        assert_eq!(g.hits(), 1);
    }

    #[test]
    fn no_attempts_limit_only_deadline() {
        let mut g = BeatGame::new();
        for _ in 0..100 {
            assert_eq!(g.tap(0), BeatOutcome::Miss);
        }
        assert_eq!(g.state(), BeatState::Playing);
        assert_eq!(g.hits(), 0);
    }

    #[test]
    fn deadline_boundary() {
        let mut g = BeatGame::new();
        assert_eq!(g.update(DEADLINE_MS - 1), BeatState::Playing);
        assert_eq!(g.update(DEADLINE_MS), BeatState::Lost);

        assert_scale(scale_at(15_000), 1.4);
        let mut fresh = BeatGame::new();
        assert_eq!(fresh.tap(15_000), BeatOutcome::Over);
        assert_eq!(fresh.state(), BeatState::Lost);
        assert_eq!(fresh.hits(), 0);
    }

    #[test]
    fn tap_just_before_deadline_at_peak_still_counts() {
        let mut g = BeatGame::new();
        assert_eq!(g.tap(DEADLINE_MS - 1), BeatOutcome::Hit);
        assert_eq!(g.state(), BeatState::Playing);
    }

    #[test]
    fn deterministic_replay() {
        let script = [0, 300, 600, 601, 1_200, 1_800, 3_000, 4_200, 15_000];
        let run = |g: &mut BeatGame| script.iter().map(|&t| g.tap(t)).collect::<Vec<_>>();
        let mut a = BeatGame::new();
        let mut b = BeatGame::new();
        assert_eq!(run(&mut a), run(&mut b));
        assert_eq!(a.state(), b.state());
        assert_eq!(a.hits(), b.hits());
    }
}
